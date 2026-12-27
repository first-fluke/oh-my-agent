//! Properties for which one question to the compiler is not enough.

use crate::doubt::{is_function, is_inline};
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, NoAnswer, Reply, Symbol, Type};
use crate::role::{bare_key, is_pattern};
use crate::tree::Node;

/// What a function says about an object that it is given, see [`Checker::bound`].
pub enum Bound {
    /// The object has to fit this type.
    By(Type),
    /// The same, but not only this one: `cart: T & { note?: string }`.
    Partly(Type),
    /// It says nothing more than the type that is expected there.
    No,
    /// Nobody knows the function.
    Unknown,
}

/// What a key should be when the type that is expected there is made from the object itself.
pub enum Proposed {
    By(Symbol),
    /// Nothing but the object has it.
    No,
    Unknown,
}

/// See [`Proposed::Unknown`].
pub const UNSAID: &str = "the compiler does not say if anything else declares this key";

/// What a pattern without a declaration takes apart: `cart` in `({ total } = cart)`, together with
/// any default value such as `none` in `({ cart: { total } = none } = order)`.
#[derive(Default)]
pub struct Taken {
    /// Types taken apart directly: the right side or a property of it.
    pub exact: Vec<Type>,
    /// Types of default values, such as `none` in `({ cart: { total } = none } = order)`.
    pub defaults: Vec<Type>,
    /// Candidate element types from an enclosing list or `for-of` loop.
    pub loose: Vec<Type>,
    /// True when the pattern stands in a list, a `for-of` loop, or another container whose element
    /// type cannot be determined exactly without the compiler's own search.
    pub is_partial: bool,
}

impl Checker<'_> {
    /// The properties with this name in a type or in the parts of a union, as far as anything declares them.
    pub fn declared_in(&self, of: Option<Type>, name: &str) -> Reply<Vec<Symbol>> {
        let mut found = self.named_in(of, name)?;
        found.retain(|property| !property.declarations.is_empty());
        Ok(found)
    }

    /// The same with those that nobody declares, like `first` in `Record<"first", Cart>`.
    pub fn named_in(&self, of: Option<Type>, name: &str) -> Reply<Vec<Symbol>> {
        let Some(of) = of else {
            return Ok(Vec::new());
        };
        let is_open = |part: &Type| part.flags.has(types::ANY) || part.flags.has(types::UNKNOWN);
        let property = |part: &Type| match is_open(part) {
            true => Ok(None),
            false => self.property(part, name),
        };
        self.each(&of, property)
    }

    /// Has a type this name, although nobody declares it? A mapped type makes some, like `Record<Kind, Cart>`.
    pub fn makes(&self, of: &Type, name: &str) -> Reply<bool> {
        let parts = self.each(of, |part| {
            let without = [types::UNION, types::UNDEFINED, types::NULL];
            if without.iter().any(|flag| part.flags.has(*flag)) {
                return Ok(None);
            }
            // Both are asked at once.
            let (property, indexes) = (self.property(part, name), self.indexes(part));
            let is_made = property?.map(|property| property.declarations.is_empty());
            let mut indexes = indexes?.into_iter();
            let is_allowed =
                || indexes.any(|index| index.declaration.is_none() && index.fits(name));
            Ok(Some(is_made.unwrap_or_else(is_allowed)))
        })?;
        Ok(!parts.is_empty() && !parts.contains(&false))
    }

    /// `register({ total: 1 })` with `register<T extends Cart>(cart: T)`: the compiler makes `T` from the object,
    /// so what a key means stands in the constraint of `T`. The same with `cart: T & { note?: string }`.
    pub fn bound(&self, file: &File, object: Node) -> Reply<Bound> {
        let call = object.parent();
        let mut arguments = call.child(Part::Arguments).children();
        let Some(position) = arguments.position(|one| one == object) else {
            return Ok(Bound::No);
        };
        let Some(signature) = self.called_at(file, call)? else {
            return Ok(Bound::Unknown);
        };
        let parameters = self.written_parameters(&signature)?;
        let Some(parameter) = parameters.get(position).or(parameters.last()) else {
            return Ok(Bound::No);
        };
        let Some(type_) = self.type_of(parameter)? else {
            return Ok(Bound::No);
        };
        if type_.flags.has(types::TYPE_PARAMETER) {
            return Ok(self.constraint(&type_)?.map_or(Bound::No, Bound::By));
        }
        if type_.flags.has(types::INTERSECTION) {
            let mut parts = self.parts(&type_)?;
            parts.retain(|part| part.flags.has(types::TYPE_PARAMETER));
            for part in parts {
                if let Some(bound) = self.constraint(&part)? {
                    return Ok(Bound::Partly(bound));
                }
            }
        }
        Ok(Bound::No)
    }

    /// What a pattern without a declaration takes apart: that of `cart` in `({ total } = cart)`, and any
    /// default value such as `none` in `({ cart: { total } = none } = order)`. For a part of a list and
    /// for `for ({ total } of carts)` the element types stay `loose` and `is_partial` is set.
    pub fn taken_apart(&self, file: &File, pattern: Node) -> Reply<Taken> {
        let mut outer = pattern.parent();
        let mut default = None;
        // In `({ cart: { total } = none } = shop)` there is another value for when the shop has no cart.
        if outer.kind() == Kind::BINARY_EXPRESSION
            && outer.child(Part::Left) == pattern
            && is_pattern(outer)
        {
            default = self.type_at(file, outer.child(Part::Right))?;
            outer = outer.parent();
        }
        let mut taken = match outer.kind() {
            Kind::BINARY_EXPRESSION => Taken {
                exact: self
                    .type_at(file, outer.child(Part::Right))?
                    .into_iter()
                    .collect(),
                ..Taken::default()
            },
            Kind::PROPERTY_ASSIGNMENT => {
                let parent = self.taken_apart(file, outer.parent())?;
                let raw = outer.child(Part::Name);
                let key = bare_key(outer);
                let is_dynamic = raw.kind() == Kind::COMPUTED_PROPERTY_NAME
                    && !key.is_quoted()
                    && key.kind() != Kind::NUMERIC_LITERAL;
                if is_dynamic {
                    let mut loose = Vec::new();
                    let all = parent
                        .exact
                        .iter()
                        .chain(&parent.defaults)
                        .chain(&parent.loose);
                    for of in all {
                        loose.extend(self.any_index_of(of)?);
                    }
                    Taken {
                        exact: Vec::new(),
                        defaults: Vec::new(),
                        loose,
                        is_partial: true,
                    }
                } else {
                    let name = key.text();
                    let mut exact = Vec::new();
                    let mut defaults = Vec::new();
                    let mut loose = Vec::new();
                    let mut is_partial = parent.is_partial;
                    for of in &parent.exact {
                        let (direct, from_parts) = self.property_of(of, &name)?;
                        exact.extend(direct);
                        if !from_parts.is_empty() {
                            is_partial = true;
                            loose.extend(from_parts);
                        }
                    }
                    for of in &parent.defaults {
                        let (direct, from_parts) = self.property_of(of, &name)?;
                        defaults.extend(direct);
                        defaults.extend(from_parts);
                    }
                    for of in &parent.loose {
                        let (direct, from_parts) = self.property_of(of, &name)?;
                        loose.extend(direct);
                        loose.extend(from_parts);
                    }
                    Taken {
                        exact,
                        defaults,
                        loose,
                        is_partial,
                    }
                }
            }
            Kind::SPREAD_ELEMENT => self.taken_apart(file, outer.parent())?,
            // `[{ total }] = [JSON.parse(text)]` and `for ({ total } of JSON.parse(text))`: expand
            // unions and look one level into each list or iterable (nested lists recurse here).
            Kind::ARRAY_LITERAL_EXPRESSION | Kind::FOR_OF_STATEMENT => {
                let whole = match outer.kind() {
                    Kind::ARRAY_LITERAL_EXPRESSION => {
                        let parent = self.taken_apart(file, outer)?;
                        parent
                            .exact
                            .into_iter()
                            .chain(parent.defaults)
                            .chain(parent.loose)
                            .collect()
                    }
                    _ => self
                        .type_at(file, outer.child(Part::Expression))?
                        .into_iter()
                        .collect(),
                };
                Taken {
                    exact: Vec::new(),
                    defaults: Vec::new(),
                    loose: self.elements_of(whole)?,
                    is_partial: true,
                }
            }
            _ => Taken {
                is_partial: true,
                ..Taken::default()
            },
        };
        taken.defaults.extend(default);
        Ok(taken)
    }

    /// Expands unions and intersections into their parts.
    fn flatten(&self, types: Vec<Type>) -> Reply<Vec<Type>> {
        let mut out = Vec::new();
        let mut layer = types;
        for _ in 0..8 {
            if layer.is_empty() {
                break;
            }
            let mut next = Vec::new();
            for one in layer {
                if one.flags.has(types::UNION) || one.flags.has(types::INTERSECTION) {
                    next.extend(self.parts(&one)?);
                } else {
                    out.push(one);
                }
            }
            layer = next;
        }
        out.extend(layer);
        Ok(out)
    }

    /// The types of property `name` on `of`. Returns `(direct, from_parts)`: `direct` when `of`
    /// itself has the property (or is `any`/`unknown` or an index signature), and `from_parts` when
    /// `of` is a union that only has the property on some of its parts (e.g. `{ cart: any } | undefined`).
    fn property_of(&self, of: &Type, name: &str) -> Reply<(Vec<Type>, Vec<Type>)> {
        // `({ cart: { total } } = JSON.parse(text))`: nobody knows what `cart` is.
        if is_open(of) {
            return Ok((vec![of.clone()], Vec::new()));
        }
        if let Some(found) = self.property(of, name)?
            && let Some(type_) = self.type_of(&found)?
        {
            return Ok((vec![type_], Vec::new()));
        }
        if of.flags.has(types::UNION) {
            let from_parts = self.each(of, |part| {
                if is_open(part) {
                    return Ok(Some(part.clone()));
                }
                if part.flags.has(types::UNION) {
                    return Ok(None);
                }
                if let Some(found) = self.property(part, name)? {
                    return self.type_of(&found);
                }
                let index = self.indexes(part)?.into_iter().find(|one| one.fits(name));
                Ok(index.map(|one| one.value_type))
            })?;
            return Ok((Vec::new(), from_parts));
        }
        // `Record<string, any>` has no property of that name, only `[name: string]: any`.
        let index = self.indexes(of)?.into_iter().find(|one| one.fits(name));
        Ok((
            index.map(|one| one.value_type).into_iter().collect(),
            Vec::new(),
        ))
    }

    /// Values behind any index signature of a type (or `any`/`unknown` itself), expanding unions.
    fn any_index_of(&self, of: &Type) -> Reply<Vec<Type>> {
        let mut out = Vec::new();
        for part in self.flatten(vec![of.clone()])? {
            if is_open(&part) {
                out.push(part);
            } else {
                let indexes = self.indexes(&part)?;
                out.extend(indexes.into_iter().map(|one| one.value_type));
            }
        }
        Ok(out)
    }

    /// Candidate element types one level inside a list or iterable, expanding unions and intersections.
    fn elements_of(&self, whole: Vec<Type>) -> Reply<Vec<Type>> {
        let mut found = Vec::new();
        let mut next = Vec::new();
        for one in self.flatten(whole)? {
            if is_open(&one) {
                found.push(one);
            } else {
                next.extend(self.arguments(&one)?);
            }
        }
        found.extend(self.flatten(next)?);
        Ok(found)
    }

    /// `const carts: Cart[] = totals.map((total) => ({ total }))`: the type that the compiler expects of the object
    /// is the one of the object. What it proposes for the key leaves that out.
    pub fn proposed(&self, file: &File, name: Node) -> Reply<Proposed> {
        // In front of the name it takes the end of a comment for what stands there.
        let found = match self.proposed_at(file, name.word().end) {
            // In a `switch` it wants to propose the cases that are missing, too, and fails. Everywhere else it fails
            // only when it knows no key.
            Err(NoAnswer::Failed(_)) => {
                let mut above = name.above();
                let is_in_switch = above.any(|outer| outer.kind() == Kind::CASE_BLOCK);
                return Ok(if is_in_switch {
                    Proposed::Unknown
                } else {
                    Proposed::No
                });
            }
            found => found?,
        };
        let mut found = found.into_iter();
        let found = found.find(|symbol| symbol.name == name.text());
        Ok(found.map_or(Proposed::No, Proposed::By))
    }

    /// What a name means that is found by itself. `this` in `listen(function () { this.total; })` can be a
    /// parameter that whoever takes the function has named. The compiler knows it only after a look at the function.
    pub fn named_at(&self, file: &File, name: Node) -> Reply<Option<Symbol>> {
        if name.kind() == Kind::THIS_KEYWORD {
            let mut functions = name.above().filter(|outer| is_function(*outer));
            let function = functions.find(|one| one.kind() != Kind::ARROW_FUNCTION);
            if let Some(function) = function.filter(|function| is_inline(*function)) {
                self.type_at(file, function)?;
            }
        }
        self.symbol_at(file, name.end() - 1)
    }

    /// What a key of `module.exports = { close, shut: close }` stands for, and one of `export = { close }`.
    pub fn exported_by(&self, file: &File, entry: Node) -> Reply<Option<Symbol>> {
        let object = entry.parent();
        let holder = object.parent();
        let is_object = object.kind() == Kind::OBJECT_LITERAL_EXPRESSION;
        let is_exported = match holder.kind() {
            Kind::BINARY_EXPRESSION => is_exports(holder.child(Part::Left)),
            // With `export default { close }` it is no name of the module.
            _ => holder.is_export_equals(),
        };
        if !is_object || !is_exported {
            return Ok(None);
        }
        let value = entry.child(Part::Initializer);
        match entry.kind() {
            Kind::SHORTHAND_PROPERTY_ASSIGNMENT => self.shorthand_value(file, entry),
            _ if value.kind() == Kind::IDENTIFIER => self.symbol_at(file, value.end() - 1),
            _ => Ok(None),
        }
    }
}

/// `module.exports` or `exports`
pub fn is_exports(left: Node) -> bool {
    let name = left.child(Part::Name);
    let name = if name.is_missing() { left } else { name };
    name.text() == "exports"
}

fn is_open(of: &Type) -> bool {
    of.flags.has(types::ANY) || of.flags.has(types::UNKNOWN)
}
