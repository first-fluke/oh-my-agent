//! Which projects are the same for the compiler?
//!
//! In a large repository dozens of configs can take all that they say from one. Then their projects have the same files, and
//! behind those that a question is about the compiler goes the same way in each of them. So one of them can answer for all.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{ProjectPath, Refusal, SourceText};

use super::super::{Graph, is_script};
use crate::config::Config;
use crate::statements::{Reader, Token};

/// So many projects somebody looks at in vain. How the compiler goes through one is quick to see, but there can be a hundred.
const LOOKS: usize = 8;

/// Some files of the project with this config.
pub type Share<'f> = (Option<Rc<str>>, Vec<&'f ProjectPath>);

/// Projects that somebody asks one after the other, each about some of its files.
pub struct Waiting<'f> {
    projects: BTreeMap<Option<Rc<str>>, Vec<&'f ProjectPath>>,
    /// So many more can be looked at.
    looks: usize,
}

impl<'f> Waiting<'f> {
    /// Files, each with the config of the project in which somebody asks about it.
    pub fn new(files: impl Iterator<Item = (Option<Rc<str>>, &'f ProjectPath)>) -> Self {
        let mut projects = BTreeMap::<_, Vec<_>>::new();
        for (config, file) in files {
            projects.entry(config).or_default().push(file);
        }
        let looks = LOOKS;
        Self { projects, looks }
    }
}

impl Graph<'_> {
    /// Takes away the first of these projects, and of the others all files that can be asked about as if they were its own.
    /// Nothing when none is left. `own`: the file with the declaration, which the compiler gets as well.
    ///
    /// # Errors
    /// The question is over.
    pub fn together<'f>(
        &self,
        waiting: &mut Waiting<'f>,
        own: &ProjectPath,
    ) -> Result<Vec<Share<'f>>, Refusal> {
        let Waiting { projects, looks } = waiting;
        let mut together = Vec::from_iter(projects.pop_first());
        let Some((Some(config), _)) = together.first() else {
            return Ok(together);
        };
        let config = config.clone();
        // Somebody needs its order in any case. As long as that is known, nobody has to look at all projects to see which files
        // this one has, see [`Census`](super::Census).
        let order = || self.order(Some(&config), true);
        order()?;
        let others = projects.keys().flatten();
        let others = others.filter(|other| self.says_like(&config, other));
        let others: Vec<_> = others.cloned().collect();
        if others.is_empty() {
            return Ok(together);
        }
        let ambient = self.ambient(Some(&config), true)?;
        let number = |file: &ProjectPath| self.files.binary_search(file).ok();
        let heard = ambient.files.iter().filter(|file| self.is_heard(file));
        let heard: Vec<_> = heard.filter_map(number).collect();
        let own = Vec::from_iter(number(own));
        let has_packages = self.has_packages();
        for other in others {
            if *looks == 0 {
                break;
            }
            *looks -= 1;
            let there = self.order(Some(&other), true)?;
            // Only the orders for which somebody has asked last stay.
            let here = order()?;
            if self.ambient(Some(&other), true)? != ambient {
                continue;
            }
            let other = Some(other);
            let Some(files) = projects.get_mut(&other) else {
                continue;
            };
            let is_part = |file: &&ProjectPath| number(file).is_some_and(|file| there.has(file));
            let alike: Vec<_> = files.iter().copied().filter(is_part).collect();
            let begins = alike.iter().filter_map(|file| number(file));
            let mut begins: Vec<_> = begins.chain(heard.iter().copied()).collect();
            if has_packages {
                // What these say to everyone counts in the order in which they come, and that can be from each file with which the
                // compiler begins.
                let asked = together.iter().flat_map(|(_, files)| files);
                begins.extend(
                    asked
                        .filter_map(|file| number(file))
                        .chain(own.iter().copied()),
                );
            }
            // Nothing leads from these files to the declaration, or it is one of those behind them. So it can come at another turn.
            let mut both = [&begins, &own].into_iter();
            if !alike.is_empty() && both.all(|files| there.goes_like(&here, files)) {
                files.retain(|file| !is_part(file));
                if files.is_empty() {
                    projects.remove(&other);
                }
                together.push((other, alike));
                // The compiler takes longer for a project than somebody who looks at two.
                *looks += 2;
            }
        }
        Ok(together)
    }

    /// Does the compiler know the same from two configs, before it reads any file?
    fn says_like(&self, one: &str, other: &str) -> bool {
        let [this, that] = [one, other].map(|config| self.configs.read(config));
        let speaking = |config| {
            let speaking = self.speaking(Some(config)).into_iter();
            speaking.map(|(path, _)| path).collect::<Vec<_>>()
        };
        // In its own package a project has the source, whatever others get of it, see `Configs::has_source`.
        let built = |config: &Config| {
            let home = self.own.around(config.home());
            home.filter(|home| self.own.is_built(home))
        };
        // From the folder of its config the compiler looks for what no import names: packages for everyone, the one in
        // `/// <reference types="node" />`, and parts of the library.
        this.says_like(&that)
            && self.place_of(&this) == self.place_of(&that)
            && built(&this) == built(&that)
            && speaking(one) == speaking(other)
    }

    /// Does a file say anything to those that do not import it? If not, it does not matter when the compiler reads it. A file of
    /// the repository to which it leads is one of these itself, or counts only for those who import it. But a package can say
    /// something, and the order of a project does not have it.
    fn is_heard(&self, file: &ProjectPath) -> bool {
        let says = |text: Arc<SourceText>| {
            let (path, text) = (file.as_str(), text.as_str());
            text.contains("<reference")
                || self.speaks_for_everyone(file) && !declares_nothing(path, text)
        };
        self.has_packages() || self.context.read(file).ok().is_none_or(says)
    }
}

/// Does a file certainly declare nothing, like a test that only calls `describe()`? The compiler takes a file without imports for
/// a script, and what one declares everyone knows.
fn declares_nothing(path: &str, text: &str) -> bool {
    const WORDS: [&str; 14] = [
        "class",
        "const",
        "declare",
        "enum",
        "export",
        "function",
        "global",
        "import",
        "interface",
        "let",
        "module",
        "namespace",
        "type",
        "using",
    ];
    let mut read = Reader { text, at: 0 };
    let mut open = Vec::new();
    loop {
        match read.token() {
            Token::End => return open.is_empty() && !is_script(path),
            Token::Sign('(') => open.push(')'),
            Token::Sign('[') => open.push(']'),
            Token::Sign('{') => open.push('}'),
            Token::Sign(sign @ (')' | ']' | '}')) => {
                if open.pop() != Some(sign) {
                    return false;
                }
            }
            // In a regular expression a bracket can be none.
            Token::Sign('/') => return false,
            // It also counts outside of the block in which it stands.
            Token::Word("var") => return false,
            Token::Word(word) if open.is_empty() && WORDS.contains(&word) => return false,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::with_graph;
    use super::*;

    /// Who is asked together when somebody asks about these files, each of them in its own project?
    fn asked(graph: &Graph, files: &[&str], own: &str) -> Vec<String> {
        let path = |file: &&str| ProjectPath::new(file).unwrap();
        let files: Vec<_> = files.iter().map(path).collect();
        let files = files.iter().map(|file| (graph.configs.of(file), file));
        let mut waiting = Waiting::new(files);
        let together = std::iter::from_fn(|| {
            let together = graph.together(&mut waiting, &path(&own)).unwrap();
            let files = together.iter().flat_map(|(_, files)| files);
            let files: Vec<_> = files.map(|file| file.as_str()).collect();
            (!files.is_empty()).then(|| files.join(" "))
        });
        together.collect()
    }

    /// All apps take what they say from one config, so they have the same files. But each takes first those in its own folder.
    #[test]
    fn projects_that_are_asked_together() {
        let text = r#"
=== base.json
{ "include": ["apps"], "exclude": ["**/no.ts"] }
=== apps/a/tsconfig.json
{ "extends": "../../base.json" }
=== apps/a/one.ts
import "../lib/x"; import "../lib/y";
=== apps/a/two.ts
export {};
=== apps/a/kinds.ts
KINDS
=== apps/b/tsconfig.json
{ "extends": "../../base.json" }
=== apps/b/one.ts
import "../lib/x";
=== apps/b/two.ts
export {};
=== apps/b/kinds.ts
KINDS
=== apps/b/no.ts
import "../lib/x";
=== apps/c/tsconfig.json
{ "extends": "../../base.json" }
=== apps/c/one.ts
import "../lib/y"; import "../lib/x";
=== apps/d/tsconfig.json
{ "extends": "../../base.json", "compilerOptions": { "strict": true } }
=== apps/d/one.ts
import "../lib/x";
=== apps/lib/both.ts
import "../a/two"; import "../b/two";
=== apps/lib/x.ts
export {};
=== apps/lib/y.ts
export {};
=== far/x.ts
export {};
"#;
        let files = ["a/one", "b/no", "b/one", "c/one", "d/one"];
        let files = files.map(|file| format!("apps/{file}.ts"));
        let files = files.each_ref().map(String::as_str);
        // A file that no config lists stays with its own project.
        let together = "a/one b/one, b/no, c/one, d/one";
        let apart = "a/one, b/no b/one, c/one, d/one";
        for (kinds, own, expected) in [
            (
                "describe('a', () => { const one = 1; });",
                "apps/lib/x.ts",
                together,
            ),
            // Which of these declarations comes first is not the same in the two.
            ("interface Kind {}", "apps/lib/x.ts", apart),
            // This one says nothing, and the file to which it leads counts only for those who import it.
            (
                "describe('a', () => import('../lib/both'));",
                "apps/lib/x.ts",
                together,
            ),
            // Nothing leads to these declarations. Behind the second one there are files in another order.
            ("", "far/x.ts", together),
            ("", "apps/lib/both.ts", apart),
        ] {
            with_graph(&text.replace("KINDS", kinds), |_, graph| {
                let asked = asked(graph, &files, own).join(", ");
                let asked = asked.replace("apps/", "").replace(".ts", "");
                assert_eq!(asked, expected, "{kinds} {own}");
            });
        }
    }

    /// A package can say something to everyone, and it comes with the first file that leads to it. So as soon as there is any, all
    /// files have to come in the same order with which the compiler begins.
    #[test]
    fn projects_with_packages() {
        let text = r#"
=== base.json
{ "include": ["all.ts", "apps"] }
=== all.ts
ALL
=== own.ts
export {};
=== apps/a/tsconfig.json
{ "extends": "../../base.json" }
=== apps/a/one.ts
export {};
=== apps/a/one.test.ts
TEST
=== apps/b/tsconfig.json
{ "extends": "../../base.json" }
=== apps/b/one.ts
export {};
=== apps/b/one.test.ts
TEST
"#;
        let kit =
            "=== node_modules/kit/index.d.ts\ndeclare global { interface Kind {} } export {};\n";
        let ones = "import './apps/a/one'; import './apps/b/one';";
        let tests = "import './apps/a/one.test'; import './apps/b/one.test';";
        let test = "describe('one', () => { let kit: typeof import('kit') });";
        for (all, test, more, expected) in [
            ("", test, "", "a b"),
            // Each project takes its own one first.
            ("", "export {};", kit, "a, b"),
            // Only the tests come in another order, and by the first one the package.
            (ones, test, kit, "a, b"),
            (&format!("{ones} {tests}"), test, kit, "a b"),
        ] {
            let text = text.replace("ALL", all).replace("TEST", test) + more;
            with_graph(&text, |_, graph| {
                let asked = asked(graph, &["apps/a/one.ts", "apps/b/one.ts"], "own.ts");
                let asked = asked.join(", ").replace("apps/", "").replace("/one.ts", "");
                assert_eq!(asked, expected, "{all} {test} {more}");
            });
        }
    }

    /// One of many projects answers for all when they are alike. When they are not, nobody goes through all of them to see that. And
    /// in no case somebody looks at all of them together to know what is in one.
    #[test]
    fn many_projects_one_after_the_other() {
        let count = LOOKS + 4;
        // This is another folder for each of them.
        let root = r#", "compilerOptions": { "rootDir": "." }"#;
        for (more, kinds, together, looks) in [
            ("", "", count, count - 1),
            ("", "interface Kind {}", 1, LOOKS),
            (root, "", 1, 0),
        ] {
            let app = |app| {
                format!(
                    "=== apps/{app}/tsconfig.json\n{{ \"extends\": \"../../base.json\"{more} }}\n\
                     === apps/{app}/one.ts\nexport {{}};\n=== apps/{app}/kinds.ts\n{kinds}\n"
                )
            };
            let apps: String = (0..count).map(app).collect();
            let text = format!("\n=== base.json\n{{ \"include\": [\"apps\"] }}\n{apps}");
            with_graph(&text, |_, graph| {
                let files = graph.files.iter().filter(|file| file.name() == "one.ts");
                let mut waiting = Waiting::new(files.map(|file| (graph.configs.of(file), file)));
                let own = ProjectPath::new("apps/0/one.ts").unwrap();
                let mut asked = graph.together(&mut waiting, &own).unwrap();
                assert_eq!(asked.len(), together);
                assert_eq!(graph.orders.borrow().alone, 1 + looks);
                while let Some((config, files)) = asked.first() {
                    graph.around_in(config.as_deref(), files[0]).unwrap();
                    asked = graph.together(&mut waiting, &own).unwrap();
                }
                assert!(graph.census.borrow().is_none());
            });
        }
    }

    #[test]
    fn a_file_that_declares_nothing() {
        let text = "/* A test. */ describe('cart', () => { const total = [1]; let cart: typeof import('./cart') })";
        for text in ["", "// Made by a tool.\n", text] {
            assert!(declares_nothing("a.test.ts", text), "{text}");
            // There a program declares also what it gives to `this`.
            assert!(!declares_nothing("a.test.js", text), "{text}");
        }
        for text in [
            "describe('cart', () => {}); const { total } = cart()",
            "function* totals() {}",
            "async function load() {}",
            "{ var total = 1 }",
            "type Total = number",
            "declare global { interface Cart {} }",
            "export {}",
            // Between these two patterns nobody knows what is outside.
            "find(/\\{/); const total = 1; find(/\\}/)",
            "describe('cart', () => {",
            "describe('cart', () => {)}",
            "}",
        ] {
            assert!(!declares_nothing("a.test.ts", text), "{text}");
        }
    }
}
