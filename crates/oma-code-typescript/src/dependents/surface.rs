//! What a file of TypeScript or JavaScript takes from others, and what it shows to them.

use std::collections::BTreeSet;

use oma_code_core::ProjectPath;
use oma_code_core::dependents::{Brings, OBJECT, Shape, Surface};
use rustc_hash::FxHashSet as HashSet;
use tsrs_ast::{Kind as K, ModifierFlags};

use super::shape::{At, Drawing, Literal, access, bound, plain, root_of};
use super::uses::{MODULE, used};
use crate::disk::is_declaration;
use crate::engine::{Parsed, tried};
use crate::graph::is_script;

/// How the export without a name is called here. `export *` leaves it out.
const DEFAULT: &str = "default";

/// Reads a file. Nothing when the parser of the compiler fails at it.
pub fn read(path: &ProjectPath, text: &str) -> Option<Surface> {
    let parsed = tried("parse", || Parsed::read(path.as_str(), text)).ok()?;
    let read = || {
        let file = parsed.file;
        let is_module = file.external_module_indicator().is_some();
        let is_script = is_script(path.as_str());
        let mut reader = Reader {
            text,
            is_script,
            surface: Surface::default(),
        };
        // In a module without code everything can be imported.
        let holder = match is_module && is_declaration(path.as_str()) {
            true => Holder::Module,
            false => Holder::File,
        };
        let root = file.as_node();
        reader.statements(root.statements(), holder);
        if !is_module && is_script && file.common_js_module_indicator().is_some() {
            let whole = reader.draw(true, true, |drawing| drawing.all(root));
            reader.surface.declared.insert(OBJECT.to_owned(), whole);
            reader.show(OBJECT, OBJECT);
        } else if !is_module {
            reader
                .surface
                .everywhere
                .clone_from(&reader.surface.declared);
        }
        reader.finish()
    };
    tried("read", read).ok()
}

/// Who sees a declaration?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holder {
    /// Those who import it, when it has an `export`.
    File,
    /// Those who import it: `declare module "./cart"`.
    Module,
    /// Everybody: `declare global`.
    Everybody,
}

struct Reader<'t> {
    text: &'t str,
    is_script: bool,
    surface: Surface,
}

impl Reader<'_> {
    fn draw(&self, is_value: bool, is_type: bool, draw: impl FnOnce(&mut Drawing)) -> Shape {
        let mut drawing = Drawing::new(self.text, self.is_script);
        draw(&mut drawing);
        Shape {
            is_value,
            is_type,
            ..drawing.shape
        }
    }

    fn statements(&mut self, statements: &[At], holder: Holder) {
        // Of a function with several forms nobody sees the one with the body.
        let forms = statements.iter();
        let forms =
            forms.filter(|one| one.kind() == K::FunctionDeclaration && one.body().is_none());
        let forms: HashSet<_> = forms.filter_map(|one| one.name().map(plain)).collect();
        for node in statements {
            let is_hidden = node.kind() == K::FunctionDeclaration
                && node.body().is_some()
                && node.name().is_some_and(|name| forms.contains(plain(name)));
            used(*node, &mut self.surface.uses);
            if !is_hidden {
                self.statement(*node, holder);
            }
        }
        // `Page.title = "Cart"` says something about `Page`, wherever that stands.
        for node in statements {
            self.add_to(*node);
        }
    }

    fn statement(&mut self, node: At, holder: Holder) {
        match node.kind() {
            K::ImportDeclaration | K::JSImportDeclaration => self.import(node),
            K::ImportEqualsDeclaration => self.import_equals(node, holder),
            K::ExportDeclaration => self.export(node),
            K::ExportAssignment => self.export_value(node),
            K::VariableStatement => {
                let list = node.as_variable_statement().declaration_list;
                for one in list.as_variable_declaration_list().declarations.nodes() {
                    let mut names = Vec::new();
                    bound(one.as_variable_declaration().name, &mut names);
                    let shape = self.draw(true, false, |drawing| drawing.variable(*one));
                    for name in names {
                        self.declare(node, name, shape.clone(), holder);
                    }
                }
            }
            K::FunctionDeclaration => {
                let draw = |drawing: &mut Drawing| drawing.function(node, Literal::Wide);
                let shape = self.draw(true, false, draw);
                self.declare(node, node.name().map_or("", plain), shape, holder);
            }
            K::ClassDeclaration => {
                let shape = self.draw(true, true, |drawing| drawing.class(node));
                self.declare(node, node.name().map_or("", plain), shape, holder);
            }
            K::InterfaceDeclaration
            | K::TypeAliasDeclaration
            | K::JSTypeAliasDeclaration
            | K::EnumDeclaration => {
                let is_value = node.kind() == K::EnumDeclaration;
                let shape = self.draw(is_value, true, |drawing| drawing.type_(node));
                self.declare(node, node.name().map_or("", plain), shape, holder);
            }
            K::ModuleDeclaration => self.module(node, holder),
            _ => {}
        }
    }

    fn declare(&mut self, node: At, name: &str, shape: Shape, holder: Holder) {
        let name = if name.is_empty() { DEFAULT } else { name };
        if holder == Holder::Everybody {
            let known = self.surface.everywhere.entry(name.to_owned());
            return known.or_default().join(shape);
        }
        let flags = node.modifier_flags();
        if flags.intersects(ModifierFlags::Default) {
            self.show(DEFAULT, name);
        } else if holder == Holder::Module || flags.intersects(ModifierFlags::Export) {
            self.show(name, name);
        }
        let known = self.surface.declared.entry(name.to_owned());
        known.or_default().join(shape);
    }

    /// Others get `here` under this name.
    fn show(&mut self, name: &str, here: &str) {
        let exports = &mut self.surface.exports;
        exports.insert(name.to_owned(), here.to_owned());
    }

    fn brings(&mut self, path: &str, brings: Brings) {
        let imports = self.surface.imports.entry(path.to_owned());
        imports.or_default().insert(brings);
    }

    fn import(&mut self, node: At) {
        let import = node.as_import_declaration();
        let path = plain(import.module_specifier);
        let Some(clause) = import.import_clause else {
            return self.brings(path, Brings::Nothing);
        };
        let clause = clause.as_import_clause();
        if let Some(name) = clause.name {
            self.brings(path, one(DEFAULT, plain(name)));
        }
        let Some(names) = clause.named_bindings else {
            return;
        };
        match names.kind() {
            K::NamespaceImport => {
                let name = names.name().map_or("", plain);
                self.brings(path, Brings::Object(name.to_owned()));
            }
            _ => {
                if names.elements().is_empty() {
                    self.brings(path, Brings::Nothing);
                }
                for name in names.elements() {
                    let here = name.name().map_or("", plain);
                    let there = name.property_name().map_or(here, plain);
                    self.brings(path, one(there, here));
                }
            }
        }
    }

    /// `import cart = require("./cart")` and `import Total = Shop.Total`
    fn import_equals(&mut self, node: At, holder: Holder) {
        let import = node.as_import_equals_declaration();
        let (name, value) = (plain(import.name), import.module_reference);
        if value.kind() != K::ExternalModuleReference {
            let shape = self.draw(true, true, |drawing| drawing.all(value));
            return self.declare(node, name, shape, holder);
        }
        let path = value.expression().map_or("", plain);
        self.brings(path, Brings::Object(name.to_owned()));
        if node.modifier_flags().intersects(ModifierFlags::Export) {
            self.show(name, name);
        }
    }

    fn export(&mut self, node: At) {
        let export = node.as_export_declaration();
        let path = export.module_specifier.map(plain);
        let Some(names) = export.export_clause else {
            let but = BTreeSet::from([DEFAULT.to_owned()]);
            return self.brings(path.unwrap_or_default(), Brings::Names { but });
        };
        // What only passes through has no name that the code can use.
        let hidden = |name: &str| format!("export {name}");
        if names.kind() == K::NamespaceExport {
            let name = names.name().map_or("", plain);
            self.show(name, &hidden(name));
            return self.brings(path.unwrap_or_default(), Brings::Object(hidden(name)));
        }
        if names.elements().is_empty()
            && let Some(path) = path
        {
            self.brings(path, Brings::Nothing);
        }
        for name in names.elements() {
            let shown = name.name().map_or("", plain);
            let there = name.property_name().map_or(shown, plain);
            let hidden = if node.is_type_only() || name.is_type_only() {
                format!("export type {shown}")
            } else {
                hidden(shown)
            };
            match path {
                Some(path) => {
                    self.show(shown, &hidden);
                    self.brings(path, one(there, &hidden));
                }
                None => self.show(shown, there),
            }
        }
    }

    /// `export default cart` and `export = cart`
    fn export_value(&mut self, node: At) {
        let is_object = node.as_export_assignment().is_export_equals;
        let shown = if is_object { OBJECT } else { DEFAULT };
        let Some(value) = node.expression() else {
            return;
        };
        if value.kind() == K::Identifier {
            return self.show(shown, value.text());
        }
        let draw = |drawing: &mut Drawing| drawing.value(value, Literal::Here);
        let shape = self.draw(true, false, draw);
        self.surface.declared.insert(shown.to_owned(), shape);
        self.show(shown, shown);
    }

    fn module(&mut self, node: At, holder: Holder) {
        let (name, body) = (node.name(), node.body());
        let statements = body.map_or(&[][..], |body| match body.kind() {
            K::ModuleBlock => body.statements(),
            _ => &[],
        });
        if node.as_module_declaration().keyword == K::GlobalKeyword {
            return self.statements(statements, Holder::Everybody);
        }
        if name.is_some_and(|name| name.kind() == K::StringLiteral) {
            return self.statements(statements, Holder::Module);
        }
        // `namespace Shop.Parts { … }` has another one in place of statements.
        let inner = body.filter(|body| body.kind() == K::ModuleDeclaration);
        let mut reader = Reader {
            text: self.text,
            is_script: self.is_script,
            surface: Surface::default(),
        };
        reader.statements(statements, Holder::Module);
        inner
            .into_iter()
            .for_each(|inner| reader.module(inner, Holder::Module));
        let mut shape = Shape {
            is_type: true,
            ..Shape::default()
        };
        let declared = reader.surface.declared;
        for (name, part) in &declared {
            shape.text += &format!(" {name}{}", part.text);
            shape.uses.join(part.uses.clone());
            shape.members.insert(name.clone(), part.text.clone());
            shape.is_value |= part.is_value;
        }
        declared.keys().for_each(|name| shape.uses.remove(name));
        self.declare(node, name.map_or("", plain), shape, holder);
    }

    /// `Page.title = "Cart"` gives a function another property.
    fn add_to(&mut self, node: At) {
        let value = (node.kind() == K::ExpressionStatement).then(|| node.expression());
        let value = value
            .flatten()
            .filter(|value| value.kind() == K::BinaryExpression);
        let Some(value) = value.map(|value| value.as_binary_expression()) else {
            return;
        };
        let (left, is_given) = (value.left, value.operator_token.kind() == K::EqualsToken);
        if !is_given || left.kind() != K::PropertyAccessExpression {
            return;
        }
        let shape = self.draw(true, false, |drawing| {
            drawing.all(left);
            drawing.value(value.right.get(), Literal::Wide);
        });
        let whole = root_of(access(left).0).unwrap_or_default();
        if let Some(known) = self
            .surface
            .declared
            .get_mut(whole)
            .filter(|one| one.is_value)
        {
            known.text += &shape.text;
            known.uses.join(shape.uses);
        }
    }

    /// Adds the modules that the code loads where it uses them.
    fn finish(mut self) -> Surface {
        let declared = self.surface.declared.values().map(|shape| &shape.uses);
        let uses = declared
            .chain([&self.surface.uses])
            .flat_map(|uses| uses.iter());
        let paths = uses.filter_map(|(name, _)| name.strip_prefix(MODULE));
        let paths: BTreeSet<_> = paths.map(str::to_owned).collect();
        for path in paths {
            self.brings(&path, Brings::Object(format!("{MODULE}{path}")));
        }
        self.surface
    }
}

fn one(name: &str, here: &str) -> Brings {
    Brings::One {
        name: name.to_owned(),
        here: here.to_owned(),
    }
}
