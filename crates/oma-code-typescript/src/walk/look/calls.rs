//! Calls and tests: which functions can be meant, what decides between them, and what they say about a value.

use super::forms::{Form, Forms, called};
use super::{FUNCTIONS, Look, SIGNATURES, TYPES, VALUES, extended, is_script, plain};
use crate::class::is_class;
use crate::pinned::{self, Kind, Part, types};
use crate::program::{Handle, Reply, Symbol, Type};
use crate::tree::Node;
use crate::walk::guards::{asserting, is_constructor, way};
use crate::walk::{Choice, Lack, Step};

/// What a declaration is for somebody who calls it.
enum Callable {
    Form(Form),
    /// A value. Its type says how it can be called.
    Value,
    No,
}

impl<'l> Look<'l, '_> {
    pub fn calling(&mut self, call: Node<'l>) {
        let function = called(call);
        let is_require = function.text() == "require" && is_script(&self.file.key);
        if function.kind() != Kind::IMPORT_KEYWORD && !is_require {
            return self.go(Step::Call, call);
        }
        let path = call.child(Part::Arguments).children().next();
        if let Some(path) = path.filter(|path| path.is_quoted()) {
            self.go(Step::Module, path);
        }
    }

    /// The names in what is called. The type of the function itself does not matter, only what it returns.
    pub fn function(&mut self, function: Node<'l>) {
        match function.kind() {
            Kind::IDENTIFIER => {
                self.go(Step::Called, function);
                self.tested(function);
            }
            Kind::PROPERTY_ACCESS_EXPRESSION => {
                self.names(function.child(Part::Expression));
                self.go(Step::Called, function.child(Part::Name));
            }
            _ => self.names(function),
        }
    }

    pub fn call(&mut self, call: Node<'l>) -> Reply<()> {
        self.function(called(call));
        let written = call.child(Part::TypeArguments);
        self.names(written);
        let forms = self.forms(call)?;
        if forms.is_open(written, Form::is_echo) && !forms.is_same() {
            self.choose(Choice::Here);
            self.takes(&forms);
            self.given(call, call.missing());
            self.fits(call, &forms)?;
        }
        Ok(())
    }

    /// What these functions take.
    pub fn takes(&mut self, forms: &Forms) {
        let handles = forms.all.iter().map(Form::handle);
        self.on(handles.map(Step::Parameters));
    }

    /// Goes on at these steps. In the library there is nothing to find: everything there is loaded.
    pub fn on(&mut self, steps: impl Iterator<Item = Step>) {
        let steps = steps.filter(|step| !self.checker.is_library(step.at().file()));
        self.seen.next.extend(steps);
    }

    /// What is given to a function, except for one of the values.
    pub fn given(&mut self, call: Node<'l>, except: Node<'l>) {
        for value in call.child(Part::Arguments).children() {
            if value != except {
                self.names(value);
            }
        }
        // sql`${table}`
        if call.kind() == Kind::TAGGED_TEMPLATE_EXPRESSION {
            let spans = call.below().filter(|node| {
                node.kind() == Kind::TEMPLATE_SPAN && node.parent().parent() == call
            });
            for value in spans.map(|span| span.child(Part::Expression)) {
                if value != except {
                    self.names(value);
                }
            }
        }
    }

    /// The functions that a call or a tag can mean. Nothing when nobody knows what it calls.
    pub fn forms(&mut self, call: Node<'l>) -> Reply<Forms> {
        let function = called(call);
        self.seen.is_typed |= function.kind() != Kind::IDENTIFIER;
        let mut forms = Forms::default();
        let symbol = self.symbol(function)?;
        for one in symbol.iter().flat_map(|symbol| &symbol.declarations) {
            match self.form(one)? {
                Callable::Form(form) => forms.all.push(form),
                Callable::Value => return self.signed(call),
                Callable::No => {}
            }
        }
        match symbol {
            None if !function.is_word() => self.signed(call),
            _ => Ok(forms),
        }
    }

    /// The same by the type of what is called: `const run: Runner = …`, `load()(cart)`.
    fn signed(&mut self, call: Node<'l>) -> Reply<Forms> {
        self.seen.is_typed = true;
        let with_new = match call.kind() {
            Kind::CALL_EXPRESSION | Kind::TAGGED_TEMPLATE_EXPRESSION => &[false][..],
            Kind::NEW_EXPRESSION | Kind::EXPRESSION_WITH_TYPE_ARGUMENTS => &[true],
            _ => &[false, true],
        };
        let type_ = self.checker.type_at(self.file, called(call))?;
        let parts = match type_ {
            Some(type_) if type_.flags.has(types::UNION) => self.checker.parts(&type_)?,
            type_ => type_.into_iter().collect(),
        };
        let mut forms = Forms::default();
        for part in &parts {
            for with_new in with_new {
                for one in self.checker.signatures(part, *with_new)? {
                    let form = one.declaration.as_ref().map(|one| self.form(one));
                    match form.transpose()? {
                        Some(Callable::Form(form)) => forms.all.push(form),
                        _ => forms.has_more = true,
                    }
                }
            }
        }
        Ok(forms)
    }

    fn form(&self, declared: &Handle) -> Reply<Callable> {
        let is_type = |kind| {
            let classes = [Kind::CLASS_DECLARATION, Kind::CLASS_EXPRESSION];
            (TYPES.contains(&kind) || kind == Kind::MODULE_DECLARATION) && !classes.contains(&kind)
        };
        if is_type(declared.kind()) {
            return Ok(Callable::No);
        }
        let file = self.checker.file_by(declared.file())?;
        let mut node = file.tree.node(declared.index());
        if VALUES.contains(&node.kind()) {
            let type_ = node.child(Part::Type);
            node = match type_.is_missing() {
                true => plain(node.child(Part::Initializer)),
                false => type_,
            };
        }
        let kind = node.kind();
        let is_getter = [Kind::GET_ACCESSOR, Kind::SET_ACCESSOR].contains(&kind);
        let is_function = FUNCTIONS.contains(&kind) || SIGNATURES.contains(&kind);
        Ok(match is_class(node) || is_function && !is_getter {
            true => Callable::Form(Form::new(&file, node)),
            false => Callable::Value,
        })
    }

    pub fn parameters(&mut self, function: Node<'l>) -> Reply<()> {
        if !is_class(function) {
            for one in function.children() {
                match one.kind() {
                    Kind::TYPE_PARAMETER => self.names(one),
                    Kind::PARAMETER if one.child(Part::Type).is_missing() => {
                        self.names(one.child(Part::Initializer));
                    }
                    Kind::PARAMETER => self.names(one.child(Part::Type)),
                    _ => {}
                }
            }
            return Ok(());
        }
        let members = function.children();
        let makers: Vec<_> = members
            .filter(|one| one.kind() == Kind::CONSTRUCTOR)
            .collect();
        if makers.len() > 1 {
            self.choose(Choice::Here);
        }
        for maker in &makers {
            self.go(Step::Parameters, *maker);
        }
        if makers.is_empty() {
            // Then it has that of the class above.
            for base in extended(function) {
                self.names(base);
                let forms = self.forms(base)?;
                self.takes(&forms);
            }
        }
        Ok(())
    }

    /// A test that something depends on. As long as something in it is missing, nobody knows what it says.
    pub fn test(&mut self, test: Node<'l>) -> Reply<()> {
        let is_call = test.kind() != Kind::BINARY_EXPRESSION;
        // `ok(shape instanceof Derived)` says it only when `ok` does.
        let calls = [is_call.then_some(test), asserting(test)];
        let mut asked = Vec::new();
        for call in calls.into_iter().flatten() {
            match self.testing(call)? {
                Some(forms) => asked.push((call, forms)),
                None => return Ok(()),
            }
        }
        self.choose(Choice::Here);
        if !is_call {
            self.names(class_of(test));
        }
        for (call, forms) in asked {
            if forms.is_empty() {
                self.seen.lacks.push(Lack::Unknown);
            }
            self.function(called(call));
            self.names(call.child(Part::TypeArguments));
            self.takes(&forms);
            self.given(call, call.missing());
        }
        Ok(())
    }

    /// The functions that a call can mean, when it can say something about what it is given. They are empty
    /// when nobody knows them.
    fn testing(&mut self, call: Node<'l>) -> Reply<Option<Forms>> {
        let function = called(call);
        if call.parent().kind() == Kind::EXPRESSION_STATEMENT && !self.is_written(function)? {
            return Ok(None);
        }
        let forms = self.forms(call)?;
        let can_test = match forms.is_empty() {
            true => !self.is_of_library(function)?,
            false => forms.can_test(),
        };
        Ok(can_test.then_some(forms))
    }

    /// Has somebody written the type of each name in `check.ok`, and not `any`? Otherwise `check.ok(shape);` says
    /// nothing about the shape: the compiler does not look for the type of a function while it finds out what
    /// follows.
    fn is_written(&self, function: Node<'l>) -> Reply<bool> {
        let mut names = Vec::new();
        let mut rest = function;
        while rest.kind() == Kind::PROPERTY_ACCESS_EXPRESSION {
            names.push(rest.child(Part::Name));
            rest = plain(rest.child(Part::Expression));
        }
        names.extend(Some(rest).filter(|rest| rest.kind() == Kind::IDENTIFIER));
        let names = names.iter();
        let symbols = names.map(|name| self.checker.symbol_at(self.file, name.end() - 1));
        // All of them are asked at once.
        let symbols: Vec<_> = symbols.collect();
        for symbol in symbols {
            for one in symbol?.iter().flat_map(|symbol| &symbol.declarations) {
                let is_value = VALUES.contains(&one.kind()) || one.kind() == Kind::BINDING_ELEMENT;
                if !is_value || self.checker.is_library(one.file()) {
                    continue;
                }
                let file = self.checker.file_by(one.file())?;
                let value = file.tree.node(one.index());
                let type_ = value.child(Part::Type);
                // `for (const check of checks)`, or a comment in JavaScript.
                let is_told = value.parent().parent().kind() == Kind::FOR_OF_STATEMENT
                    || is_script(one.file());
                if type_.kind() == Kind::ANY_KEYWORD || type_.is_missing() && !is_told {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Does this begin with a name that only the library can declare, like `console.log`? None of its functions
    /// leads to a type of the repository.
    fn is_of_library(&self, function: Node<'l>) -> Reply<bool> {
        let mut root = function;
        while root.kind() == Kind::PROPERTY_ACCESS_EXPRESSION {
            root = plain(root.child(Part::Expression));
        }
        if root.kind() != Kind::IDENTIFIER || !pinned::in_library(&root.text()) {
            return Ok(false);
        }
        let symbol = self.checker.symbol_at(self.file, root.end() - 1)?;
        Ok(symbol.is_none())
    }

    /// Behind `if (isFull(shelf))` a property can be the one that `Full` declares anew. When the compiler
    /// takes another one, it has compared both types.
    pub fn narrowed(&mut self, value: Node<'l>, name: &str, found: &[Symbol]) -> Reply<()> {
        let Some(way) = way(value) else {
            return Ok(());
        };
        for test in self.walk.guards(self.file).about(&way, value.end() - 1) {
            let Some(says) = self.says(self.file.tree.node(test))? else {
                continue;
            };
            let other = self.checker.property(&says, name)?;
            let mut other = other.iter().flat_map(|other| &other.declarations);
            let is_other = |one| !found.iter().any(|found| found.declarations.contains(one));
            if other.any(is_other) {
                let type_ = self.checker.type_at(self.file, value)?;
                self.compares(type_, Some(says))?;
            }
        }
        Ok(())
    }

    /// The compiler compares two types by their members, and one whose type is missing goes with everything. So
    /// it has to be known what those are that both of them declare.
    fn compares(&mut self, one: Option<Type>, other: Option<Type>) -> Reply<()> {
        self.seen.is_typed = true;
        let (Some(one), Some(other)) = (one, other) else {
            return Ok(());
        };
        let (ones, others) = (
            self.checker.properties(&one)?,
            self.checker.properties(&other)?,
        );
        for one in &ones {
            let same = others
                .iter()
                .filter(|other| other.name == one.name && other.declarations != one.declarations);
            for declared in
                same.flat_map(|other| one.declarations.iter().chain(&other.declarations))
            {
                if VALUES.contains(&declared.kind()) && !self.checker.is_library(declared.file()) {
                    self.seen.next.push(Step::Declared(declared.clone()));
                    self.choose(Choice::Here);
                }
            }
        }
        Ok(())
    }

    /// The compiler has taken one of these functions, and others stand behind it. So it has compared what that
    /// one takes with what it is given.
    pub fn fits(&mut self, call: Node<'l>, forms: &Forms) -> Reply<()> {
        let chosen = self.checker.called_at(self.file, call)?;
        let Some(chosen) = chosen.and_then(|chosen| chosen.declaration) else {
            return Ok(());
        };
        let forms_behind = forms.all.iter().rev();
        let mut behind = forms_behind.take_while(|form| form.handle() != chosen);
        // The last one with a body is no choice.
        let is_last = !forms.has_more && behind.all(Form::has_body);
        if is_last || self.checker.is_library(chosen.file()) {
            return Ok(());
        }
        let file = self.checker.file_by(chosen.file())?;
        let takes = file.tree.node(chosen.index()).children();
        let takes = takes.filter(|one| one.kind() == Kind::PARAMETER);
        for (value, one) in call.child(Part::Arguments).children().zip(takes) {
            let value = self.checker.type_at(self.file, value)?;
            let one = self.checker.type_at(&file, one)?;
            self.compares(value, one)?;
        }
        Ok(())
    }

    /// The type that a test finds.
    fn says(&self, test: Node<'l>) -> Reply<Option<Type>> {
        if test.kind() != Kind::BINARY_EXPRESSION {
            let function = self.checker.called_at(self.file, test)?;
            return function.map_or(Ok(None), |function| self.checker.tested(&function));
        }
        let class = match self.symbol(class_of(test))? {
            Some(class) => self.checker.declared(&class)?,
            None => None,
        };
        Ok(class)
    }
}

/// The class in `shape instanceof Derived`, `shape.constructor === Derived` and
/// `Derived === shape.constructor`.
fn class_of(test: Node) -> Node {
    let (left, right) = (test.child(Part::Left), test.child(Part::Right));
    plain(match is_constructor(plain(right)) {
        true => left,
        false => right,
    })
}
