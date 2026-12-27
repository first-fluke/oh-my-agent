//! What a Python module gives to other files. A function contributes its
//! decorators and signature. Its body can use an import without passing it on.

use std::collections::BTreeSet;
use std::ops::Range;

use oma_code_core::dependents::{Brings, Shape, Surface, Taken, Uses};
use rustc_hash::FxHashSet as HashSet;

use super::child_module;
use crate::influence::KEYWORDS;
use crate::scopes::{Blocks, Scope};
use crate::tokens::{Kind, Role, Tokens, in_name};

/// A changed file needs only its declarations. In each importer we also
/// need the uses in function bodies and their local imports.
pub fn read(tokens: &Tokens, with_uses: bool) -> Option<Surface> {
    if !tokens.is_sound() {
        return None;
    }
    let mut all = Surface::default();
    let blocks = Blocks::new(tokens);
    let mut names = HashSet::default();
    let mut star = false;
    let mut depth = 1;
    for import in tokens.imports() {
        let scopes = blocks.around(import.all.start);
        let at_module = scopes == [Scope::Module];
        let local = scopes
            .iter()
            .any(|scope| matches!(scope, Scope::Function(_)));
        if !with_uses && local {
            continue;
        }
        let module = tokens.module(import);
        if import.star {
            star = true;
            let brings = all.imports.entry(module).or_default();
            brings.insert(Brings::All {
                but: BTreeSet::new(),
            });
            if at_module {
                brings.insert(Brings::Names {
                    but: BTreeSet::new(),
                });
            }
            continue;
        }
        for (parts, alias) in &import.names {
            let here = tokens.text(alias.unwrap_or(parts[0]));
            names.insert(here);
            if at_module {
                all.exports.insert(here.to_owned(), here.to_owned());
            } else if !local && let Some(class) = outer_class(tokens, &scopes) {
                let mut shape = Shape {
                    text: format!(" {module} {}", tokens.text(parts[0])),
                    ..Shape::default()
                };
                shape.uses.add(here, Taken::All);
                show(&mut all, Some(class), here, shape);
            }
            let object = Brings::Object(here.to_owned());
            if import.is_from() {
                // 'from shop import cart' can take a declaration or a submodule.
                let name = tokens.text(parts[0]);
                let one = Brings::One {
                    name: name.to_owned(),
                    here: here.to_owned(),
                };
                all.imports.entry(module.clone()).or_default().insert(one);
                all.imports
                    .entry(child_module(&module, name))
                    .or_default()
                    .insert(object);
            } else {
                if alias.is_none() {
                    depth = depth.max(parts.len());
                }
                let mut name = String::new();
                for part in parts {
                    if !name.is_empty() {
                        if alias.is_some() {
                            all.imports
                                .entry(name.clone())
                                .or_default()
                                .insert(Brings::Nothing);
                        }
                        name.push('.');
                    }
                    name += tokens.text(*part);
                    // 'import shop.cart' gives both 'shop' and 'shop.cart'.
                    if alias.is_none() {
                        all.imports
                            .entry(name.clone())
                            .or_default()
                            .insert(Brings::Object(name.clone()));
                        if at_module && name != here {
                            let package = all.declared.entry(here.to_owned()).or_default();
                            package.uses.add(&name, Taken::All);
                        }
                    }
                }
                if alias.is_some() {
                    all.imports.entry(name).or_default().insert(object);
                }
            }
        }
    }
    if with_uses {
        for load in tokens.loaded() {
            for module in &load.modules {
                let name = format!("load {module}");
                all.uses.add(&name, Taken::All);
                all.imports
                    .entry(module.clone())
                    .or_default()
                    .insert(Brings::Object(name));
            }
        }
    }
    let mut at = 0;
    while at < tokens.len() {
        let statement = tokens.around(at);
        at = statement.end + 1;
        if with_uses {
            for token in statement.clone() {
                if star
                    || names.contains(tokens.text(token))
                    || tokens.kind(token) == Some(Kind::Text)
                {
                    used(tokens, token, depth, &mut all.uses);
                }
            }
        }
        declare(tokens, &blocks, &mut all, statement, depth);
    }
    Some(all)
}

/// A name in a type between quotes counts too. Keep the part of a module
/// that is used, so a change to cart.count need not reach cart.total.
fn used(tokens: &Tokens, at: usize, depth: usize, uses: &mut Uses) {
    match tokens.kind(at) {
        Some(Kind::Text) if quoted_type(tokens, at) => {
            let text = &tokens.source().as_str()[tokens.content(at)];
            for name in text.split(|c| !in_name(c)).filter(|name| !name.is_empty()) {
                uses.add(name, Taken::All);
            }
        }
        Some(Kind::Name)
            if tokens.role_of(at) == Role::Name && !KEYWORDS.contains(&tokens.text(at)) =>
        {
            if !tokens.is(at + 1, ".") {
                uses.add(tokens.text(at), Taken::All);
                return;
            }
            let mut name = tokens.text(at).to_owned();
            let mut here = at;
            for _ in 0..depth {
                if !tokens.is(here + 1, ".") || tokens.kind(here + 2) != Some(Kind::Name) {
                    uses.add(&name, Taken::All);
                    return;
                }
                let part = tokens.text(here + 2);
                uses.add(&name, Taken::part(part));
                name.push('.');
                name += part;
                here += 2;
            }
        }
        _ => {}
    }
}

/// Check a subscript at its opening bracket. Looking back from each
/// string in a long list would visit all its earlier elements every time.
fn quoted_type(tokens: &Tokens, at: usize) -> bool {
    let open = tokens.bracket(at).filter(|open| tokens.is(*open, "["));
    tokens.is_in_type(open.unwrap_or(at))
}

fn outer_class<'t>(tokens: &'t Tokens, scopes: &[Scope]) -> Option<&'t str> {
    scopes.iter().rev().find_map(|scope| match scope {
        Scope::Class(at) => Some(tokens.text(at + 1)),
        _ => None,
    })
}

/// The public part of one statement. A method or field belongs to the
/// outermost class and changes what those who import the class see.
fn declare(
    tokens: &Tokens,
    blocks: &Blocks,
    all: &mut Surface,
    statement: Range<usize>,
    depth: usize,
) {
    let Range { mut start, end } = statement;
    while start < end {
        let scopes = blocks.around(start);
        let class = outer_class(tokens, &scopes);
        let in_function = scopes
            .iter()
            .any(|scope| matches!(scope, Scope::Function(_)));
        let head = start + usize::from(tokens.is(start, "async"));
        let block = matches!(tokens.text(head), "class" | "def");
        if block {
            let Some(colon) = tokens.end_of_part(head, &[":"]) else {
                return;
            };
            if !in_function {
                let name = tokens.text(head + 1);
                let from = tokens.decorators(head + 1).start;
                let mut shape = signature(tokens, from..colon + 1, depth);
                shape.is_type = tokens.is(head, "class");
                // A call of an async generator gives an iterator.
                if tokens.is(start, "async")
                    && tokens.inside(start).any(|at| {
                        tokens.is(at, "yield")
                            && blocks.around(at).first() == Some(&Scope::Function(start))
                    })
                {
                    shape.text += " yield";
                }
                show(all, class, name, shape);
            }
            start = colon + 1;
            continue;
        }
        if tokens.import_at(start).is_some() || tokens.is(start, "@") {
            return;
        }
        // The attribute assigned by a method is visible on instances,
        // even when the class body has no declaration for it.
        if in_function {
            let [Scope::Function(method), Scope::Class(_), ..] = scopes.as_slice() else {
                return;
            };
            if !tokens.is(start + 1, ".") {
                return;
            }
            let parameters = tokens.end_of_part(*method, &["("]);
            if parameters.is_none_or(|open| !tokens.is(open + 1, tokens.text(start))) {
                return;
            }
            start += 2;
        }
        let is_alias = tokens.is(start, "type") && tokens.kind(start + 1) == Some(Kind::Name);
        let name = start + usize::from(is_alias);
        if tokens.kind(name) != Some(Kind::Name) || KEYWORDS.contains(&tokens.text(name)) {
            return;
        }
        let Some(sign) = tokens.end_of_part(name, &[":", "="]) else {
            return;
        };
        if sign != name + 1 && !is_alias && !tokens.is(name + 1, ",") {
            return;
        }
        // With a written type only the presence of a default matters to a dataclass.
        // An alias or an unparameterized qualifier still gets its type from the value.
        let mut last = end;
        if tokens.is(sign, ":")
            && let Some(equal) = tokens.end_of_part(sign, &["="])
            && !needs_value(tokens, equal - 1)
        {
            last = equal + 1;
        }
        let mut shape = signature(tokens, start..last, depth);
        shape.is_type = is_alias;
        for at in name..sign {
            if tokens.kind(at) == Some(Kind::Name) && tokens.bracket(at).is_none() {
                show(all, class, tokens.text(at), shape.clone());
            }
        }
        return;
    }
}

/// The last word also covers qualified annotations such as typing_extensions.TypeAlias.
/// Final[int] and ClassVar[int] end in a bracket and already give the type.
fn needs_value(tokens: &Tokens, last: usize) -> bool {
    let marker = |word: &str| matches!(word, "TypeAlias" | "Final" | "ClassVar");
    let word = tokens.text(last);
    if marker(word) {
        return true;
    }
    if tokens.kind(last) != Some(Kind::Name) {
        return false;
    }
    tokens.imports().iter().any(|import| {
        import.is_from()
            && matches!(
                tokens.module(import).as_str(),
                "typing" | "typing_extensions"
            )
            && import.names.iter().any(|(parts, alias)| {
                alias.is_some_and(|at| tokens.is(at, word)) && marker(tokens.text(parts[0]))
            })
    })
}

fn signature(tokens: &Tokens, range: Range<usize>, depth: usize) -> Shape {
    let mut shape = Shape {
        is_value: true,
        ..Shape::default()
    };
    for at in range {
        shape.text.push(' ');
        shape.text += tokens.text(at);
        used(tokens, at, depth, &mut shape.uses);
    }
    shape
}

fn show(all: &mut Surface, class: Option<&str>, name: &str, mut shape: Shape) {
    let outer = class.unwrap_or(name);
    if class.is_some() {
        shape.members.insert(name.to_owned(), shape.text.clone());
        shape.is_type = false;
    } else {
        all.exports.insert(outer.to_owned(), outer.to_owned());
    }
    all.declared
        .entry(outer.to_owned())
        .or_default()
        .join(shape);
}
