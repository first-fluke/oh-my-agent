//! A bundler can turn a glob or a directory into a collection of modules. The compiler
//! alone cannot see this edge. Look it up when following a file, without expanding a
//! pattern such as `src/**/*.ts` into thousands of edges.

use std::cell::RefCell;
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use super::paths::{Importers, Keys, add};
use super::{Graph, Sort, Written, name};
use crate::config::fits_name;
use crate::disk::{folder, join};

/// A relative or rooted path can name a directory on its own. Bare paths are also common in
/// settings such as `entry: ["src/*.ts"]`. A dot on its own is often punctuation, as in
/// `name.split(".")`, unless a loader asks for the current directory.
pub(super) fn is_path(text: &str, spec: &str) -> bool {
    let dots = spec.starts_with('.') && spec.split('/').all(|part| matches!(part, "" | "." | ".."));
    if !dots && spec.starts_with(['.', '@', '#', '~', '/']) {
        return true;
    }
    let at = spec.as_ptr().addr() - text.as_ptr().addr();
    let before = text[..at - 1].trim_end();
    let in_loader = |before: &str| {
        before.strip_suffix('(').is_some_and(|name| {
            [".context", ".glob", ".globEager", "load"]
                .iter()
                .any(|word| name.trim_end().ends_with(word))
        })
    };
    if in_loader(before) {
        return true;
    }
    if dots {
        return false;
    }
    // A list can also have earlier entries, including patterns with braces.
    let setting = |before: &str| {
        let Some(key) = before.strip_suffix(':') else {
            return false;
        };
        let key = key.trim_end().trim_end_matches(['\'', '"']);
        let key = key
            .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
            .next();
        matches!(key, Some("entry" | "entries" | "stories"))
    };
    let list = match before.as_bytes().last() {
        Some(b'[') => before.strip_suffix('['),
        Some(b',') => before
            .rsplit_once('[')
            .and_then(|(start, items)| (!items.contains(']')).then_some(start)),
        _ => None,
    };
    let list = list.map(str::trim_end);
    setting(before) || list.is_some_and(|start| in_loader(start) || setting(start))
}

/// Does a function get this path as the first thing, as in `load("./cart")`? In `name.split(".")` a text gets it.
pub(super) fn is_given(text: &str, spec: &str) -> bool {
    let at = spec.as_ptr().addr() - text.as_ptr().addr();
    let Some(name) = text[..at - 1].trim_end().strip_suffix('(') else {
        return false;
    };
    let of_texts = [
        "concat",
        "endsWith",
        "includes",
        "indexOf",
        "join",
        "lastIndexOf",
        "padEnd",
        "padStart",
        "replace",
        "replaceAll",
        "split",
        "startsWith",
    ];
    let mut words = name.trim_end().rsplit(|sign: char| !sign.is_alphanumeric());
    let is_dots = spec.chars().all(|sign| matches!(sign, '.' | '/'));
    !is_dots || !of_texts.contains(&words.next().unwrap_or_default())
}

/// What `./pages/${name}.ts` can mean, as a pattern. The name can have folders in it, and `.js` can stand for the source
/// that a build makes it of. Nothing for a path that begins with something unknown.
pub(super) fn computed(spec: &str) -> Option<String> {
    let (certain, rest) = spec.split_once("${")?;
    let (folder, _) = certain.rsplit_once('/')?;
    let end = rest.rsplit_once('}').map_or("", |(_, end)| end);
    let ending = end.rfind('.').map(|at| &end[at..]);
    Some(match ending.filter(|ending| !ending.contains('/')) {
        Some(".js") => format!("{folder}/**/*.{{js,jsx,ts,tsx}}"),
        Some(".jsx") => format!("{folder}/**/*.{{jsx,tsx}}"),
        Some(".mjs") => format!("{folder}/**/*.{{mjs,mts}}"),
        Some(".cjs") => format!("{folder}/**/*.{{cjs,cts}}"),
        Some(ending) => format!("{folder}/**/*{ending}"),
        None => format!("{folder}/**"),
    })
}

pub(super) struct Loaders {
    /// The first one is the root of the repository.
    steps: Vec<Step>,
    /// The number of each pattern, by its text from the root.
    numbers: HashMap<String, usize>,
    /// The files that use each pattern, by its number, until [`Keys`] has them.
    files: Vec<Importers>,
    /// The list there of the first pattern. Those of the others stand behind it.
    first: usize,
    /// What stands for something, by the text of it. Many files have the same ones, and nearly all of these are nothing.
    known: HashMap<Written, Rc<[usize]>>,
    /// The steps to which each folder leads, see [`folder`](Self::folder).
    folders: RefCell<HashMap<String, Rc<[usize]>>>,
}

/// A place in patterns, behind as many of their folders. A large repository has many hundreds of patterns, and one step is there
/// for all that begin alike. So whoever goes down to a folder follows all patterns at once.
#[derive(Default)]
struct Step {
    /// The steps behind a folder with this name.
    named: HashMap<String, usize>,
    /// The same for a part that stands for more than itself.
    wild: Vec<(String, usize)>,
    /// The step behind `**`, which can stand for no folder at all.
    any: Option<usize>,
    /// Is this such a step? Then it is still there behind each folder that follows.
    is_any: bool,
    /// The patterns that can end here, each with what the name of the file has to fit for that. Without such a name every
    /// file fits.
    ends: Vec<(Option<Rc<str>>, usize)>,
}

/// With these a part of a pattern stands for more than itself.
const WILD: [char; 3] = ['*', '?', '{'];

impl Default for Loaders {
    fn default() -> Self {
        Self {
            steps: vec![Step::default()],
            numbers: HashMap::default(),
            files: Vec::new(),
            first: 0,
            known: HashMap::default(),
            folders: RefCell::default(),
        }
    }
}

impl Loaders {
    pub fn add(&mut self, graph: &Graph, written: &Written, file: usize) {
        let known = self.known.get(written).cloned();
        let patterns = known.unwrap_or_else(|| {
            let patterns = patterns_of(graph, written).into_iter();
            let numbers: Rc<[_]> = patterns.map(|pattern| self.number(pattern)).collect();
            self.known.insert(written.clone(), numbers.clone());
            numbers
        });
        for number in patterns.iter() {
            add(&mut self.files[*number], file, Sort::Quoted);
        }
    }

    /// The number of a pattern.
    fn number(&mut self, pattern: String) -> usize {
        if let Some(known) = self.numbers.get(&pattern) {
            return *known;
        }
        let number = self.files.len();
        self.files.push(Importers::new());
        let above = |path| match path {
            "**" => Some(""),
            path => path.strip_suffix("/**"),
        };
        let mut file = pattern.as_str();
        if above(file).is_some() {
            let step = self.behind(file);
            self.steps[step].ends.push((None, number));
        }
        // Nothing at all fits a double star, too. So what stands in front of the last ones can be a file.
        while let Some(shorter) = above(file) {
            file = shorter;
        }
        let (folders, name) = file.rsplit_once('/').unwrap_or(("", file));
        let step = self.behind(folders);
        let names = choices(name).map(|name| (Some(name.into()), number));
        self.steps[step].ends.extend(names);
        self.numbers.insert(pattern, number);
        number
    }

    /// The step behind these folders.
    fn behind(&mut self, folders: &str) -> usize {
        let parts = folders.split('/').filter(|_| !folders.is_empty());
        parts.fold(0, |at, part| {
            let new = self.steps.len();
            let step = &mut self.steps[at];
            let next = match part {
                "**" if step.is_any => at,
                "**" => *step.any.get_or_insert(new),
                part if part.contains(WILD) => {
                    let known = step.wild.iter().find(|(other, _)| other == part);
                    known.map_or(new, |(_, next)| *next)
                }
                part => *step.named.entry(part.to_owned()).or_insert(new),
            };
            if next == new {
                if part != "**" && part.contains(WILD) {
                    step.wild.push((part.to_owned(), new));
                }
                self.steps.push(Step {
                    is_any: part == "**",
                    ..Step::default()
                });
            }
            next
        })
    }

    /// Gives the lists of the files to the others. All patterns are there now.
    pub fn move_to(&mut self, keys: &mut Keys) {
        self.first = keys.len();
        for files in self.files.drain(..) {
            keys.add(files);
        }
    }

    /// The lists for the patterns that files in this folder can fit, each with what the name of the file has to fit for
    /// that. Without such a name every file fits. `at` is in lower case.
    pub fn around(&self, at: &str) -> impl Iterator<Item = (Option<&Rc<str>>, usize)> {
        let steps = self.folder(at);
        let ends = (0..steps.len()).flat_map(move |at| &self.steps[steps[at]].ends);
        ends.map(|(name, number)| (name.as_ref(), self.first + number))
    }

    /// The steps to which this folder leads, from those of the folder around it. All patterns are there now.
    fn folder(&self, at: &str) -> Rc<[usize]> {
        if let Some(known) = self.folders.borrow().get(at) {
            return known.clone();
        }
        let mut steps = Vec::new();
        if at.is_empty() {
            steps.push(0);
        } else {
            let (above, name) = at.rsplit_once('/').unwrap_or(("", at));
            for at in self.folder(above).iter() {
                let step = &self.steps[*at];
                let wild = step.wild.iter().filter(|(part, _)| component(part, name));
                steps.extend(step.named.get(name));
                steps.extend(wild.map(|(_, next)| next));
                steps.extend(step.is_any.then_some(at));
            }
        }
        let any: Vec<_> = steps.iter().filter_map(|at| self.steps[*at].any).collect();
        steps.extend(any);
        steps.sort_unstable();
        steps.dedup();
        let steps: Rc<[_]> = steps.into();
        let mut folders = self.folders.borrow_mut();
        folders.insert(at.to_owned(), steps.clone());
        steps
    }

    /// The lists for the patterns that this file fits.
    pub fn of(&self, file: &ProjectPath) -> impl Iterator<Item = usize> {
        let path = file.as_str().to_lowercase();
        let around = self.around(folder(&path).unwrap_or_default());
        let fitting = around.filter(|(pattern, _)| {
            pattern.is_none_or(|pattern| fits_name(pattern, name(&path), true))
        });
        let mut lists: Vec<_> = fitting.map(|(_, list)| list).collect();
        lists.sort_unstable();
        lists.dedup();
        lists.into_iter()
    }
}

/// `*.ts` and `*.tsx` for `*.{ts,tsx}`: the ending can be either one.
fn choices(name: &str) -> impl Iterator<Item = String> {
    let parts = name.split_once('{');
    let parts = parts.and_then(|(begin, rest)| Some((begin, rest.split_once('}')?)));
    let whole = parts.is_none().then(|| name.to_owned());
    let choices = parts.into_iter().flat_map(|(begin, (choices, end))| {
        let choices = choices.split(',');
        choices.map(move |choice| format!("{begin}{choice}{end}"))
    });
    whole.into_iter().chain(choices)
}

/// What a text in quotation marks can collect, as patterns from the root.
fn patterns_of(graph: &Graph, written: &Written) -> Vec<String> {
    let mut found = Vec::new();
    let mut add = |path: &str| {
        let path = path.replace("//", "/").to_lowercase();
        let path = path.trim_start_matches('/').to_owned();
        if path.contains(WILD) {
            found.push(path);
        } else if path.is_empty() || graph.folders().contains(&path) {
            found.push(join(&path, "**"));
        }
    };
    match written {
        Written::Relative(path) => add(path),
        Written::Other(spec) => {
            add(spec);
            if spec.contains(WILD) || spec.starts_with(['@', '#', '~']) {
                for (_, path) in graph.aliases.targets(spec).iter() {
                    add(path);
                }
            }
        }
        _ => {}
    }
    found
}

fn component(part: &str, name: &str) -> bool {
    match part.contains('{') {
        true => choices(part).any(|part| fits_name(&part, name, true)),
        false => fits_name(part, name, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    #[test]
    fn matches_whole_components() {
        for (pattern, file, yes) in [
            ("*.ts", "cart.ts", true),
            ("*.ts", "nested/cart.ts", false),
            ("*.ts", "cart.tsx", false),
            ("**/*.stories.tsx", "cart.stories.tsx", true),
            ("**/*.stories.tsx", "nested/cart.tsx", false),
            ("**/*.{ts,tsx}", "cart.ts", true),
            ("**/*.{ts,tsx}", "a/b/cart.tsx", true),
            ("**/*.{ts,tsx}", "a/b/cart.js", false),
            ("**/x/**/cart.ts", "a/x/b/c/cart.ts", true),
            ("**/x/**/cart.ts", "a/b/cart.ts", false),
            ("*/cart.ts", "cart.ts", false),
            ("c?rt.ts", "cart.ts", true),
            ("**/cart.ts", "cart.ts", true),
            ("cart.{ts,tsx}", "cart.tsx", true),
            ("cart.{ts,tsx}", "carts.tsx", false),
            ("cart/{a,b}.{ts}", "cart/a.{ts}", true),
            ("cart/{a", "cart/{a", true),
            ("**", "a/b/cart.ts", true),
            ("cart/", "cart", false),
        ] {
            let mut loaders = Loaders::default();
            loaders.number(pattern.to_owned());
            let found: Vec<_> = loaders.of(&ProjectPath::new(file).unwrap()).collect();
            let expected = if yes { vec![0] } else { vec![] };
            assert_eq!(found, expected, "{pattern} against {file}");
        }
    }

    /// The plain way to say it, for one pattern: a double star stands for any number of whole parts.
    fn fits(parts: &[&str], names: &[&str]) -> bool {
        match (parts, names) {
            ([], []) => true,
            (["**", rest @ ..], _) => {
                fits(rest, names) || !names.is_empty() && fits(parts, &names[1..])
            }
            ([part, rest @ ..], [name, further @ ..]) => {
                component(part, name) && fits(rest, further)
            }
            _ => false,
        }
    }

    #[test]
    fn many_patterns_at_once() {
        let mut random = Random(7);
        let parts = [
            "a", "b", "c.ts", "**", "**", "*", "a*", "?", "{a,b}", "*.ts", "*.{ts,b}", "",
        ];
        let names = ["a", "b", "ab", "c.ts", "a.b"];
        let mut count = [0, 0];
        for _ in 0..200 {
            let mut path = |parts: &[&str]| {
                let parts = (0..random.below(5) + 1).map(|_| parts[random.below(parts.len())]);
                parts.collect::<Vec<_>>().join("/")
            };
            // One from the root has no slash in front, see `patterns_of`.
            let pattern = |_| path(&parts).trim_start_matches('/').to_owned();
            let mut patterns: Vec<_> = (0..12).map(pattern).collect();
            patterns.sort();
            patterns.dedup();
            let mut loaders = Loaders::default();
            for (number, pattern) in patterns.iter().enumerate() {
                assert_eq!(loaders.number(pattern.clone()), number);
                assert_eq!(loaders.number(pattern.clone()), number);
            }
            for _ in 0..12 {
                let file = path(&names);
                let of_file: Vec<_> = file.split('/').collect();
                let fitting = patterns
                    .iter()
                    .enumerate()
                    .filter(|(_, pattern)| fits(&pattern.split('/').collect::<Vec<_>>(), &of_file));
                let expected: Vec<_> = fitting.map(|(number, _)| number).collect();
                let found: Vec<_> = loaders.of(&ProjectPath::new(&file).unwrap()).collect();
                assert_eq!(found, expected, "{patterns:?} against {file}");
                count[usize::from(expected.is_empty())] += 1;
            }
        }
        assert!(count.iter().all(|count| *count > 500), "{count:?}");
    }

    #[test]
    fn paths_that_are_made_while_the_program_runs() {
        for (spec, pattern) in [
            ("./${name}", Some("./**")),
            ("./pages/${name}.ts", Some("./pages/**/*.ts")),
            ("./pages/${name}.js", Some("./pages/**/*.{js,jsx,ts,tsx}")),
            ("@/pages/cart-${name}.jsx", Some("@/pages/**/*.{jsx,tsx}")),
            ("../${area}/${name}.mjs", Some("../**/*.{mjs,mts}")),
            ("./${area}/index", Some("./**")),
            ("./locales/${name}.json", Some("./locales/**/*.json")),
            ("./cart.js?v=${now}", Some("./**")),
            // The text ends at the first mark inside of the braces.
            ("./${is_full ? ", Some("./**")),
            ("${base}/cart.ts", None),
            ("./cart.ts", None),
        ] {
            assert_eq!(computed(spec).as_deref(), pattern, "{spec}");
        }
    }
}
