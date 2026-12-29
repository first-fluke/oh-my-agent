//! The way of the compiler through the files of a project, without their syntax trees.
//!
//! Before it looks at any type, the compiler reads all that the files of a project import, and all that those import. What it
//! says about one of them needs little of that, see [`crate::late`]. But any of them can declare something for everyone, and
//! where two declare the same, the one counts that was read first. So somebody has to go the whole way once. The text of a
//! file says what it asks for, see [`Part`], and the resolver of the compiler says where that leads. Only where a text leaves
//! a doubt the compiler parses the file for it, and nobody keeps the tree. It also parses the files that the question is about,
//! those that declare something for everyone, and those with a text that is not on the disk. It needs the trees of the first
//! two anyway, and somebody may be in the middle of writing the others.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::mem::{replace, take};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use oma_code_core::{Context, Refusal, parallel_from};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use tsrs_ast::{Kind, SourceFile, SourceFileMetaData, SourceFileParseOptions};
use tsrs_compiler::CompilerHost;
use tsrs_core::arena::Region;
use tsrs_core::tspath::{self, Path};
use tsrs_core::{
    CompilerOptions, ModuleKind, P, ResolutionMode, ScriptKind, ensure_script_kind_from_file_name,
};
use tsrs_module::{
    DefaultResolver, INFERRED_TYPES_CONTAINING_FILE, PackageId, Resolver, ResolverOptions,
    get_automatic_type_directive_names, new_resolver,
};
use tsrs_parser::parse_source_file_owned;
use tsrs_tsoptions::{
    ParsedCommandLine, get_supported_extensions,
    get_supported_extensions_with_json_if_resolve_json_module,
};

use crate::engine::{Parsed, Sources};
use crate::graph::{Part, has_only_declarations};
use crate::late::{Brings, Rest, brings, counts, data, mode_at, syntax_of_statement, usual_mode};

/// What files mean for a project that has them, by their absolute paths.
pub type Parts = HashMap<String, Arc<Part>>;

/// All files to which the compiler comes from those of a project.
#[derive(Default)]
pub struct Trail {
    numbers: Numbers,
    files: Vec<File>,
    /// The config, as if it was a file: it leads to those with which the compiler begins, in this order, and then to those that
    /// come for the option `types`.
    config: File,
    /// Does it take every copy of a package for itself?
    has_copies: bool,
    /// All that a checker has needed so far.
    pub needed: HashSet<String>,
}

/// All files have a number, and so have the packages and the notes.
#[derive(Default)]
struct Numbers {
    /// By the paths as the compiler compares them.
    files: HashMap<Path, u32>,
    names: Vec<Arc<str>>,
    /// For each of the files the package that it belongs to. Two with the same one are copies.
    packages: Vec<Option<u32>>,
    ids: HashMap<String, u32>,
    notes: HashMap<Note, u32>,
    /// Does somebody write a path in another way than others?
    is_mixed: bool,
}

impl Numbers {
    /// The number of a file, and whether it is new.
    fn of(&mut self, found: &Found) -> (u32, bool) {
        let next = number(self.names.len());
        let file = *self.files.entry(found.path.clone()).or_insert(next);
        let is_new = file == next;
        if is_new {
            self.names.push(found.name.as_str().into());
            self.packages.push(None);
        } else {
            self.is_mixed |= *self.names[file as usize] != *found.name;
        }
        if let Some(package) = &found.package {
            let next = number(self.ids.len());
            let package = *self.ids.entry(package.clone()).or_insert(next);
            self.packages[file as usize].get_or_insert(package);
        }
        (file, is_new)
    }

    /// All that somebody has seen in a file, by numbers. `new` gets the files that nobody had before.
    fn file(&mut self, seen: Seen, new: &mut Vec<(u32, Arc<str>)>) -> File {
        let leads = seen.leads.iter().map(|(by, found)| {
            let (to, is_new) = self.of(found);
            if is_new {
                new.push((to, self.names[to as usize].clone()));
            }
            Lead {
                to,
                is_written: *by != By::Made,
                is_packed: found.is_packed,
            }
        });
        let leads = leads.collect();
        let notes = seen.notes.into_iter();
        File {
            is_there: true,
            leads,
            notes: notes.map(|note| self.of_note(note)).collect(),
            for_everyone: seen.for_everyone,
            passes_on: seen.passes_on,
            length: seen.length,
        }
    }

    fn of_note(&mut self, note: Note) -> u32 {
        let next = number(self.notes.len());
        *self.notes.entry(note).or_insert(next)
    }
}

fn number(count: usize) -> u32 {
    u32::try_from(count).expect("a project has less files")
}

/// What the compiler remembers of a file for the whole project.
#[derive(PartialEq, Eq, Hash)]
enum Note {
    /// An import leads to a package with this name, and maybe to a declaration file in it.
    Package(String, bool),
    /// An import goes over a link by this path, and leads to this file.
    Link(String, String),
    /// The nearest folder with a `package.json`.
    Home(String),
}

#[derive(Default)]
struct File {
    is_there: bool,
    /// The files to which it leads, in the order in which the compiler goes there.
    leads: Vec<Lead>,
    notes: Vec<u32>,
    /// It declares something for files that do not import it.
    for_everyone: bool,
    /// It can export what it has from another file.
    passes_on: bool,
    length: usize,
}

struct Lead {
    to: u32,
    /// Has somebody written it? The compiler imports by itself what tags need.
    is_written: bool,
    /// It leads into a package. Of what only such ones lead to, the compiler writes nothing.
    is_packed: bool,
}

/// How a file asks for another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum By {
    /// `/// <reference path="./cart.ts" />`
    Path,
    /// `/// <reference types="node" />`
    Types,
    /// `import "./cart"`
    Import,
    /// Nobody has written it, see [`Lead::is_written`].
    Made,
    /// The compiler looks where it leads, but does not go there: `declare module "./cart"` in a module.
    Noted,
}

struct Wish<'t> {
    by: By,
    name: Cow<'t, str>,
    mode: ResolutionMode,
}

impl<'t> Wish<'t> {
    fn new(by: By, name: impl Into<Cow<'t, str>>, mode: ResolutionMode) -> Self {
        let name = name.into();
        Self { by, name, mode }
    }
}

/// A file to which something leads.
struct Found {
    name: String,
    path: Path,
    package: Option<String>,
    is_packed: bool,
}

/// What a thread has done.
struct Done {
    /// The resolver remembers all that it has found, and that lies here. So this has to stay as long as the resolver.
    region: Region,
    files: Vec<(u32, File)>,
    parts: Vec<(String, Arc<Part>)>,
}

impl Default for Done {
    fn default() -> Self {
        Self {
            region: Region::new(64 << 10),
            files: Vec::new(),
            parts: Vec::new(),
        }
    }
}

impl Trail {
    /// Goes from the files of a config to all others. What somebody has seen before stays as it is. `asked`: the files that the
    /// question is about. `false`: the compiler finds some in a way that nobody goes here.
    ///
    /// # Errors
    /// The question is over.
    pub fn follow(
        &mut self,
        context: &Context,
        sources: &Sources,
        config: &str,
        asked: &HashSet<String>,
        parts: &mut Parts,
    ) -> Result<bool, Refusal> {
        let region = Region::new(64 << 10);
        let _scope = region.enter();
        let Some(guide) = Guide::new(sources, config, asked) else {
            return Ok(false);
        };
        self.has_copies = guide.options.deduplicate_packages.is_false();
        let mut new = Vec::new();
        self.config = self.numbers.file(guide.begin(), &mut new);

        let numbers = Mutex::new(take(&mut self.numbers));
        let known = &*parts;
        let look = |(file, name): (u32, Arc<str>), done: &mut Done| {
            let mut new = Vec::new();
            if context.check().is_err() {
                return new;
            }
            let _scope = done.region.enter();
            let Some(mut seen) = guide.look(&name, known.get(&*name)) else {
                done.files.push((file, File::default()));
                return new;
            };
            let part = seen.part.take().map(|part| (name.to_string(), part));
            done.parts.extend(part);
            done.files.push((file, lock(&numbers).file(seen, &mut new)));
            new
        };
        let done = parallel_from(new, look);
        self.numbers = numbers.into_inner().unwrap_or_else(PoisonError::into_inner);
        self.files
            .resize_with(self.numbers.names.len(), File::default);
        // Whatever the resolver has found lies in the memory of the threads.
        drop(guide);
        for done in done {
            for (number, file) in done.files {
                self.files[number as usize] = file;
            }
            parts.extend(done.parts);
        }
        context.check()?;
        Ok(!self.numbers.is_mixed)
    }

    /// The files to which this one leads.
    pub fn leads(&self, name: &str) -> impl Iterator<Item = &str> {
        let names = &self.numbers.names;
        let file = names.iter().position(|one| **one == *name);
        let leads = file.map(|file| self.files[file].leads.iter());
        let leads = leads.into_iter().flatten();
        leads.map(|lead| &*names[lead.to as usize])
    }

    /// The order in which the compiler takes these files.
    pub fn walk(&self) -> Walk<'_> {
        let count = self.files.len();
        let mut walk = Walk {
            trail: self,
            order: Vec::with_capacity(count),
            counts: vec![None; count],
            copies: Vec::new(),
            importers: vec![None; count],
        };
        let mut taken = HashMap::default();
        let mut open = Vec::new();
        for root in &self.config.leads {
            open.extend(walk.enter(root.to, &mut taken));
            while let Some((file, next)) = open.last_mut() {
                let file = *file;
                let Some(lead) = self.files[file as usize].leads.get(*next) else {
                    // Before a file come all to which it leads.
                    walk.order.push(file);
                    open.pop();
                    continue;
                };
                *next += 1;
                if lead.is_written {
                    walk.importers[lead.to as usize].get_or_insert(file);
                }
                open.extend(walk.enter(lead.to, &mut taken));
            }
        }
        walk
    }
}

fn lock(numbers: &Mutex<Numbers>) -> MutexGuard<'_, Numbers> {
    numbers.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The files of a project in the order in which the compiler takes them.
pub struct Walk<'t> {
    trail: &'t Trail,
    order: Vec<u32>,
    /// For each file the one that counts, which is another copy of it or itself. Nothing for one that is not there.
    counts: Vec<Option<u32>>,
    /// Each file that has copies, and one of them.
    copies: Vec<(u32, u32)>,
    /// For each the file with the first import of it.
    importers: Vec<Option<u32>>,
}

impl<'t> Walk<'t> {
    /// The file, when the compiler goes on from there: nobody has come there before, nor to a copy of it.
    fn enter(&mut self, file: u32, taken: &mut HashMap<u32, u32>) -> Option<(u32, usize)> {
        let at = file as usize;
        if self.counts[at].is_some() || !self.trail.files[at].is_there {
            return None;
        }
        let package = self.trail.numbers.packages[at].filter(|_| !self.trail.has_copies);
        let first = package.map_or(file, |package| *taken.entry(package).or_insert(file));
        self.counts[at] = Some(first);
        if first != file {
            self.copies.push((first, file));
            return None;
        }
        Some((file, 0))
    }

    fn name(&self, file: u32) -> &'t Arc<str> {
        &self.trail.numbers.names[file as usize]
    }

    fn file(&self, file: u32) -> &'t File {
        &self.trail.files[file as usize]
    }

    /// All files, without those of the library.
    pub fn files(&self) -> impl Iterator<Item = &'t str> {
        self.order.iter().map(|file| &**self.name(*file))
    }

    /// With which files a checker begins that is asked about `asked`, in the order of all: they and what they import, the ones with
    /// which the project begins, all that declare something for everyone, and `more`.
    pub fn first(&self, asked: &HashSet<String>, more: &HashSet<String>) -> Vec<String> {
        let roots = self.trail.config.leads.iter();
        let mut first: Vec<_> = roots.map(|lead| lead.to).collect();
        for file in &self.order {
            let (name, about) = (&**self.name(*file), self.file(*file));
            let is_asked = asked.contains(name);
            if is_asked {
                first.extend(about.leads.iter().map(|lead| lead.to));
            }
            if is_asked || about.for_everyone || more.contains(name) {
                first.push(*file);
            }
        }
        let first = first.into_iter();
        let mut is_wanted = vec![false; self.counts.len()];
        for file in first.filter_map(|file| self.counts[file as usize]) {
            is_wanted[file as usize] = true;
        }
        let wanted = self.order.iter().filter(|file| is_wanted[**file as usize]);
        wanted.map(|file| self.name(*file).to_string()).collect()
    }

    /// Of what lies nearest behind the imports of these files, with no more text than this together, all that only declares
    /// something. A checker needs most of that, but little of the code.
    pub fn near(&self, asked: &HashSet<String>, most: usize) -> HashSet<String> {
        let (mut near, mut room) = (HashSet::default(), most);
        let is_asked = |file: &&u32| asked.contains(&**self.name(**file));
        let mut next: VecDeque<_> = self.order.iter().filter(is_asked).copied().collect();
        let mut is_seen = vec![false; self.counts.len()];
        for file in &next {
            is_seen[*file as usize] = true;
        }
        while let Some(file) = next.pop_front() {
            for lead in &self.file(file).leads {
                let Some(to) = self.counts[lead.to as usize] else {
                    continue;
                };
                let is_new = !replace(&mut is_seen[to as usize], true);
                let left = room.checked_sub(self.file(to).length);
                if let Some(left) = left.filter(|_| is_new) {
                    room = left;
                    next.push_back(to);
                    let name = &**self.name(to);
                    near.extend(has_only_declarations(name).then(|| name.to_owned()));
                }
            }
        }
        near
    }

    /// The files that can export something of these, however far away it comes from.
    pub fn passing(&self, files: &HashSet<Path>) -> Vec<String> {
        let mut by = HashMap::<_, Vec<_>>::default();
        for file in &self.order {
            let about = self.file(*file);
            for lead in about.leads.iter().filter(|_| about.passes_on) {
                by.entry(self.counts[lead.to as usize])
                    .or_default()
                    .push(*file);
            }
        }
        let numbers = &self.trail.numbers.files;
        let known = files.iter().filter_map(|path| numbers.get(path));
        let mut open: Vec<_> = known.copied().collect();
        let mut passing = HashSet::default();
        while let Some(file) = open.pop() {
            let new = by.remove(&Some(file)).unwrap_or_default();
            open.extend(new.into_iter().filter(|file| passing.insert(*file)));
        }
        let names = passing.into_iter();
        names.map(|file| self.name(file).to_string()).collect()
    }

    /// Would the compiler write each of these files, if it is no declaration file? Not when only packages have it.
    fn is_written(&self) -> Vec<bool> {
        let mut is_written = vec![false; self.counts.len()];
        let mut open: Vec<_> = self.trail.config.leads.iter().collect();
        while let Some(lead) = open.pop() {
            if !lead.is_packed && !replace(&mut is_written[lead.to as usize], true) {
                open.extend(&self.file(lead.to).leads);
            }
        }
        is_written
    }

    /// All of them for a checker that has only some.
    pub fn rest(&self) -> Rest {
        let numbers = &self.trail.numbers;
        let mut rest = Rest::default();
        let mut copies = HashMap::<_, Vec<_>>::default();
        for (file, copy) in &self.copies {
            let copy = self.name(*copy).to_string();
            copies.entry(file).or_default().push(copy);
        }
        for (path, file) in &numbers.files {
            if let Some(counts) = self.counts[*file as usize] {
                rest.files.insert(path.clone(), self.name(counts).clone());
            }
            if let Some(copies) = copies.remove(file) {
                rest.copies.insert(path.clone(), copies);
            }
        }
        let is_written = self.is_written();
        let mut has = vec![(false, false); numbers.notes.len()];
        for note in &self.trail.config.notes {
            has[*note as usize].0 = true;
        }
        for file in &self.order {
            for note in &self.file(*file).notes {
                let (is_there, is_ours) = &mut has[*note as usize];
                (*is_there, *is_ours) = (true, *is_ours || is_written[*file as usize]);
            }
        }
        for (note, number) in &numbers.notes {
            let (is_there, is_ours) = has[*number as usize];
            match note {
                Note::Package(name, is_declared) if is_there => {
                    *rest.packages.entry(name.clone()).or_default() |= *is_declared;
                }
                Note::Link(by, file) if is_there => rest.links.push((by.clone(), file.clone())),
                Note::Home(folder) if is_ours => rest.homes.push(folder.clone()),
                _ => {}
            }
        }
        rest
    }

    /// The file with the first import of the one with this key.
    pub fn importer(&self, key: &str) -> Option<&'t str> {
        let file = *self.trail.numbers.files.get(&Path::new(key))?;
        let importer = self.importers[file as usize]?;
        Some(self.name(importer))
    }
}

/// What the compiler sees in a file, as far as that leads to others.
#[derive(Default)]
struct Seen {
    leads: Vec<(By, Found)>,
    notes: Vec<Note>,
    for_everyone: bool,
    passes_on: bool,
    length: usize,
    /// When nobody had it yet.
    part: Option<Arc<Part>>,
}

impl Seen {
    /// `by`: the path when it goes over a link.
    fn note_link(&mut self, by: &str, file: &str) {
        if !by.is_empty() {
            self.notes.push(Note::Link(by.to_owned(), file.to_owned()));
        }
    }
}

/// Says where the imports of a project lead.
struct Guide<'q> {
    sources: &'q Sources,
    asked: &'q HashSet<String>,
    line: ParsedCommandLine,
    options: P<CompilerOptions>,
    resolver: DefaultResolver<'q>,
    /// The endings of the files that the compiler reads, and the same with data.
    endings: Vec<Vec<String>>,
    all_endings: Vec<String>,
    /// A file without a text, and one that only declares something. What an import brings can depend on this.
    blank: [P<SourceFile>; 2],
}

impl<'q> Guide<'q> {
    /// Nothing for a config with which the compiler finds files in another way.
    fn new(sources: &'q Sources, config: &str, asked: &'q HashSet<String>) -> Option<Self> {
        let (line, _) = sources.line(config, true)?;
        let options = line.compiler_options()?;
        let depth = options.max_node_module_js_depth;
        let is_special = options.no_resolve.is_true()
            || options.rewrite_relative_import_extensions.is_true()
            || depth.is_some_and(|depth| depth > 0)
            || !line.resolved_project_reference_paths().is_empty()
            || !line.content_mapper_extensions().is_empty();
        if is_special {
            return None;
        }
        let resolver = new_resolver(ResolverOptions::new(sources, options)).with_shared_paths();
        let endings = get_supported_extensions(Some(&options), &[]);
        let all =
            get_supported_extensions_with_json_if_resolve_json_module(Some(&options), &endings);
        let blank = ["/blank.ts", "/blank.d.ts"].map(|name| {
            let options = SourceFileParseOptions {
                file_name: name.to_owned(),
                path: Path::new(name),
                ..SourceFileParseOptions::default()
            };
            parse_source_file_owned(options, String::new(), ScriptKind::TS)
        });
        Some(Self {
            sources,
            asked,
            line,
            options,
            resolver,
            endings,
            all_endings: all.concat(),
            blank,
        })
    }

    /// The files that the config names, and those that the option `types` brings.
    fn begin(&self) -> Seen {
        let current = self.sources.get_current_directory();
        let names = self.line.file_names().iter();
        let names = names.map(|name| tspath::get_normalized_absolute_path(name, current));
        let named = names.filter_map(|name| Some((By::Path, self.by_path(&name)?)));
        let mut seen = Seen {
            leads: named.collect(),
            ..Seen::default()
        };
        let config = &self.options.config_file_path;
        let home = match config.is_empty() {
            true => current.to_owned(),
            false => tspath::get_directory_path(config),
        };
        let from = tspath::combine_paths(&home, &[INFERRED_TYPES_CONTAINING_FILE]);
        let names = get_automatic_type_directive_names(&self.options, current, self.sources.fs());
        let types = names.iter();
        let types = types.map(|name| Wish::new(By::Types, name.as_str(), ModuleKind::NONE));
        self.fulfil(&from, types, &mut seen);
        seen
    }

    fn path(&self, name: &str) -> Path {
        let is_exact = self.sources.fs().use_case_sensitive_file_names();
        tspath::to_path(name, self.sources.get_current_directory(), is_exact)
    }

    fn found(&self, name: &str, package: &PackageId, is_packed: bool) -> Found {
        let name = tspath::normalize_path(name);
        Found {
            path: self.path(&name),
            name,
            is_packed,
            package: (!package.name.is_empty()).then(|| {
                let PackageId {
                    name,
                    sub_module_name,
                    version,
                    peer_dependencies,
                } = package;
                format!("{name}\n{sub_module_name}\n{version}\n{peer_dependencies}")
            }),
        }
    }

    /// The file that a path means which somebody has written in a config, or in `/// <reference path="./cart.ts" />`.
    fn by_path(&self, path: &str) -> Option<Found> {
        if tspath::is_network_path(path) {
            return None;
        }
        let fs = self.sources.fs();
        let name = if tspath::has_extension(path) {
            let key = tspath::get_canonical_file_name(path, fs.use_case_sensitive_file_names());
            let mut endings = self.all_endings.iter();
            let is_read = endings.any(|ending| tspath::file_extension_is_one_of(&key, &[ending]));
            (is_read && fs.file_exists(path)).then(|| path.to_owned())
        } else {
            let endings = self.endings.first()?.iter();
            let mut names = endings.map(|ending| format!("{path}{ending}"));
            names.find(|name| fs.file_exists(name))
        };
        Some(self.found(&name?, &PackageId::default(), false))
    }

    /// Looks into a file that is there. `known`: what its text says when somebody has read it on the disk.
    fn look(&self, name: &str, known: Option<&Arc<Part>>) -> Option<Seen> {
        let options = &*self.options;
        let data = data(&self.resolver, options, name);
        let is_json = name.ends_with(tspath::EXTENSION_JSON);
        let is_script = matches!(
            ensure_script_kind_from_file_name(name),
            ScriptKind::JS | ScriptKind::JSX
        );
        let is_never_written = tspath::is_declaration_file_name(name)
            || is_json && options.out_dir.is_empty()
            || is_script && options.no_emit_for_js_files.is_true();
        let home = (!is_never_written).then(|| data.package_json_directory.clone());
        let home = home.filter(|home| !home.is_empty()).map(Note::Home);
        let notes = home.into_iter().collect();
        if is_json {
            return Some(Seen {
                notes,
                ..Seen::default()
            });
        }
        let is_told = self.sources.is_told(name);
        let mut text = None;
        let known = known.filter(|part| part.exact.is_some() && !is_told);
        let part = match known {
            Some(known) => known.clone(),
            None => {
                let text = text.insert(self.sources.fs().read_file(name)?);
                Arc::new(Part::exact(name, text))
            }
        };
        let exact = part.exact.as_ref().expect("no other one is taken");
        let mut seen = Seen {
            notes,
            for_everyone: part.for_everyone,
            passes_on: exact.passes_on,
            length: exact.length,
            ..Seen::default()
        };
        let stays = part.for_everyone || is_told || self.asked.contains(name);
        if let Some(count) = exact.sure.filter(|_| !stays) {
            let mode = self.mode(name, &data);
            let made = self.made(name, true, None, mode).into_iter();
            let leads = part.leads[..count].iter();
            let leads = leads.map(|path| Wish::new(By::Import, path, mode));
            self.fulfil(name, made.chain(leads), &mut seen);
        } else {
            let parsed = self.parse(name, &data, text, stays)?;
            seen.for_everyone |= speaks_for_everyone(parsed.file);
            self.fulfil(name, self.wishes(name, &data, &parsed), &mut seen);
        }
        seen.part = (known.is_none() && !is_told).then_some(part);
        Some(seen)
    }

    /// Finds out where all of these lead.
    fn fulfil<'t>(&self, file: &str, wishes: impl IntoIterator<Item = Wish<'t>>, seen: &mut Seen) {
        let blank = self.blank[usize::from(tspath::is_declaration_file_name(file))];
        for Wish { by, name, mode } in wishes {
            let found = match by {
                By::Path => {
                    let path = tspath::resolve_file(&tspath::get_directory_path(file), &name);
                    // A file can name itself.
                    self.by_path(&path)
                        .filter(|found| found.path != self.path(file))
                }
                By::Types => {
                    let resolver = &self.resolver;
                    let led = resolver.resolve_type_reference_directive(&name, file, mode, None);
                    Some(led.0).filter(|led| led.is_resolved()).map(|led| {
                        let (to, is_packed) =
                            (led.resolved_file_name, led.is_external_library_import);
                        seen.note_link(led.original_path, to);
                        self.found(to, &led.package_id, is_packed)
                    })
                }
                By::Import | By::Made | By::Noted => {
                    let led = self.resolver.resolve_module_name(&name, file, mode, None);
                    let led = led.ok().map(|(led, _)| led);
                    led.filter(|led| led.is_resolved()).and_then(|led| {
                        let (to, is_packed) =
                            (led.resolved_file_name, led.is_external_library_import);
                        seen.note_link(led.original_path, to);
                        if !led.package_id.name.is_empty() {
                            let is_declared = led.extension() == tspath::EXTENSION_DTS;
                            let name = led.package_id.name.to_owned();
                            seen.notes.push(Note::Package(name, is_declared));
                        }
                        let brings = brings(&self.options, &led, blank, false);
                        (by != By::Noted && brings == Brings::File)
                            .then(|| self.found(to, &led.package_id, is_packed))
                    })
                }
            };
            seen.leads.extend(found.map(|found| (by, found)));
        }
    }

    /// How the compiler looks for what a statement of this file imports.
    fn mode(&self, name: &str, data: &SourceFileMetaData) -> ResolutionMode {
        let options = &*self.options;
        let format = tsrs_ast::get_emit_module_format_of_file_worker(name, options, data);
        match counts(options) {
            true => syntax_of_statement(format),
            false => ModuleKind::NONE,
        }
    }

    /// What the compiler imports into a file by itself: its helpers, and what tags need.
    fn made(
        &self,
        name: &str,
        is_module: bool,
        file: Option<P<SourceFile>>,
        mode: ResolutionMode,
    ) -> Vec<Wish<'static>> {
        let options = &*self.options;
        let kind = ensure_script_kind_from_file_name(name);
        let is_js = matches!(kind, ScriptKind::JS | ScriptKind::JSX);
        let mut made = Vec::new();
        let has_helpers = is_js
            || !tspath::is_declaration_file_name(name)
                && (options.get_isolated_modules() || is_module);
        if options.import_helpers.is_true() && has_helpers {
            made.push(Wish::new(By::Made, "tslib", mode));
        }
        if is_js || kind == ScriptKind::TSX {
            let base = tsrs_ast::get_jsx_implicit_import_base(options, file);
            let path = tsrs_ast::get_jsx_runtime_import(&base, options);
            made.extend((!path.is_empty()).then(|| Wish::new(By::Made, path, mode)));
        }
        made
    }

    /// The syntax tree of a file. When it `stays`, the compiler gets the same one afterwards.
    fn parse(
        &self,
        name: &str,
        data: &SourceFileMetaData,
        text: Option<String>,
        stays: bool,
    ) -> Option<Arc<Parsed>> {
        let how = SourceFileParseOptions {
            file_name: name.to_owned(),
            path: self.path(name),
            external_module_indicator_options: tsrs_ast::get_external_module_indicator_options(
                name,
                &self.options,
                data,
            ),
        };
        if stays {
            return self.sources.file(how);
        }
        if let Some(known) = self.sources.known(&how) {
            return Some(known);
        }
        let text = text.or_else(|| self.sources.fs().read_file(name))?;
        let (length, kind) = (text.len(), ensure_script_kind_from_file_name(name));
        let parse = || Some(parse_source_file_owned(how, text, kind));
        Parsed::new(length, false, parse).map(Arc::new)
    }

    /// What a file asks for by its syntax tree, in the order in which the compiler goes there.
    fn wishes(&self, name: &str, data: &SourceFileMetaData, parsed: &Parsed) -> Vec<Wish<'static>> {
        let file = parsed.file;
        let tree = file.get();
        let options = &*self.options;
        let named = parsed.paths.iter();
        let named = named.map(|one| Wish::new(By::Path, one.file_name.as_str(), ModuleKind::NONE));
        let types = tree.type_reference_directives().iter().map(|one| {
            let mode = match one.resolution_mode {
                ModuleKind::NONE => usual_mode(name, data, options),
                mode => mode,
            };
            Wish::new(By::Types, one.file_name.as_str(), mode)
        });
        let is_module = tsrs_ast::is_external_module(file);
        let made = self.made(name, is_module, Some(file), self.mode(name, data));
        let imports = tree.imports().iter().map(|path| (By::Import, *path));
        let adds_to = tree.module_augmentations().iter();
        let adds_to = adds_to.filter(|path| path.kind() == Kind::StringLiteral);
        let imports = imports.chain(adds_to.map(|path| (By::Noted, *path)));
        let imports = imports.filter(|(_, path)| {
            let is_source = path.parent().is_some_and(tsrs_ast::is_source_phase_import);
            !path.text().is_empty()
                && !is_source
                && !tree.ambient_module_names().contains(&path.text())
        });
        let imports = imports
            .map(|(by, path)| Wish::new(by, path.text(), mode_at(name, data, path, options)));
        named.chain(types).chain(made).chain(imports).collect()
    }
}

/// Does this file declare something that others see without importing it?
fn speaks_for_everyone(file: P<SourceFile>) -> bool {
    let mut statements = file.statements().nodes().iter();
    !tsrs_ast::is_external_or_common_js_module(file)
        || !file.module_augmentations().is_empty()
        // `export as namespace Shop`
        || file.is_declaration_file()
            && statements.any(|one| one.kind() == Kind::NamespaceExportDeclaration)
}

#[cfg(test)]
mod tests;
