//! Every file that can use a symbol, and what the symbol is called there.
//!
//! A name on the top level of a module is used by files that import one of the modules it can be had from.
//! Renames, default exports and modules that pass others on are followed until nothing new appears. A member
//! is used by files that have the file with its declaration somewhere in their chain of imports: without
//! that, no type there can have the member. And what a file declares for everyone, all files of a project use
//! that has the file.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use oma_code_core::{Context, Language, Open, ProjectPath, Refusal, SourceText, Word, parallel};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::config::Configs;
use crate::filled::Filled;
use crate::graph::{Graph, Modules, Reached, Wanted, given_in, is_mixed};
use crate::kin::Kin;
use crate::mixed::other_names;
use crate::program::Handle;
use crate::statements::{ALL, DEFAULT, Loaded, Passed, Statements, defaults_in, goes_on};

mod registered;
mod supplied;

/// Who can use a declaration?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Only its own file, like a local variable, `#total`, or what a module does not export.
    File,
    /// Whoever has its name: by an import, or without one when the file declares it for everyone.
    Importers,
    /// Whoever imports it by another name, like `default`. Only its own file has this one.
    Renamed,
    /// It is a member: whoever has a value of its type.
    Holders,
    /// The same, but only few files get past `private`.
    Private,
}

/// The modules that have the symbol as their default export, and whether another one can hold one of them.
type Defaults<'d> = (&'d Modules, &'d dyn Fn(&ProjectPath) -> bool);

/// See [`Names::apart`].
type Apart = HashMap<ProjectPath, BTreeSet<ProjectPath>>;

/// See [`Names::gaps`].
type Gaps = BTreeMap<ProjectPath, Vec<Open>>;

/// The texts of a question and what their statements say.
pub struct Texts<'q> {
    context: &'q Context,
    statements: RefCell<HashMap<ProjectPath, Rc<Statements>>>,
    /// See [`given_in`].
    given: RefCell<HashMap<ProjectPath, Rc<[String]>>>,
}

impl<'q> Texts<'q> {
    pub fn new(context: &'q Context) -> Self {
        Self {
            context,
            statements: RefCell::default(),
            given: RefCell::default(),
        }
    }

    /// A file that is gone or cannot be read counts as empty here. Who listed the files has named it.
    pub fn text(&self, file: &ProjectPath) -> Arc<SourceText> {
        text(self.context, file)
    }

    /// Reads all these files at once, because somebody goes over them next.
    fn prepare(&self, files: &BTreeSet<ProjectPath>) {
        let (mut statements, mut given) = (self.statements.borrow_mut(), self.given.borrow_mut());
        let new: Vec<_> = files
            .iter()
            .filter(|file| !statements.contains_key(*file) || !given.contains_key(*file))
            .collect();
        let context = self.context;
        let read = parallel(&new, |_, file| {
            let text = text(context, file);
            let given: Vec<_> = given_in(text.as_str()).map(str::to_owned).collect();
            (Statements::read(text.as_str()), given)
        });
        for (file, (said, paths)) in new.into_iter().zip(read) {
            statements.insert(file.clone(), Rc::new(said));
            given.insert(file.clone(), paths.into());
        }
    }

    /// The import paths that a file gives to a function.
    fn given(&self, file: &ProjectPath) -> Rc<[String]> {
        if let Some(known) = self.given.borrow().get(file) {
            return known.clone();
        }
        let text = self.text(file);
        let given: Rc<[String]> = given_in(text.as_str()).map(str::to_owned).collect();
        self.given.borrow_mut().insert(file.clone(), given.clone());
        given
    }

    pub fn statements(&self, file: &ProjectPath) -> Rc<Statements> {
        if let Some(known) = self.statements.borrow().get(file) {
            return known.clone();
        }
        let statements = Rc::new(Statements::read(self.text(file).as_str()));
        let mut known = self.statements.borrow_mut();
        known.insert(file.clone(), statements.clone());
        statements
    }
}

fn text(context: &Context, file: &ProjectPath) -> Arc<SourceText> {
    let text = context.read(file);
    text.unwrap_or_else(|_| Arc::new(SourceText::new("")))
}

/// `import("./cart")`, `require("./cart")` or `import * as cart from "./cart"` of a module that has the symbol as its
/// default export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Load {
    /// Where the path stands, in UTF-16 units and without quotes.
    pub path: Range<u32>,
    /// With `module.exports = Cart` it is the symbol itself that `require` gives.
    pub is_itself: bool,
    /// The path leads to a file that is there. Without one it only can mean this module.
    pub is_known: bool,
    /// It is one of many that a bundler loads there: `import.meta.glob("./pages/*.ts")`.
    pub is_one_of_many: bool,
}

pub struct Names {
    /// What it is called by the modules that pass it on. `default` is one of these names: whoever has the module as an
    /// object takes its default export by it.
    public: BTreeSet<String>,
    /// What else it is called inside of single files.
    local: HashMap<ProjectPath, BTreeSet<String>>,
    /// The modules it can be had from.
    pub through: Modules,
    /// The files in which it can stand. Git ignores none of them.
    pub files: BTreeSet<ProjectPath>,
    /// Those into which a tool like Nuxt can bring it without an import, see `supplied.rs`.
    pub supplied: BTreeSet<ProjectPath>,
    /// Those of them that only the compiler of a framework understands, and that import it from nowhere.
    pub unimported: BTreeSet<ProjectPath>,
    /// Those like `cart.vue` whose scripts the compiler reads, and where these stand, in UTF-16 units.
    pub pages: HashMap<ProjectPath, Vec<Range<u32>>>,
    /// A property can be this symbol: it is a member, or somebody uses its module as an object.
    pub as_property: bool,
    /// The files that use its module as an object, and all that have one of them somewhere in their chain of imports.
    holders: Rc<Reached>,
    /// The files in which something can have the type to which the member belongs, because they have it behind an import.
    /// Nothing when a declaration that holds without one knows it.
    pub typed: Option<Reached>,
    /// The same only in these files. They see something from a file that is not there, and that can use the module
    /// as an object.
    pub behind_lost: Reached,
    /// Where files load a module that has it as its default export. Who gets that as a whole needs no name for it.
    pub loads: HashMap<ProjectPath, Vec<Load>>,
    /// Where `default` is what another module exports. The path next to it says so: a module has nothing but what it
    /// exports, and none of those with the symbol can be meant.
    foreign: HashMap<ProjectPath, BTreeSet<usize>>,
    /// A declaration that holds without an import has to do with it. So it can come in by way of a package
    /// or a global name, and it matters which project a file belongs to.
    pub for_everyone: bool,
    /// The files that see the symbol, or can have a value of its type or its module, and declare something for everyone.
    pub speaking: BTreeSet<ProjectPath>,
    /// For some of the files: modules from which it can be had and that declare something for everyone, while it is
    /// certain of no project that it has both. When they are loaded together, the file sees what it does not see in
    /// truth.
    pub apart: Apart,
    /// The files that nobody could read, and that can have to do with it.
    pub open: Vec<Open>,
    /// Files in which a name can be it only because nobody can read a config, each with what that is. It counts where
    /// no declaration says what the name is, see [`Judge::unsettled`](crate::judge::Judge::unsettled).
    pub gaps: Gaps,
    /// The files with an import that only such a config explains, when it can lead to the symbol.
    pub hiding: BTreeSet<ProjectPath>,
    /// Those of [`files`](Self::files) that see one of them somewhere behind their own imports. Nowhere else a type can
    /// be made of what such an import brings.
    pub behind_hidden: BTreeSet<ProjectPath>,
    /// What belongs to a member besides itself. Nothing for everything that nobody can override.
    pub kin: Option<Rc<Kin>>,
}

impl Names {
    /// For a declaration that only its own file knows.
    pub fn alone(file: &ProjectPath, name: &str) -> Self {
        Self {
            public: BTreeSet::from([name.to_owned()]),
            local: HashMap::default(),
            through: Modules::default(),
            files: BTreeSet::from([file.clone()]),
            supplied: BTreeSet::new(),
            unimported: BTreeSet::new(),
            pages: HashMap::default(),
            as_property: false,
            holders: Rc::default(),
            typed: None,
            behind_lost: Reached::default(),
            loads: HashMap::default(),
            foreign: HashMap::default(),
            for_everyone: false,
            speaking: BTreeSet::new(),
            apart: Apart::default(),
            open: Vec::new(),
            gaps: Gaps::new(),
            hiding: BTreeSet::new(),
            behind_hidden: BTreeSet::new(),
            kin: None,
        }
    }

    /// Everything that this file or the module says it is called.
    pub fn of(&self, file: &ProjectPath) -> BTreeSet<&str> {
        let local = self.local.get(file).into_iter().flatten();
        let all = self.public.iter().chain(local);
        all.map(String::as_str).collect()
    }

    /// Do modules pass it on by this name? By another one it is no property of a module.
    pub fn is_public(&self, name: &str) -> bool {
        self.public.contains(name)
    }

    /// Can a property with this name be it in this file, when it is no member? A value that is one of its modules comes from
    /// a file that uses the module as an object. So nobody has such a value without that file in the chain of imports,
    /// unless a declaration or a tool brings it in for everyone.
    pub fn is_property(&self, name: &str, file: Option<&ProjectPath>) -> bool {
        let is_near = |file: &ProjectPath| {
            self.for_everyone || self.holders.contains(file) || self.supplied.contains(file)
        };
        self.as_property && self.is_public(name) && file.is_none_or(is_near)
    }

    /// Says what belongs to a member. `above`: its declarations and those that it overrides, if somebody has looked.
    pub fn with_kin(self, above: HashSet<Handle>, graph: &Graph) -> Self {
        let name = self.public.iter().next().cloned().unwrap_or_default();
        let is_known = !self.through.files().is_empty() && !self.for_everyone;
        let reach = is_known.then(|| self.holders.clone());
        let added = reach.as_ref().map(|reach| graph.based_by(reach));
        let kin = Kin {
            name,
            above,
            reach,
            added: added.unwrap_or_default(),
            hiding: self.hiding.clone(),
        };
        Self {
            kin: Some(Rc::new(kin)),
            ..self
        }
    }

    /// Can this module have at hand a module with the symbol, as an object?
    pub fn is_held(&self, module: &ProjectPath) -> bool {
        self.holders.contains(module)
    }

    /// Where `default` can be it in the text of this file.
    pub fn defaults(&self, file: &ProjectPath, text: &str) -> Vec<usize> {
        let mut places = defaults_in(text, is_mixed(file));
        if let Some(foreign) = self.foreign.get(file) {
            places.retain(|at| !foreign.contains(at));
        }
        places
    }

    /// The names by which modules pass it on, without `default`. That word stands in most files for something else.
    fn words(&self) -> impl Iterator<Item = &str> + Clone {
        let public = self.public.iter().map(String::as_str);
        public.filter(|name| *name != DEFAULT)
    }

    /// Does no project have this file together with the module, although that holds for everyone?
    pub fn is_apart(&self, file: &ProjectPath, module: &ProjectPath) -> bool {
        let apart = self.apart.get(file);
        apart.is_some_and(|apart| apart.contains(module))
    }

    /// How much is known. While this grows there can be more.
    fn size(&self) -> usize {
        let local = self.local.values().map(BTreeSet::len);
        local.sum::<usize>() + self.public.len() + self.through.files().len()
    }
}

/// What it takes to follow a symbol.
pub struct Finder<'q> {
    pub graph: &'q Graph<'q>,
    pub configs: &'q Configs<'q>,
    pub texts: &'q Texts<'q>,
}

impl Finder<'_> {
    /// Follows a symbol that is declared in `file`. `past`: the files that get past `private`. `above`: those with the
    /// members that this one overrides. Whoever has one of these can have this one, too.
    ///
    /// # Errors
    /// The question is over.
    pub fn follow(
        &self,
        file: &ProjectPath,
        name: &str,
        who: Reach,
        past: &BTreeSet<ProjectPath>,
        above: &BTreeSet<ProjectPath>,
    ) -> Result<Names, Refusal> {
        let mut names = Names::alone(file, name);
        names.as_property = matches!(who, Reach::Holders | Reach::Private);
        if who == Reach::Renamed {
            names.public.clear();
            names
                .local
                .insert(file.clone(), BTreeSet::from([name.to_owned()]));
        }
        self.graph.add(file, &mut names.through);
        for file in above {
            self.graph.add(file, &mut names.through);
            names.files.insert(file.clone());
        }
        match who {
            Reach::File => {}
            Reach::Importers | Reach::Renamed => self.pass_on(&mut names, file, name)?,
            Reach::Holders => self.hold(&mut names)?,
            Reach::Private => {
                self.hold(&mut names)?;
                names
                    .files
                    .retain(|other| other == file || past.contains(other));
            }
        }
        let context = self.texts.context;
        // Nobody changes what a build makes. But who asks for something in such a file wants to see it there, too.
        let is_left_out = |at: &ProjectPath| at != file && self.graph.is_made(at);
        names
            .files
            .retain(|at| !context.is_ignored(at) && !is_left_out(at));
        names.unimported.retain(|at| names.files.contains(at));
        if who != Reach::File {
            names.open = self.graph.open().to_vec();
            let mut gaps = self.gaps(&names);
            names.apart = self.apart(&names, &mut gaps)?;
            names.gaps = gaps;
            let can_hold = |file: &&ProjectPath| names.for_everyone || names.is_held(file);
            let hiding: BTreeSet<_> = self.graph.hiding().filter(can_hold).cloned().collect();
            if !hiding.is_empty() {
                let sight = Sight::new(self, hiding.clone())?;
                for file in &names.files {
                    if sight.has_in_view(file)? {
                        names.behind_hidden.insert(file.clone());
                    }
                }
            }
            names.hiding = hiding;
        }
        Ok(names)
    }

    /// See [`Names::apart`]. `gaps` gets the configs because of which it is not certain.
    fn apart(&self, names: &Names, gaps: &mut Gaps) -> Result<Apart, Refusal> {
        let mut apart = Apart::default();
        let modules = names.through.files().iter();
        for module in modules.filter(|module| self.graph.speaks_for_everyone(module)) {
            let certain = Told::new(self, vec![module.clone()], true);
            let possible = Told::new(self, vec![module.clone()], false);
            for file in names.files.iter().filter(|file| *file != module) {
                if certain.both(file)?.is_some() {
                    continue;
                }
                if let Some((config, is_part)) = possible.both(file)?
                    && names.for_everyone
                {
                    let config = config.as_deref();
                    let read = config.map(|config| self.configs.read(config));
                    let gaps = gaps.entry(file.clone()).or_default();
                    match read.filter(|config| config.is_vague()) {
                        // Any file can belong to it, so what other configs say does not count.
                        Some(config) => gaps.extend_from_slice(config.gaps()),
                        None => {
                            let files = self.graph.unsure_in(config, is_part)?.into_iter();
                            gaps.extend(files.flat_map(|file| self.configs.open(&file)));
                        }
                    }
                }
                let modules = apart.entry(file.clone()).or_default();
                modules.insert(module.clone());
            }
        }
        Ok(apart)
    }

    /// See [`Names::gaps`]. A config counts where it alone says what an import path means, and that can be a module
    /// with the symbol. And for a symbol that everyone sees it counts that it says which files a project has.
    fn gaps(&self, names: &Names) -> Gaps {
        let is_vague = |file: &ProjectPath| {
            let config = self.configs.of(file);
            config.is_some_and(|config| self.configs.read(&config).is_vague())
        };
        let files = names.files.iter().filter(|file| {
            self.graph.is_unsure(file, &names.through) || names.for_everyone && is_vague(file)
        });
        let gaps = files.map(|file| (file.clone(), self.configs.open(file)));
        gaps.collect()
    }

    /// A member goes wherever a value of its type goes.
    fn hold(&self, names: &mut Names) -> Result<(), Refusal> {
        let mut sight = Sight::new(self, names.files.clone())?;
        let candidates = names.words().next().and_then(|word| self.graph.named(word));
        let is_page =
            |file: &ProjectPath| file.extension() == Some("svelte") && !sight.reach.contains(file);
        if candidates.is_none_or(|files| files.iter().any(is_page)) {
            self.handed_on(&mut sight.reach)?;
        }
        if !sight.is_wide() && sight.reach.len() > names.files.len() {
            names.typed = self.importing(&names.files, &sight.reach)?;
        }
        names.for_everyone = sight.is_wide();
        names.speaking.extend(sight.speaking.iter().cloned());
        names.files.extend(sight.with_name(names, None)?);
        self.supply_values(names, &sight.reach);
        self.register(names, &sight.reach);
        names.holders = Rc::new(sight.reach);
        Ok(())
    }

    /// A page can give a child all its props. The child imports neither the route nor the source of its data.
    fn handed_on(&self, reach: &mut Reached) -> Result<(), Refusal> {
        let mut pages = Vec::new();
        let mut routes = Vec::new();
        for file in reach.iter() {
            if file.extension() == Some("svelte") {
                pages.push(file.clone());
            } else if let Some(part @ ("+layout" | "+page")) = file.name().split(['.', '@']).next()
            {
                routes.push((file.folder(), part == "+layout"));
            }
        }
        if !routes.is_empty() {
            // A spread alone never has to spell out "data" or "form".
            for file in self.graph.files() {
                if file.extension() != Some("svelte")
                    || !file.name().starts_with('+')
                    || reach.contains(file)
                {
                    continue;
                }
                let folder = file.folder();
                let gets = |(home, layout): &(ProjectPath, bool)| {
                    *home == folder || *layout && folder.is_within(home)
                };
                if routes.iter().any(gets) && self.texts.text(file).as_str().contains("...") {
                    reach.insert(file.clone());
                    pages.push(file.clone());
                }
            }
        }
        while let Some(page) = pages.pop() {
            self.graph.check()?;
            let text = self.texts.text(&page);
            if !["...", "data", "form"]
                .iter()
                .any(|word| text.as_str().contains(word))
            {
                continue;
            }
            let tags = crate::mixed::handed_to(&page, text.as_str());
            let statements = self.texts.statements(&page);
            for binding in &statements.imports {
                let Some(from) = &binding.from else { continue };
                if !tags.contains(binding.here.as_str()) {
                    continue;
                }
                let mut targets = self.graph.targets(from, &page);
                let mut seen = BTreeSet::new();
                while let Some(child) = targets.pop() {
                    if !seen.insert(child.clone()) {
                        continue;
                    }
                    if child.extension() == Some("svelte") {
                        if reach.insert(child.clone()) {
                            pages.push(child.clone());
                        }
                    } else {
                        // A module can pass the component on, including under another name.
                        let next = self.texts.statements(child);
                        let exports = next.exports.iter().filter_map(|item| item.from.as_ref());
                        for spec in exports.chain(&next.stars) {
                            targets.extend(self.graph.targets(spec, child));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// An import can bring the type into another file, even if some project settings are missing.
    /// Keep every path that can be an import. A route or a name supplied by a tool can bring in a value without one.
    fn importing(
        &self,
        files: &BTreeSet<ProjectPath>,
        reach: &Reached,
    ) -> Result<Option<Reached>, Refusal> {
        let mut loaded = self.graph.loading(files.iter().cloned())?;
        if reach.is_subset(&loaded) {
            return Ok(None);
        }
        let mut more: Vec<_> = loaded.iter().cloned().collect();
        while let Some(file) = more.pop() {
            self.graph.check()?;
            let mut source = Modules::default();
            for next in self.graph.importers(&file) {
                if loaded.contains(next) {
                    continue;
                }
                if source.files().is_empty() {
                    self.graph.add(&file, &mut source);
                }
                let statements = self.texts.statements(next);
                let sees = |spec: &String| self.graph.means(spec, next, &source);
                if is_mixed(next)
                    || self.graph.is_unsure(next, &source)
                    || statements.paths().any(sees)
                    || statements.loads.iter().any(|one| sees(&one.path))
                {
                    if self.graph.speaks_for_everyone(next) {
                        return Ok(None);
                    }
                    loaded.insert(next.clone());
                    more.push(next.clone());
                }
            }
        }
        Ok(Some(loaded))
    }

    /// Finds the modules that pass a name on, what they call it, and the files that use them.
    fn pass_on(&self, names: &mut Names, origin: &ProjectPath, own: &str) -> Result<(), Refusal> {
        // Modules that have it as their default export: who imports that calls it as they like.
        let mut defaults = Modules::default();
        if names.public.contains(DEFAULT) {
            for file in names.through.files() {
                self.graph.add(file, &mut defaults);
            }
        }
        let all = |_: &ProjectPath| true;
        let home = names.through.files().clone();
        let (mut importers, mut everyone) = (BTreeSet::new(), BTreeSet::new());
        let (mut asked, mut speaking) = (BTreeSet::new(), BTreeSet::new());
        let mut size = 0;
        while names.size() + defaults.files().len() > size {
            size = names.size() + defaults.files().len();
            for file in names.through.files() {
                if asked.insert(file.clone()) {
                    importers.extend(self.graph.importers(file).cloned());
                    if self.graph.speaks_for_everyone(file) {
                        speaking.insert(file.clone());
                    }
                }
            }
            everyone =
                Sight::new(self, speaking.clone())?.with_name(names, Some((&defaults, &all)))?;
            let users = speaking.iter().flat_map(|file| self.graph.users(file));
            importers.extend(users.cloned());
            let mut files: BTreeSet<_> = importers.union(&everyone).cloned().collect();
            files.extend(names.through.files().iter().cloned());
            self.texts.prepare(&files);
            for file in &files {
                self.graph.check()?;
                self.examine(file, names, &mut defaults, everyone.contains(file), own);
            }
        }

        if !speaking.is_empty() {
            // `declare module "./cart"` adds to a module, but only in projects that have the file with it.
            let by_import = self.graph.loading(home)?;
            let sight = Sight::new(self, speaking.clone())?;
            let mut knowing = BTreeSet::new();
            for file in importers {
                if by_import.contains(&file) || sight.has_in_view(&file)? {
                    knowing.insert(file);
                }
            }
            names.local.retain(|file, _| {
                file == origin || knowing.contains(file) || everyone.contains(file)
            });
            importers = knowing;
        }
        let lost = importers.iter().filter(|file| self.sees_lost(file));
        let behind_lost = Sight::new(self, lost.cloned().collect())?;
        names
            .files
            .extend(behind_lost.with_name(names, Some((&defaults, &all)))?);
        if !names.public.contains(own) {
            // A file that is not there could have given it back its own name.
            for file in behind_lost.with_words(std::iter::once(own))? {
                names
                    .local
                    .entry(file.clone())
                    .or_default()
                    .insert(own.to_owned());
                names.files.insert(file);
            }
        }
        names.behind_lost = behind_lost.reach;
        let (mut objects, mut takers) = (BTreeSet::new(), BTreeSet::new());
        if names.words().next().is_some() {
            (objects, takers) = self.objects(&names.through, &importers);
        }
        let has_names = !objects.is_empty();
        if names.is_public(DEFAULT) {
            // `export * from "./cart"` does not pass on the default export, so these can be fewer.
            let found = self.objects(&defaults, &importers);
            objects.extend(found.0);
            takers.extend(found.1);
        }
        let holds = !objects.is_empty() || !takers.is_empty();
        let sight = Sight::new(self, objects)?;
        names.as_property = !names.public.is_empty() && (holds || !speaking.is_empty());
        names.speaking = speaking;
        names.speaking.extend(sight.speaking.iter().cloned());
        names.for_everyone = !names.speaking.is_empty();
        let named = self.with_words(names.words());
        let named = named.into_iter().filter(|file| importers.contains(file));
        names.files.extend(named);
        let holds = |module: &ProjectPath| sight.reach.contains(module) || takers.contains(module);
        if names.is_public(DEFAULT) {
            let named = importers.iter();
            let named = named.filter(|file| self.has_default(file, Some((&defaults, &holds))));
            names.files.extend(named.cloned());
            names.loads = self.loads(names, &defaults, &importers, (origin, own));
            names.files.extend(names.loads.keys().cloned());
        }
        names
            .files
            .extend(sight.with_name(names, Some((&defaults, &holds)))?);
        names.files.extend(everyone);
        names.files.extend(names.local.keys().cloned());
        names.files.extend(names.through.files().iter().cloned());
        self.supply(names, &defaults);
        if has_names {
            // `cart.total` can be it, too, when a tool brings the whole module in as `cart`.
            names.unimported.clear();
        }
        if names.is_public(DEFAULT) {
            for file in &names.files {
                let foreign = self.foreign(file, (&defaults, &holds));
                if !foreign.is_empty() {
                    names.foreign.insert(file.clone(), foreign);
                }
            }
        }
        let mut holders = sight.reach;
        holders.extend(takers);
        names.holders = Rc::new(holders);
        Ok(())
    }

    /// Looks for the symbol in the imports and exports of a file. `everywhere`: it is declared for everyone,
    /// so any package can lead to it.
    fn examine(
        &self,
        file: &ProjectPath,
        names: &mut Names,
        defaults: &mut Modules,
        everywhere: bool,
        own: &str,
    ) {
        let statements = self.texts.statements(file);
        let comes = |passed: &Passed, names: &Names, defaults: &Modules| {
            let there = passed.there.as_str();
            match &passed.from {
                Some(path) if there == DEFAULT => self.graph.means(path, file, defaults),
                Some(path) => {
                    let is_named = names.public.contains(there)
                        || there == own && self.graph.is_lost(path, file);
                    is_named && (everywhere || self.graph.means(path, file, &names.through))
                }
                None => names.of(file).contains(there),
            }
        };
        for passed in &statements.imports {
            let is_new = passed.here != passed.there || !names.public.contains(&passed.here);
            if is_new && comes(passed, names, defaults) {
                let local = names.local.entry(file.clone()).or_default();
                local.insert(passed.here.clone());
            }
        }
        // `declare global { const sum: typeof import("./cart")["total"] }`
        let is_told = self.graph.speaks_for_everyone(file);
        let typed = statements.typed.iter().filter(|_| is_told);
        for passed in statements.exports.iter().chain(typed) {
            if comes(passed, names, defaults) {
                self.graph.add(file, &mut names.through);
                if passed.here == DEFAULT {
                    self.graph.add(file, defaults);
                }
                names.public.insert(passed.here.clone());
            }
        }
        let mut stars = statements.stars.iter();
        if stars.any(|path| self.graph.means(path, file, &names.through)) {
            self.graph.add(file, &mut names.through);
        }
    }

    /// Does a file import something from a path at which nothing is?
    fn sees_lost(&self, file: &ProjectPath) -> bool {
        let statements = self.texts.statements(file);
        let mut paths = statements.paths();
        paths.any(|path| self.graph.is_lost(path, file))
    }

    /// Where these files load one of the modules that have it as their default export. `declared`: the file with the
    /// symbol, and how that calls it.
    fn loads(
        &self,
        names: &Names,
        defaults: &Modules,
        importers: &BTreeSet<ProjectPath>,
        declared: (&ProjectPath, &str),
    ) -> HashMap<ProjectPath, Vec<Load>> {
        let itself = self.itself(names, defaults, declared);
        let mut found = HashMap::default();
        for file in importers {
            let statements = self.texts.statements(file);
            let loads = statements.loads.iter();
            let leads = |load: &&Loaded| match load.is_pattern {
                true => self.graph.collects(&load.path, file, defaults),
                false => self.graph.means(&load.path, file, defaults),
            };
            let mut loads = loads.filter(leads).peekable();
            if loads.peek().is_none() {
                continue;
            }
            let text = self.texts.text(file);
            // In the project of this file it can lead nowhere all the same, see `Graph::is_lost`.
            let is_there =
                |path: &str| self.graph.is_known(path, file) && !self.graph.is_lost(path, file);
            let loads = loads.map(|load| Load {
                path: text.to_utf16(load.at)..text.to_utf16(load.at + load.path.len()),
                is_itself: self.graph.means(&load.path, file, &itself),
                is_known: is_there(&load.path),
                is_one_of_many: load.is_pattern,
            });
            found.insert(file.clone(), loads.collect());
        }
        found
    }

    /// Those of the modules that are the symbol itself: `module.exports = Cart`, and
    /// `module.exports = require("./cart")` of such a one.
    fn itself(
        &self,
        names: &Names,
        defaults: &Modules,
        (origin, own): (&ProjectPath, &str),
    ) -> Modules {
        let mut itself = Modules::default();
        let mut size = usize::MAX;
        while itself.files().len() != size {
            size = itself.files().len();
            for file in defaults.files() {
                let statements = self.texts.statements(file);
                let comes = |passed: &Passed| match &passed.from {
                    Some(path) if passed.there == DEFAULT => self.graph.means(path, file, &itself),
                    Some(path) => {
                        names.is_public(&passed.there)
                            && self.graph.means(path, file, &names.through)
                    }
                    None => false,
                };
                let is_it = match &statements.value {
                    // `module.exports = class Cart {}` is `default` for others.
                    Some(value) if file == origin => value == own || own == DEFAULT,
                    Some(value) if value != DEFAULT => {
                        let mut imports = statements.imports.iter();
                        imports.any(|passed| passed.here == *value && comes(passed))
                    }
                    _ => {
                        let mut exports = statements.exports.iter();
                        exports.any(|passed| {
                            passed.here == DEFAULT && passed.there == DEFAULT && comes(passed)
                        })
                    }
                };
                if is_it {
                    self.graph.add(file, &mut itself);
                }
            }
        }
        itself
    }

    /// Can somebody take a default export from an object in this file?
    fn has_default(&self, file: &ProjectPath, defaults: Option<Defaults>) -> bool {
        let text = self.texts.text(file);
        let places = defaults_in(text.as_str(), is_mixed(file));
        if places.is_empty() {
            return false;
        }
        let foreign = defaults.map(|defaults| self.foreign(file, defaults));
        let foreign = foreign.unwrap_or_default();
        places.iter().any(|at| !foreign.contains(at))
    }

    /// See [`Names::foreign`].
    fn foreign(&self, file: &ProjectPath, (defaults, holds): Defaults) -> BTreeSet<usize> {
        let statements = self.texts.statements(file);
        let (graph, texts) = (self.graph, self.texts);
        let filled = Filled {
            graph,
            texts,
            holds,
        };
        let is_other = |path: &Option<String>| match path {
            // What a tool like Nuxt brings in, or what somebody adds to a package, can be behind these.
            Some(path) if path.starts_with('#') || graph.adds_elsewhere(defaults) => false,
            Some(path) => {
                !graph.means(path, file, defaults) && !filled.can_have(path, file, DEFAULT)
            }
            None => !defaults.files().contains(file),
        };
        let taken = statements.defaults.iter();
        let taken = taken.filter(|(_, path)| is_other(path));
        taken.map(|(at, _)| *at).collect()
    }

    /// The files that use one of the modules as an object: those from which it can go to everyone, and those that only
    /// take single names from it, as in `(await import("./cart")).total`.
    fn objects(
        &self,
        modules: &Modules,
        importers: &BTreeSet<ProjectPath>,
    ) -> (BTreeSet<ProjectPath>, BTreeSet<ProjectPath>) {
        // The default import of a CommonJS module is the object with all its exports.
        let mut common = Modules::default();
        for file in modules.files() {
            if self.texts.statements(file).is_common {
                self.graph.add(file, &mut common);
            }
        }
        let loaded = modules.files().iter();
        let loaded = loaded.flat_map(|file| self.graph.loaded_by(file));
        let mut goes: BTreeSet<_> = loaded.cloned().collect();
        let mut stays = BTreeSet::new();
        for file in importers {
            let (statements, text) = (self.texts.statements(file), self.texts.text(file));
            let object = |path: &String| self.graph.means(path, file, modules);
            let is_loaded =
                |path: &String| statements.loads.iter().any(|loaded| loaded.path == *path);
            // Does a name stand for all of a module? `import * as cart from "./cart"`, `const cart = require("./cart")`, and
            // the default import of a CommonJS module.
            let is_whole = |passed: &&Passed| {
                let is_it = |path: &String| match passed.there.as_str() {
                    ALL => object(path),
                    DEFAULT => {
                        self.graph.means(path, file, &common) || is_loaded(path) && object(path)
                    }
                    _ => false,
                };
                passed.from.iter().any(is_it)
            };
            let wholes: Vec<_> = statements.imports.iter().filter(is_whole).collect();
            // `jest.requireActual("./cart")`: nobody says what a function gives for a path.
            let told = |path: &String| {
                self.graph.is_known(path, file) && self.graph.means(path, file, modules)
            };
            if statements.objects.iter().any(object)
                || wholes
                    .iter()
                    .any(|passed| goes_on(text.as_str(), &passed.here))
                // `export * as cart from "./cart"`, and `export { default as cart } from "./cart.js"`
                || statements.exports.iter().any(|passed| is_whole(&passed))
                || self.texts.given(file).iter().any(told)
            {
                goes.insert(file.clone());
            } else if !wholes.is_empty() || statements.parts.iter().any(object) {
                stays.insert(file.clone());
            }
        }
        (goes, stays)
    }

    /// The files that have one of these names.
    fn with_words<'a>(&self, words: impl Iterator<Item = &'a str> + Clone) -> Vec<ProjectPath> {
        let mut iter = words.clone();
        let Some(first) = iter.next() else {
            return Vec::new();
        };
        if iter.next().is_none()
            && let Some(files) = self.graph.named(first)
        {
            return files.iter().cloned().collect();
        }
        let list: Vec<_> = words.collect();
        let compiled: Vec<_> = list
            .iter()
            .map(|name| Word::new(name, Language::TypeScript))
            .collect();
        let has = |file: &&ProjectPath| {
            let text = self.texts.text(file);
            let mut others = list.iter().flat_map(|name| other_names(file, name));
            compiled.iter().any(|word| word.is_in(text.as_str()))
                || others.any(|other| text.as_str().contains(&other))
        };
        self.graph.files().iter().filter(has).cloned().collect()
    }
}

/// Who can have a value that comes from some files? Everyone who has one of them somewhere in the chain of
/// imports. And when one of those declares something for everyone, all files of the projects that have it.
struct Sight<'f> {
    finder: &'f Finder<'f>,
    /// Those files, and who imports them.
    reach: Reached,
    /// Those of them that declare something for everyone.
    speaking: Vec<ProjectPath>,
    /// Who hears them, once somebody has asked for it.
    told: OnceCell<Told<'f>>,
}

impl<'f> Sight<'f> {
    fn new(finder: &'f Finder<'f>, files: BTreeSet<ProjectPath>) -> Result<Self, Refusal> {
        let graph = finder.graph;
        let reach = graph.reach(files)?;
        // Hardly any file does.
        let speaking = graph.for_everyone().iter();
        let speaking = speaking.filter(|file| reach.contains(file));
        Ok(Self {
            finder,
            speaking: speaking.cloned().collect(),
            reach,
            told: OnceCell::new(),
        })
    }

    /// Does one of the files declare something for everyone?
    fn is_wide(&self) -> bool {
        !self.speaking.is_empty()
    }

    /// The files with one of the public names that see it.
    fn with_name(
        &self,
        names: &Names,
        defaults: Option<Defaults>,
    ) -> Result<BTreeSet<ProjectPath>, Refusal> {
        let mut found = self.with_words(names.words())?;
        if names.is_public(DEFAULT) && !self.reach.is_empty() {
            let all = self.is_wide().then(|| self.finder.graph.files().iter());
            let near = all.is_none().then(|| self.reach.iter());
            for file in all.into_iter().flatten().chain(near.into_iter().flatten()) {
                if self.finder.has_default(file, defaults) && self.has_in_view(file)? {
                    found.insert(file.clone());
                }
            }
        }
        Ok(found)
    }

    fn with_words<'a>(
        &self,
        words: impl Iterator<Item = &'a str> + Clone,
    ) -> Result<BTreeSet<ProjectPath>, Refusal> {
        let mut out = BTreeSet::new();
        if !self.reach.is_empty() {
            for file in self.finder.with_words(words) {
                if self.has_in_view(&file)? {
                    out.insert(file);
                }
            }
        }
        Ok(out)
    }

    fn has_in_view(&self, file: &ProjectPath) -> Result<bool, Refusal> {
        if self.reach.contains(file) {
            return Ok(true);
        }
        if !self.is_wide() {
            return Ok(false);
        }
        let new = || Told::new(self.finder, self.speaking.clone(), false);
        Ok(self.told.get_or_init(new).both(file)?.is_some())
    }
}

/// A project: its config, and whether it has only what is a part of it, see [`Graph::has`].
type Home = (Option<Rc<str>>, bool);

/// Where does it hold what some files declare for everyone?
struct Told<'f> {
    finder: &'f Finder<'f>,
    /// Those files.
    wanted: Wanted,
    /// Does the project with this config have one of these files? As far as somebody has asked.
    projects: RefCell<HashMap<Rc<str>, bool>>,
    /// The nearest configs of those that lead there, once somebody has asked for them; nothing stands for no config.
    near: OnceCell<BTreeSet<Option<Rc<str>>>>,
    /// Does it not count what a project only can have, because nobody can read its config?
    is_certain: bool,
    /// By a config, whether the files around it that are no part of its project have one of them.
    beside: RefCell<HashMap<Option<Rc<str>>, bool>>,
}

impl<'f> Told<'f> {
    fn new(finder: &'f Finder<'f>, files: Vec<ProjectPath>, is_certain: bool) -> Self {
        Self {
            finder,
            wanted: finder.graph.wanted(files),
            projects: RefCell::default(),
            near: OnceCell::new(),
            is_certain,
            beside: RefCell::default(),
        }
    }

    /// Does the project with this config have one of the files?
    fn is_told_in(&self, config: &Rc<str>) -> Result<bool, Refusal> {
        if let Some(known) = self.projects.borrow().get(config) {
            return Ok(*known);
        }
        let graph = self.finder.graph;
        let is_told =
            graph.is_project(config) && graph.has_one(config, &self.wanted, self.is_certain)?;
        self.projects.borrow_mut().insert(config.clone(), is_told);
        Ok(is_told)
    }

    /// Do the files around this config have one of the files when they are no part of its project?
    fn is_told_beside(&self, own: Option<&Rc<str>>) -> Result<bool, Refusal> {
        let own = own.cloned();
        if let Some(known) = self.beside.borrow().get(&own) {
            return Ok(*known);
        }
        let (graph, config) = (self.finder.graph, own.as_deref());
        let mut is_told = false;
        for file in &self.wanted.files {
            is_told = match self.is_certain {
                true => graph.surely_has(config, false, file)?,
                false => graph.has(config, false, file)?,
            };
            if is_told {
                break;
            }
        }
        self.beside.borrow_mut().insert(own, is_told);
        Ok(is_told)
    }

    /// A project that has this file and one of those. The compiler cannot say so later, because it is given both.
    fn both(&self, file: &ProjectPath) -> Result<Option<Home>, Refusal> {
        let configs = self.finder.configs;
        let own = configs.of(file);
        // Nobody can say which files a project has when its config cannot be read.
        let is_vague = |config| !self.is_certain && configs.read(config).is_vague();
        if let Some(config) = &own
            && (is_vague(config) || self.is_told_in(config)?)
        {
            return Ok(Some((own, true)));
        }
        // A file can be in several, like one that a config at the root lists together with those of all
        // packages.
        let graph = self.finder.graph;
        let wanted = graph.wanted(vec![file.clone()]);
        let is_told = |config: &Rc<str>| self.is_told_in(config);
        if let Some(config) = graph.first_with(&wanted, self.is_certain, is_told)? {
            return Ok(Some((Some(config), true)));
        }
        // A file that is no part of its project sees also others that are none.
        let is_part = |config: &Rc<str>| graph.has_one(config, &wanted, self.is_certain);
        if own.as_ref().map_or(Ok(false), is_part)? {
            return Ok(None);
        }
        let leading = self.wanted.leading(graph)?.iter();
        let near = || leading.map(|file| configs.of(file)).collect();
        let has_both =
            self.near.get_or_init(near).contains(&own) && self.is_told_beside(own.as_ref())?;
        Ok(has_both.then_some((own, false)))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use oma_code_core::testing::Project;

    use super::*;
    use crate::disk::Disk;
    use crate::graph::scan;
    use crate::own::Own;
    use crate::parts;

    /// The files, each with the names that the symbol has there, and what else is known.
    fn follow(files: &[(&str, &str)], name: &str, who: Reach) -> (Vec<String>, Names) {
        let project = Project::new(files);
        let context = project.context();
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        let scanned = scan(&context, Some(name)).unwrap();
        let graph = Graph::new(&context, &disk, &own, &configs, scanned);
        let texts = Texts::new(&context);
        let finder = Finder {
            graph: &graph,
            configs: &configs,
            texts: &texts,
        };
        let file = ProjectPath::new(files[0].0).unwrap();
        let past = crate::alone::past(&context, name).unwrap();
        let past = parts(past).0.into_iter().map(|(file, _)| file).collect();
        let names = finder
            .follow(&file, name, who, &past, &BTreeSet::new())
            .unwrap();
        let show = |file: &ProjectPath| {
            let names = names.of(file).into_iter().collect::<Vec<_>>();
            format!("{file}: {}", names.join(" "))
        };
        (names.files.iter().map(show).collect(), names)
    }

    /// The configs that nobody could read and that count for some file.
    fn gaps(names: &Names) -> Vec<&str> {
        let gaps = names.gaps.values().flatten();
        let gaps: BTreeSet<_> = gaps.map(|open| open.path.as_str()).collect();
        gaps.into_iter().collect()
    }

    #[test]
    fn a_name_that_is_passed_on() {
        let (files, names) = follow(
            &[
                ("a.ts", "export function open() {}"),
                ("b.ts", "export { open as shut } from './a'"),
                (
                    "c.ts",
                    "import { shut as mine } from './b'; export default mine;",
                ),
                ("d.ts", "import any from './c'; any()"),
                ("e.ts", "export * from './b'"),
                ("f.ts", "import { shut } from './e'; shut()"),
                ("g.ts", "import { open } from './x'; open()"),
                ("h.ts", "import { other } from './a'"),
                ("x.ts", "export const open = 1"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(
            files,
            [
                "a.ts: default open shut",
                "b.ts: default open shut",
                "c.ts: default mine open shut",
                "d.ts: any default open shut",
                "e.ts: default open shut",
                "f.ts: default open shut",
            ]
        );
        assert!(!names.as_property);
    }

    #[test]
    fn a_module_that_goes_on_as_an_object() {
        let (files, names) = follow(
            &[
                ("a.ts", "export function open() {}"),
                ("b.ts", "import * as door from './a'; export { door };"),
                ("c.ts", "import { door } from './b'; door.open();"),
                ("d.ts", "import { door } from './b'; door.shut();"),
                ("e.ts", "import { open } from './a'; open(gate.open);"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(files, ["a.ts: open", "c.ts: open", "e.ts: open"]);
        // The gate cannot be the module.
        let is_property = |file| names.is_property("open", Some(&ProjectPath::new(file).unwrap()));
        let found = ["a.ts", "b.ts", "c.ts", "e.ts"].map(is_property);
        assert_eq!(found, [false, true, true, false]);
    }

    /// Then nothing outside of its file has this name because of it: `door.open` is something else, and so is a key. But
    /// `door.default` is it.
    #[test]
    fn a_name_that_only_its_own_file_knows() {
        let mut files = [
            ("a.ts", "const open = 1; export default open;"),
            (
                "b.ts",
                "import * as door from './a'; export { door }; declare global { var shut: 1 }",
            ),
            (
                "c.ts",
                "import { door } from './b'; door.default; ({ open: 1 });",
            ),
            ("d.ts", "import any from './a'; any;"),
            ("e.ts", "export {}; ({ open: 1 });"),
            ("tsconfig.json", "{}"),
        ];
        let (found, names) = follow(&files, "open", Reach::Renamed);
        let expected = [
            "a.ts: default open",
            "b.ts: default",
            "c.ts: default",
            "d.ts: any default",
        ];
        assert_eq!(found, expected);
        assert!(names.as_property && names.is_public(DEFAULT) && !names.is_public("open"));
        // Another module gives it back its name.
        files[3].1 = "export { default as open } from './a';";
        let (found, names) = follow(&files, "open", Reach::Renamed);
        let expected = ["a.ts", "b.ts", "c.ts", "d.ts", "e.ts"];
        assert_eq!(found, expected.map(|file| format!("{file}: default open")));
        assert!(names.is_public("open"));
        // Exported only by another name: properties with its own name stay out until a module gives it back.
        let mut renamed = [
            ("a.ts", "const theme = 1; export { theme as dark };"),
            ("b.ts", "import * as all from './a'; export { all };"),
            (
                "c.ts",
                "import { all } from './b'; all.dark; ({ theme: 1 });",
            ),
            ("d.ts", "import { all } from './b'; all.theme;"),
            ("e.ts", "import { dark } from './a'; dark;"),
        ];
        let (found, names) = follow(&renamed, "theme", Reach::Renamed);
        assert_eq!(found, ["a.ts: dark theme", "c.ts: dark", "e.ts: dark"]);
        assert!(names.as_property);
        // Behind a file that is not there, its own name can come back.
        renamed[3].1 = "import * as gone from './gone'; gone.theme;";
        let (found, names) = follow(&renamed, "theme", Reach::Renamed);
        assert_eq!(
            found,
            [
                "a.ts: dark theme",
                "c.ts: dark",
                "d.ts: dark theme",
                "e.ts: dark",
            ]
        );
        assert!(
            names
                .behind_lost
                .contains(&ProjectPath::new("d.ts").unwrap())
        );
        // Its own file keeps its local name even when that file also declares something for everyone.
        let global = [
            (
                "a.ts",
                "const open = 1; export default open; declare global { var shut: 1 }",
            ),
            ("b.ts", "import any from './a'; any;"),
            ("tsconfig.json", "{}"),
        ];
        let (found, _) = follow(&global, "open", Reach::Renamed);
        assert_eq!(found, ["a.ts: default open", "b.ts: any default"]);
    }

    /// `import("./a")` with what gets the default export of a module, by the places of the paths.
    #[test]
    fn modules_that_are_loaded_as_a_whole() {
        let (files, names) = follow(
            &[
                ("a.js", "class Door {}\nmodule.exports = Door;"),
                ("b.js", "module.exports = require('./a');"),
                (
                    "c.js",
                    "/* ü */ load(require('./b')); load(require('./d'));",
                ),
                ("d.js", "module.exports = { door: require('./a').Door };"),
                (
                    "e.ts",
                    "load(import(`./${name}`)); import * as all from './a';",
                ),
                ("f.ts", "import * as all from './a'; load(all);"),
                ("g.ts", "import door from './b'; load(door);"),
            ],
            "Door",
            Reach::Importers,
        );
        let expected = [
            "a.js: Door default",
            "b.js: Door default",
            "c.js: Door default",
            "d.js: Door default",
            "e.ts: Door default",
            "f.ts: Door default",
            "g.ts: Door default door",
        ];
        assert_eq!(files, expected);
        let shown = |(file, loads): (&ProjectPath, &Vec<Load>)| {
            let show = |load: &Load| (load.path.start, load.is_itself, load.is_known);
            (
                file.as_str().to_owned(),
                loads.iter().map(show).collect::<Vec<_>>(),
            )
        };
        let loads: BTreeMap<_, _> = names.loads.iter().map(shown).collect();
        let expected = [
            ("b.js", vec![(26, true, true)]),
            ("c.js", vec![(22, true, true)]),
            ("d.js", vec![(34, true, true)]),
            ("e.ts", vec![(13, true, false)]),
            ("f.ts", vec![(22, true, true)]),
        ];
        assert_eq!(
            loads,
            expected
                .map(|(file, loads)| (file.to_owned(), loads))
                .into()
        );
    }

    #[test]
    fn a_commonjs_module() {
        let (files, names) = follow(
            &[
                ("a.js", "function open() {}\nexports.shut = open;"),
                ("b.js", "const { shut: mine } = require('./a'); mine();"),
                ("c.ts", "import door from './a'; door.shut();"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(
            files,
            ["a.js: open shut", "b.js: mine open shut", "c.ts: open shut"]
        );
        assert!(names.as_property);
    }

    /// In a project whose config extends one that is not there an import path can mean anything.
    #[test]
    fn a_config_that_nobody_can_read() {
        let mut files = [
            ("a.ts", "export default function open() {}"),
            ("web/tsconfig.json", r#"{"extends": "../base.json"}"#),
            ("web/b.ts", "import any from '~door'; any()"),
            ("web/c.ts", "import fs from 'node:fs'; fs.open()"),
            ("web/e.ts", "import open from 'opener'; open()"),
            ("package.json", r#"{"dependencies": {"opener": "1"}}"#),
            ("d.ts", "import any from '~door'; any()"),
        ];
        let (found, names) = follow(&files, "open", Reach::Importers);
        assert_eq!(found, ["a.ts: default open", "web/b.ts: any default open"]);
        assert_eq!(gaps(&names), ["web/tsconfig.json"]);
        // A package that is missing knows only the project itself.
        files[1].1 = r#"{"extends": "strictest"}"#;
        let (found, names) = follow(&files, "open", Reach::Importers);
        assert_eq!(found, ["a.ts: default open"]);
        assert!(gaps(&names).is_empty());
        let inside = [&[("web/a.ts", files[0].1)], &files[1..]].concat();
        let (found, _) = follow(&inside, "open", Reach::Importers);
        assert_eq!(
            found,
            ["web/a.ts: default open", "web/b.ts: any default open"]
        );
        // It does not matter for a name that nobody writes there.
        files[0].1 = "export interface Cart { total: 1 }";
        let (found, names) = follow(&files, "total", Reach::Holders);
        assert_eq!(found, ["a.ts: total"]);
        assert!(gaps(&names).is_empty());
    }

    /// When a merge left its marks in a `package.json`, nobody knows the name of the package.
    #[test]
    fn a_package_that_nobody_can_read() {
        let (files, _) = follow(
            &[
                ("ui/src/a.ts", "export function open() {}"),
                (
                    "ui/package.json",
                    "{\n<<<<<<< HEAD\n  \"name\": \"@acme/ui\"",
                ),
                ("b.ts", "import { open } from '@acme/ui'"),
                ("c.ts", "import { open } from 'pack'"),
                ("node_modules/pack/package.json", "{}"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(files, ["b.ts: open", "ui/src/a.ts: open"]);
    }

    fn speaking(names: &Names) -> Vec<&str> {
        names.speaking.iter().map(ProjectPath::as_str).collect()
    }

    const EVERYONE: [(&str, &str); 7] = [
        ("app/globals.d.ts", "declare var total: number;"),
        ("app/tsconfig.json", "{}"),
        ("app/a.ts", "export {}; total;"),
        ("app/b.ts", "import '../lib/c'"),
        ("lib/tsconfig.json", "{}"),
        ("lib/c.ts", "export {}; total;"),
        ("other/d.ts", "export {}; total;"),
    ];

    #[test]
    fn a_name_that_everyone_sees() {
        let (files, names) = follow(&EVERYONE, "total", Reach::Importers);
        // The project of `app` takes in `lib/c.ts`, too. Nothing connects `other` with it.
        let expected = [
            "app/a.ts: total",
            "app/globals.d.ts: total",
            "lib/c.ts: total",
        ];
        assert_eq!(files, expected);
        assert!(names.for_everyone);
        assert_eq!(speaking(&names), ["app/globals.d.ts"]);
    }

    /// What is found out about one file holds for those behind it, too.
    #[test]
    fn a_name_that_everyone_sees_far_from_its_project() {
        let (files, _) = follow(
            &[
                ("app/globals.d.ts", "declare var total: number;"),
                ("app/tsconfig.json", "{}"),
                ("app/a.ts", "import '../lib/b'"),
                ("lib/tsconfig.json", "{}"),
                ("lib/b.ts", "import './c'; total;"),
                // These two import each other.
                ("lib/c.ts", "import './d'; total;"),
                ("lib/d.ts", "import './c'; import './h'; total;"),
                // Nobody imports the first of these, so it says nothing about `c.ts`, nor that about it.
                ("lib/e.ts", "import './c'; import './f'; total;"),
                ("lib/f.ts", "import './g'; import './h'; total;"),
                ("lib/g.ts", "export {}; total;"),
                // This one comes in by `d.ts`.
                ("lib/h.ts", "export {}; total;"),
            ],
            "total",
            Reach::Importers,
        );
        let expected = ["lib/b.ts", "lib/c.ts", "lib/d.ts", "lib/h.ts"];
        let expected = expected.map(|file| format!("{file}: total"));
        assert_eq!(files[1..], expected);
    }

    /// Each has a project of its own, and the one at the top has both.
    #[test]
    fn a_name_that_everyone_sees_in_a_wider_project() {
        let (files, _) = follow(
            &[
                ("app/globals.d.ts", "declare var total: number;"),
                ("app/tsconfig.json", "{}"),
                ("lib/tsconfig.json", "{}"),
                ("lib/a.ts", "export {}; total;"),
                (
                    "tsconfig.json",
                    r#"{"files": [], "references": [{"path": "tsconfig.all.json"}]}"#,
                ),
                ("tsconfig.all.json", r#"{"include": ["app", "lib"]}"#),
                ("tsconfig.eslint.json", r#"{"include": ["**/*"]}"#),
                ("other/tsconfig.json", "{}"),
                ("other/a.ts", "export {}; total;"),
            ],
            "total",
            Reach::Importers,
        );
        assert_eq!(files, ["app/globals.d.ts: total", "lib/a.ts: total"]);
    }

    /// Nobody can say which files a project has when its config cannot be read. So the answer names that config, and
    /// it does not claim that the files there see the name.
    #[test]
    fn a_name_that_everyone_sees_beside_a_config_with_a_gap() {
        let (files, names) = follow(
            &[
                ("app/globals.d.ts", "declare var total: number;"),
                ("app/tsconfig.json", "{}"),
                ("web/tsconfig.json", r#"{"extends": "../gone.json"}"#),
                ("web/a.ts", "export {}; total;"),
                // One that a package lacks says nothing about files.
                ("lib/tsconfig.json", r#"{"extends": "gone"}"#),
                ("lib/a.ts", "export {}; total;"),
            ],
            "total",
            Reach::Importers,
        );
        assert_eq!(files, ["app/globals.d.ts: total", "web/a.ts: total"]);
        assert_eq!(gaps(&names), ["web/tsconfig.json"]);
        let [globals, a] = ["app/globals.d.ts", "web/a.ts"].map(ProjectPath::new);
        assert!(names.is_apart(&a.unwrap(), &globals.unwrap()));
    }

    /// An import in one project can lead to every file, as long as nobody can read what its config says. That does
    /// not bring together what two others have.
    #[test]
    fn a_name_that_everyone_sees_in_two_projects_beside_a_gap() {
        let (files, names) = follow(
            &[
                ("app/globals.d.ts", "declare var total: number;"),
                ("app/tsconfig.json", "{}"),
                ("lib/tsconfig.json", "{}"),
                ("lib/a.ts", "export {}; total;"),
                (
                    "web/tsconfig.json",
                    r#"{"extends": "./made/tsconfig.json"}"#,
                ),
                ("web/b.ts", "import '$lib/b';"),
                (
                    "kit/tsconfig.json",
                    r#"{"extends": "./made/tsconfig.json"}"#,
                ),
            ],
            "total",
            Reach::Importers,
        );
        assert_eq!(files, ["app/globals.d.ts: total", "lib/a.ts: total"]);
        assert_eq!(gaps(&names), ["web/tsconfig.json"]);
        let [globals, a] = ["app/globals.d.ts", "lib/a.ts"].map(ProjectPath::new);
        assert!(names.is_apart(&a.unwrap(), &globals.unwrap()));
    }

    #[test]
    fn a_name_for_everyone_that_a_module_passes_on() {
        let (files, _) = follow(
            &[
                ("a.d.ts", "declare function open(): void;"),
                ("b.ts", "export default open;"),
                ("c.ts", "import any from './b'; any()"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(
            files,
            [
                "a.d.ts: default open",
                "b.ts: default open",
                "c.ts: any default open"
            ]
        );
    }

    #[test]
    fn a_name_in_the_description_of_a_package() {
        let (files, names) = follow(
            &[
                ("a.d.ts", "declare module 'x' { export interface Cart {} }"),
                ("b.ts", "import { Cart as Mine } from 'x/y'; let b: Mine"),
                (
                    "c.d.ts",
                    "declare module 'z' { export default function open(): void }",
                ),
                ("d.ts", "import any from 'z'; any()"),
            ],
            "Cart",
            Reach::Importers,
        );
        assert_eq!(files, ["a.d.ts: Cart", "b.ts: Cart Mine"]);
        assert!(names.for_everyone);
        let (files, _) = follow(
            &[
                (
                    "c.d.ts",
                    "declare module 'z' { export default function open(): void }",
                ),
                ("d.ts", "import any from 'z'; any()"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(files, ["c.d.ts: default open", "d.ts: any default open"]);
    }

    #[test]
    fn a_module_with_a_name_for_everyone() {
        let files = [
            (
                "a.d.ts",
                "export function open(): void; export { open as shut };\nexport as namespace Door;",
            ),
            ("b.js", "Door.shut()"),
            ("c.ts", "export {}; Door.open()"),
            ("d.ts", "export {}; Door.other()"),
            ("jsconfig.json", "{}"),
        ];
        let (files, names) = follow(&files, "open", Reach::Importers);
        assert_eq!(
            files,
            ["a.d.ts: open shut", "b.js: open shut", "c.ts: open shut"]
        );
        assert!(names.as_property && names.for_everyone);
    }

    #[test]
    fn a_module_that_becomes_a_global_object() {
        let (files, names) = follow(
            &[
                ("a.ts", "export function open() {}"),
                ("b.d.ts", "declare var door: typeof import('./a');"),
                ("c.ts", "export {}; door.open()"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(files, ["a.ts: open", "c.ts: open"]);
        assert!(names.as_property && names.for_everyone);
        assert_eq!(speaking(&names), ["b.d.ts"]);
    }

    #[test]
    fn a_file_that_git_ignores() {
        let (files, names) = follow(
            &[
                ("a.ts", "export function open() {}"),
                (".gitignore", "*.d.ts"),
                ("b.d.ts", "export { open as shut } from './a'; open"),
                ("c.ts", "import { shut } from './b'"),
            ],
            "open",
            Reach::Importers,
        );
        assert_eq!(files, ["a.ts: open shut", "c.ts: open shut"]);
        assert_eq!(names.through.files().len(), 2);
    }

    #[test]
    fn a_member() {
        let member = |more: (&str, &str)| {
            let files = [
                ("a.ts", "export interface Cart { total: number }"),
                (
                    "b.ts",
                    "import type { Cart } from './a'; export const cart: Cart;",
                ),
                ("c.ts", "import { cart } from './b'; cart.total;"),
                ("d.ts", "export {}; window.cart.total;"),
                ("tsconfig.json", "{}"),
                more,
            ];
            follow(&files, "total", Reach::Holders)
        };
        let (files, names) = member(("e.ts", "export {}"));
        assert_eq!(files, ["a.ts: total", "c.ts: total"]);
        assert!(names.as_property && !names.for_everyone);
        // Somebody gives the type to everyone.
        let (files, names) = member(("e.d.ts", "interface Window { cart: import('./a').Cart }"));
        assert_eq!(files, ["a.ts: total", "c.ts: total", "d.ts: total"]);
        assert!(names.for_everyone);
        assert_eq!(speaking(&names), ["e.d.ts"]);
    }

    #[test]
    fn a_private_member() {
        let (files, _) = follow(
            &[
                ("a.ts", "export class Cart { private total = 1 }"),
                ("b.ts", "import './a'; total(cart)"),
                ("c.ts", "import './a'; cart['total']"),
                ("d.ts", "import './a'; (cart as any).total"),
                ("e.ts", "cart['total']"),
            ],
            "total",
            Reach::Private,
        );
        assert_eq!(files, ["a.ts: total", "c.ts: total", "d.ts: total"]);
    }

    #[test]
    fn a_name_of_the_file_itself() {
        let files = [("a.ts", "const total = 1"), ("b.ts", "import './a'; total")];
        let (files, _) = follow(&files, "total", Reach::File);
        assert_eq!(files, ["a.ts: total"]);
    }
}
