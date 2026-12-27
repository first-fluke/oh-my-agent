//! Values without a type, because the package that they come from is not installed.
//!
//! `ty` says as little about them as about a parameter without a type. But only they can be helped: whoever installs the
//! package gets an answer. So the text has to tell the one from the other. Only the imports of the file itself count,
//! because most of what comes through another file has no type for another reason.

use std::cell::RefCell;

use oma_code_core::{ProjectPath, Why};
use rustc_hash::FxHashMap as HashMap;

use crate::around::Around;
use crate::definition::unknown;
use crate::fixtures::asking;
use crate::influence::Doubts;
use crate::tokens::{Kind, Role, Tokens};
use crate::ty::Spot;

/// Finds the package that is missing to know what something belongs to.
pub struct Missing<'a> {
    around: &'a Around<'a>,
    /// What depends on imports of something that is not there, by the file.
    known: RefCell<HashMap<ProjectPath, Option<Doubts>>>,
}

impl<'a> Missing<'a> {
    pub fn new(around: &'a Around<'a>) -> Self {
        let known = RefCell::default();
        Self { around, known }
    }

    /// Why nobody knows here what the name at this place belongs to, when a package is missing.
    pub fn at(&self, spot: &Spot) -> Option<String> {
        let tokens = self.around.files.tokens(&spot.path).ok()?;
        let token = tokens.at(spot.offset)?;
        let value = match tokens.role_of(token) {
            Role::Attribute => tokens.value(token - 1),
            Role::Argument => tokens.value(tokens.bracket(token)?),
            _ => return None,
        };
        if is_without_type(&tokens, value) {
            return None;
        }
        let mut known = self.known.borrow_mut();
        let doubts = known.entry(spot.path.clone());
        let doubts = doubts.or_insert_with(|| self.doubts(&spot.path, &tokens));
        let (_, gone) = doubts.as_ref()?.at(spot)?;
        let (_, unknown) = unknown(&tokens, spot.offset);
        Some(format!("{unknown}, because {gone}"))
    }

    fn doubts(&self, path: &ProjectPath, tokens: &Tokens) -> Option<Doubts> {
        let missing = tokens.imports().iter().filter_map(|import| {
            let leads = self.around.leads(path, tokens, import);
            // Of `import json, mocket` one is there, and nobody knows which of them it is about.
            let gone = leads.iter().map(|lead| self.around.lacks(lead));
            let gone = gone.collect::<Option<Vec<_>>>()?.into_iter().next()?;
            let begin = tokens.range(import.all.start).start;
            Some((Some(begin), (Why::Missing, gone)))
        });
        let missing = HashMap::from_iter([(path.clone(), missing.collect())]);
        Doubts::new(self.around.files, &missing).ok()
    }
}

/// Is this the name of a parameter that says no type, and gets it from nobody?
fn is_without_type(tokens: &Tokens, name: usize) -> bool {
    let text = tokens.text(name);
    if tokens.kind(name) != Some(Kind::Name) || matches!(text, "self" | "cls" | "super") {
        return false;
    }
    let mut at = tokens.statement(name);
    let mut limit = tokens.column(at) + 1;
    loop {
        if tokens.column(at) < limit {
            limit = tokens.column(at);
            let start = at + usize::from(tokens.is(at, "async"));
            if tokens.is(start, "def") {
                let mut head = start..tokens.around(start).end;
                let parameter = head.find(|token| {
                    tokens.is(*token, text) && tokens.role_of(*token) == Role::Parameter
                });
                if let Some(parameter) = parameter {
                    return matches!(tokens.text(parameter + 1), "," | ")")
                        && asking(tokens, parameter).is_none();
                }
            }
        }
        match at.checked_sub(1) {
            Some(end) => at = tokens.statement(end),
            None => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;
    use rustc_hash::FxHashSet as HashSet;

    use super::*;
    use crate::environment::{Environments, Order};
    use crate::files::Files;
    use crate::setup::Step;
    use crate::testing::{at, environment, path};
    use crate::walk::About;

    /// What is said about the marked names in `app.py` to be missing, or nothing.
    fn check(project: &Project, places: &[(&str, &str)]) {
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::new(&files).about(About::default(), HashSet::default());
        let asked = [path("app.py")];
        let way = (Step::Real, Order::Shared);
        let groups = environments.groups(&files, &asked, &ProjectPath::root(), way);
        let groups = groups.unwrap();
        let missing = groups[0].missing();
        for (place, gone) in places {
            let at = at(project, "app.py", place).at;
            let source = context.read(&asked[0]).unwrap();
            let spot = Spot::new(&asked[0], source.offset(at).unwrap());
            let (_, marked) = place.split_once('|').unwrap();
            let name = marked.split([' ', '.', '(', '=', '\n']).next().unwrap();
            let said = missing.at(&spot);
            let expected = (!gone.is_empty())
                .then(|| format!("nothing says what `{name}` belongs to here, because {gone}"));
            assert_eq!(said, expected, "{place}");
        }
    }

    #[test]
    fn a_package_that_is_not_installed() {
        let text = r"
from __future__ import annotations
import json, pytest
from mocket import Entry
import mocket.plugins as own
Entry.single_register(Entry.GET, status=200)
made = Entry()
made.reply(uri=1).body
own.start()
class Mock(Entry):
    def go(self): self.stop()
def show(entry, name: annotations):
    entry.level
    name.upper()
    json.loads(name).get(1)
with own.Mocketizer() as entry:
    entry.level += 1
pytest.raises
";
        let project = Project::new(&[("app.py", text)]);
        let (mocket, plugins) = (
            "`mocket` is not installed",
            "`mocket.plugins` is not installed",
        );
        let places = [
            ("Entry.|single_register(", mocket),
            ("|status=200", mocket),
            ("made.|reply(", mocket),
            ("|uri=1", mocket),
            (".|body\n", mocket),
            ("own.|start(", plugins),
            ("self.|stop(", mocket),
            ("entry.|level +=", plugins),
            // These come from parameters, and from Python itself.
            ("    entry.|level\n", ""),
            ("name.|upper(", ""),
            (".|get(1)", ""),
            ("pytest.|raises\n", ""),
        ];
        check(&project, &places);
        environment(&project, ".venv", "mocket/plugins.py", "");
        environment(&project, ".venv", "mocket/__init__.py", "");
        check(&project, &places.map(|(place, _)| (place, "")));
    }

    #[test]
    fn what_pytest_does() {
        let text = r"
import pytest
@pytest.fixture
def cart(): ...
def test_cart(cart):
    with pytest.raises(TypeError) as failed: cart.total
    failed.value
";
        let project = Project::new(&[("app.py", text)]);
        let places = [
            ("cart.|total\n", ""),
            ("failed.|value\n", "`pytest` is not installed"),
        ];
        check(&project, &places);
    }

    #[test]
    fn a_part_of_a_package() {
        let text = r"
from . import _version
from .built import table
from shop.gone import cart
from google.cloud import storage
from google.cloud import storage as other, pubsub
_version.text
table.rows
cart.total
storage.Client
pubsub.Client
";
        let project = Project::new(&[("app.py", text), ("shop/__init__.py", "")]);
        let places = |storage, pubsub| {
            [
                ("_version.|text\n", "`._version` is not there"),
                ("table.|rows\n", "`.built` is not there"),
                ("cart.|total\n", "`shop.gone` is not there"),
                ("storage.|Client\n", storage),
                ("pubsub.|Client\n", pubsub),
            ]
        };
        let none = "`google.cloud` is not installed";
        check(&project, &places(none, none));
        environment(&project, ".venv", "google/cloud/pubsub/__init__.py", "");
        check(
            &project,
            &places("`google.cloud.storage` is not installed", ""),
        );
        environment(&project, ".venv", "google/cloud/storage/__init__.py", "");
        check(&project, &places("", ""));
    }
}
