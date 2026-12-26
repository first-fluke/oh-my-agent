//! What is wrong in some files.

use std::collections::{BTreeMap, HashSet};
use std::mem;
use std::sync::Arc;

use oma_code_core::{
    Answer, Checked, Context, Diagnostic, Found, Open, ProjectPath, Refusal, SourceText,
    TextToCheck, Unread, Why,
};

use crate::environment::{Environments, Group, Modules, Order};
use crate::files::Files;
use crate::settings::Settings;
use crate::setup::{Setup, Step};
use crate::ty::{Finding, Said, Ty};
use crate::walk::Unsure;

pub fn diagnostics(context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>> {
    let (found, is_guess) = look(context, texts, true)?;
    if !is_guess {
        return Ok(found);
    }
    Ok(look(context, texts, false)?.0)
}

/// The answer, and whether [a guess](Setup::may_guess) has a say in it.
fn look(
    context: &Context,
    texts: &[TextToCheck],
    may_guess: bool,
) -> Result<(Found<Vec<Checked>>, bool), Refusal> {
    let mut is_guess = false;
    let files = Files::new(context);
    let environments = Environments::new(&files);
    let mut all: Vec<_> = texts.iter().map(|_| Checked::Excluded).collect();
    let mut open = Vec::new();
    // Whoever asks about an earlier text as well compares the two, and must not find a difference that
    // only comes from the threads of `ty`.
    let begin = if texts.iter().any(|asked| asked.text.is_some()) {
        Ty::begin_steady
    } else {
        Ty::begin
    };

    // `ty` works with the settings of one folder.
    let mut of_folder = BTreeMap::<_, Vec<usize>>::new();
    for (number, asked) in texts.iter().enumerate() {
        let settings = Settings::of(&files, &asked.path);
        if settings.leaves_out(&asked.path) {
            continue;
        }
        all[number] = Checked::Analysed(vec![]);
        match context.read(&asked.path) {
            Err(unread) if asked.text.is_none() => open.push(unread.into()),
            _ => of_folder.entry(settings.folder).or_default().push(number),
        }
    }
    let mut read = HashSet::new();
    for (folder, numbers) in of_folder {
        let rounds = TextToCheck::rounds(texts, numbers);
        let views = rounds.iter().map(|round| {
            let texts = round.iter().map(|number| &texts[*number]);
            files.with(texts.filter_map(|asked| Some((&asked.path, asked.text.as_deref()?))))
        });
        let views: Vec<_> = views.collect();
        let mut left = rounds.clone();
        // Then once more what turned out to need another order of the folders, and at last what only then did.
        let orders = [Order::Shared, Order::Own, Order::Own];
        for (pass, order) in orders.into_iter().enumerate() {
            let is_last = pass + 1 == orders.len();
            // What sees the same modules is checked by one `ty`, also when it is of another round.
            let mut runs = Vec::<(Modules, Vec<(usize, Vec<usize>, Group)>)>::new();
            for (round, numbers) in left.iter_mut().enumerate() {
                let numbers = mem::take(numbers);
                let paths = numbers.iter().map(|number| texts[*number].path.clone());
                let paths: Vec<_> = paths.collect();
                let way = (Step::Real, order);
                for group in environments.groups(&views[round], &paths, &folder, way)? {
                    let numbers = group.numbers.iter().map(|at| numbers[*at]).collect();
                    let known = runs.iter();
                    let mut known = known.map(|(modules, _)| *modules == group.modules);
                    let run = known.position(|is_same| is_same).unwrap_or_else(|| {
                        runs.push((group.modules.clone(), vec![]));
                        runs.len() - 1
                    });
                    runs[run].1.push((round, numbers, group));
                }
            }
            for (modules, parts) in runs {
                let mut setup = Setup::for_checks(&modules)?;
                setup.may_guess = may_guess;
                let mut ty = begin(context, &folder, setup)?;
                for (round, numbers, group) in parts {
                    for number in &rounds[round] {
                        let TextToCheck { path, text } = &texts[*number];
                        let text = match text {
                            Some(text) => Arc::new(SourceText::new(text.as_str())),
                            None if numbers.contains(number) => context.read(path)?,
                            // `ty` reads it from the disk.
                            None => continue,
                        };
                        ty.write(path, text)?;
                    }
                    let paths = numbers.iter().map(|number| texts[*number].path.clone());
                    let paths: Vec<_> = paths.collect();
                    let said = ty.diagnostics(&paths)?;
                    let checked = environments.check(&group, ty.seen()?);
                    is_guess |= checked.is_guess;
                    for ((number, path), said) in numbers.into_iter().zip(&paths).zip(said) {
                        if !is_last && checked.again.contains(path) {
                            left[round].push(number);
                            continue;
                        }
                        let (found, why) = judge(path, said);
                        all[number] = Checked::Analysed(found);
                        let unsure = checked.unsure.get(path);
                        let unsure = unsure.map(|unsure| doubts(&views[round], path, unsure));
                        for why in why
                            .into_iter()
                            .chain(unsure.transpose()?.unwrap_or_default())
                        {
                            // The same import can stand in several texts of a file.
                            if !open.contains(&why) {
                                open.push(why);
                            }
                        }
                    }
                    read.extend(paths);
                }
            }
        }
    }
    open.extend(context.changed(&Vec::from_iter(read)));
    Ok((Found::new(all, open), is_guess))
}

/// The imports of a file that can lead elsewhere than `ty` says. Everything that comes from them is unsure.
fn doubts(files: &Files, path: &ProjectPath, unsure: &Unsure) -> Result<Vec<Open>, Unread> {
    let tokens = files.tokens(path)?;
    let unsure = unsure.iter().filter_map(|(begin, (why, message))| {
        let (path, message) = (path.clone(), message.clone());
        let Some(begin) = *begin else {
            return Some(Open::file(path, *why, message));
        };
        let at = tokens.source().position(begin);
        // Some are only words in a text.
        let is_import = tokens.is_import(begin);
        is_import.then(|| Open::at(path, at, *why, message))
    });
    Ok(unsure.collect())
}

fn judge(path: &ProjectPath, said: Said<Vec<Finding>>) -> (Vec<Diagnostic>, Option<Open>) {
    let open = |why| Some(Open::file(path.clone(), Why::Undecided, why));
    let mut found = match said {
        Ok(found) => found,
        Err(why) => return (vec![], open(why)),
    };
    // `ty` broke off in the middle of this file, and says it in this way.
    let broken = found
        .iter()
        .position(|found| found.code.as_deref() == Some("panic"));
    let broken = broken.map(|at| found.swap_remove(at).message);
    let found = found.into_iter().map(|found| {
        let mut message = found.message;
        if found.code.as_deref() == Some("import-not-found")
            && let Some((what, _where_it_was_looked_for)) = message.split_once("\n\ninfo:")
        {
            message = what.to_owned();
        }
        Diagnostic {
            path: path.clone(),
            span: found.span,
            severity: found.severity,
            code: found.code,
            message,
            doubt: None,
        }
    });
    let why = broken.map(|why| {
        let first = why.lines().next().unwrap_or_default();
        format!("`ty` failed in the middle of {path}: {first}")
    });
    (found.collect(), why.and_then(open))
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::testing::{environment, parts, path};

    /// What is said about these texts, as `line code`; and the files that are open.
    fn say(project: &Project, texts: &[(&str, Option<&str>)]) -> (Vec<String>, Vec<Why>) {
        let texts = texts.iter().map(|(file, text)| TextToCheck {
            path: path(file),
            text: text.map(str::to_owned),
        });
        let texts: Vec<_> = texts.collect();
        let (checked, open) = parts(diagnostics(&project.context(), &texts).unwrap());
        let shown = texts.iter().zip(checked).map(|(asked, checked)| {
            let Checked::Analysed(found) = checked else {
                return "excluded".to_owned();
            };
            assert!(found.iter().all(|found| found.path == asked.path));
            let found = found.iter().map(|found| {
                let code = found.code.as_deref().unwrap_or_default();
                format!("{} {code}", found.span.from.line())
            });
            found.collect::<Vec<_>>().join(", ")
        });
        (shown.collect(), open.iter().map(|open| open.why).collect())
    }

    #[test]
    fn what_is_wrong_in_files() {
        let project = Project::new(&[
            ("model.py", "size: int = 1\n"),
            ("good.py", "from model import size\nx: int = size\n"),
            (
                "bad.py",
                "from model import size\nx: str = size\nundefined\n",
            ),
            ("broken.py", "def f(:\n"),
        ]);
        let (said, open) = say(
            &project,
            &[
                ("bad.py", None),
                ("good.py", None),
                ("gone.py", None),
                ("broken.py", None),
            ],
        );
        assert_eq!(
            said[..3],
            ["2 invalid-assignment, 3 unresolved-reference", "", ""]
        );
        assert!(said[3].contains("invalid-syntax"), "{}", said[3]);
        // Nobody looked at the file that is not there.
        assert_eq!(open, [Why::Unread]);
    }

    #[test]
    fn a_package_that_is_missing_and_one_that_is_there() {
        let project = Project::new(&[("a.py", "import metrics\nimport gone\nmetrics.gauge.x\n")]);
        environment(&project, ".venv", "metrics.py", "gauge = 1\n");
        let asked = TextToCheck {
            path: path("a.py"),
            text: None,
        };
        let (checked, open) = parts(diagnostics(&project.context(), &[asked]).unwrap());
        assert_eq!(open, []);
        let Checked::Analysed(found) = &checked[0] else {
            panic!("nothing leaves it out");
        };
        // The folders where it was looked for say nothing to anybody else.
        assert_eq!(found[0].message, "Cannot resolve imported module `gone`");
        assert_eq!(found[1].code.as_deref(), Some("missing-attribute"));
        assert_eq!(found.len(), 2);
    }

    /// A function gets another name, and its use as well. Beside the new text of the other file, each of the
    /// earlier texts would have an error that it never had.
    #[test]
    fn earlier_texts_belong_together() {
        let project = Project::new(&[
            ("model.py", "def new(): ...\n"),
            ("shop.py", "import model\nmodel.new()\nmodel.other()\n"),
        ]);
        let (said, open) = say(
            &project,
            &[
                ("model.py", None),
                ("shop.py", None),
                ("model.py", Some("def old(): ...\n")),
                ("shop.py", Some("import model\nmodel.old()\n")),
            ],
        );
        assert_eq!(said, ["", "3 missing-attribute", "", ""]);
        assert_eq!(open, []);
        // A file without a text is asked about as it is on disk, and the texts of others change nothing.
        let old = ("model.py", Some("def old(): ...\n"));
        let twice = ("shop.py", Some("import model\nmodel.new()\n"));
        let once = ("shop.py", Some("import model\nmodel.old()\n"));
        let (said, _) = say(&project, &[old, ("shop.py", None), once, twice]);
        let expected = ["", "3 missing-attribute", "", "2 missing-attribute"];
        assert_eq!(said, expected);
    }

    /// The value of `data` is made from `data`. With several threads `ty` words the error in `add` in one way
    /// or in another, and then one of three edits that have nothing to do with it seems to bring a new one.
    #[test]
    fn an_edit_is_not_blamed_for_what_was_there() {
        let text = "\
from collections import defaultdict

class Groups:
    def __init__(self):
        self.data = defaultdict(set)
    def add(self, key):
        self.data.setdefault(key, self.data.default_factory())
    def pairs(self):
        for key, items in self.data.items():
            yield key, items
    def sort(self):
        keys = sorted(self.data)
        self.data = {key: self.data[key] for key in keys}
    def freeze(self):
        for key, items in self.data.items():
            self.data[key] = sorted(items)
    def count(self):
        return sum(len(items) for items in self.data.values())
";
        let project = Project::new(&[("a.py", text)]);
        let context = project.context();
        let methods = text.match_indices("\n    def ").map(|(at, _)| at);
        for end in methods.skip(1).cycle().take(15) {
            let (head, tail) = text.split_at(end);
            let texts = [None, Some(format!("{head}\n        pass{tail}"))];
            let texts = texts.map(|text| TextToCheck {
                path: path("a.py"),
                text,
            });
            let (checked, open) = parts(diagnostics(&context, &texts).unwrap());
            assert_eq!(open, []);
            let said = checked.into_iter().map(|checked| {
                let Checked::Analysed(found) = checked else {
                    panic!("nothing leaves it out");
                };
                let said = found.into_iter().map(|found| found.message);
                said.collect::<Vec<_>>()
            });
            let said: Vec<_> = said.collect();
            assert!(said[0][0].contains("`default_factory`"), "{said:?}");
            assert_eq!(said[0], said[1]);
        }
    }

    /// Another object is asked for `total`, and so another thread reads `rare.py`. Nobody can tell which `config` is meant
    /// there, but nobody needs it either.
    #[test]
    fn what_was_read_for_nothing() {
        let main = "from cart import Cart\nCart().size\ndef show(it):\n    return it.total\n";
        let cart = "from rare import Rare\nfrom sizes import Size\n\
                    class Cart:\n    size: Size\n    total: Rare\n";
        let project = Project::new(&[
            ("main.py", main),
            ("cart.py", cart),
            ("sizes.py", "class Size: ...\n"),
            ("rare.py", "from config import *\nclass Rare: ...\n"),
            ("services/a/pyproject.toml", "[project]\n"),
            ("services/a/src/config.py", ""),
            ("services/b/pyproject.toml", "[project]\n"),
            ("services/b/src/config.py", ""),
        ]);
        for _ in 0..10 {
            assert_eq!(
                say(&project, &[("main.py", None)]),
                (vec![String::new()], vec![])
            );
        }
        // Here somebody does.
        project.write("main.py", &format!("{main}Cart().total\n"));
        let (said, open) = say(&project, &[("main.py", None)]);
        assert_eq!((said, open.len()), (vec![String::new()], 1));
    }

    /// The module near the file is meant, as it is when the tests run. `ty` takes the one at the root.
    #[test]
    fn a_module_with_the_same_name_elsewhere() {
        let project = Project::new(&[
            ("tests/__init__.py", ""),
            ("tests/utils.py", "def far(): ...\n"),
            ("my-lib/pyproject.toml", "[project]\nname = 'my-lib'\n"),
            ("my-lib/src/my_lib/__init__.py", ""),
            ("my-lib/tests/__init__.py", ""),
            ("my-lib/tests/utils.py", "def near(): ...\n"),
            (
                "my-lib/tests/a.py",
                "from tests.utils import near\nfrom .utils import near as same\nfrom tests.utils import far\n",
            ),
            (
                "my-lib/tests/b.py",
                "from tests.utils import near\nnear(1)\n",
            ),
            // It gets the function from a module that finds it near itself.
            ("my-lib/tests/c.py", "from .b import near\nnear(1)\n"),
        ]);
        let files = ["b", "c"].map(|name| format!("my-lib/tests/{name}.py"));
        let files = files.each_ref().map(|file| (&**file, None));
        let (said, open) = say(&project, &files);
        assert_eq!(said, ["2 too-many-positional-arguments"; 2]);
        assert_eq!(open, []);
        // Only the other module has what the last import takes, and nobody knows whether that is wrong or its name.
        let (said, open) = say(&project, &[("my-lib/tests/a.py", None)]);
        assert_eq!(said, ["3 missing-module-member"]);
        assert_eq!(open, [Why::Undecided]);
    }

    /// Two services have a module with this name. Only for a script that lies in none of them it is open which one counts.
    #[test]
    fn a_module_of_two_services() {
        let use_ = "from config import load\nload(1)\n";
        let project = Project::new(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/config.py", "def load(): ...\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/config.py", "def load(size: int): ...\n"),
            ("b/src/main.py", use_),
            ("b/tests/test_main.py", use_),
            ("start.py", use_),
            (
                "later.py",
                "\"\"\"As in:\n\nfrom start import load\n\"\"\"\nimport os\nfrom start import load\nload(os)\n",
            ),
        ]);
        let files = [("b/src/main.py", None), ("b/tests/test_main.py", None)];
        assert_eq!(say(&project, &files), (vec![String::new(); 2], vec![]));
        let (said, open) = say(&project, &[("start.py", None)]);
        assert_eq!(said, ["2 too-many-positional-arguments"]);
        assert_eq!(open, [Why::Undecided]);
        // It has the function from there, and only the second of its imports is one.
        let later = TextToCheck {
            path: path("later.py"),
            text: None,
        };
        let (_, open) = parts(diagnostics(&project.context(), &[later]).unwrap());
        let places = open.iter().map(|open| open.at.unwrap().line());
        assert_eq!(places.collect::<Vec<_>>(), [6]);
    }

    /// Nobody can tell which module is meant there. That counts only when a setting says that a function returns what its
    /// body does, because `ty` does not look at it otherwise.
    #[test]
    fn an_import_in_a_function_of_another_file() {
        let cart = "def total():\n    from config import size\n    return size\n";
        let project = Project::new(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/src/config.py", "size: int = 1\n"),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/src/config.py", "size: int = 2\n"),
            ("cart.py", cart),
            ("main.py", "from cart import total\ntotal().lost\n"),
        ]);
        let always = "[analysis]\nreturn-type-inference = 'always'\n";
        for (settings, said, open) in [
            ("", "", &[][..]),
            (always, "2 missing-attribute", &[Why::Undecided]),
        ] {
            project.write("ty.toml", settings);
            let found = say(&project, &[("main.py", None)]);
            assert_eq!(found, (vec![said.to_owned()], open.to_vec()), "{settings}");
        }
    }

    /// Two packages have tests with a module of the same name, and the text that somebody has changed is one of them.
    #[test]
    fn texts_that_see_different_modules() {
        let use_ = "from tests.utils import make\nmake(1)\n";
        let project = Project::new(&[
            ("a/pyproject.toml", "[project]\nname = 'a'\n"),
            ("a/tests/__init__.py", ""),
            ("a/tests/utils.py", "def make(size): ...\n"),
            ("a/tests/test_a.py", use_),
            ("b/pyproject.toml", "[project]\nname = 'b'\n"),
            ("b/tests/__init__.py", ""),
            ("b/tests/utils.py", "def make(): ...\n"),
            ("b/tests/test_b.py", use_),
        ]);
        let [a, b] = ["a/tests/test_a.py", "b/tests/test_b.py"];
        let few = "2 too-many-positional-arguments";
        let (said, open) = say(&project, &[(a, None), (b, None), (a, Some(use_))]);
        assert_eq!(
            (said, open),
            (vec!["".into(), few.into(), "".into()], vec![])
        );
        // The earlier text of the module had another function, and only for its neighbour.
        let earlier = Some("def make(size, more): return size + more\n");
        let texts = [
            (a, None),
            (b, None),
            ("a/tests/utils.py", earlier),
            (a, Some(use_)),
            (b, Some(use_)),
        ];
        let (said, open) = say(&project, &texts);
        assert_eq!(said, ["", few, "", "2 missing-argument", few]);
        assert_eq!(open, []);
        // An earlier text did not need the module at all.
        let texts = [
            (b, Some("def make(size): return size\nmake(1)\n")),
            (b, None),
        ];
        assert_eq!(say(&project, &texts), (vec!["".into(), few.into()], vec![]));
    }

    /// `ty` gets a setting for all files, so that it names those in which it follows imports. That changes nothing.
    #[test]
    fn a_module_that_may_be_missing() {
        let project = Project::new(&[("a.py", "import gone\nimport lost\n")]);
        for (settings, said) in [
            ("", "1 import-not-found, 2 import-not-found"),
            (
                "[analysis]\nallowed-unresolved-imports = ['gone']\n",
                "2 import-not-found",
            ),
            (
                "[[overrides]]\ninclude = ['a.py']\n[overrides.analysis]\nallowed-unresolved-imports = ['lost']\n",
                "1 import-not-found",
            ),
        ] {
            project.write("ty.toml", settings);
            let found = say(&project, &[("a.py", None)]);
            assert_eq!(found, (vec![said.to_owned()], vec![]), "{settings}");
        }
    }

    /// Each app of a repository can have settings of its own for `ty`.
    #[test]
    fn settings_below_the_root() {
        let settings = "[tool.ty.src]\nexclude = ['old']\n[[tool.ty.overrides]]\n\
                        include = ['src/optional.py']\n[tool.ty.overrides.rules]\n\
                        import-not-found = 'ignore'\n";
        let lost = "import gone\nfrom src.model import size\nx: str = size\n";
        let project = Project::new(&[
            ("api/pyproject.toml", settings),
            ("api/src/model.py", "size: int = 1\n"),
            ("api/src/optional.py", lost),
            ("api/src/usual.py", lost),
            ("api/old/a.py", lost),
            ("web/src/model.py", "size: str = ''\n"),
            ("web/src/usual.py", lost),
        ]);
        let (said, open) = say(
            &project,
            &[
                ("api/src/optional.py", None),
                ("api/src/usual.py", None),
                ("api/old/a.py", None),
                ("web/src/usual.py", None),
            ],
        );
        let expected = [
            "3 invalid-assignment",
            "1 import-not-found, 3 invalid-assignment",
            "excluded",
            "1 import-not-found",
        ];
        assert_eq!(said, expected);
        assert_eq!(open, []);
    }
}
