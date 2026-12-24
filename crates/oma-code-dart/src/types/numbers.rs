//! What numbers calculate. The SDK declares it with `num`, and the language knows more: `1 + 1` is an `int`.

use super::classes::Look;
use super::{Ty, Types};
use crate::scope::class_of;
use crate::syntax::ast::{Kind, N, Ns};

/// What a number calculates with one other number.
const CALCULATES: [&str; 5] = ["+", "-", "*", "%", "remainder"];

impl<'a> Types<'_, 'a> {
    /// The type of `left + other` or `left.clamp(low, high)`. Nothing: these are not the numbers of the SDK.
    pub(super) fn of_numbers(
        &mut self,
        left: Ty<'a>,
        name: &'a str,
        others: &[N<'a>],
        node: N<'a>,
    ) -> Option<Ty<'a>> {
        let is_clamp = name == "clamp";
        if others.len() != 1 + usize::from(is_clamp) || !self.is_of_sdk(left, name, node) {
            return None;
        }
        let is_double = self.is_number(left, "double");
        if is_double && !is_clamp {
            return Some(self.of_core("double", &[]));
        }
        let others: Vec<Ty> = others.iter().map(|other| self.value(other)).collect();
        if let Some(&unknown) = others.iter().find(|ty| matches!(ty, Ty::Unknown(_))) {
            return Some(unknown);
        }
        let mut are = |class| {
            let mut others = others.iter();
            others.all(|&ty| !matches!(ty, Ty::Never) && self.is_number(ty, class))
        };
        let (are_int, are_double) = (are("int"), are("double"));
        let class = if are_int && self.is_number(left, "int") {
            "int"
        } else if are_double && is_double == is_clamp {
            "double"
        } else {
            "num"
        };
        Some(self.of_core(class, &[]))
    }

    /// The type that `left + …` or `left.clamp(…)` asks for behind it: `1` is a `double` in `double x = i + 1;`
    pub(super) fn wanted_by_number(
        &mut self,
        left: Ty<'a>,
        name: &'a str,
        node: N<'a>,
    ) -> Option<Ty<'a>> {
        if !self.is_of_sdk(left, name, node) {
            return None;
        }
        let whole = match node.kind {
            Kind::Assignment { target, .. } => self.taken_by(target),
            _ => self.expected(node),
        };
        if let unknown @ Ty::Unknown(_) = self.without_future(whole) {
            return Some(unknown);
        }
        let is_double = self.is_number(left, "double");
        let class = if self.takes_number(whole, "num") {
            "num"
        } else if self.takes_number(whole, "int") && self.is_number(left, "int") {
            "int"
        } else if self.takes_number(whole, "double") && is_double == (name == "clamp") {
            "double"
        } else {
            "num"
        };
        Some(self.of_core(class, &[]))
    }

    /// `1` is a `double` where only that fits.
    pub(super) fn whole_number(&mut self, node: N<'a>) -> Ty<'a> {
        let wanted = self.expected(node);
        if let unknown @ Ty::Unknown(_) = self.without_future(wanted) {
            return unknown;
        }
        let is_double = !self.takes_number(wanted, "int") && self.takes_number(wanted, "double");
        self.of_core(if is_double { "double" } else { "int" }, &[])
    }

    /// Does the SDK declare for numbers what this name means on `left`? An extension type of a number can have its own.
    fn is_of_sdk(&mut self, left: Ty<'a>, name: &'a str, node: N<'a>) -> bool {
        if name != "clamp" && !CALCULATES.contains(&name) {
            return false;
        }
        let Look::Found(member) = self.look(left, name, false, node) else {
            return false;
        };
        let class = member.found.first().and_then(|one| class_of(one));
        let mut classes = ["num", "int", "double"].into_iter();
        class.is_some_and(|class| classes.any(|name| self.is_core(class, name)))
    }

    /// Is every value of this type one of this class of numbers?
    fn is_number(&mut self, ty: Ty<'a>, class: &'static str) -> bool {
        let class = self.of_core(class, &[]);
        self.subtype(ty, class) == Some(true)
    }

    /// Can a number of this class go where a value of this type is wanted?
    fn takes_number(&mut self, wanted: Ty<'a>, class: &'static str) -> bool {
        let class = self.of_core(class, &[]);
        self.subtype(class, wanted) == Some(true)
    }
}

/// The parts of `left.remainder(other)` and `left.clamp(low, high)`.
pub(super) fn call_on_number<'a>(call: N<'a>) -> Option<(N<'a>, &'a str, Ns<'a>)> {
    let Kind::Call { callee, args, .. } = call.kind else {
        return None;
    };
    let Kind::Member { target, name, .. } = callee.kind else {
        return None;
    };
    let name = name.word();
    matches!(name, "clamp" | "remainder").then_some((target, name, args))
}
