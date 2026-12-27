//! The complete compiler as a judge for the tests: all projects of a repository are loaded as they are.

use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::rc::Rc;
use std::time::Duration;

use oma_code_core::{Context, Limits, Place, ProjectPath, SourceText};

use crate::class::is_made;
use crate::config::{Configs, Told};
use crate::disk::Disk;
use crate::graph::{Graph, is_mixed};
use crate::kin::home;
use crate::own::Own;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, Compiler, File, Guests, Handle, Project, Reply, Symbol};
use crate::property::Proposed;
use crate::role::{Role, is_pattern};
use crate::statements::DEFAULT;
use crate::subject::is_member;
use crate::tree::Node;

/// What has keys instead of members.
const OBJECTS: [Kind; 2] = [Kind::OBJECT_LITERAL_EXPRESSION, Kind::JSX_ATTRIBUTES];

/// What the compiler's own search finds from a declaration, without the declaration itself.
#[derive(Debug, Clone, Default)]
pub struct Uses {
    pub uses: BTreeSet<Place>,
    /// Places of something else that the search has as well, or that has the same name: the property that the
    /// pattern `{ total }` reads, the value beside a type, the class of a constructor.
    pub related: BTreeSet<Place>,
    /// Places of members that only override the same one. The search has these, and no answer may have them.
    pub beside: BTreeSet<Place>,
}

pub struct Complete<'q> {
    context: &'q Context,
    compiler: Compiler<'q>,
    /// The files of each project.
    inside: Vec<BTreeSet<ProjectPath>>,
    /// The same in the order in which the compiler has read them.
    orders: Vec<Vec<ProjectPath>>,
}

impl<'q> Complete<'q> {
    /// All projects as they are.
    pub fn load(context: &'q Context, disk: &'q Disk<'q>) -> Self {
        let names = ["tsconfig.json", "jsconfig.json"];
        let configs = disk.files().iter();
        let configs = configs.filter(|path| names.contains(&path.name()));
        let projects = configs.map(|path| Project {
            config: Some(disk.full(path).into()),
            ..Project::default()
        });
        Self::open(context, disk, projects.collect())
    }

    /// The same, but an import of a package of the repository leads to its source, whether the package is
    /// built or not. The engine takes it for that, and tells the compiler so. Imports in what others get as built mean
    /// what they mean in the package itself, whether that makes a difference or not.
    pub fn with_sources(
        context: &'q Context,
        disk: &'q Disk<'q>,
        own: &Own,
        configs: &Configs,
        graph: &Graph,
    ) -> Self {
        let told = Told::new(own.paths(&graph.own_paths()));
        let options = |config: &str| configs.told(Some(config), &told);
        let projects = configs.projects().into_iter().map(|config| {
            let mut guests: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
            for file in graph.files().iter().filter(|file| !is_mixed(file)) {
                if let Some(own) = configs.deciding(Some(&config), file) {
                    guests.entry(own).or_default().insert(file.clone());
                }
            }
            let guests = guests.into_iter().map(|(config, files)| Guests {
                options: options(&config),
                config,
                files,
            });
            Project {
                guests: guests.collect(),
                options: options(&config),
                config: Some(config.into()),
                ..Project::default()
            }
        });
        Self::open(context, disk, projects.collect())
    }

    fn open(context: &'q Context, disk: &'q Disk<'q>, projects: Vec<Project>) -> Self {
        // It may take what it needs.
        context.set_limits(Limits {
            memory_mb: 8000,
            time: Duration::from_secs(3600),
        });
        let mut compiler = Compiler::start(context, disk).unwrap();
        compiler.know(disk.files());
        compiler.open(projects).unwrap();
        let orders = compiler.programs().iter().map(|program| {
            let checker = Checker::new(&compiler, program);
            let names = compiler.decide(&[()], |()| checker.names()).unwrap();
            let names = names.into_iter().flat_map(Result::unwrap);
            names.filter_map(|name| disk.inside(&name)).collect()
        });
        let orders: Vec<Vec<ProjectPath>> = orders.collect();
        let sets = orders.iter().map(|files| files.iter().cloned().collect());
        Self {
            context,
            inside: sets.collect(),
            orders,
            compiler,
        }
    }

    /// The files about which the graph says something else: whether a project has them, and in which order. When
    /// nobody can read all of its config, it may have too many.
    pub fn differences(&self, configs: &Configs, graph: &Graph) -> Vec<String> {
        let mut found = Vec::new();
        let programs = self.compiler.programs().iter();
        for ((program, inside), order) in programs.zip(&self.inside).zip(&self.orders) {
            let config = program.project().config.as_deref();
            let has_gaps = config.is_some_and(|config| configs.read(config).has_gaps());
            let mut is_same = true;
            for file in graph.files().iter().filter(|file| !is_mixed(file)) {
                let is_inside = graph.has(config, true, file).unwrap();
                if is_inside != inside.contains(file) && !(is_inside && has_gaps) {
                    let word = if is_inside { "does not have" } else { "has" };
                    let config = config.unwrap_or_default();
                    found.push(format!("{config}: the compiler {word} {file}"));
                    is_same = false;
                }
            }
            if is_same && !has_gaps {
                let order = order
                    .iter()
                    .filter(|file| graph.files().binary_search(file).is_ok());
                let read = graph.read_by(config).unwrap();
                let mut pairs = order.zip(&read);
                if let Some((there, here)) = pairs.find(|(there, here)| there != here) {
                    let config = config.unwrap_or_default();
                    found.push(format!(
                        "{config}: the compiler reads {there} before {here}"
                    ));
                }
            }
        }
        found.extend(graph.differences());
        // Not all projects are looked at to find those of a file.
        for file in graph.files() {
            let leading = graph.loading([file.clone()]).unwrap();
            let projects = graph.projects(std::slice::from_ref(file), &leading, false);
            let projects = projects.unwrap();
            for config in configs.projects() {
                let has = graph.has(Some(&config), true, file).unwrap();
                if has != projects.contains(config.as_str()) {
                    found.push(format!("{config}: has {file} or not"));
                }
            }
        }
        found
    }

    /// The projects that have this file.
    pub fn checkers(&self, file: &ProjectPath) -> impl Iterator<Item = Checker<'_>> {
        let projects = self.compiler.programs().iter().zip(&self.inside);
        let projects = projects.filter(|(_, files)| files.contains(file));
        projects.map(|(program, _)| Checker::new(&self.compiler, program))
    }

    /// Is this file part of a project?
    pub fn has(&self, file: &ProjectPath) -> bool {
        self.inside.iter().any(|files| files.contains(file))
    }

    /// Searches from each of these declarations in every project that has it.
    pub fn uses(&self, wanted: &[&Place]) -> Vec<Uses> {
        let mut all = vec![Uses::default(); wanted.len()];
        for (program, files) in self.compiler.programs().iter().zip(&self.inside) {
            let checker = Checker::new(&self.compiler, program);
            let numbers = 0..wanted.len();
            let numbers = numbers.filter(|number| files.contains(&wanted[*number].path));
            let numbers: Vec<_> = numbers.collect();
            let found = self.compiler.decide(&numbers, |number| {
                let Place { path, at } = wanted[*number];
                let text = self.context.read(path).unwrap();
                let begin = text.to_utf16(text.offset(*at).unwrap());
                self.search(checker, path, begin)
            });
            for (number, found) in numbers.into_iter().zip(found.unwrap()) {
                let found = found.unwrap();
                all[number].uses.extend(found.uses);
                all[number].related.extend(found.related);
                all[number].beside.extend(found.beside);
            }
        }
        for (found, itself) in all.iter_mut().zip(wanted) {
            // In one project a place can be a use, and in another one not.
            found.related = &found.related - &found.uses;
            found.beside = &found.beside - &found.uses;
            found.uses.remove(itself);
        }
        all
    }

    /// Does the name at a place mean what is declared at the other one? The search does not follow a module
    /// that is passed on as an object, but the compiler knows what `<Menu.Items.Help />` is. And of what a member overrides it
    /// only knows what stands right behind `extends` and `implements`, and nothing by another name like `Pick<Cart, "total">`.
    pub fn leads(&self, place: &Place, declared: &Place) -> bool {
        let text = self.context.read(&declared.path).unwrap();
        let begin = text.to_utf16(text.offset(declared.at).unwrap());
        let mut projects = self.projects_with(place, declared);
        projects.any(|(checker, there, own)| {
            let is_family = checker.find(|| {
                let name = checker
                    .file(&declared.path)?
                    .tree
                    .around(begin)
                    .text()
                    .into_owned();
                family(checker, &name, &own, &there)
            });
            there.iter().any(|one| own.contains(one)) || is_family.unwrap().unwrap().is_some()
        })
    }

    /// Does the name at a place mean the same as what is declared at the other one, but in another file with the same
    /// `declare module "*.png"`? Which of the two the service of the compiler takes can depend on the file that somebody
    /// has opened first.
    pub fn leads_to_a_copy(&self, place: &Place, declared: &Place) -> bool {
        let mut projects = self.projects_with(place, declared);
        projects.any(|(checker, there, own)| {
            let names = |all: &[Handle]| {
                let names = all.iter().map(|one| names_in_pattern(checker, one));
                names.collect::<Reply<Vec<_>>>()
            };
            let both = checker.find(|| Ok([names(&there)?, names(&own)?]));
            let [there, own] = both.unwrap().unwrap();
            there
                .iter()
                .flatten()
                .any(|one| own.contains(&Some(one.clone())))
        })
    }

    /// The projects that have both of these places, with what the names there mean in each.
    fn projects_with<'c>(
        &'c self,
        place: &'c Place,
        declared: &'c Place,
    ) -> impl Iterator<Item = (Checker<'c>, Vec<Handle>, Vec<Handle>)> {
        let both = [place, declared];
        let projects = self.compiler.programs().iter().zip(&self.inside);
        projects.filter_map(move |(program, files)| {
            if !both.iter().all(|place| files.contains(&place.path)) {
                return None;
            }
            let checker = Checker::new(&self.compiler, program);
            let found = self
                .compiler
                .decide(&both, |place| self.meant(checker, place));
            let mut found = found.unwrap().into_iter().map(Result::unwrap);
            Some((checker, found.next()?, found.next()?))
        })
    }

    fn meant(&self, checker: Checker, Place { path, at }: &Place) -> Reply<Vec<Handle>> {
        let text = self.context.read(path).unwrap();
        let begin = text.to_utf16(text.offset(*at).unwrap());
        let file = checker.file(path)?;
        let symbol = match checker.symbol_at(&file, begin)? {
            Some(symbol) if symbol.flags.has(symbols::ALIAS) => checker.aliased(&symbol)?,
            symbol => symbol,
        };
        // `const { total } = cart` declares a variable and reads a property. The search leaves that out when the
        // cart can be `null`.
        let read = expected(checker, &file, file.tree.around(begin))?;
        Ok([declarations(symbol), read.unwrap_or_default()].concat())
    }

    fn search(&self, checker: Checker, path: &ProjectPath, begin: u32) -> Reply<Uses> {
        let file = checker.file(path)?;
        let name = file.tree.around(begin);
        let own = checker.symbol_at(&file, begin)?;
        // From `const { read } = require("fs")` it goes on to everything that uses the package.
        let is_import = own
            .as_ref()
            .is_some_and(|own| own.flags.has(symbols::ALIAS));
        let own = declarations(own);
        let is_taken = is_taken(&own);
        let mut found = Uses::default();
        for one in checker.references(&file, name, begin)? {
            let Some((place, file)) = self.place(checker, &one)? else {
                continue;
            };
            let node = file.node(&one);
            let symbol = checker.symbol_at(&file, node.end() - 1)?;
            // In `export default memo(Board, same)` it takes `same` for the name of what is exported.
            if let Some(symbol) = symbol.as_ref()
                && symbol.flags.has(symbols::ALIAS)
            {
                let target = declarations(checker.aliased(symbol)?);
                let is_nameless = |one: &Handle| one.kind() == Kind::EXPORT_ASSIGNMENT;
                if target.iter().any(is_nameless) && !target.iter().any(|one| own.contains(one)) {
                    continue;
                }
            }
            let is_related = match name.kind() {
                Kind::CONSTRUCTOR => node.is_word() && !is_made(node),
                _ if is_short_for(checker, &file, node, &own)? => false,
                _ => {
                    let there = match symbol {
                        // It can be an import of the variable, or of what the pattern reads.
                        Some(symbol) if is_taken && symbol.flags.has(symbols::ALIAS) => {
                            declarations(checker.aliased(&symbol)?)
                        }
                        symbol => declarations(symbol),
                    };
                    let there = expected(checker, &file, node)?.unwrap_or(there);
                    let is_related = is_related(checker, &own, &there)?;
                    // `super.total()` means only the one above.
                    let is_above = is_of_super(node);
                    match family(checker, &name.text(), &own, &there)? {
                        Some(way) if is_related => way == Way::Up && is_above,
                        None if is_related && has_home(checker, &own)? => {
                            found.beside.insert(place);
                            continue;
                        }
                        _ => is_related,
                    }
                }
            };
            if is_related {
                found.related.insert(place);
            } else if !is_import || place.path == *path {
                found.uses.insert(place);
            }
        }
        for other in &own {
            let file = checker.file_by(other.file())?;
            let other = file.node(other).child(Part::Name);
            if file.path.is_none() || !other.is_word() {
                continue;
            }
            let begin = other.end() - 1;
            for node in checker.references(&file, other, begin)? {
                let place = self.place(checker, &node)?;
                found.related.extend(place.map(|(place, ..)| place));
            }
        }
        // The place of a name in quotes is that of the first quote.
        if let Some(own) = self.word(&file, name) {
            found.uses.remove(&own);
        }
        Ok(found)
    }

    /// Where a node of the search stands. Nothing for a file that no answer has.
    fn place(&self, checker: Checker, node: &Handle) -> Reply<Option<(Place, Rc<File>)>> {
        let file = checker.file_by(node.file())?;
        let place = self.word(&file, file.node(node));
        Ok(place.map(|place| (place, file)))
    }

    /// Where the word of a node begins. Nothing for a whole declaration, and for `{ default as total }`, where
    /// an answer has the other name of the same statement.
    fn word(&self, file: &File, node: Node) -> Option<Place> {
        let path = file.path.as_ref()?;
        if self.context.is_ignored(path) {
            return None;
        }
        let text = self.context.read(path).unwrap();
        let begin = begin_of_word(node, &text)?;
        Some(Place {
            path: path.clone(),
            at: text.position(begin),
        })
    }
}

/// The names on the way to a declaration in `declare module "*.png"`, from the inside to that of the module. Nothing for
/// all other declarations.
fn names_in_pattern(checker: Checker, at: &Handle) -> Reply<Option<Vec<String>>> {
    let file = checker.file_by(at.file())?;
    let declared = file.node(at);
    let mut names: Vec<String> = Vec::new();
    for node in iter::once(declared).chain(declared.above()) {
        if node.kind() == Kind::MODULE_BLOCK
            && let Some(last) = names.last_mut()
        {
            // With `export default src` others get `src` by this name.
            let mut exports = node.children();
            let is_default = exports.any(|export| {
                export.kind() == Kind::EXPORT_ASSIGNMENT
                    && export.child(Part::Expression).text() == last.as_str()
            });
            if is_default {
                DEFAULT.clone_into(last);
            }
        }
        let name = node.child(Part::Name);
        if name.is_word() || name.is_quoted() {
            names.push(name.text().into_owned());
        }
        if node.kind() == Kind::MODULE_DECLARATION && name.is_quoted() {
            return Ok(name.text().contains('*').then_some(names));
        }
    }
    Ok(None)
}

fn declarations(symbol: Option<Symbol>) -> Vec<Handle> {
    symbol.map_or(Vec::new(), |symbol| symbol.declarations)
}

/// What a key stands for by the type that is expected around it, or that its pattern takes apart.
fn expected(checker: Checker, file: &File, name: Node) -> Reply<Option<Vec<Handle>>> {
    let type_ = match Role::of(name) {
        Role::Key(object) if !is_pattern(object) => checker.expected_at(file, object)?,
        Role::Attribute(attributes) => checker.expected_at(file, attributes)?,
        Role::Taken(pattern) => checker.type_at(file, pattern)?,
        _ => None,
    };
    let Some(type_) = type_ else {
        return Ok(None);
    };
    let mut found = Vec::new();
    let mut parts = vec![type_];
    while let Some(part) = parts.pop() {
        match checker.property(&part, &name.text())? {
            Some(property) => found.extend(property.declarations),
            None if part.flags.has(types::UNION) => parts.extend(checker.parts(&part)?),
            None => {}
        }
    }
    // In `rows.map(x => ({ sequence: 1 }))` the compiler can infer the type from the object
    // itself. Its completion for that key also knows the property of the expected row.
    if matches!(Role::of(name), Role::Key(_))
        && found.as_slice() == [Handle::new(file, name.parent())]
        && let Proposed::By(property) = checker.proposed(file, name)?
    {
        found.extend(property.declarations);
    }
    Ok((!found.is_empty()).then_some(found))
}

/// `const { total } = cart` declares a variable and reads something else, which the search finds as well: a
/// property, or what a module exports.
fn is_taken(own: &[Handle]) -> bool {
    own.iter().any(|one| one.kind() == Kind::BINDING_ELEMENT)
}

/// Does `{ total }` stand for the value of what is declared here? Then it is a use, whatever the key means.
fn is_short_for(checker: Checker, file: &File, name: Node, own: &[Handle]) -> Reply<bool> {
    let entry = name.parent();
    if entry.kind() != Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
        return Ok(false);
    }
    let value = declarations(checker.shorthand_value(file, entry)?);
    Ok(value.iter().any(|one| own.contains(one)))
}

#[derive(PartialEq, Eq)]
enum Way {
    /// To what these override.
    Up,
    /// To what overrides them.
    Down,
}

/// Do these members override one of the others, or the other way round? Only those count that the repository declares.
fn family(checker: Checker, name: &str, own: &[Handle], there: &[Handle]) -> Reply<Option<Way>> {
    for (ones, others, way) in [(own, there, Way::Up), (there, own, Way::Down)] {
        for one in ones {
            let above = checker.overridden(one, name)?;
            let mut above = above.iter();
            if above.any(|one| others.contains(one) && checker.path(one.file()).is_some()) {
                return Ok(Some(way));
            }
        }
    }
    Ok(None)
}

/// Are these members of a class or an interface?
fn has_home(checker: Checker, own: &[Handle]) -> Reply<bool> {
    for one in own {
        let file = checker.file_by(one.file())?;
        if home(file.node(one)).is_missing() {
            return Ok(false);
        }
    }
    Ok(!own.is_empty())
}

/// `super.total`
fn is_of_super(name: Node) -> bool {
    matches!(Role::of(name), Role::Property(of) if of.kind() == Kind::SUPER_KEYWORD)
}

/// Does a name mean something that only has to do with a declaration, by what each of them declares?
fn is_related(checker: Checker, own: &[Handle], there: &[Handle]) -> Reply<bool> {
    let is_taken = is_taken(own);
    for other in there {
        let file = checker.file_by(other.file())?;
        let node = file.node(other);
        let is_key = OBJECTS.contains(&node.parent().kind());
        // `this.total = 1` in a JavaScript file declares a member, too.
        let is_member = is_member(node) || !home(node).is_missing();
        let is_member = is_member && !is_key;
        if own.contains(other) || !is_member && !is_taken {
            return Ok(false);
        }
    }
    Ok(!there.is_empty())
}

fn begin_of_word(node: Node, text: &SourceText) -> Option<usize> {
    if node.is_word() || node.is_quoted() {
        let name = node.text();
        let length = u32::try_from(name.encode_utf16().count()).unwrap();
        let begin = node.end() - u32::from(node.is_quoted()) - length;
        let passing = [Kind::IMPORT_SPECIFIER, Kind::EXPORT_SPECIFIER];
        let is_passed = name == "default" && passing.contains(&node.parent().kind());
        return (!is_passed).then(|| text.from_utf16(begin));
    }
    let from = text.from_utf16(node.begin());
    match node.kind() {
        Kind::THIS_KEYWORD | Kind::SUPER_KEYWORD => Some(text.from_utf16(node.word().start)),
        Kind::CONSTRUCTOR => Some(from + text.as_str()[from..].find("constructor")?),
        _ => None,
    }
}

#[test]
fn key_returned_by_a_mapped_callback() {
    use oma_code_core::Position;
    use oma_code_core::testing::Project;

    let project = Project::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"strict":true,"target":"ES2022"}}"#,
        ),
        (
            "a.ts",
            "type Row = { sequence: number };
type Result = { results: Row[] };
export async function run(xs: number[]): Promise<Result> {
  return { results: xs.map(x => ({ sequence: 1 })) };
}
type Log = { sequence: number };
",
        ),
    ]);
    let context = project.context();
    let disk = Disk::new(&context);
    let complete = Complete::load(&context, &disk);
    let at = |line, column| Place {
        path: ProjectPath::new("a.ts").unwrap(),
        at: Position::new(line, column).unwrap(),
    };
    let row = at(1, 14);
    let key = at(4, 36);
    let log = at(6, 14);
    let truth = complete.uses(&[&row, &log]);
    assert!(truth[0].uses.contains(&key) || complete.leads(&key, &row));
    assert!(!truth[1].uses.contains(&key) && !complete.leads(&key, &log));
}

#[test]
fn a_copy_is_the_same_name_in_the_same_pattern_of_the_same_project() {
    use oma_code_core::Position;
    use oma_code_core::testing::Project;

    let icon = "declare module '*.ico' {\nconst url: string;\nexport default url;\nexport const size: number;\n}";
    let folder = Project::new(&[
        ("tsconfig.json", r#"{"include":["a","b","icons.ts"]}"#),
        ("a/icon.d.ts", icon),
        ("b/icon.d.ts", &icon.replace("url", "path")),
        ("b/other.d.ts", &icon.replace("ico", "svg")),
        ("c/tsconfig.json", "{}"),
        ("c/icon.d.ts", icon),
        (
            "icons.ts",
            "import icon from './home.ico';\nconsole.log(icon);",
        ),
    ]);
    let context = folder.context();
    let disk = Disk::new(&context);
    let complete = Complete::load(&context, &disk);
    let at = |file: &str, line, column| Place {
        path: ProjectPath::new(file).unwrap(),
        at: Position::new(line, column).unwrap(),
    };
    let icon = at("icons.ts", 2, 13);
    for (file, is_it, is_copy) in [
        ("a/icon.d.ts", true, true),
        ("b/icon.d.ts", false, true),
        ("b/other.d.ts", false, false),
        ("c/icon.d.ts", false, false),
    ] {
        assert_eq!(complete.leads(&icon, &at(file, 2, 7)), is_it, "{file}");
        assert_eq!(
            complete.leads_to_a_copy(&icon, &at(file, 2, 7)),
            is_copy,
            "{file}"
        );
        assert!(!complete.leads_to_a_copy(&icon, &at(file, 4, 14)), "{file}");
    }
}
