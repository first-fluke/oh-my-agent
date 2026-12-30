//! Files that a build has made.
//!
//! Git ignores them, so the list of files has none of them. But the compiler follows an import to such a file like to
//! every other one, and `src/generated/graph.ts` can pass on what `src/cart.ts` has. So each one to which an import
//! leads is read, with whatever it imports, and nothing else of its folder.

use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::{Context, Language, ProjectPath, in_parts, parallel};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{File, Front, Graph, Paths, Relative, Seen, Sought, Written, is_in, key, quoted};
use crate::config::Built;
use crate::disk::{Disk, is_absolute, is_installed, join};
use crate::statements::{ALL, DEFAULT, Statements, declared, taken_from};

/// What a build makes, and others import it.
#[derive(Default)]
pub(super) struct Sources {
    /// By the import paths: those of the sources, and what is known about these.
    known: HashMap<String, (String, Rc<Built>)>,
    pub more: More,
    /// The sources of those files.
    pub parts: BTreeSet<ProjectPath>,
}

/// Files, and such an import path in each. They take a name from there that the source does not have, or nobody sees which
/// ones they take. So a build can make that file of more than this source.
#[derive(Default)]
pub(super) struct More(HashSet<(ProjectPath, String)>);

impl More {
    /// Can this file take something from there that is not in the source?
    pub fn has(&self, importer: &ProjectPath, written: &Written) -> bool {
        let is_one = |path: &String| self.0.contains(&(importer.clone(), path.clone()));
        !self.0.is_empty() && matches!(written, Written::Relative(path) if is_one(path))
    }
}

impl Sources {
    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }

    pub fn get(&self, path: &str) -> Option<&(String, Rc<Built>)> {
        self.known.get(path)
    }

    /// The import paths of all that it makes.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.known.keys().map(String::as_str)
    }

    /// Does this file take from anywhere what is not in the source?
    pub fn has_more(&self, importer: &ProjectPath) -> bool {
        self.more.0.iter().any(|(file, _)| file == importer)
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

/// Many configs give the same alias a different home. A missing folder rules out every generated
/// file below it, but the alias still counts when working out what a missing import can mean.
#[derive(Default)]
struct Missing(HashMap<String, bool>);

impl Missing {
    fn rules_out(&mut self, path: &str, absent: impl Fn(&str) -> bool) -> bool {
        let Some((at, file)) = path.rsplit_once('/') else {
            return false;
        };
        // Only paths that need no normalization. A later `..` can lead out of a missing folder.
        let special = |part: &str| matches!(part, "" | "." | "..");
        if special(file) || path.contains('\\') || is_absolute(path) {
            return false;
        }
        if let Some(known) = self.0.get(at) {
            return *known;
        }
        if at.split('/').any(special) {
            return false;
        }
        let above = at.match_indices('/').any(|(end, _)| {
            let prefix = &at[..end];
            if let Some(known) = self.0.get(prefix) {
                return *known;
            }
            let gone = absent(prefix);
            self.0.insert(prefix.to_owned(), gone);
            gone
        });
        let missing = above || absent(at);
        self.0.insert(at.to_owned(), missing);
        missing
    }
}

impl Graph<'_> {
    /// Adds the files that a build has made to the others, and says which ones they are. Those of which the source is
    /// known are not among them, because an import of one leads there. When the question is over, it stops, and whoever
    /// checks that next says so. `relative`: see [`look_up`](Self::look_up).
    pub(super) fn add_made(
        &self,
        files: &mut Vec<File>,
        paths: &mut Paths,
        relative: &mut Vec<Option<Relative>>,
    ) -> (BTreeSet<ProjectPath>, Sources) {
        let sought = Sought {
            tools: self.tools,
            ..Sought::new(self.name.as_deref())
        };
        let mut made = BTreeSet::new();
        let (mut sources, mut offers) = (Sources::default(), Offers::default());
        let mut begin = 0;
        while begin < files.len() && self.context.check().is_ok() {
            // The absolute paths to which imports lead beside the files of the list.
            let mut beside = self.leads_beside(paths, relative.len());
            self.look_up(paths, relative);
            // Where a relative path leads beside them, only a text can say what that means.
            let is_missing = |at: usize| relative[at].is_some_and(|found| !found.is_there);
            let new = &files[begin..];
            let is_new = parallel(new, |_, file| {
                let mut imports = file.imports.iter();
                imports.any(|(at, ..)| is_missing(*at))
            });
            let new = new.iter().zip(is_new).filter(|(_, is_new)| *is_new);
            let new: Vec<_> = new.map(|(file, _)| &file.path).collect();
            self.find_sources(&new, &mut beside, (&mut sources, &mut offers));
            let (disk, beside) = (self.disk, Vec::from_iter(beside));
            let new = parallel(&beside, |_, at| made_at(disk, at)).into_iter();
            let new: BTreeSet<_> = new.flatten().filter(|file| !made.contains(file)).collect();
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
                    files.push(File::new(file, seen, paths));
                }
            }
        }
        if !made.is_empty() {
            files.sort_unstable_by(|one, other| one.path.cmp(&other.path));
        }
        (made, sources)
    }

    /// Where import paths without a dot in front lead beside the files of the list, for all from this number on. A large
    /// repository has ten thousand of them, so several threads look for that.
    fn leads_beside(&self, paths: &Paths, first: usize) -> BTreeSet<String> {
        let (disk, own, known, plain) = (self.disk, self.own, &self.known, self.plain());
        let (expanded, patterns) = (self.aliases.known.borrow(), &self.aliases.patterns);
        let expanded = &*expanded;
        let is_missing = |path: &str| {
            let path = key(path);
            !known.contains_key(&path) && !is_in(plain, &path)
        };
        let absent = |at: &str| disk.folders().absent(&join(disk.root(), at));
        let specs = paths.free().filter(|(number, ..)| *number >= first);
        let mut specs: Vec<_> = specs.map(|(_, spec, _)| spec).collect();
        let beside = in_parts(&mut specs, |_, specs| {
            let (mut beside, mut folders) = (Vec::new(), Missing::default());
            for spec in specs {
                // Those of a file that a build has made are not expanded yet.
                let targets = expanded.get(*spec).map(|known| known.targets.clone());
                let targets = targets.unwrap_or_else(|| patterns.targets(spec));
                for (_, path) in &*targets {
                    if !folders.rules_out(path, absent) && is_missing(path) {
                        beside.push(join(disk.root(), path));
                    }
                }
                let leads = own.leads(spec);
                let leads = leads.iter().filter(|path| {
                    let inside = disk.inside(path);
                    inside.is_none_or(|path| is_missing(path.as_str()))
                });
                beside.extend(leads.cloned());
            }
            beside
        });
        beside.into_iter().flatten().collect()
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
                    sources.more.0.insert((file.clone(), target.clone()));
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
}

/// The file with source at an absolute path, unless it is one of the list or a part of an installed package.
fn made_at(disk: &Disk, path: &str) -> Option<ProjectPath> {
    let source = disk.can_have(path).then(|| disk.source(path));
    let file = disk.inside(&source.flatten()?)?;
    let is_source = Language::of(&file) == Some(Language::TypeScript);
    let is_ours = !is_installed(file.as_str()) && !disk.is_listed(&file);
    (is_source && is_ours).then_some(file)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use oma_code_core::{Limits, Root, Tools};

    use super::super::Aliases;
    use super::*;
    use crate::config::Configs;
    use crate::disk::Disk;
    use crate::own::Own;

    #[test]
    fn a_re_export_leads_to_files_that_were_found_after_somebody_followed_it() {
        // Without any time nobody lists the folder, so there are only the files below.
        let limits = Limits {
            time: Duration::ZERO,
            ..Limits::default()
        };
        let root = Root::open(&std::env::temp_dir()).unwrap();
        let context = Context::new(root, Tools::in_folder(""), limits);
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let mut graph = Graph::empty(&context, &disk, &own, &configs);
        let alias = ("@/*".to_owned(), "src/*".to_owned());
        graph.aliases = Aliases::new(BTreeSet::from([alias]), &disk);
        let mut paths = Paths::default();
        let mut file = |path: &str| {
            let path = ProjectPath::new(path).unwrap();
            let seen = Seen::new(&path, "", &Sought::new(None));
            File::new(path, seen, &mut paths)
        };

        // `add_made` follows `export *` in the source of a build before it knows what else a build has made.
        let mut files = vec![file("src/index.ts")];
        graph.know(&files);
        let stars = ["@/made/chart", "@/made/graph"].map(str::to_owned);
        let offer = graph.offer(&files[0].path, (HashSet::default(), stars.to_vec()));
        assert_eq!(offer.stars, []);

        files.extend(["src/made/chart.js", "src/made/graph.ts"].map(&mut file));
        graph.made = files[1..].iter().map(|file| file.path.clone()).collect();
        graph.know(&files);
        let [chart, graph] = stars.map(|spec| graph.keys(&Written::Other(spec)));
        assert_eq!(graph, ["src/made/graph"]);
        // Nobody sees of what a script was made, so it can still be something else with this name.
        assert_eq!(chart, ["src/made/chart", "/*/chart"]);
    }

    #[test]
    fn a_missing_folder_rules_out_only_its_own_subtree() {
        let mut missing = Missing::default();
        let absent = |at: &str| match at {
            "web" | "web/other" => false,
            "web/out" => true,
            _ => panic!("unexpected lookup of {at}"),
        };
        assert!(missing.rules_out("web/out/cart/index", absent));
        assert!(!missing.rules_out("web/other/cart", absent));
        let cached = |_: &str| panic!("already known or needs normalization");
        assert!(missing.rules_out("web/out/cart/item", cached));
        assert!(missing.rules_out("web/out/shop/item", cached));
        for path in [
            "web/out",
            "web/out/",
            "web/out/..",
            "web/out/../other/item",
            "web/out/.",
            "web/out/..\\item",
            "/web/out/item",
            "C:/web/out/item",
        ] {
            assert!(!missing.rules_out(path, cached), "{path}");
        }
    }
}
