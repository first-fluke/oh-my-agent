//! What comes back from a function with several signatures: `find(one).total`.
//!
//! The compiler takes the first signature that fits. Something of which it knows no type fits everywhere. So when a package
//! is not there, or a config that says where an import leads, it can take the wrong one, and nothing shows that.

use oma_code_core::{ProjectPath, Why};

use super::{Judge, Verdict, taken_apart};
use crate::doubt::is_missing;
use crate::pinned::{Kind, Part};
use crate::program::{File, Reply, Signature, Symbol, Type};
use crate::role::Role;
use crate::tree::Node;
use crate::walk::{called, parameters, plain};

const CHOSEN: Verdict = Verdict::Open(
    Why::Missing,
    "the function has several signatures, and nobody knows which one this call takes",
);

/// A call, and whether somebody waits for what comes back.
struct Call<'t> {
    node: Node<'t>,
    is_awaited: bool,
}

impl<'t> Call<'t> {
    /// The one that gives this value.
    fn of(value: Node<'t>) -> Option<Self> {
        let mut node = plain(value);
        let is_awaited = node.kind() == Kind::AWAIT_EXPRESSION;
        if is_awaited {
            node = plain(node.child(Part::Expression));
        }
        (node.kind() == Kind::CALL_EXPRESSION).then_some(Self { node, is_awaited })
    }
}

/// Can this function be called with so many arguments?
fn has_room(function: Node, count: usize) -> bool {
    let has = |one: &Node, part| !one.child(part).is_missing();
    let is_endless = |one: &Node| has(one, Part::DotDotDotToken);
    let is_needed = |one: &Node| {
        !is_endless(one) && !has(one, Part::QuestionToken) && !has(one, Part::Initializer)
    };
    let all = || parameters(function);
    all().filter(is_needed).count() <= count
        && (count <= all().count() || all().any(|one| is_endless(&one)))
}

impl Judge<'_> {
    /// `verdict` is what the compiler says about the place that ends here.
    pub(super) fn chosen(&self, path: &ProjectPath, end: u32, verdict: Verdict) -> Reply<Verdict> {
        if !self.subject.is_member || !matches!(verdict, Verdict::Use | Verdict::Other) {
            return Ok(verdict);
        }
        let file = self.checker.file(path)?;
        let name = file.tree.name_at(end);
        let of = match Role::of(name) {
            Role::Property(of) => of,
            Role::Taken(pattern) => taken_apart(pattern),
            _ => return Ok(verdict),
        };
        let (mut can_be_it, mut can_be_other) = (false, false);
        for result in self.results(&file, of)? {
            let found = self.members(&result, &name.text())?;
            let mut is_it = false;
            for property in &found {
                is_it = is_it || self.is_it(property)?;
            }
            can_be_it |= is_it;
            // Code that somebody runs does not take a signature whose result has no such member.
            can_be_other |= !is_it && !found.is_empty();
        }
        let is_open = match verdict {
            Verdict::Use => can_be_other,
            _ => can_be_it,
        };
        Ok(if is_open { CHOSEN } else { verdict })
    }

    fn members(&self, of: &Type, name: &str) -> Reply<Vec<Symbol>> {
        self.checker
            .each(of, |part| self.checker.property(part, name))
    }

    /// All that a value can be, when it comes from a call of which nobody knows the signature.
    fn results(&self, file: &File, value: Node) -> Reply<Vec<Type>> {
        if let Some(call) = Call::of(value) {
            return self.results_of(file, &call);
        }
        let name = plain(value);
        if name.kind() == Kind::PROPERTY_ACCESS_EXPRESSION {
            // `find(one).cart`
            let mut types = Vec::new();
            for result in self.results(file, name.child(Part::Expression))? {
                for member in self.members(&result, &name.child(Part::Name).text())? {
                    types.extend(self.checker.type_of(&member)?);
                }
            }
            return Ok(types);
        }
        // `const cart = find(one);`. To ask the compiler costs more than to look for that.
        let is_given = || {
            let text = format!("{} = ", name.text());
            file.path
                .as_ref()
                .is_some_and(|path| self.checker.text(path).as_str().contains(&text))
        };
        if name.kind() != Kind::IDENTIFIER || !is_given() {
            return Ok(Vec::new());
        }
        let symbol = self.checker.symbol_at(file, name.end() - 1)?;
        let declarations = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        let [declared] = &declarations[..] else {
            return Ok(Vec::new());
        };
        if declared.kind() != Kind::VARIABLE_DECLARATION {
            return Ok(Vec::new());
        }
        let file = self.checker.file_by(declared.file())?;
        let variable = file.node(declared);
        match Call::of(variable.child(Part::Initializer)) {
            Some(call) if variable.child(Part::Type).is_missing() => self.results_of(&file, &call),
            _ => Ok(Vec::new()),
        }
    }

    fn results_of(&self, file: &File, call: &Call) -> Reply<Vec<Type>> {
        let function = self.checker.type_at(file, called(call.node))?;
        let forms = function.map(|function| self.checker.signatures(&function, false));
        let mut forms = forms.transpose()?.unwrap_or_default();
        if forms.len() > 1 {
            forms = self.with_room(forms, call.node)?;
        }
        if forms.len() < 2 || !self.is_given_unknown(file, call.node)? {
            return Ok(Vec::new());
        }
        let mut results = Vec::new();
        for form in &forms {
            let Some(result) = self.checker.result(form)? else {
                continue;
            };
            let awaited = match call.is_awaited {
                true => self.checker.arguments(&result)?.into_iter().next(),
                false => None,
            };
            results.push(awaited.unwrap_or(result));
        }
        Ok(results)
    }

    /// Those that can take as many arguments. The compiler leaves out the other ones before it looks at any type.
    fn with_room(&self, forms: Vec<Signature>, call: Node) -> Reply<Vec<Signature>> {
        let arguments = call.child(Part::Arguments);
        if arguments
            .children()
            .any(|one| one.kind() == Kind::SPREAD_ELEMENT)
        {
            return Ok(forms);
        }
        let count = arguments.children().count();
        let mut fitting = Vec::new();
        for form in forms {
            let has_room = match &form.declaration {
                Some(written) => {
                    has_room(self.checker.file_by(written.file())?.node(written), count)
                }
                None => true,
            };
            fitting.extend(has_room.then_some(form));
        }
        Ok(fitting)
    }

    /// Does a call get something of which the compiler has not found the type?
    fn is_given_unknown(&self, file: &File, call: Node) -> Reply<bool> {
        for one in call.child(Part::Arguments).below() {
            if one.kind() == Kind::IDENTIFIER
                && matches!(Role::of(one), Role::Name | Role::Property(_))
                && self
                    .checker
                    .type_at(file, one)?
                    .is_some_and(|of| is_missing(&of))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
