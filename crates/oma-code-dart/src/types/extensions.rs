//! Members that extensions give to a type.

use super::classes::{Look, Member};
use super::guess::Guess;
use super::written::type_params;
use super::{Ty, Types};
use crate::doubt::Doubt;
use crate::syntax::ast::{Kind, N};

/// An extension that fits a value.
struct Fit<'a> {
    extension: N<'a>,
    member: Member<'a>,
    /// What it stands on, for this value and for any.
    here: Ty<'a>,
    usual: Ty<'a>,
}

impl<'a> Types<'_, 'a> {
    /// The member that an extension gives a value of this type under a name. Every extension that the file sees is
    /// looked at.
    pub(super) fn extension(
        &mut self,
        ty: Ty<'a>,
        name: &'a str,
        writes: bool,
        from: N<'a>,
    ) -> Look<'a> {
        match ty {
            Ty::Unknown(doubt) => return Look::Unknown(doubt),
            // These are no values.
            Ty::Class(..) | Ty::Prefix(_) | Ty::Super(_) | Ty::Blank | Ty::Void => {
                return Look::Nobody;
            }
            Ty::Dynamic | Ty::Never => return Look::Nobody,
            _ => {}
        }
        let ask = self.ask(name, writes, from);
        let file = self.world.file_of(from);
        let mut doubt = None;
        let mut fits: Vec<Fit> = Vec::new();
        for &extension in self.project.extensions(file, super::classes::sign(name)) {
            let own = self.own_members(extension, ask);
            if own.is_empty() {
                continue;
            }
            match self.fit(extension, ty) {
                Ok(Some((here, usual, with))) => fits.push(Fit {
                    extension,
                    member: Member { found: own, with },
                    here,
                    usual,
                }),
                Ok(None) => {}
                Err(reason) => doubt = doubt.or(Some(reason)),
            }
        }
        if let Some(doubt) = doubt {
            return Look::Unknown(doubt);
        }
        let mut fits = fits.into_iter();
        let Some(mut best) = fits.next() else {
            return Look::Nobody;
        };
        for next in fits {
            match self.is_closer(&next, &best) {
                Some(true) => best = next,
                Some(false) => {}
                None => {
                    let text = "several extensions have a member {}";
                    return Look::Unknown(Doubt::undecided(text, name));
                }
            }
        }
        Look::Found(best.member)
    }

    /// Does an extension stand on a type that values of this type have? Then what it stands on here, what it stands on
    /// for any value, and its type arguments.
    fn fit(
        &mut self,
        extension: N<'a>,
        ty: Ty<'a>,
    ) -> Result<Option<(Ty<'a>, Ty<'a>, super::Sub<'a>)>, Doubt<'a>> {
        let on = self.this(extension);
        let params = type_params(extension);
        let usual = self.bounds(params);
        let usual = self.fill(on, self.pairs(params, usual));
        let mut guess = Guess::new(params);
        self.match_argument(on, ty, &mut guess);
        let with = self.finish(guess);
        let here = self.fill(on, with);
        let mut fits = self.subtype(ty, here);
        for &(param, arg) in with {
            if fits == Some(true)
                && matches!(param.kind, Kind::TypeParameter { bound: Some(_), .. })
            {
                let bound = self.bound(param);
                let bound = self.fill(bound, with);
                fits = self.subtype(arg, bound);
            }
        }
        match fits {
            Some(true) => Ok(Some((here, usual, with))),
            Some(false) => Ok(None),
            None => {
                let text = "nobody knows whether the extension {} fits here";
                Err(Doubt::undecided(text, extension.name()))
            }
        }
    }

    /// Does the language prefer the first one? Nothing: none of the two.
    fn is_closer(&mut self, one: &Fit<'a>, other: &Fit<'a>) -> Option<bool> {
        // An extension of the SDK gives way to any other.
        let of_sdk = |types: &Self, fit: &Fit<'a>| {
            let file = types.world.file_of(fit.extension);
            types.project.packages.in_sdk(types.world, file).is_some()
        };
        let (first, second) = (of_sdk(self, one), of_sdk(self, other));
        if first != second {
            return Some(second);
        }
        // The narrower type wins, and between equal ones that which is narrower for any value.
        for (a, b) in [(one.here, other.here), (one.usual, other.usual)] {
            match (self.subtype(a, b), self.subtype(b, a)) {
                (Some(true), Some(false)) => return Some(true),
                (Some(false), Some(true)) => return Some(false),
                (Some(true), Some(true)) => {}
                _ => return None,
            }
        }
        None
    }
}
