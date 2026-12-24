//! What is wrong in some files.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use oma_code_core::{
    Answer, Checked, Context, Diagnostic, Found, Open, ProjectPath, SourceText, TextToCheck, Why,
};

use crate::environment::Environments;
use crate::files::Files;
use crate::settings::Settings;
use crate::setup::{Setup, Step};
use crate::ty::{Finding, Said, Ty};

pub fn diagnostics(context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>> {
    let files = Files::new(context);
    let environments = Environments::new(&files);
    let mut all: Vec<_> = texts.iter().map(|_| Checked::Excluded).collect();
    let mut open = Vec::new();
    // Whoever asks about an earlier text as well compares the two, and must not find a difference that
    // only comes from the threads of `ty`.
    let start = if texts.iter().any(|asked| asked.text.is_some()) {
        Ty::start_steady
    } else {
        Ty::start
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
        let paths: Vec<_> = numbers.iter().map(|at| texts[*at].path.clone()).collect();
        for (modules, group) in environments.groups(&paths, Step::Real)? {
            let setup = Setup::for_checks(&modules)?;
            let mut ty = start(context, setup.environment.as_deref())?;
            ty.begin(&folder, setup)?;
            let group = group.into_iter().map(|at| numbers[at]).collect();
            for round in rounds(texts, group) {
                for number in &round {
                    let TextToCheck { path, text } = &texts[*number];
                    let text = match text {
                        Some(text) => Arc::new(SourceText::new(text.as_str())),
                        None => context.read(path)?,
                    };
                    ty.write(path, text)?;
                }
                let paths: Vec<_> = round.iter().map(|at| texts[*at].path.clone()).collect();
                let said = ty.diagnostics(&paths)?;
                for ((number, path), said) in round.into_iter().zip(&paths).zip(said) {
                    let (found, why) = judge(path, said);
                    all[number] = Checked::Analysed(found);
                    open.extend(why);
                }
                read.extend(paths);
            }
        }
    }
    open.extend(context.changed(&Vec::from_iter(read)));
    Ok(Found::new(all, open))
}

/// First the files as they are on disk, then all other texts together: when a change goes over several files,
/// the earlier text of one means something only beside those of the others. One more text for the same
/// file has to wait for the next round.
fn rounds(texts: &[TextToCheck], numbers: Vec<usize>) -> Vec<Vec<usize>> {
    let (now, mut others): (Vec<_>, Vec<_>) = numbers
        .into_iter()
        .partition(|number| texts[*number].text.is_none());
    let mut rounds = vec![now];
    while !others.is_empty() {
        let mut seen = HashSet::new();
        let (round, later) = others
            .into_iter()
            .partition(|number| seen.insert(&texts[*number].path));
        rounds.push(round);
        others = later;
    }
    rounds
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
        ]);
        let (said, open) = say(&project, &[("my-lib/tests/a.py", None)]);
        assert_eq!(said, ["3 missing-module-member"]);
        assert_eq!(open, []);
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
