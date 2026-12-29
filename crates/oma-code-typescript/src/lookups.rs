//! Where imports lead, found out once for all who ask.
//!
//! Before the compiler loads a project for the errors in its files, somebody goes through them, see [`crate::trail`], and
//! afterwards its checker asks for more. All of them have to know where each import leads. Many files also ask for the same: those of
//! a folder for the file beside them, and those of a package for another one. So there is one resolver for all of them, and
//! everybody asks it in the same way. It remembers what it has found.

use std::borrow::Cow;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rustc_hash::FxHashMap as HashMap;
use tsrs_compiler::CompilerHost;
use tsrs_core::arena::Region;
use tsrs_core::{CompilerOptions, P, ResolutionMode, tspath};
use tsrs_module::packagejson::InfoCacheEntry;
use tsrs_module::{
    DefaultResolver, DiagAndArgs, ResolutionData, ResolutionHost, ResolvedModule,
    ResolvedProjectReference, ResolvedTypeReferenceDirective, Resolver, ResolverOptions,
    new_resolver,
};
use tsrs_vfs::FS;

use crate::disk::{folder, join};

/// The resolver of the compiler for a project. Whoever has something from a shared one needs it, too: that is where it lies.
#[derive(Clone)]
pub struct Lookups(Arc<All>);

struct All {
    resolver: DefaultResolver<'static>,
    /// Nothing when one program has it for itself. What it finds lies in the memory of that.
    shared: Option<Shared>,
}

struct Shared {
    options: P<CompilerOptions>,
    host: P<Host>,
    /// See [`Shared::place`].
    places: Mutex<HashMap<String, Arc<str>>>,
    /// The `package.json` that counts in each folder.
    packages: Mutex<HashMap<String, Option<P<InfoCacheEntry>>>>,
    found: Mutex<Found>,
    /// Here lies what the resolver itself needs.
    _region: Region,
}

/// Memory for what the resolver finds. Several threads ask at the same time.
#[derive(Default)]
struct Found {
    all: Vec<Region>,
    /// Those of them in which nobody writes now.
    free: Vec<Region>,
}

struct Host(Arc<dyn CompilerHost>);

impl ResolutionHost for Host {
    fn fs(&self) -> &dyn FS {
        self.0.fs()
    }

    fn get_current_directory(&self) -> &str {
        self.0.get_current_directory()
    }
}

fn lock<T>(of_all: &Mutex<T>) -> MutexGuard<'_, T> {
    of_all.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    /// From where, and by which name, everybody asks for what the files of this folder import by that one.
    fn way<'n>(&self, from: &str, name: &'n str) -> (Arc<str>, Cow<'n, str>) {
        if !tspath::path_is_relative(name) {
            return (self.place(from), name.into());
        }
        let path = tspath::combine_paths(from, &[name]);
        // `..` can only be a folder, and `../cart` is first of all a file.
        let is_folder = path.ends_with("/.") || path.ends_with("/..");
        let path = tspath::normalize_path(&path);
        if is_folder {
            return (path.into(), ".".into());
        }
        let above = tspath::get_directory_path(&path);
        let name = path[above.len()..].trim_start_matches('/');
        (above.into(), format!("./{name}").into())
    }

    /// The nearest folder from here upwards that has packages, or a `package.json`, or that is itself a package. All files behind
    /// the same one find the same by a name.
    fn place(&self, from: &str) -> Arc<str> {
        if let Some(place) = lock(&self.places).get(from) {
            return place.clone();
        }
        let (above, fs) = (folder(from), self.host.fs());
        let is_place = above.is_none_or(|above| above.ends_with("/node_modules"))
            || fs.directory_exists(&join(from, "node_modules"))
            || fs.file_exists(&join(from, "package.json"));
        let above = above.filter(|_| !is_place);
        let place = above.map_or_else(|| from.into(), |above| self.place(above));
        lock(&self.places).insert(from.to_owned(), place.clone());
        place
    }

    /// Lets the resolver find something. That stays as long as this.
    fn keep<T>(&self, find: impl FnOnce() -> T) -> T {
        let free = lock(&self.found).free.pop();
        let region = free.unwrap_or_else(|| {
            let region = Region::new(16 << 10);
            lock(&self.found).all.push(region.clone());
            region
        });
        let scope = region.enter();
        let found = find();
        drop(scope);
        lock(&self.found).free.push(region);
        found
    }
}

type Led = Result<(P<ResolvedModule>, Vec<DiagAndArgs>), String>;

impl Lookups {
    /// For one program alone.
    pub fn alone(options: ResolverOptions<'static>) -> Self {
        Self(Arc::new(All {
            resolver: new_resolver(options).with_shared_paths(),
            shared: None,
        }))
    }

    /// For all who ask about projects with these options.
    pub fn shared(host: Arc<dyn CompilerHost>, options: CompilerOptions) -> Self {
        let region = Region::new(64 << 10);
        let scope = region.enter();
        let (host, options) = (P::new(Host(host)), P::new(options));
        let resolver = new_resolver(ResolverOptions::new(host.get(), options));
        let resolver = resolver.with_shared_paths();
        drop(scope);
        let shared = Shared {
            options,
            host,
            places: Mutex::default(),
            packages: Mutex::default(),
            found: Mutex::default(),
            _region: region,
        };
        Self(Arc::new(All {
            resolver,
            shared: Some(shared),
        }))
    }

    pub fn is_for(&self, options: &CompilerOptions) -> bool {
        let shared = self.0.shared.as_ref();
        shared.is_some_and(|shared| *shared.options == *options)
    }

    /// See [`Shared::way`].
    pub fn way<'n>(&self, from: &str, name: &'n str) -> (Arc<str>, Cow<'n, str>) {
        match &self.0.shared {
            Some(shared) => shared.way(from, name),
            None => (from.into(), name.into()),
        }
    }

    /// The `package.json` that counts in a folder.
    pub fn package_of(&self, folder: &str) -> Option<P<InfoCacheEntry>> {
        let All { resolver, shared } = &*self.0;
        let Some(shared) = shared else {
            return resolver.get_package_scope_for_path(folder);
        };
        let known = lock(&shared.packages).get(folder).copied();
        known.unwrap_or_else(|| {
            let package = shared.keep(|| resolver.get_package_scope_for_path(folder));
            lock(&shared.packages).insert(folder.to_owned(), package);
            package
        })
    }

    /// The folder of the package that a file calls so.
    pub fn folder_of(
        &self,
        package: &str,
        file: &str,
        mode: ResolutionMode,
    ) -> Option<P<ResolvedModule>> {
        let All { resolver, shared } = &*self.0;
        let find = || resolver.resolve_package_directory(package, file, mode, None);
        match shared {
            Some(shared) => shared.keep(find),
            None => find(),
        }
    }
}

impl Resolver for Lookups {
    fn resolve_module_name(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> Led {
        match &self.0.shared {
            Some(_) => {
                let folder = tspath::get_directory_path(file);
                self.resolve_module_name_from_directory(name, &folder, mode)
            }
            None => self.0.resolver.resolve_module_name(name, file, mode, by),
        }
    }

    fn resolve_module_name_from_directory(
        &self,
        name: &str,
        folder: &str,
        mode: ResolutionMode,
    ) -> Led {
        let All { resolver, shared } = &*self.0;
        let find = |name: &str, folder: &str| {
            Resolver::resolve_module_name_from_directory(resolver, name, folder, mode)
        };
        let Some(shared) = shared else {
            return find(name, folder);
        };
        let (folder, name) = shared.way(folder, name);
        shared.keep(|| find(&name, &folder))
    }

    fn resolve_type_reference_directive(
        &self,
        name: &str,
        file: &str,
        mode: ResolutionMode,
        by: Option<&dyn ResolvedProjectReference>,
    ) -> (P<ResolvedTypeReferenceDirective>, Vec<DiagAndArgs>) {
        let All { resolver, shared } = &*self.0;
        let find = || Resolver::resolve_type_reference_directive(resolver, name, file, mode, by);
        match shared {
            Some(shared) => shared.keep(find),
            None => find(),
        }
    }

    fn get_resolution_data(&self) -> P<ResolutionData> {
        self.0.resolver.get_resolution_data()
    }
}

#[cfg(test)]
mod tests;
