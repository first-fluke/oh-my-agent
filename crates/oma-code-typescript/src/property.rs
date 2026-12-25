//! Properties for which one question to the compiler is not enough.

use crate::doubt::{is_function, is_inline};
use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, NoAnswer, Reply, Symbol, Type};
use crate::role::is_pattern;
use crate::tree::Node;

/// What a function says about an object that it is given, see [`Checker::bound`].
pub enum Bound {
    /// The object has to fit this type.
    By(Type),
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
    /// so what a key means stands in the constraint of `T`.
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
        let type_ = self.type_of(parameter)?;
        let Some(type_) = type_.filter(|one| one.flags.has(types::TYPE_PARAMETER)) else {
            return Ok(Bound::No);
        };
        Ok(self.constraint(&type_)?.map_or(Bound::No, Bound::By))
    }

    /// The type of what a pattern without a declaration takes apart: that of `cart` in `({ total } = cart)`. Nothing
    /// where only the compiler's own search knows it, for a part of a list and for `for ({ total } of carts)` with a
    /// type that is known. Where nobody knows the type of what stands there, it is that type.
    pub fn taken_apart(&self, file: &File, pattern: Node) -> Reply<Option<Type>> {
        let mut outer = pattern.parent();
        // In `({ cart: { total } = none } = shop)` there is another value for when the shop has no cart.
        if outer.kind() == Kind::BINARY_EXPRESSION && is_pattern(outer) {
            outer = outer.parent();
        }
        let is_open = |of: &Type| of.flags.has(types::ANY) || of.flags.has(types::UNKNOWN);
        match outer.kind() {
            Kind::BINARY_EXPRESSION => self.type_at(file, outer.child(Part::Right)),
            Kind::PROPERTY_ASSIGNMENT => {
                let Some(of) = self.taken_apart(file, outer.parent())? else {
                    return Ok(None);
                };
                // `({ cart: { total } } = JSON.parse(text))`: nobody knows what `cart` is.
                if is_open(&of) {
                    return Ok(Some(of));
                }
                let name = outer.child(Part::Name).text();
                if let Some(found) = self.property(&of, &name)? {
                    return self.type_of(&found);
                }
                // `Record<string, any>` has no property of that name, only `[name: string]: any`.
                let index = self.indexes(&of)?.into_iter().find(|one| one.fits(&name));
                Ok(index.map(|one| one.value_type))
            }
            // `[{ total }] = [JSON.parse(text)]` and `for ({ total } of JSON.parse(text))`: what stands there is
            // not known when the type of the list is not, or what it holds is not. A list can hold lists:
            // `[[JSON.parse(text)]]`, and `Object.entries(JSON.parse(text))` holds `[string, any]`.
            Kind::ARRAY_LITERAL_EXPRESSION | Kind::FOR_OF_STATEMENT => {
                let whole = match outer.kind() {
                    Kind::ARRAY_LITERAL_EXPRESSION => self.taken_apart(file, outer)?,
                    _ => self.type_at(file, outer.child(Part::Expression))?,
                };
                let Some(whole) = whole else {
                    return Ok(None);
                };
                if is_open(&whole) {
                    return Ok(Some(whole));
                }
                let mut layer = vec![whole];
                for _ in 0..3 {
                    let mut next = Vec::new();
                    for one in &layer {
                        next.extend(self.arguments(one)?);
                    }
                    layer = next;
                    if let Some(open) = layer.iter().find(|one| is_open(one)) {
                        return Ok(Some(open.clone()));
                    }
                }
                Ok(None)
            }
            _ => Ok(None),
        }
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

    /// What a key of `module.exports = { close, shut: close }` stands for.
    pub fn exported_by(&self, file: &File, entry: Node) -> Reply<Option<Symbol>> {
        let object = entry.parent();
        let holder = object.parent();
        let is_object = object.kind() == Kind::OBJECT_LITERAL_EXPRESSION;
        if !is_object
            || holder.kind() != Kind::BINARY_EXPRESSION
            || !is_exports(holder.child(Part::Left))
        {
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
