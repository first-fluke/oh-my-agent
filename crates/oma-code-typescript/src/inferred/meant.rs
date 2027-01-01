//! Which form of a function a call can mean. The compiler takes the first one that fits exactly, and that one can ask for less than the
//! one that somebody has meant.

use crate::pinned::{Kind, Part, types};
use crate::program::{Checker, File, Handle, Reply, Signature, Symbol, Type};
use crate::tree::Node;

use super::{Fit, Own, Placed, all, name_of};

/// A call, as far as it is about one of its values.
pub(super) struct Called<'n> {
    /// The form of the function that the compiler has taken.
    pub form: Signature,
    /// Those that can be meant, in the order in which the compiler tries them.
    pub forms: Vec<Signature>,
    pub placed: Placed<'n>,
}

impl Checker<'_> {
    /// What this value is given to, when somebody knows the function. It is noted in [`Own::is_led`] when only the compiler can say
    /// what is meant.
    pub(super) fn called_with<'n>(
        &self,
        call: Node<'n>,
        value: Node<'n>,
        own: Own,
    ) -> Reply<Option<Called<'n>>> {
        let is_tag = !call.child(Part::TagName).is_missing();
        let mut values = match is_tag {
            true => vec![Placed::default()],
            false => self.placed(own.file, call)?,
        };
        let mut all = values.iter();
        let place = all.position(|one| is_tag || one.value == Some(value));
        let (Some(place), Some(form)) = (place, self.called_at(own.file, call)?) else {
            return Ok(None);
        };
        let forms = self.forms(own.file, call, &values, values[place].first)?;
        let called = Called {
            form,
            forms,
            placed: values.swap_remove(place),
        };
        if self.is_led(&called, values.is_empty())? {
            own.is_led.set(true);
        }
        Ok(Some(called))
    }

    /// The forms of the function that is called here, in the order in which the compiler tries them, as far as they take all these
    /// values and something at this `place`.
    fn forms(
        &self,
        file: &File,
        call: Node,
        values: &[Placed],
        place: usize,
    ) -> Reply<Vec<Signature>> {
        let (name, with_new) = match call.kind() {
            Kind::CALL_EXPRESSION => (Part::Expression, &[false][..]),
            Kind::NEW_EXPRESSION => (Part::Expression, &[true][..]),
            Kind::TAGGED_TEMPLATE_EXPRESSION => (Part::Tag, &[false][..]),
            _ => (Part::TagName, &[false, true][..]),
        };
        // In `shop?.sell({ total: 1 })` it can be missing.
        let function = self.type_at(file, call.child(name))?;
        let function = function.map_or(Ok(Vec::new()), |of| self.something(&of))?;
        let Some(function) = self.either(&function)? else {
            return Ok(Vec::new());
        };
        let forms = all(with_new.iter().map(|one| self.signatures(&function, *one)))?;
        let sure = values.iter().rfind(|one| !one.is_open);
        let sure = sure.map_or(0, Placed::next);
        let count = sure + usize::from(values.last().is_some_and(|one| one.is_open));
        let (mut found, mut others) = (Vec::new(), Vec::new());
        for form in self.tried(forms.concat())? {
            if !self.takes_at(&form, place)? {
                continue;
            }
            let takes_all =
                self.needs(&form)? <= sure && self.takes_at(&form, count.saturating_sub(1))?;
            match takes_all {
                true => found.push(form),
                false => others.push(form),
            }
        }
        // Somebody can still be writing the call.
        Ok(if found.is_empty() { others } else { found })
    }

    /// Has the compiler to say what it would expect if the object said nothing itself? For `some([{ total: 1 }], isBig)` it looks
    /// for a form that fits exactly. When the cart of `isBig` can have more than the object, it goes past `some<T>(all: T[], by:
    /// (one: T) => boolean)` to `some<T extends object>(all: T, by: unknown)`, and that one asks for nothing. `is_only`: does the
    /// call give nothing else?
    fn is_led(&self, called: &Called, is_only: bool) -> Reply<bool> {
        let is_chosen = |form: &Signature| form.declaration == called.form.declaration;
        for form in called.forms.iter().take_while(|form| !is_chosen(form)) {
            // `freeze<T>(of: T)`: nobody else can say what the `T` is.
            let takes = self.taken_at(form, called.placed.first)?;
            let is_free = is_only && takes.flags.has(types::TYPE_PARAMETER);
            if !is_free && !self.type_parameters(form).is_empty() {
                return Ok(true);
            }
        }
        for parameter in self.type_parameters(&called.form) {
            // `query<T = Cart>(by: T)` says what is meant, too. For `then<A = T>` of the library it is only what comes out without a
            // function.
            if !self.is_built_in_type(&parameter)?
                && let Some(usual) = self.default_of(&parameter)?
                && !self.is_nothing(&usual)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Does this type say nothing about an object, like `{}`, `unknown` and `string`?
    fn is_nothing(&self, of: &Type) -> Reply<bool> {
        Ok(match of.flags.has(types::OBJECT) {
            true => {
                !self.has_properties(of)? && !self.has_signatures(of)? && self.mapped(of)?.is_none()
            }
            false => of.is_plain() || of.takes_all(),
        })
    }

    /// What the compiler would expect if the object said nothing itself.
    pub(super) fn alone(&self, own: Own, expected: Option<&Type>) -> Reply<Vec<Fit>> {
        let (itself, name) = (Handle::new(own.file, own.entry), name_of(own.entry));
        let expected = self.declared_in(expected.cloned(), &name)?;
        let is_kept = |one: &Symbol| one.declarations.contains(&itself);
        if !expected.is_empty() && !expected.iter().any(is_kept) {
            // The compiler has kept another object in its place.
            return Ok(Vec::new());
        }
        let said = self.said_alone(own.file, own.entry.parent())?;
        let fit = |property| Fit {
            property,
            is_certain: false,
            unseen: None,
        };
        let said = self.declared_in(said, &name)?;
        Ok(said.into_iter().map(fit).collect())
    }
}
