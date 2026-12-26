//! Files that a build has made.
//!
//! Git ignores them, so the list of files has none of them. But the compiler follows an import to such a file like to
//! every other one, and `src/generated/graph.ts` can pass on what `src/cart.ts` has. So each one to which an import
//! leads is read, with whatever it imports, and nothing else of its folder.

use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::{Context, Language, ProjectPath, parallel};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{Front, Graph, Seen, Sort, Sought, Written, key, quoted};
use crate::config::Built;
use crate::disk::{folder, is_installed, join};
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

    /// Does this file take from anywhere what is not in the source?
    pub fn has_more(&self, importer: &ProjectPath) -> bool {
        self.more.iter().any(|(file, _)| file == importer)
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

/// What a text takes from a module by an import path: each name, and what it takes from the object that `*` or `default`
/// stands for. None when nobody sees what.
type Taken = Option<Vec<(String, Vec<String>)>>;

/// The names that others can have of a module, and the import paths of the modules that it passes on.
fn offered(context: &Context, module: &ProjectPath) -> (HashSet<String>, Vec<String>) {
    let text = context.read(module);
    let text = text.as_ref().map_or("", |text| text.as_str());
    let statements = Statements::read(text);
    let mut names: HashSet<_> = declared(text).into_iter().map(str::to_owned).collect();
    names.extend(statements.exports.into_iter().map(|passed| passed.here));
    if statements.has_default {
        names.insert(DEFAULT.to_owned());
    }
    (names, statements.stars)
}

fn taken(text: &str, statements: &Statements, spec: &str) -> Taken {
    let whole = statements.objects.iter().chain(&statements.parts);
    if whole.chain(&statements.stars).any(|path| path == spec) {
        return None;
    }
    let passed = statements.imports.iter().chain(&statements.exports);
    let passed = passed.chain(&statements.typed);
    let passed = passed.filter(|passed| passed.from.as_deref() == Some(spec));
    let taken = passed.map(|passed| {
        let names = match passed.there.as_str() {
            DEFAULT | ALL => taken_from(text, &passed.here),
            _ => Vec::new(),
        };
        let names = names.into_iter().map(str::to_owned).collect();
        (passed.there.clone(), names)
    });
    Some(taken.collect())
}

impl Graph<'_> {
    /// Adds the files that a build has made to the others, and says which ones they are. Those of which the source is
    /// known are not among them, because an import of one leads there. When the question is over, it stops, and whoever
    /// checks that next says so.
    pub(super) fn add_made(
        &self,
        files: &mut Vec<(ProjectPath, Seen)>,
    ) -> (BTreeSet<ProjectPath>, Sources) {
        let sought = Sought::new(self.name.as_deref());
        let (mut made, mut asked) = (BTreeSet::new(), HashSet::default());
        let (mut sources, mut offers) = (Sources::default(), Offers::default());
        let mut begin = 0;
        while begin < files.len() && self.context.check().is_ok() {
            // The absolute paths to which imports lead beside the files of the list.
            let mut beside = BTreeSet::new();
            let new = files[begin..].iter();
            let new = new.filter(|(_, seen)| self.lead_beside(seen, &mut asked, &mut beside));
            let new: Vec<_> = new.map(|(path, _)| path).collect();
            self.find_sources(&new, &mut beside, (&mut sources, &mut offers));
            let new = beside.iter().filter_map(|at| self.made_at(at));
            let new: BTreeSet<_> = new.filter(|file| !made.contains(file)).collect();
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

    /// Where the imports of a file lead beside the files of the list. Is a relative one among them? What it means stands
    /// only in the text.
    fn lead_beside(
        &self,
        seen: &Seen,
        asked: &mut HashSet<String>,
        beside: &mut BTreeSet<String>,
    ) -> bool {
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
                    let own = self.own.leads(spec);
                    let leads = by_config.chain(own.iter().cloned());
                    beside.extend(leads.filter(leads_nowhere));
                }
                _ => {}
            }
        }
        has_missing
    }

    /// The sources of what these files import by relative paths and only a build makes. Where none is known, the path goes
    /// to `beside`. Everything that needs nothing but a text is worked out for all files at once.
    fn find_sources(
        &self,
        files: &[&ProjectPath],
        beside: &mut BTreeSet<String>,
        (sources, offers): (&mut Sources, &mut Offers),
    ) {
        let imports = parallel(files, |_, file| {
            let text = self.context.read(file);
            let text = text.as_ref().map_or("", |text| text.as_str());
            let relative = |(spec, front): (&str, Front)| {
                let written = front.is_import().then(|| Written::new(spec, file))?;
                let Written::Relative(target) = written else {
                    return None;
                };
                Some((spec.to_owned(), target))
            };
            quoted(text).filter_map(relative).collect::<Vec<_>>()
        });
        let (mut importers, mut found) = (Vec::new(), Vec::new());
        for (file, imports) in files.iter().zip(imports) {
            let home = self.disk.full(&file.folder());
            let (mut specs, mut all) = (Vec::new(), Vec::new());
            for (spec, target) in imports {
                if self.is_there(&target) {
                    continue;
                }
                let full = join(&home, &spec);
                match self.configs.behind(&full) {
                    Some(built) => {
                        specs.push(spec);
                        all.push((target, built));
                    }
                    None => {
                        beside.insert(full);
                    }
                }
            }
            if !specs.is_empty() {
                importers.push((*file, specs));
                found.push(all);
            }
        }

        let all_taken = parallel(&importers, |_, (file, specs)| {
            let text = self.context.read(file);
            let text = text.as_ref().map_or("", |text| text.as_str());
            let statements = Statements::read(text);
            let taken = specs.iter().map(|spec| taken(text, &statements, spec));
            taken.collect::<Vec<_>>()
        });
        let modules = found.iter().flatten().map(|(_, built)| &built.source);
        let modules: BTreeSet<_> = modules.filter(|one| !offers.contains_key(*one)).collect();
        let modules: Vec<_> = modules.into_iter().cloned().collect();
        let read = parallel(&modules, |_, module| offered(self.context, module));
        for (module, offered) in modules.into_iter().zip(read) {
            let offer = self.offer(&module, offered);
            offers.insert(module, offer);
        }
        for (((file, _), found), taken) in importers.into_iter().zip(found).zip(all_taken) {
            for ((target, built), taken) in found.into_iter().zip(taken) {
                if self.takes_more(&taken, &built.source, offers) {
                    sources.more.insert((file.clone(), target.clone()));
                    sources.parts.insert(built.source.clone());
                }
                let source = key(built.source.as_str());
                sources.known.insert(target, (source, built));
            }
        }
    }

    /// Is something taken that the source does not have, or does nobody see what?
    fn takes_more(&self, taken: &Taken, source: &ProjectPath, offers: &mut Offers) -> bool {
        let Some(taken) = taken else {
            return true;
        };
        let mut has = |name: &str| self.offers(source, name, offers, &mut Vec::new());
        taken.iter().any(|(there, names)| match there.as_str() {
            // `import cart from "./dist"`, but the same stands for `const cart = await import("./dist")`.
            DEFAULT if has(DEFAULT) => false,
            DEFAULT | ALL => names.iter().any(|name| !has(name)),
            name => !has(name),
        })
    }

    /// Does a module have this name, or one of those that it passes on? One that is no part of the repository does not
    /// say it. `around`: those that pass this one on.
    fn offers(
        &self,
        module: &ProjectPath,
        name: &str,
        offers: &mut Offers,
        around: &mut Vec<ProjectPath>,
    ) -> bool {
        if !offers.contains_key(module) {
            let offer = self.offer(module, offered(self.context, module));
            offers.insert(module.clone(), offer);
        }
        let offer = &offers[module];
        if offer.names.contains(name) {
            return true;
        }
        // `export *` leaves out what has no name.
        if name == DEFAULT || offer.stars.is_empty() {
            return false;
        }
        let stars = offer.stars.clone();
        around.push(module.clone());
        stars.iter().any(|module| {
            let is_new = !around.contains(module);
            is_new && self.offers(module, name, offers, around)
        })
    }

    fn offer(&self, module: &ProjectPath, offered: (HashSet<String>, Vec<String>)) -> Offer {
        let (names, stars) = offered;
        let stars = stars.iter().flat_map(|path| self.targets(path, module));
        Offer {
            names,
            stars: stars.cloned().collect(),
        }
    }

    /// The file with source at an absolute path, unless it is one of the list or a part of an installed package.
    fn made_at(&self, path: &str) -> Option<ProjectPath> {
        // Nearly every file that is not there lies in a folder that is not there either.
        folder(path).filter(|at| self.disk.is_folder(at))?;
        let file = self.disk.inside(&self.disk.source(path)?)?;
        let is_source = Language::of(&file) == Some(Language::TypeScript);
        let is_ours = !is_installed(file.as_str()) && !self.disk.is_listed(&file);
        (is_source && is_ours).then_some(file)
    }
}
