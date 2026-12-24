//! What names mean from one file to another, as one project sees it: imports, exports and extensions.

use std::cell::OnceCell;

use memchr::memmem;
use oma_code_core::{Language, Why};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::doubt::Doubt;
use crate::packages::{Outside, Packages};
use crate::paths;
use crate::syntax::arena::Arena;
use crate::syntax::ast::{DirectiveKind, Kind, N, Ns};
use crate::syntax::parser;
use crate::world::{F, L, Library, World, directive, found};

const EXPORTS: &[DirectiveKind] = &[DirectiveKind::Export];
const IMPORTS: &[DirectiveKind] = &[DirectiveKind::Import];
const PARTS: &[DirectiveKind] = &[DirectiveKind::Part];
const PART_OF: &[DirectiveKind] = &[DirectiveKind::PartOf];

/// Which declarations are looked for.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Whose {
    /// Those of the project. No package is read for them, because a package cannot export what is ours; only one that
    /// needs a package of the project can. Of one that is not there [`Outside`] says it.
    Ours,
    Anybody,
}

/// The declarations that a name means. None: nobody has it. A doubt: nobody who was found has it, and something is
/// missing that may.
pub type Found<'a> = Result<Ns<'a>, Doubt<'a>>;

/// All that a library gives on: what is declared in it and in every library that it exports, also through others. Which
/// names an export shows or hides is not looked at here.
struct Reach<'a> {
    /// Sorted.
    names: &'a [&'a str],
    /// The files with extensions, and those with parts that were not understood.
    extensions: &'a [F<'a>],
    broken: &'a [F<'a>],
    /// An export or a part that leads nowhere.
    missing: Option<N<'a>>,
}

/// The files of the question as one project sees them.
pub struct Project<'w, 'a> {
    pub world: &'w World<'a>,
    pub packages: Packages<'a>,
    /// The file that is asked about.
    pub asked: Option<F<'a>>,
    /// What can need its package from outside.
    outside: OnceCell<Outside>,
    /// The condition that holds, for directives that lead to several files. Nothing: every one leads to its first.
    case: Option<&'a str>,
    /// Where directives lead, by their number.
    targets: FxHashMap<u32, Option<F<'a>>>,
    /// The files that list a part, for parts that know only the name of their library.
    wholes: Option<FxHashMap<u32, F<'a>>>,
    reaches: FxHashMap<u32, &'a Reach<'a>>,
    exports: FxHashMap<(u32, &'a str, Whose), Found<'a>>,
    extensions: FxHashMap<(u32, &'a str), Ns<'a>>,
}

impl<'w, 'a> Project<'w, 'a> {
    pub fn new(world: &'w World<'a>, packages: Packages<'a>) -> Self {
        Project {
            world,
            packages,
            asked: None,
            outside: OnceCell::new(),
            case: None,
            targets: FxHashMap::default(),
            wholes: None,
            reaches: FxHashMap::default(),
            exports: FxHashMap::default(),
            extensions: FxHashMap::default(),
        }
    }

    /// The same project, when this condition holds.
    pub fn under(&mut self, case: &'a str) -> Self {
        Project {
            asked: self.asked,
            outside: std::mem::take(&mut self.outside),
            case: Some(case),
            ..Project::new(self.world, std::mem::take(&mut self.packages))
        }
    }

    // ---- addresses

    /// The file that an address in this file means, if there is one.
    pub fn find(&mut self, uri: &str, from: F<'a>) -> Option<F<'a>> {
        let world = self.world;
        let path = if let Some(path) = uri.strip_prefix("package:") {
            let (package, path) = path.split_once('/')?;
            paths::join(self.packages.folder(world, package)?, &paths::decoded(path))
        } else if let Some(name) = uri.strip_prefix("dart:") {
            return self.packages.sdk_library(world, name);
        } else if let Some(path) = paths::from_uri(uri) {
            path
        } else if uri.is_empty() || paths::has_scheme(uri) {
            return None;
        } else {
            paths::join(paths::folder(from.path), &paths::decoded(uri))
        };
        let file = world.file(&path);
        world.source(file).map(|_| file)
    }

    /// The file that an import, an export or a part leads to. Of several that conditions choose from, it is the first,
    /// as for the analyzer, unless this project looks at one of the conditions.
    pub fn target(&mut self, node: N<'a>) -> Option<F<'a>> {
        if let Some(&known) = self.targets.get(&node.id) {
            return known;
        }
        let one = directive(node)?;
        let uri = self.case.and_then(|case| under(one.others, case));
        let target = self.find(uri.unwrap_or(one.uri), self.world.file_of(node));
        self.targets.insert(node.id, target);
        target
    }

    /// All files that one names, under whatever condition.
    pub fn leads_to(&mut self, file: F<'a>) -> Vec<F<'a>> {
        let kinds = [
            DirectiveKind::Import,
            DirectiveKind::Export,
            DirectiveKind::Part,
            DirectiveKind::PartOf,
        ];
        let directives = self.world.directives(file, &kinds).filter_map(directive);
        let uris = directives.flat_map(|one| {
            let others = one.others.iter().map(|&(_, uri)| uri);
            std::iter::once(one.uri).chain(others)
        });
        let uris: Vec<&str> = uris.collect();
        let files = uris.into_iter().filter_map(|uri| self.find(uri, file));
        files.collect()
    }

    /// Notes the conditions of a directive when the name comes from behind it, or can come from there. It can mean
    /// something else in each of these cases.
    fn note(&mut self, node: N<'a>, name: &'a str, whose: Whose, comes: bool) {
        let others = directive(node).map_or(&[][..], |one| one.others);
        let from = self.world.file_of(node);
        for &(case, uri) in others {
            // What a package has only in some cases is a mistake of others.
            let can_come = comes
                || from.own.is_some() && {
                    let other = self.find(uri, from);
                    other.is_some_and(|file| self.exported(file, name, whose) != Ok(&[]))
                };
            if can_come {
                self.world.note(case, from);
            }
        }
    }

    // ---- libraries

    /// The library that a file belongs to. A file that says it is a part, and that nobody lists as one, sees the library
    /// that it names all the same.
    pub fn library(&mut self, file: F<'a>) -> L<'a> {
        if let Some(known) = file.library.get() {
            return known;
        }
        let mut way = vec![file];
        while let Some(whole) = self.whole_of(way[way.len() - 1])
            && !way.contains(&whole)
        {
            way.push(whole);
        }
        let main = way[way.len() - 1];
        let library = match main.library.get() {
            Some(known) => known,
            None => self.library_from(main),
        };
        if library.files.contains(&file) {
            return library;
        }
        let mut files = library.files.to_vec();
        for (part, whole) in way.iter().zip(&way[1..]) {
            if !library.files.contains(part) {
                part.whole.set(Some(whole));
                files.push(part);
            }
        }
        let files = self.world.arena.list(&files);
        let own = Library { files, ..*library };
        file.library.get_or_init(|| self.world.arena.alloc(own))
    }

    /// The library of a part that says only its name, in the old form `part of name;`
    pub fn library_by_name(&mut self, part: F<'a>) -> Option<F<'a>> {
        let says = self.world.directives(part, PART_OF).next()?;
        let is_name = directive(says)?.uri.is_empty();
        let library = is_name.then(|| self.library(part).main)?;
        (library != part).then_some(library)
    }

    fn library_from(&mut self, main: F<'a>) -> L<'a> {
        let world = self.world;
        let mut files = vec![main];
        let mut missing = None;
        let mut next = 0;
        while let Some(&whole) = files.get(next) {
            next += 1;
            for part in world.directives(whole, PARTS) {
                match self.target(part) {
                    None => missing = missing.or(self.is_missed(part).then_some(part)),
                    Some(file) if !files.contains(&file) => {
                        file.whole.set(Some(whole));
                        files.push(file);
                    }
                    Some(_) => {}
                }
            }
        }
        let files = world.arena.list(&files);
        let lonely = world.directives(main, PART_OF).next();
        let library = world.arena.alloc(Library {
            main,
            files,
            missing,
            lonely,
        });
        for file in files {
            file.library.get_or_init(|| library);
        }
        library
    }

    /// The file that this one says it is a part of.
    fn whole_of(&mut self, file: F<'a>) -> Option<F<'a>> {
        if let Some(whole) = file.whole.get() {
            return Some(whole);
        }
        let says = self.world.directives(file, PART_OF).next()?;
        if directive(says)?.uri.is_empty() {
            self.lists(file)
        } else {
            self.target(says)
        }
    }

    /// The file of the project that lists this one as a part, for the old form `part of name;`
    fn lists(&mut self, part: F<'a>) -> Option<F<'a>> {
        if self.wholes.is_none() {
            let world = self.world;
            let all = world.context.scan(Language::Dart, |_, text| {
                memmem::find(text.as_str().as_bytes(), b"part ")?;
                let arena = Arena::default();
                let header = parser::header(&arena, 0, text.as_str());
                let directives = header.directives.iter().filter_map(|node| directive(node));
                let parts = directives.filter(|one| one.kind == DirectiveKind::Part);
                Some(parts.map(|one| one.uri.to_owned()).collect::<Vec<String>>())
            });
            let mut wholes = FxHashMap::default();
            for (path, parts) in found(all) {
                let whole = world.own_file(&path);
                for uri in parts {
                    if let Some(part) = self.find(&uri, whole) {
                        wholes.entry(part.id).or_insert(whole);
                    }
                }
            }
            self.wholes = Some(wholes);
        }
        self.wholes.as_ref()?.get(&part.id).copied()
    }

    /// The imports that a file can use: its own, and as a part also those of the files that it belongs to.
    pub fn imports(&mut self, file: F<'a>) -> Ns<'a> {
        if let Some(known) = file.imports.get() {
            return known;
        }
        let most = self.library(file).files.len();
        let around = std::iter::successors(Some(file), |file| file.whole.get()).take(most);
        let imports = around.flat_map(|file| self.world.directives(file, IMPORTS));
        let imports: Vec<N> = imports.collect();
        file.imports.get_or_init(|| self.world.arena.list(&imports))
    }

    /// What a library declares under this name: one declaration, or a getter and a setter.
    pub fn declared(&self, library: L<'a>, name: &str) -> Ns<'a> {
        let found = library
            .files
            .iter()
            .flat_map(|file| self.world.declared(file, name));
        self.world.arena.list(&found.collect::<Vec<_>>())
    }

    // ---- exports

    /// What a library gives to those who import it, under this name.
    pub fn exported(&mut self, entry: F<'a>, name: &'a str, whose: Whose) -> Found<'a> {
        if name.starts_with('_') {
            return Ok(&[]);
        }
        let key = (entry.id, name, whose);
        if let Some(known) = self.exports.get(&key) {
            return *known;
        }
        // Whoever comes back here on the way finds nothing new.
        self.exports.insert(key, Ok(&[]));
        let found = match whose {
            Whose::Ours => self.search_from(entry, name, whose),
            Whose::Anybody => {
                let reach = self.reach(entry);
                let is_there = reach.names.binary_search(&name).is_ok();
                match is_there.then(|| self.search_from(entry, name, whose)) {
                    Some(found) if found != Ok(&[]) => found,
                    _ => or_doubt(&[], self.doubt_in(reach, name)),
                }
            }
        };
        self.exports.insert(key, found);
        found
    }

    fn search_from(&mut self, entry: F<'a>, name: &'a str, whose: Whose) -> Found<'a> {
        let mut doubt = None;
        let found = self.search(entry, name, whose, &mut FxHashSet::default(), &mut doubt);
        or_doubt(found, doubt)
    }

    fn search(
        &mut self,
        entry: F<'a>,
        name: &'a str,
        whose: Whose,
        seen: &mut FxHashSet<u32>,
        doubt: &mut Option<Doubt<'a>>,
    ) -> Ns<'a> {
        let world = self.world;
        if whose == Whose::Ours && entry.own.is_none() {
            if !self.packages.leads_back(world, entry) {
                return &[];
            }
            let found = self
                .exported(entry, name, Whose::Anybody)
                .unwrap_or_default();
            let ours = found.iter().all(|node| world.file_of(node).own.is_some());
            return if ours { found } else { &[] };
        }
        // Nobody can import a part, or export it.
        let is_part = world.directives(entry, PART_OF).next().is_some();
        let library = self.library(entry);
        if is_part || !seen.insert(library.main.id) {
            return &[];
        }
        let found = self.declared(library, name);
        if !found.is_empty() {
            return found;
        }
        for file in library.files {
            for export in world.directives(file, EXPORTS) {
                if !shows(export, name) {
                    continue;
                }
                let found = match self.target(export) {
                    Some(target) => self.search(target, name, whose, seen, doubt),
                    None => {
                        *doubt = doubt.or_else(|| self.dead_end(export, whose));
                        &[]
                    }
                };
                self.note(export, name, whose, !found.is_empty());
                if !found.is_empty() {
                    return found;
                }
            }
        }
        &[]
    }

    fn reach(&mut self, entry: F<'a>) -> &'a Reach<'a> {
        if let Some(known) = self.reaches.get(&entry.id) {
            return known;
        }
        let world = self.world;
        let mut files = vec![entry];
        let mut known = FxHashSet::from_iter([entry.id]);
        let mut missing = None;
        let mut done = 0;
        while done < files.len() {
            // All that the last ones led to, several at once.
            world.load(&files[done..]);
            let first = std::mem::replace(&mut done, files.len());
            for at in first..done {
                for node in
                    world.directives(files[at], &[DirectiveKind::Export, DirectiveKind::Part])
                {
                    match self.target(node) {
                        None => missing = missing.or(self.is_missed(node).then_some(node)),
                        Some(target) if known.insert(target.id) => files.push(target),
                        Some(_) => {}
                    }
                }
            }
        }
        let names = files.iter().flat_map(|file| world.names(file));
        let mut names: Vec<&str> = names.filter(|name| !name.starts_with('_')).collect();
        names.sort_unstable();
        names.dedup();
        let those = |has: fn(&World<'a>, F<'a>) -> bool| {
            let those = files.iter().copied().filter(|file| has(world, file));
            world.arena.list(&those.collect::<Vec<_>>())
        };
        let reach = world.arena.alloc(Reach {
            names: world.arena.list(&names),
            extensions: those(World::has_extensions),
            broken: those(World::is_broken),
            missing,
        });
        self.reaches.insert(entry.id, reach);
        reach
    }

    fn doubt_in(&self, reach: &Reach<'a>, name: &'a str) -> Option<Doubt<'a>> {
        let broken = || {
            reach
                .broken
                .iter()
                .any(|file| self.world.may_declare(file, name))
        };
        let missing = reach.missing.map(leads_nowhere);
        missing.or_else(|| broken().then(|| not_understood(name)))
    }

    /// What an import or an export gives under this name, whatever it shows or hides.
    pub fn given(&mut self, node: N<'a>, name: &'a str, whose: Whose) -> Found<'a> {
        let found = match self.target(node) {
            Some(target) => self.exported(target, name, whose),
            None => or_doubt(&[], self.dead_end(node, whose)),
        };
        self.note(node, name, whose, found.is_ok_and(|all| !all.is_empty()));
        found
    }

    /// Why nobody knows what stands behind an import or an export that leads nowhere. Without the packages of others the
    /// answer about our own names is still certain, unless those can know them.
    fn dead_end(&self, node: N<'a>, whose: Whose) -> Option<Doubt<'a>> {
        let uri = directive(node)?.uri;
        let package = uri
            .strip_prefix("package:")
            .and_then(|path| path.split('/').next());
        let can_know_ours = match package {
            Some(name) => {
                self.outside().can_need_it(name) || self.world.own_packages().contains_key(name)
            }
            None => !uri.starts_with("dart:"),
        };
        let matters = (whose == Whose::Anybody || can_know_ours) && self.is_missed(node);
        matters.then(|| leads_nowhere(node))
    }

    fn outside(&self) -> &Outside {
        self.outside.get_or_init(|| {
            let outside = self.asked.map(|file| Outside::of(self.world, file));
            outside.unwrap_or_default()
        })
    }

    /// Does anything miss the file that a directive names in vain? Not in the SDK: it is whole, and names some that only
    /// those have who make it.
    fn is_missed(&self, node: N<'a>) -> bool {
        let file = self.world.file_of(node);
        self.packages.in_sdk(self.world, file).is_none()
    }

    /// The class with this name in a library of the SDK.
    pub fn of_sdk(&mut self, library: &str, name: &'static str) -> Option<N<'a>> {
        let library = self.packages.sdk_library(self.world, library)?;
        let found = self.exported(library, name, Whose::Anybody).ok()?;
        let mut classes = found.iter().copied();
        classes.find(|node| matches!(node.kind, Kind::Class(_)))
    }

    // ---- imports

    /// What a name means that no scope of its file declares: first its library says it, then the imports.
    pub fn top_level(&mut self, file: F<'a>, name: &'a str, whose: Whose) -> Found<'a> {
        let library = self.library(file);
        let own = self.declared(library, name);
        if !own.is_empty() {
            return Ok(own);
        }
        if let Some(import) = self.prefix(file, name) {
            return Ok(self.world.arena.list(&[import]));
        }
        let found = self.imported(file, None, name, whose)?;
        if found.is_empty() && whose == Whose::Anybody {
            if let Some(part) = library.missing {
                return Err(leads_nowhere(part));
            }
            if library
                .files
                .iter()
                .any(|file| self.world.may_declare(file, name))
            {
                return Err(not_understood(name));
            }
        }
        Ok(found)
    }

    /// What the imports of a file say about a name, behind this prefix or without one.
    pub fn imported(
        &mut self,
        file: F<'a>,
        prefix: Option<&str>,
        name: &'a str,
        whose: Whose,
    ) -> Found<'a> {
        if name.starts_with('_') {
            return Ok(&[]);
        }
        // The same name from two libraries is a mistake, so it does not matter who is asked first.
        if whose == Whose::Anybody && file.own.is_some() {
            let ours = self.imported(file, prefix, name, Whose::Ours);
            if ours.is_ok_and(|found| !found.is_empty()) {
                return ours;
            }
        }
        // A name from any other library wins over one from the SDK.
        let mut of_sdk: Ns = &[];
        let mut doubt = None;
        let imports = self.imports(file);
        for &import in imports {
            if prefix_of(import) != prefix || !shows(import, name) {
                continue;
            }
            match self.given(import, name, whose) {
                Err(reason) => doubt = doubt.or(Some(reason)),
                Ok([]) => {}
                Ok(found) if uri(import).starts_with("dart:") => of_sdk = found,
                found => return found,
            }
        }
        if of_sdk.is_empty() && prefix.is_none() && whose == Whose::Anybody && !names_core(imports)
        {
            match self.packages.sdk_library(self.world, "core") {
                Some(core) => of_sdk = self.exported(core, name, whose)?,
                None => doubt = doubt.or(Some(Doubt::missing("the Dart SDK is not found", name))),
            }
        }
        let doubt = doubt.or_else(|| self.doubt_of_imports(file, name));
        or_doubt(of_sdk, doubt)
    }

    /// Can there be imports that nobody knows?
    fn doubt_of_imports(&mut self, file: F<'a>, name: &'a str) -> Option<Doubt<'a>> {
        let library = self.library(file);
        let broken = || {
            library
                .files
                .iter()
                .any(|file| self.world.header(file).broken)
        };
        let unread = || {
            Doubt::new(
                Why::Syntax,
                "an import of {} may stand in a line that was not understood",
                name,
            )
        };
        library
            .lonely
            .map(leads_nowhere)
            .or_else(|| broken().then(unread))
    }

    /// The import that has this prefix. There can be several; the first one stands for all.
    pub fn prefix(&mut self, file: F<'a>, name: &str) -> Option<N<'a>> {
        self.imports(file)
            .iter()
            .copied()
            .find(|&import| prefix_of(import) == Some(name))
    }

    // ---- extensions

    /// The extensions that a file can use, with or without a prefix, and that have a member with this name.
    pub fn extensions(&mut self, file: F<'a>, member: &'a str) -> Ns<'a> {
        let key = (file.id, member);
        if let Some(known) = self.extensions.get(&key) {
            return known;
        }
        let world = self.world;
        let library = self.library(file);
        let own = library
            .files
            .iter()
            .flat_map(|file| world.extensions_with(file, member));
        let mut found: Vec<N> = own.collect();
        let imports = self.imports(file);
        let imported = imports.iter().map(|&node| (self.target(node), Some(node)));
        let mut libraries: Vec<(Option<F>, Option<N>)> = imported.collect();
        if !names_core(imports) {
            libraries.push((self.packages.sdk_library(world, "core"), None));
        }
        for (target, import) in libraries {
            let Some(target) = target else { continue };
            for other in self.reach(target).extensions {
                for extension in world.extensions_with(other, member) {
                    // One without a name cannot be exported.
                    let name = extension.name();
                    let known = name.is_empty() || found.contains(&extension);
                    if known || import.is_some_and(|import| !shows(import, name)) {
                        continue;
                    }
                    let exported = self.exported(target, name, Whose::Anybody);
                    if exported.is_ok_and(|all| all.contains(&extension)) {
                        found.push(extension);
                        if let Some(import) = import {
                            self.note(import, name, Whose::Anybody, true);
                        }
                    }
                }
            }
        }
        let found = world.arena.list(&found);
        self.extensions.insert(key, found);
        found
    }

    /// Can the name in this file mean something that another library of the project declares? Its imports say so. No
    /// package is read for that.
    pub fn sees(&mut self, file: F<'a>, name: &'a str, home: L<'a>) -> bool {
        if self.library(file) == home {
            return true;
        }
        if name.starts_with('_') {
            return false;
        }
        let mut imports = self.imports(file).iter();
        imports.any(|node| shows(node, name) && self.given(node, name, Whose::Ours) != Ok(&[]))
            || self.doubt_of_imports(file, name).is_some()
    }

    /// Do `show` and `hide` of this file have the name?
    pub fn combines(&mut self, file: F<'a>, name: &str) -> bool {
        let mut exports = self.world.directives(file, EXPORTS);
        let mut imports = self.imports(file).iter();
        imports.any(|node| names_it(node, name)) || exports.any(|node| names_it(node, name))
    }
}

/// The address that a condition puts in the place of the usual one. Whoever does not name the condition itself can name
/// another one that holds on the same computers.
fn under<'a>(others: &[(&'a str, &'a str)], case: &str) -> Option<&'a str> {
    let same = others.iter().find(|(condition, _)| *condition == case);
    let like = || {
        let kind = platform(case)?;
        let mut others = others.iter();
        others.find(|(condition, _)| platform(condition) == Some(kind))
    };
    same.or_else(like).map(|&(_, uri)| uri)
}

/// The libraries of the SDK that only browsers have, and those that they do not have. Conditions ask for them.
fn platform(condition: &str) -> Option<bool> {
    let library = condition.strip_prefix("dart.library.")?;
    match library {
        "io" | "ffi" | "isolate" | "mirrors" | "cli" => Some(false),
        "html" | "js" | "js_util" | "js_interop" | "js_interop_unsafe" | "indexed_db" | "svg"
        | "web_audio" | "web_gl" | "ui_web" => Some(true),
        _ => None,
    }
}

fn leads_nowhere(node: N<'_>) -> Doubt<'_> {
    Doubt::missing("{} is not found", uri(node))
}

fn not_understood(name: &str) -> Doubt<'_> {
    Doubt::new(
        Why::Syntax,
        "{} stands in a declaration that was not understood",
        name,
    )
}

/// The doubt counts only when nothing was found.
fn or_doubt<'a>(found: Ns<'a>, doubt: Option<Doubt<'a>>) -> Found<'a> {
    match doubt {
        Some(doubt) if found.is_empty() => Err(doubt),
        _ => Ok(found),
    }
}

/// What a directive says about its file: the address, or the name of a library.
fn uri<'a>(node: N<'a>) -> &'a str {
    let Some(directive) = directive(node) else {
        return "";
    };
    match directive.words {
        [name, ..] if directive.uri.is_empty() => name.word(),
        _ => directive.uri,
    }
}

fn prefix_of<'a>(import: N<'a>) -> Option<&'a str> {
    Some(directive(import)?.prefix?.word())
}

/// Every file sees `dart:core` that does not import it itself.
fn names_core(imports: Ns) -> bool {
    imports.iter().any(|import| uri(import) == "dart:core")
}

/// Do `show` and `hide` let this name through?
fn shows(node: N, name: &str) -> bool {
    let combinators = directive(node).map_or(&[][..], |directive| directive.combinators);
    combinators.iter().all(|combinator| match combinator.kind {
        Kind::Combinator { hides, names } => names.iter().any(|one| one.word() == name) != hides,
        _ => true,
    })
}

/// Does `show` or `hide` have this name?
fn names_it(node: N, name: &str) -> bool {
    let combinators = directive(node).map_or(&[][..], |directive| directive.combinators);
    combinators.iter().any(|combinator| match combinator.kind {
        Kind::Combinator { names, .. } => names.iter().any(|one| one.word() == name),
        _ => false,
    })
}
