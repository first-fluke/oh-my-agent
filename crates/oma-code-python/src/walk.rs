//! Which imports have a say in what `ty` says about some files.
//!
//! What comes first in a `ty` for one file comes first for all others as well. So each import on the way is looked at:
//! does it lead to what it means at its own place? When it does not, or when nobody can tell which module is meant,
//! everything is unsure that comes from it.
//!
//! Most of what can be reached from a question has nothing to do with it, and to read it would cost more than the
//! question itself. `ty` names each file in which it follows an import to learn a type, and all imports count there. It
//! only looks through some others, and does not name them: for what a star import gives, and for the way of the name
//! that it is asked about, or of a fixture. These are found here. When everything in the answer comes from `ty`, a file
//! that it has not even read has no say.

use std::cell::OnceCell;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;

use oma_code_core::{ProjectPath, Why};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::around::{Around, Lead, Leads};
use crate::scopes::keeping;
use crate::tokens::{Import, Tokens};
use crate::ty;

/// The imports of a file that can lead elsewhere, by the offsets at which they begin, and why. Some can be words in a
/// text. Nothing stands for what pytest gives to a test.
pub type Unsure = Vec<(Option<usize>, Reason)>;

/// Why an answer is open, and the text for it.
pub type Reason = (Why, String);

/// So many orders of the folders are looked at, because each means a look at all imports. Others count as if they were the
/// right ones for their files and for nobody else.
const ORDERS: usize = 8;

/// In a file with this line `ty` follows imports without a word.
const SCRIPT: &str = "# /// script";

pub struct Walk<'w> {
    around: &'w Around<'w>,
    files: Vec<Read>,
    numbers: HashMap<ProjectPath, usize>,
    /// The files from which it begins, each with those that pytest reads for it.
    starts: Vec<(usize, Vec<usize>)>,
}

/// A file with the imports that count.
struct Read {
    path: ProjectPath,
    /// By the offsets at which they begin, and whether somebody looks for what they give. Nothing stands for the plugins
    /// of pytest, which are named in a text.
    leads: BTreeMap<Option<usize>, (Leads, bool)>,
    /// Do all of them count? Nothing before it was read.
    is_whole: Option<bool>,
}

impl Read {
    fn leads(&self) -> impl Iterator<Item = (Option<usize>, &Lead)> {
        let leads = self.leads.iter();
        leads.flat_map(|(begin, (leads, _))| leads.iter().map(|lead| (*begin, lead)))
    }
}

/// What somebody looks for in a file, beside the names of the question.
#[derive(Clone)]
enum Sought {
    Everything,
    /// The names that the lead with this number takes.
    Names(Leads, usize),
    Nothing,
}

impl Sought {
    fn has(&self, name: &str) -> bool {
        match self {
            Self::Everything => true,
            Self::Names(leads, number) => leads[*number].names.iter().any(|known| known == name),
            Self::Nothing => false,
        }
    }
}

/// Does this import give one of these names, or can somebody ask at one of them what it is?
fn has(tokens: &Tokens, import: &Import, is_sought: impl Fn(&str) -> bool) -> bool {
    let names = import.names.iter();
    let names = names.flat_map(|(parts, alias)| parts.iter().chain(alias));
    let mut all = import.module.iter().chain(names);
    all.any(|name| is_sought(tokens.text(*name)))
}

/// What a question is about.
#[derive(Debug, Default)]
pub struct About {
    pub names: BTreeSet<String>,
    /// Can one of them be a fixture? Pytest finds these without an import.
    pub fixtures: bool,
}

impl<'w> Walk<'w> {
    /// Begins at some files. Of each of them it is said whether all imports count, or only those with a name of the
    /// question. `ty` has named the files that it has `used`. Without them it does not go on behind the imports. When it
    /// is known what `ty` has `read`, only that counts.
    pub fn new(
        around: &'w Around<'w>,
        starts: impl IntoIterator<Item = (ProjectPath, bool)>,
        about: &About,
        used: Option<&HashSet<ProjectPath>>,
        read: Option<&ty::Read>,
    ) -> Self {
        let mut walk = Self {
            around,
            files: Vec::new(),
            numbers: HashMap::default(),
            starts: Vec::new(),
        };
        let mut next = Vec::new();
        for (path, is_whole) in starts {
            let settings = about.fixtures.then(|| around.settings(&path));
            let settings = settings.into_iter().flatten();
            let settings: Vec<_> = settings.map(|file| walk.number(&file)).collect();
            next.extend(settings.iter().map(|file| (*file, Sought::Everything)));
            let own = walk.number(&path);
            let sought = if is_whole || about.fixtures {
                Sought::Everything
            } else {
                Sought::Nothing
            };
            next.push((own, sought));
            walk.starts.push((own, settings));
        }
        while let Some((number, sought)) = next.pop() {
            let file = &walk.files[number];
            if file.is_whole.is_some() && matches!(sought, Sought::Nothing) {
                continue;
            }
            let path = file.path.clone();
            let left_out = read.map(|read| read.get(&path));
            if left_out == Some(None) {
                continue;
            }
            // `ty` finds nothing in a file that cannot be read.
            let Ok(tokens) = around.files.imports(&path) else {
                continue;
            };
            // It names no file outside of the folder where it begins.
            let is_whole = file.is_whole.unwrap_or_else(|| {
                used.is_some_and(|used| used.contains(&path))
                    || !path.is_within(&around.folder)
                    || tokens.source().as_str().contains(SCRIPT)
            });
            walk.files[number].is_whole = Some(is_whole);
            let mut left_out = left_out.flatten().into_iter().flatten().peekable();
            let mut behind = Vec::new();
            for import in tokens.imports() {
                let is_sought = |name: &str| about.names.contains(name) || sought.has(name);
                let is_sought = import.star || has(&tokens, import, is_sought);
                if is_whole || is_sought {
                    let begin = tokens.range(import.all.start).start;
                    while left_out.next_if(|part| part.end <= begin).is_some() {}
                    if left_out.peek().is_some_and(|part| part.start <= begin) {
                        continue;
                    }
                    let leads = around.leads(&path, &tokens, import);
                    let all = import.star;
                    behind.extend(walk.follow((number, Some(begin)), leads, is_sought, all));
                }
            }
            for load in tokens.loaded() {
                let begin = tokens.range(load.argument).start;
                let left_out = read.and_then(|read| read.get(&path)).into_iter().flatten();
                let is_left_out = left_out.into_iter().any(|part| part.contains(&begin));
                let mut names = tokens.around(load.argument).map(|token| tokens.text(token));
                let is_sought = |name: &str| about.names.contains(name) || sought.has(name);
                if (is_whole || names.any(is_sought)) && !is_left_out {
                    let leads = around.loaded(&path, &tokens, load);
                    behind.extend(walk.follow((number, Some(begin)), leads, true, false));
                }
            }
            if about.fixtures {
                let leads = around.plugins(&path, &tokens);
                behind.extend(walk.follow((number, None), leads, true, true));
            }
            if used.is_some() {
                next.append(&mut behind);
            }
        }
        walk
    }

    /// Where to go on behind an import, and what to look for there: `all` names that somebody could mean, or those that
    /// it takes. Nothing when that was done before.
    fn follow(
        &mut self,
        (number, begin): (usize, Option<usize>),
        leads: Leads,
        is_sought: bool,
        all: bool,
    ) -> Vec<(usize, Sought)> {
        let known = self.files[number].leads.get(&begin);
        if known.is_some_and(|(_, was_sought)| *was_sought || !is_sought) {
            return vec![];
        }
        let sought = |at| match (all, is_sought) {
            (true, _) => Sought::Everything,
            (_, true) => Sought::Names(Rc::clone(&leads), at),
            _ => Sought::Nothing,
        };
        let numbered = leads.iter().enumerate();
        let files = numbered.flat_map(|(at, lead)| lead.files.iter().map(move |file| (at, file)));
        let next = files.map(|(at, file)| (self.number(file), sought(at)));
        let next = next.collect();
        let known = &mut self.files[number].leads;
        known.insert(begin, (leads, is_sought));
        next
    }

    fn number(&mut self, path: &ProjectPath) -> usize {
        if let Some(known) = self.numbers.get(path) {
            return *known;
        }
        let number = self.files.len();
        self.numbers.insert(path.clone(), number);
        self.files.push(Read {
            path: path.clone(),
            leads: BTreeMap::new(),
            is_whole: None,
        });
        number
    }

    /// The folders that have to come first, the nearest first, for each file from which it begins. Nothing is said
    /// about a file that needs none.
    pub fn first(&self) -> HashMap<&ProjectPath, Vec<ProjectPath>> {
        let files = self.files.iter();
        let behind = files.map(|file| file.leads().any(|(_, lead)| lead.behind().is_some()));
        let behind = behind.map(|is_so| is_so.then_some(())).collect();
        let behind = self.spread(behind, |_, _| true);
        let mut all = HashMap::default();
        for (own, settings) in &self.starts {
            let mut next = [&[*own], &settings[..]].concat();
            next.retain(|number| behind[*number].is_some());
            let mut seen: HashSet<_> = next.iter().copied().collect();
            let path = &self.files[*own].path;
            let mut first = BTreeMap::new();
            while let Some(number) = next.pop() {
                let file = &self.files[number];
                for (begin, lead) in file.leads() {
                    if let Some(folder) = lead.behind()
                        && let Some(distance) = self.around.distance(path, folder)
                        && self.around.is_import(&file.path, begin)
                    {
                        first.insert(distance, folder.clone());
                    }
                    let files = lead.files.iter().map(|file| self.numbers[file]);
                    next.extend(files.filter(|file| behind[*file].is_some() && seen.insert(*file)));
                }
            }
            if !first.is_empty() {
                all.insert(path, first.into_values().collect());
            }
        }
        all
    }

    /// One order for all files from which it begins: those `firsts` that make fewer imports unsure, the most frequent before
    /// the others.
    pub fn shared(&self, firsts: &HashMap<&ProjectPath, Vec<ProjectPath>>) -> Vec<ProjectPath> {
        let mut orders = BTreeMap::<_, usize>::new();
        for first in firsts.values() {
            *orders.entry(first).or_default() += 1;
        }
        let mut orders: Vec<_> = orders.into_iter().collect();
        orders.sort_by_key(|(_, files)| Reverse(*files));
        let count = |first: &[ProjectPath]| self.unsure(first).values().map(Vec::len).sum();
        let mut shared = Vec::new();
        let mut least: Option<usize> = None;
        for (first, _) in orders.into_iter().take(ORDERS) {
            let others = first.iter().filter(|folder| !shared.contains(*folder));
            let next = [&shared[..], &others.cloned().collect::<Vec<_>>()].concat();
            let unsure = count(&next);
            if unsure < *least.get_or_insert_with(|| count(&shared)) {
                (shared, least) = (next, Some(unsure));
            }
        }
        shared
    }

    /// The files from which it begins for which something else is unsure when their own folders come first and not these.
    pub fn changed(&self, first: &[ProjectPath]) -> HashSet<ProjectPath> {
        let mut firsts = self.first();
        let mut orders = BTreeMap::<_, Vec<_>>::new();
        for (own, _) in &self.starts {
            let path = &self.files[*own].path;
            let own = firsts.remove(path).unwrap_or_default();
            orders.entry(own).or_default().push(path);
        }
        orders.remove(first);
        let now = OnceCell::new();
        let changed = orders
            .into_iter()
            .enumerate()
            .flat_map(|(number, (own, mut paths))| {
                if number < ORDERS {
                    let now = now.get_or_init(|| self.unsure(first));
                    let then = self.unsure(&own);
                    paths.retain(|path| now.get(*path) != then.get(*path));
                }
                paths
            });
        changed.cloned().collect()
    }

    /// The imports of the files from which it begins that can lead elsewhere when these folders come first, and those
    /// from which one gets to such an import.
    pub fn unsure(&self, first: &[ProjectPath]) -> HashMap<ProjectPath, Unsure> {
        let mut is_sure = true;
        let reasons = self.files.iter().map(|file| {
            let mut leads = file.leads();
            let (why, text) = leads.find_map(|(begin, lead)| {
                let why = self.why(first, file, begin, lead)?;
                is_sure = false;
                self.is_seen(file, begin).then_some(why)
            })?;
            Some(Rc::new((why, format!("{text} in {}", file.path))))
        });
        let reasons: Vec<Option<Rc<Reason>>> = reasons.collect();
        if is_sure {
            return HashMap::default();
        }
        let reasons = self.spread(reasons, |file, begin| self.is_seen(file, begin));
        let reason = |number: usize| reasons[number].as_deref().cloned();
        let mut all = HashMap::default();
        for (own, settings) in &self.starts {
            let file = &self.files[*own];
            let settings = settings.iter();
            let settings = settings.filter_map(|file| Some((None, reason(*file)?)));
            let imports = file.leads().filter_map(|(begin, lead)| {
                let why = self.why(first, file, begin, lead);
                let why = why.map(|(why, text)| (why, text + " here"));
                let why = why.or_else(|| {
                    let mut files = lead.files.iter();
                    files.find_map(|file| reason(self.numbers[file]))
                });
                Some((begin, why?))
            });
            let unsure: Vec<_> = settings.chain(imports).collect();
            if !unsure.is_empty() {
                all.insert(file.path.clone(), unsure);
            }
        }
        all
    }

    fn why(
        &self,
        first: &[ProjectPath],
        file: &Read,
        begin: Option<usize>,
        lead: &Lead,
    ) -> Option<Reason> {
        let why = self.around.why(first, &file.path, lead)?;
        self.around.is_import(&file.path, begin).then_some(why)
    }

    /// Can others see what the import at this place gives to a file?
    fn is_seen(&self, file: &Read, begin: Option<usize>) -> bool {
        let files = self.around.files;
        let (Some(begin), Ok(imports)) = (begin, files.imports(&file.path)) else {
            return true;
        };
        // Most of them stand in no function, and nobody has to read the whole file for that.
        let before = &imports.source().as_str()[..begin];
        if !before.ends_with([' ', '\t']) || !before.contains("def ") {
            return true;
        }
        let is_kept = |tokens: &Tokens| Some(keeping(tokens, tokens.at(begin)?).is_some());
        let tokens = files.tokens(&file.path);
        !tokens.is_ok_and(|tokens| is_kept(&tokens) == Some(true))
    }

    /// Gives what some files have to every file from which one gets to them by an import that counts.
    fn spread<T: Clone>(
        &self,
        mut all: Vec<Option<T>>,
        counts: impl Fn(&Read, Option<usize>) -> bool,
    ) -> Vec<Option<T>> {
        let mut next: VecDeque<_> = (0..all.len()).filter(|at| all[*at].is_some()).collect();
        if next.is_empty() {
            return all;
        }
        let mut readers = vec![Vec::new(); self.files.len()];
        for (number, file) in self.files.iter().enumerate() {
            for (begin, lead) in file.leads() {
                for read in &lead.files {
                    readers[self.numbers[read]].push((number, begin));
                }
            }
        }
        while let Some(number) = next.pop_front() {
            for (reader, begin) in &readers[number] {
                if all[*reader].is_none() && counts(&self.files[*reader], *begin) {
                    all[*reader] = all[number].clone();
                    next.push_back(*reader);
                }
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::environment::{Environments, Group, Order};
    use crate::files::Files;
    use crate::setup::Step;
    use crate::testing::path;
    use crate::ty::Seen;

    /// Two services whose modules have the same names. All others stand in the second one, and `ty` finds the first.
    fn services(files: &[(&str, &str)]) -> Project {
        let project = Project::new(files);
        for service in ["a", "b"] {
            let file = |name: &str| format!("services/{service}/{name}");
            project.write(&file("pyproject.toml"), "[project]\n");
            project.write(&file("src/config.py"), "def make(): ...\n");
        }
        project
    }

    /// Why something can be wrong in a file when `ty` begins in this folder and has `used` these files.
    fn doubts(project: &Project, place: (&str, &str), about: About, used: &[&str]) -> Vec<String> {
        let seen = Seen {
            used: used.iter().map(|file| path(file)).collect(),
            ..Seen::default()
        };
        doubts_after(project, place, about, seen)
    }

    fn doubts_after(
        project: &Project,
        (folder, file): (&str, &str),
        about: About,
        seen: Seen,
    ) -> Vec<String> {
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, |_| None).about(about, HashSet::default());
        let folder = ProjectPath::new(folder).unwrap();
        let way = (Step::Hidden, Order::Own);
        let groups = environments.groups(&files, &[path(file)], &folder, way);
        let group: &Group = &groups.unwrap()[0];
        let mut unsure = environments.check(group, seen).unsure;
        let unsure = unsure.remove(&path(file)).unwrap_or_default().into_iter();
        unsure.map(|(_, (_, why))| why).collect()
    }

    /// The folders that come first for all these files, and the files that are asked about again with others.
    fn shared(project: &Project, asked: &[&str]) -> [Vec<String>; 2] {
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, |_| None);
        let paths: Vec<_> = asked.iter().map(|file| path(file)).collect();
        let way = (Step::Hidden, Order::Shared);
        let groups = environments.groups(&files, &paths, &ProjectPath::root(), way);
        let [group] = &groups.unwrap()[..] else {
            panic!("one `ty` is enough");
        };
        let first = group.modules.first.iter();
        let first = first.map(|folder| context.root().relative(folder).unwrap().to_string());
        let seen = Seen {
            used: files.all().unwrap().into_iter().collect(),
            ..Seen::default()
        };
        let again = environments.check(group, seen).again;
        let again: BTreeSet<_> = again.iter().map(ToString::to_string).collect();
        [first.collect(), again.into_iter().collect()]
    }

    fn names(names: &[&str]) -> About {
        About {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            fixtures: false,
        }
    }

    const WHY: &str = "`config` can be services/a/src/config.py or services/b/src/config.py in ";

    /// `one` and `main` lie in the root, from where nobody can tell which service is meant.
    #[test]
    fn what_ty_has_used_counts() {
        let (cart, given) = (&["Cart"][..], "from config import make as Cart\n");
        let class = "from config import make\nclass Cart: ...\n";
        for (one, asked, used, is_unsure) in [
            // Nobody hears of a name that is handed on.
            (given, cart, &[][..], true),
            // But `ty` names a file when it follows an import there for a type.
            (given, &[], &["main.py"], false),
            (given, &[], &["main.py", "one.py"], true),
            // It comes to neither of them.
            (given, &[], &[], false),
            // The class stands there, and what else is imported is nothing to anybody.
            (class, cart, &[], false),
            (class, cart, &["one.py"], true),
            // Who has asked for `one.make`?
            (class, &["make"], &["main.py"], true),
            // A star gives nobody knows what.
            ("from config import *\n", cart, &[], true),
            ("from config import *\n", &[], &["main.py"], true),
            ("from config import *\n", &[], &[], false),
            // Such a file has settings of its own.
            ("# /// script\n# ///\nimport config\n", cart, &[], true),
            // This is no import.
            (
                "'''\nfrom config import make as Cart\n'''\n",
                cart,
                &["one.py"],
                false,
            ),
        ] {
            let project = services(&[("one.py", one), ("main.py", "from one import Cart\n")]);
            let found = doubts(&project, ("", "main.py"), names(asked), used);
            let why = is_unsure.then(|| format!("{WHY}one.py"));
            assert_eq!(found, Vec::from_iter(why), "{one} {asked:?} {used:?}");
        }
    }

    #[test]
    fn names_that_are_handed_on_several_times() {
        for (two, is_unsure) in [
            ("from config import make as Order\n", true),
            ("from config import make as Basket\n", false),
            ("from config import *\n", true),
        ] {
            let project = services(&[
                ("two.py", two),
                ("one.py", "from two import Order as Shop\n"),
                ("main.py", "from one import Shop as Cart\n"),
            ]);
            let found = doubts(&project, ("", "main.py"), names(&["Cart"]), &[]);
            let why = is_unsure.then(|| format!("{WHY}two.py"));
            assert_eq!(found, Vec::from_iter(why), "{two}");
        }
    }

    /// Nobody else hears of an import in a function that says what it returns, unless the function sets something.
    #[test]
    fn what_a_function_keeps() {
        for (function, is_unsure) in [
            (
                "def one() -> Cart:\n    import config\n    return config.make()\n",
                false,
            ),
            (
                "async def one() -> Cart:\n    try:\n        from config import make\n    finally: ...\n",
                false,
            ),
            (
                "class One:\n    def one(self) -> Cart:\n        import config as made\n        return self.two(made)\n",
                false,
            ),
            (
                "def one() -> Cart:\n    def two():\n        from two import Order\n",
                false,
            ),
            ("def one(): import config\n", true),
            ("def one():\n    import config\n", true),
            (
                "def one() -> Cart:\n    global made\n    from config import make as made\n",
                true,
            ),
            (
                "class One:\n    def one(self) -> None:\n        import config\n        self.made = config.make()\n",
                true,
            ),
            (
                "class One:\n    def one(self) -> None:\n        import config\n        for self.made in config.make(): ...\n",
                true,
            ),
            // The whole file sees it.
            ("def one() -> Cart:\n    import plugins.make\n", true),
            ("import config\ndef one() -> Cart: ...\n", true),
            ("if one:\n    import config\ndef one() -> Cart: ...\n", true),
            ("def one():\n    from two import Order\n", true),
        ] {
            let project = services(&[
                ("one.py", &format!("class Cart: ...\n{function}")),
                ("two.py", "from config import make as Order\n"),
                ("main.py", "from one import Cart\n"),
                ("services/a/src/plugins/__init__.py", ""),
                ("services/a/src/plugins/make.py", ""),
                ("services/b/src/plugins/__init__.py", ""),
                ("services/b/src/plugins/make.py", ""),
            ]);
            let used = ["main.py", "one.py", "two.py"];
            let found = doubts(&project, ("", "main.py"), names(&[]), &used);
            assert_eq!(!found.is_empty(), is_unsure, "{function}");
            // In the file itself it counts all the same.
            let found = doubts(&project, ("", "one.py"), names(&[]), &used);
            assert!(!found.is_empty(), "{function}");
        }
    }

    /// Nothing else has a say when the whole answer comes from `ty`.
    #[test]
    fn what_ty_has_not_read() {
        let one = "from config import *\ndef make():\n    import config\n    return 1\n";
        let project = services(&[
            ("one.py", one),
            ("two.py", "import config\n"),
            ("main.py", "from one import Cart\nimport two\n"),
        ]);
        let (star, body) = (0..20, one.find("import config").unwrap()..one.len() - 1);
        for (read, is_unsure) in [
            // Nobody knows it.
            (None, true),
            (Some(vec![]), false),
            (Some(vec![("one.py", vec![])]), true),
            (Some(vec![("one.py", vec![star.clone()])]), true),
            (Some(vec![("one.py", vec![body.clone()])]), true),
            (Some(vec![("one.py", vec![star, body])]), false),
            // It has looked into this one for its text only.
            (Some(vec![("two.py", vec![])]), false),
        ] {
            let read = read.map(|read| {
                let read = read.into_iter().chain([("main.py", vec![])]);
                let read = read.map(|(file, left_out)| (path(file), left_out));
                read.collect()
            });
            let seen = Seen {
                used: HashSet::from_iter(["main.py", "one.py"].map(path)),
                read: read.clone(),
                ..Seen::default()
            };
            let found = doubts_after(&project, ("", "main.py"), names(&[]), seen);
            let why = is_unsure.then(|| format!("{WHY}one.py"));
            assert_eq!(found, Vec::from_iter(why), "{read:?}");
        }
    }

    /// Such a file counts when the same is unsure without it. Otherwise somebody has to find out whether `ty` needs it.
    #[test]
    fn what_was_read_on_a_guess() {
        let import = "from config import make\n";
        let project = services(&[
            ("one.py", "from config import *\n"),
            ("two.py", import),
            ("main.py", "from one import Cart\nimport two\n"),
            ("other.py", &format!("{import}import two\n")),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let environments = Environments::with(&files, |_| None);
        for (file, guessed, is_guess) in [
            ("main.py", &[][..], false),
            ("main.py", &["one.py"], true),
            ("main.py", &["two.py"], false),
            // Its own import is unsure as well.
            ("other.py", &["two.py"], false),
        ] {
            let way = (Step::Hidden, Order::Own);
            let groups = environments.groups(&files, &[path(file)], &ProjectPath::root(), way);
            let read = [file, "one.py", "two.py"].map(|file| (path(file), vec![]));
            let seen = Seen {
                used: HashSet::from_iter([path(file)]),
                read: Some(HashMap::from_iter(read)),
                guessed: guessed.iter().map(|file| path(file)).collect(),
                ..Seen::default()
            };
            let checked = environments.check(&groups.unwrap()[0], seen);
            assert_eq!(checked.unsure.len(), 1, "{file}");
            assert_eq!(checked.is_guess, is_guess, "{file} {guessed:?}");
        }
    }

    #[test]
    fn one_order_for_all_files() {
        let import = "from config import make\n";
        let helpers = "def help(): ...\n";
        let project = services(&[
            ("main.py", import),
            ("services/a/src/one.py", import),
            ("services/b/src/one.py", import),
            ("services/b/src/two.py", import),
            ("src/helpers.py", helpers),
            ("tests/helpers.py", helpers),
            ("tests/test_one.py", "from helpers import help\n"),
        ]);
        let [a, b] = ["services/a/src/one.py", "services/b/src/one.py"];
        let (two, test) = ("services/b/src/two.py", "tests/test_one.py");
        for (files, first, again) in [
            (&[a][..], &[][..], &[][..]),
            (&[b], &["services/b/src"], &[]),
            // One is as good as the other for them.
            (&[a, b], &[], &[b]),
            (&[a, b, two], &["services/b/src"], &[a]),
            (&[b, test], &["services/b/src", "tests"], &[]),
            // Nobody can tell what is meant there, in whatever order.
            (&["main.py"], &[], &[]),
            (&["main.py", b], &["services/b/src"], &[]),
        ] {
            assert_eq!(shared(&project, files), [first, again], "{files:?}");
        }
    }

    /// `ty` can be asked for the module of an import itself.
    #[test]
    fn the_name_of_a_module() {
        let project = services(&[("main.py", "from config import make\n")]);
        let found = doubts(&project, ("", "main.py"), names(&["config"]), &[]);
        assert_eq!(found, [format!("{WHY}here").replace("in here", "here")]);
    }

    /// Whatever stands in a `conftest.py` can be a fixture with any name, and a test names none of the modules.
    #[test]
    fn what_pytest_reads_for_a_test() {
        for (conftest, plugin, last) in [
            (
                "from one import cart\n",
                "from config import make as cart\n",
                "one.py",
            ),
            (
                "from one import *\n",
                "from config import make as cart\n",
                "one.py",
            ),
            (
                "pytest_plugins = ['one']\n",
                "from config import make\n",
                "one.py",
            ),
            ("from config import make\n", "", "conftest.py"),
        ] {
            let project = services(&[
                ("conftest.py", conftest),
                ("one.py", plugin),
                ("tests/test_a.py", ""),
            ]);
            for fixtures in [true, false] {
                let about = About {
                    fixtures,
                    ..About::default()
                };
                let found = doubts(&project, ("", "tests/test_a.py"), about, &[]);
                let why = fixtures.then(|| format!("{WHY}{last}"));
                assert_eq!(found, Vec::from_iter(why), "{conftest}");
            }
        }
    }

    /// `ty` names no file outside of the folder where it begins.
    #[test]
    fn files_that_ty_cannot_name() {
        let project = services(&[
            ("app/ty.toml", "[environment]\nextra-paths = ['..']\n"),
            (
                "app/main.py",
                "from one import Cart\nfrom two import Order\n",
            ),
            ("app/two.py", "from config import make\nclass Order: ...\n"),
            ("one.py", "from config import make\nclass Cart: ...\n"),
        ]);
        let found = doubts(
            &project,
            ("app", "app/main.py"),
            names(&[]),
            &["app/main.py"],
        );
        assert_eq!(found, [format!("{WHY}one.py")]);
    }
}
