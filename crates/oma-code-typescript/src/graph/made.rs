//! Files that a build has made.
//!
//! Git ignores them, so the list of files has none of them. But the compiler follows an import to such a file like to
//! every other one, and `src/generated/graph.ts` can pass on what `src/cart.ts` has. So each one to which an import
//! leads is read, with whatever it imports, and nothing else of its folder.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use oma_code_core::{Language, ProjectPath, parallel};

use super::{Graph, Seen, Sort, Sought, Written, key, quoted};
use crate::config::Built;
use crate::disk::{is_installed, join};
use crate::own::without_file_ending;
use crate::statements::{ALL, DEFAULT, Statements, declared, taken_from};

/// What a build makes, and others import it.
#[derive(Default)]
pub(super) struct Sources {
    /// By the import paths: those of the sources, and what is known about these.
    known: HashMap<String, (String, Rc<Built>)>,
    /// Files, and such an import path in each. They take a name from there that the source does not have, or nobody
    /// sees which ones they take. So a build can make that file of more than this source.
    more: HashSet<(ProjectPath, String)>,
    /// The sources of those files.
    pub parts: BTreeSet<ProjectPath>,
}

impl Sources {
    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }

    pub fn get(&self, path: &str) -> Option<&(String, Rc<Built>)> {
        self.known.get(path)
    }

    /// Can this file take something from there that is not in the source?
    pub fn is_more(&self, importer: &ProjectPath, path: &str) -> bool {
        !self.more.is_empty() && self.more.contains(&(importer.clone(), path.to_owned()))
    }
}

/// What others can have of a module.
struct Offer {
    names: HashSet<String>,
    /// The modules that it passes on with all they have.
    stars: Vec<ProjectPath>,
}

/// By the module, once somebody has asked for it.
type Offers = HashMap<ProjectPath, Offer>;

impl Graph<'_> {
    /// Adds the files that a build has made to the others, and says which ones they are. Those of which the source is
    /// known are not among them, because an import of one leads there. When the question is over, it stops, and whoever
    /// checks that next says so.
    pub(super) fn add_made(
        &self,
        files: &mut Vec<(ProjectPath, Seen)>,
    ) -> (BTreeSet<ProjectPath>, Sources) {
        let sought = Sought::new(self.name.as_deref());
        let (mut made, mut asked) = (BTreeSet::new(), HashSet::new());
        let (mut sources, mut offers) = (Sources::default(), Offers::new());
        let mut begin = 0;
        while begin < files.len() && self.context.check().is_ok() {
            let mut new = BTreeSet::new();
            for (path, seen) in &files[begin..] {
                for at in self.beside(path, seen, &mut asked, (&mut sources, &mut offers)) {
                    new.extend(self.made_at(&at).filter(|file| !made.contains(file)));
                }
            }
            begin = files.len();
            let new: Vec<_> = new.into_iter().collect();
            let seen = parallel(&new, |_, file| {
                let text = self.context.read(file).ok()?;
                Some(Seen::new(file, text.as_str(), &sought))
            });
            for (file, seen) in new.into_iter().zip(seen) {
                // One that nobody can read is as good as none.
                if let Some(seen) = seen {
                    made.insert(file.clone());
                    files.push((file, seen));
                }
            }
        }
        files.sort_unstable_by(|(one, _), (other, _)| one.cmp(other));
        (made, sources)
    }

    /// The absolute paths to which the imports of a file lead beside the files of the list.
    fn beside(
        &self,
        path: &ProjectPath,
        seen: &Seen,
        asked: &mut HashSet<String>,
        (sources, offers): (&mut Sources, &mut Offers),
    ) -> Vec<String> {
        let mut out = Vec::new();
        let is_missing = |path: &str| !self.known.contains_key(path) && !self.is_plain(path);
        let leads_nowhere = |path: &String| {
            let inside = self.disk.inside(path);
            inside.is_none_or(|path| is_missing(&key(path.as_str())))
        };
        let imports = seen.paths.iter().filter(|(_, sort, _)| *sort > Sort::Text);
        let mut has_missing = false;
        for (written, ..) in imports {
            match written {
                // What is built is no better than nothing, when its source is known.
                Written::Relative(path) => has_missing |= !self.is_there(path),
                Written::Other(spec) if asked.insert(without_file_ending(spec).to_owned()) => {
                    let spec = without_file_ending(spec);
                    let by_config = self.aliases.targets(spec);
                    let by_config = by_config
                        .iter()
                        .map(|(_, path)| join(self.disk.root(), path));
                    let leads = by_config.chain(self.own.leads(spec));
                    out.extend(leads.filter(leads_nowhere));
                }
                _ => {}
            }
        }
        if has_missing && let Ok(text) = self.context.read(path) {
            let (text, home) = (text.as_str(), self.disk.full(&path.folder()));
            let mut statements = None;
            for (spec, _) in quoted(text).filter(|(_, front)| front.is_import()) {
                let Written::Relative(target) = Written::new(spec, path) else {
                    continue;
                };
                if self.is_there(&target) {
                    continue;
                }
                let full = join(&home, spec);
                let Some(built) = self.configs.behind(&full) else {
                    out.push(full);
                    continue;
                };
                let statements = statements.get_or_insert_with(|| Statements::read(text));
                if self.takes_more(text, statements, spec, &built.source, offers) {
                    sources.more.insert((path.clone(), target.clone()));
                    sources.parts.insert(built.source.clone());
                }
                let source = key(built.source.as_str());
                sources.known.insert(target, (source, built));
            }
        }
        out
    }

    /// Does a text take something with this import path that the source does not have, or does nobody see what?
    fn takes_more(
        &self,
        text: &str,
        statements: &Statements,
        spec: &str,
        source: &ProjectPath,
        offers: &mut Offers,
    ) -> bool {
        let whole = statements.objects.iter().chain(&statements.parts);
        if whole.chain(&statements.stars).any(|path| path == spec) {
            return true;
        }
        let mut has = |name: &str| self.offers(source, name, offers, &mut HashSet::new());
        let passed = statements.imports.iter().chain(&statements.exports);
        let passed = passed.chain(&statements.typed);
        let mut passed = passed.filter(|passed| passed.from.as_deref() == Some(spec));
        passed.any(|passed| match passed.there.as_str() {
            // `import cart from "./dist"`, but the same stands for `const cart = await import("./dist")`.
            DEFAULT if has(DEFAULT) => false,
            DEFAULT | ALL => {
                let mut taken = taken_from(text, &passed.here).into_iter();
                taken.any(|name| !has(name))
            }
            name => !has(name),
        })
    }

    /// Does a module have this name, or one of those that it passes on? One that is no part of the repository does not
    /// say it.
    fn offers(
        &self,
        module: &ProjectPath,
        name: &str,
        offers: &mut Offers,
        seen: &mut HashSet<ProjectPath>,
    ) -> bool {
        if !seen.insert(module.clone()) {
            return false;
        }
        let offer = offers.entry(module.clone());
        let offer = offer.or_insert_with(|| self.offer(module));
        if offer.names.contains(name) {
            return true;
        }
        let stars = match name {
            // `export *` leaves it out.
            DEFAULT => Vec::new(),
            _ => offer.stars.clone(),
        };
        let mut stars = stars.iter();
        stars.any(|module| self.offers(module, name, offers, seen))
    }

    fn offer(&self, module: &ProjectPath) -> Offer {
        let text = self.context.read(module);
        let text = text.as_ref().map_or("", |text| text.as_str());
        let statements = Statements::read(text);
        let mut names: HashSet<_> = declared(text).into_iter().map(str::to_owned).collect();
        names.extend(statements.exports.into_iter().map(|passed| passed.here));
        if statements.has_default {
            names.insert(DEFAULT.to_owned());
        }
        let stars = statements.stars.iter();
        let stars = stars.flat_map(|path| self.keys(&Written::new(path, module)));
        let stars = stars.filter_map(|key| self.known.get(&key));
        let stars = stars.flat_map(|named| named.files.iter().map(|(_, file)| *file));
        Offer {
            names,
            stars: stars.map(|file| self.files[file].clone()).collect(),
        }
    }

    /// The file with source at an absolute path, unless it is one of the list or a part of an installed package.
    fn made_at(&self, path: &str) -> Option<ProjectPath> {
        let file = self.disk.inside(&self.disk.source(path)?)?;
        let is_source = Language::of(&file) == Some(Language::TypeScript);
        let is_ours = !is_installed(file.as_str()) && !self.disk.is_listed(&file);
        (is_source && is_ours).then_some(file)
    }
}
