//! Where do the imports of a file lead in a project?
//!
//! That depends on a few things which the config says, and in a large repository hundreds of configs say the same about
//! them. So whatever is known about an import path holds for all of their projects.

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use super::super::{Form, Graph, Sort, Written, can_have_tags, is_mixed, is_script, key};
use crate::config::Config;
use crate::disk::{ENDINGS, bare, folder, join};

/// What a config says about the files that an import can bring.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Loading {
    /// What `moduleSuffixes` says, in the order in which the compiler tries it.
    suffixes: Vec<String>,
    /// Does the compiler load JavaScript, and files with tags?
    scripts: bool,
    tags: bool,
}

/// What it says about import paths without a dot in front.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Naming {
    loading: Loading,
    /// See [`Config::number_of_paths`].
    paths: Option<usize>,
    /// The folders with types for packages.
    roots: Vec<String>,
    /// The import that the compiler adds to files with tags.
    runtime: Option<String>,
}

impl Naming {
    /// Without a config the compiler loads everything.
    fn new(config: Option<&Config>) -> Self {
        let texts = |option| config.iter().flat_map(move |config| config.texts(option));
        Self {
            loading: Loading {
                suffixes: texts("moduleSuffixes").map(str::to_lowercase).collect(),
                scripts: config.is_none_or(Config::has_scripts),
                tags: config.is_none_or(|config| config.options().contains_key("jsx")),
            },
            paths: config.map(Config::number_of_paths),
            roots: texts("typeRoots").map(str::to_owned).collect(),
            runtime: config.and_then(Config::runtime),
        }
    }
}

/// Where an import path leads.
#[derive(Debug, Clone, Copy)]
enum Lead {
    /// To this file from everywhere, or to none.
    Same(Option<usize>),
    /// To what a package of the repository has for it. This one counts when there is nothing, and in the folders in which
    /// the path means another package.
    Own(Option<usize>),
    /// Each package says itself what `#cart` is.
    Inner,
}

/// What is known about import paths, by their numbers: first where any file counts, and then where only one counts that
/// the compiler loads.
#[derive(Default)]
struct Known {
    leads: [RefCell<HashMap<usize, Lead>>; 2],
    /// What a package of the repository has for them.
    own: [RefCell<HashMap<usize, Option<usize>>>; 2],
}

/// What is known about them in all projects.
#[derive(Default)]
pub struct Shared {
    /// About relative ones.
    near: RefCell<HashMap<Loading, Rc<Known>>>,
    /// About all others.
    far: RefCell<HashMap<Rc<Naming>, Rc<Known>>>,
    outside: Outside,
}

impl Shared {
    /// Forgets all of it.
    pub fn release(&self) {
        self.near.take();
        self.far.take();
        self.outside.known.take();
    }
}

/// Where a path means a package that is no part of the repository. All files of a folder have the same ones.
#[derive(Default)]
struct Outside {
    /// The number of the folder of each file.
    folders: OnceCell<Vec<usize>>,
    /// By the number of a path and that of a folder.
    known: RefCell<HashMap<(usize, usize), bool>>,
}

impl Graph<'_> {
    /// The number of the folder of a file.
    pub fn folder_of(&self, file: usize) -> usize {
        let folders = self.shared.outside.folders.get_or_init(|| {
            let mut numbers = HashMap::default();
            let folders = self.files.iter().map(|file| {
                let new = numbers.len();
                let folder = folder(file.as_str()).unwrap_or_default();
                *numbers.entry(folder).or_insert(new)
            });
            folders.collect()
        });
        folders[file]
    }

    /// Does the import path with this number mean such a package in a file? See [`Own::is_elsewhere`].
    ///
    /// [`Own::is_elsewhere`]: crate::own::Own::is_elsewhere
    fn is_outside(&self, at: usize, file: usize) -> bool {
        let outside = &self.shared.outside;
        let key = (at, self.folder_of(file));
        if let Some(known) = outside.known.borrow().get(&key) {
            return *known;
        }
        let spec = self.paths.at(at).text();
        let new = self.own.is_elsewhere(spec, &self.files[file]);
        outside.known.borrow_mut().insert(key, new);
        new
    }
}

/// Where an import leads.
#[derive(PartialEq)]
pub struct Import<'f> {
    pub to: usize,
    /// Does the compiler load that file?
    pub is_loaded: bool,
    /// What only looks like an import, as long as nobody has looked at it closely.
    pub unsure: Option<&'f Written>,
}

/// Follows imports as one config has them.
pub struct Resolver<'f, 'q> {
    graph: &'f Graph<'q>,
    config: Option<Rc<Config>>,
    naming: Rc<Naming>,
    near: Rc<Known>,
    far: Rc<Known>,
}

impl<'f, 'q> Resolver<'f, 'q> {
    pub fn new(graph: &'f Graph<'q>, config: Option<Rc<Config>>) -> Self {
        let naming = Rc::new(Naming::new(config.as_deref()));
        let mut near = graph.shared.near.borrow_mut();
        let near = near.entry(naming.loading.clone()).or_default();
        let mut far = graph.shared.far.borrow_mut();
        let far = far.entry(naming.clone()).or_default();
        Self {
            graph,
            config,
            near: near.clone(),
            far: far.clone(),
            naming,
        }
    }

    /// Imports lead to the same files for all configs that say the same here.
    pub fn naming(&self) -> &Rc<Naming> {
        &self.naming
    }

    /// The import that the compiler adds to files with tags.
    pub fn runtime(&self) -> Option<&str> {
        self.naming.runtime.as_deref()
    }

    /// Where the imports of a file lead, in the order in which the compiler follows them.
    pub fn imports(&self, file: usize) -> Vec<Import<'f>> {
        let imports = &self.graph.imports[file];
        let mut found = Vec::with_capacity(imports.len());
        for (at, sort) in imports {
            let loaded = self.lead(file, *at, true);
            let to = loaded.or_else(|| self.lead(file, *at, false));
            found.extend(to.map(|to| Import {
                to,
                is_loaded: loaded.is_some(),
                unsure: (*sort < Sort::Import).then(|| &**self.graph.paths.at(*at)),
            }));
        }
        found
    }

    /// The file to which an import of another one leads, by the number of its path. `really`: only one that the compiler
    /// loads counts.
    fn lead(&self, from: usize, at: usize, really: bool) -> Option<usize> {
        let written = self.graph.paths.at(at);
        let known = match **written {
            Written::Relative(_) => &self.near,
            _ => &self.far,
        };
        let way = usize::from(really);
        let lead = known.leads[way].borrow().get(&at).copied();
        let lead = lead.unwrap_or_else(|| {
            let new = self.lead_of(written, really);
            known.leads[way].borrow_mut().insert(at, new);
            new
        });
        match lead {
            Lead::Same(to) => to,
            Lead::Own(other) if self.graph.is_outside(at, from) => other,
            Lead::Own(other) => {
                let own = self.near.own[way].borrow().get(&at).copied();
                let own = own.unwrap_or_else(|| {
                    let new = self.by_name(written.text(), really);
                    self.near.own[way].borrow_mut().insert(at, new);
                    new
                });
                own.or(other)
            }
            Lead::Inner => {
                let leads = self
                    .graph
                    .own
                    .inner(written.text(), &self.graph.files[from]);
                leads.iter().find_map(|path| self.at(path, really))
            }
        }
    }

    fn lead_of(&self, written: &Written, really: bool) -> Lead {
        match written {
            Written::Relative(path) => {
                let path = self.graph.source_of(path);
                Lead::Same(self.found(path, really))
            }
            Written::Runtime(spec) if self.runtime() != Some(spec.as_str()) => Lead::Same(None),
            Written::Other(spec) | Written::Runtime(spec) => {
                let configs = self.graph.configs;
                let leads = self.config.iter();
                let mut leads = leads.flat_map(|config| configs.leads(config, spec));
                match leads.find_map(|path| self.at(&path, really)) {
                    Some(to) => Lead::Same(Some(to)),
                    None if spec.starts_with('#') => Lead::Inner,
                    None => Lead::Own(self.by_roots(spec, really)),
                }
            }
            Written::Types(name) => match self.by_roots(name, really) {
                Some(to) => Lead::Same(Some(to)),
                None => Lead::Own(None),
            },
        }
    }

    /// The types that one of the `typeRoots` has for a package.
    pub fn by_roots(&self, package: &str, really: bool) -> Option<usize> {
        let mut roots = self.naming.roots.iter();
        roots.find_map(|root| self.at(&join(root, package), really))
    }

    /// The file that a package of the repository has for an import path.
    pub fn by_name(&self, spec: &str, really: bool) -> Option<usize> {
        let own = self.graph.own;
        let source = own.file(spec);
        let file = source.and_then(|source| self.at(&source.file, really));
        // Perhaps there is nothing but what a build has made.
        file.or_else(|| {
            let leads = own.leads(spec);
            leads.iter().find_map(|path| self.at(path, really))
        })
    }

    /// The file at an absolute path, which can lack its ending.
    pub fn at(&self, path: &str, really: bool) -> Option<usize> {
        let path = self.graph.disk.inside(path)?;
        self.found(&key(path.as_str()), really)
    }

    /// The same for a path from the root, as the keys have it.
    fn found(&self, path: &str, really: bool) -> Option<usize> {
        let suffixes = &self.naming.loading.suffixes;
        if suffixes.is_empty() {
            return self.named(path, really);
        }
        let mut suffixes = suffixes.iter();
        suffixes.find_map(|suffix| self.named(&format!("{path}{suffix}"), really))
    }

    fn named(&self, path: &str, really: bool) -> Option<usize> {
        let files = &self.graph.files;
        let named = self.graph.known.get(path)?.files.iter();
        let named = named.filter(|(form, _)| *form != Form::Part);
        // The compiler takes `cart.js` before it looks into the folder `cart`.
        let rank = |(form, number): &&(Form, usize)| {
            let file = files[*number].as_str();
            let ending = &file[bare(file).len()..];
            (*form, ENDINGS.iter().position(|other| *other == ending))
        };
        let (_, number) = *named.min_by_key(rank)?;
        (!really || self.is_loaded(&files[number])).then_some(number)
    }

    /// Does the compiler load a file like this when it is imported? For JavaScript and JSX that needs an option.
    fn is_loaded(&self, file: &ProjectPath) -> bool {
        let loading = &self.naming.loading;
        !is_mixed(file)
            && (loading.scripts || !is_script(file.as_str()))
            && (loading.tags || !can_have_tags(file))
    }
}
