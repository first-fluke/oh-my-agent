//! Calls and tests: which functions can be meant, what decides between them, and what they say about a value.

use super::forms::{CHILDREN, Form, Forms, called, given, parameters};
use super::{
    FUNCTIONS, Look, SIGNATURES, TYPES, VALUES, extended, holds_for_everyone, is_script, plain,
};
use crate::class::is_class;
use crate::pinned::{self, Kind, Part, symbols, types};
use crate::program::{Handle, Reply, Signature, Symbol, Type};
use crate::tree::Node;
use crate::walk::compare::is_known;
use crate::walk::guards::{By, Test, asserting, deciding, is_constructor, owner, root, way};
use crate::walk::{Choice, Lack, Step};

/// What a declaration is for somebody who calls it.
enum Callable {
    Form(Form),
    /// A value. Its type says how it can be called.
    Value,
    No,
}

/// The functions of the library that say something about what has them, like `this is S[]`, or about what they are
/// given, and one that never comes back.
const SPEAKING: [&str; 7] = [
    "every",
    "isArray",
    "isError",
    "isRawJSON",
    "isView",
    "matches",
    "valueOf",
];

/// What one parameter takes.
struct Takes {
    types: Vec<Type>,
    /// `...carts: Cart[]` takes all values from there on, and each is a cart.
    has_rest: bool,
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
            Kind::IDENTIFIER => self.go(Step::Called, function),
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
        let mut forms = self.forms(call)?;
        if forms.is_open(written, Form::is_echo) && !forms.is_same() {
            self.makers(call, &mut forms)?;
            self.choose(forms.choice());
            self.takes(&forms);
            self.given(call, call.missing());
            self.fits(call, &forms)?;
            self.results(call, &forms)?;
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
        let given = given(call).into_iter().filter(|one| one.value != except);
        given.for_each(|one| self.names(one.value));
    }

    /// The functions that a call or a tag can mean. Nothing when nobody knows what it calls.
    pub fn forms(&mut self, call: Node<'l>) -> Reply<Forms> {
        let function = called(call);
        self.seen.calls.push(self.at(call));
        self.seen.is_typed |= function.kind() != Kind::IDENTIFIER;
        let mut forms = Forms::default();
        let symbol = self.symbol(function)?;
        let declarations = symbol.map_or(Vec::new(), |symbol| symbol.declarations);
        for one in &declarations {
            match self.form(one)? {
                Callable::Form(form) => forms.all.push(form),
                Callable::Value => return self.signed(call),
                Callable::No => {}
            }
        }
        // Nobody declares `first` in a `Record<"first", Load>`.
        if declarations.is_empty() && !function.is_word() {
            return self.signed(call);
        }
        self.in_order(forms.all.iter().map(Form::handle).collect())?;
        Ok(forms)
    }

    /// Adds the constructors that a call of a class can mean. Somebody who only wants to know what comes back does not ask.
    pub fn makers(&self, call: Node<'l>, forms: &mut Forms) -> Reply<()> {
        if forms.all.iter().any(Form::is_class) {
            let class = self.checker.type_at(self.file, called(call))?;
            let makers = self.functions(call, class)?.into_iter();
            forms.makers = makers.filter_map(|maker| maker.declaration).collect();
        }
        Ok(())
    }

    /// The same by the type of what is called: `const run: Runner = …`, `load()(cart)`.
    fn signed(&mut self, call: Node<'l>) -> Reply<Forms> {
        self.seen.is_typed = true;
        let mut forms = Forms::default();
        let type_ = self.checker.type_at(self.file, called(call))?;
        self.check(type_.as_ref());
        for one in self.functions(call, type_)? {
            let form = one.declaration.as_ref().map(|one| self.form(one));
            match form.transpose()? {
                Some(Callable::Form(form)) => forms.all.push(form),
                _ => forms.has_more = true,
            }
        }
        self.in_order(forms.all.iter().map(Form::handle).collect())?;
        Ok(forms)
    }

    /// The functions in the type of what is called.
    pub fn functions(&self, call: Node<'l>, type_: Option<Type>) -> Reply<Vec<Signature>> {
        let with_new = match call.kind() {
            Kind::CALL_EXPRESSION | Kind::TAGGED_TEMPLATE_EXPRESSION => &[false][..],
            Kind::NEW_EXPRESSION | Kind::EXPRESSION_WITH_TYPE_ARGUMENTS => &[true],
            _ => &[false, true],
        };
        let parts = match type_ {
            Some(type_) if type_.flags.has(types::UNION) => self.checker.parts(&type_)?,
            type_ => type_.into_iter().collect(),
        };
        let mut functions = Vec::new();
        for part in &parts {
            for with_new in with_new {
                functions.extend(self.checker.signatures(part, *with_new)?);
            }
        }
        Ok(functions)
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
        let mut node = file.node(declared);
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

    /// `shape instanceof Derived`: the `prototype` that the class declares says what the shape is. When it declares none, that is
    /// what the class makes.
    fn by_class(&mut self, class: Node<'l>) -> Reply<()> {
        self.names(class);
        let type_ = self.checker.type_at(self.file, class)?;
        self.property(type_, "prototype", None)?;
        Ok(())
    }

    /// A test that something depends on. As long as something in it is missing, nobody knows what it says.
    pub fn test(&mut self, test: Node<'l>, by: By) -> Reply<()> {
        let is_call = test.kind() != Kind::BINARY_EXPRESSION;
        let mut asked = Vec::new();
        if is_call {
            asked.extend(self.testing(test, by)?.map(|forms| (test, forms)));
        }
        let conditions = self.file.guards().conditions(&self.file.tree, test);
        let is_unknown = asked.iter().any(|(_, forms)| forms.is_empty());
        let mut says = !is_call || !asked.is_empty();
        // `const found = find(cart); show(found);`: most functions like `find` are no tests. As long as nobody knows
        // this one, `show` does not matter.
        if says && !(is_unknown && conditions != [test]) {
            // `ok(shape instanceof Derived)` says it only when `ok` does. In `log(isFull(cart) && cart.total)` the
            // test says something for itself.
            let outer: Vec<_> = conditions.into_iter().map(asserting).collect();
            says = outer.contains(&None) || deciding(test).is_some();
            for call in outer.into_iter().flatten() {
                let forms = self.testing(call, By::Given)?;
                says |= forms.is_some();
                asked.extend(forms.map(|forms| (call, forms)));
            }
        }
        if !says {
            self.seen.is_blind = false;
            return Ok(());
        }
        self.choose(Choice::Here);
        match test.child(Part::Left).kind() {
            // `#total in cart`: which class around it has this name?
            Kind::PRIVATE_IDENTIFIER => self.seen.lacks.push(Lack::Unknown),
            _ if is_call => {}
            _ => self.by_class(class_of(test))?,
        }
        for (call, forms) in asked {
            if forms.is_empty() {
                self.seen.lacks.push(Lack::Unknown);
            }
            self.function(called(call));
            let written = call.child(Part::TypeArguments);
            self.names(written);
            // Whether it comes back does not depend on what stands for a type parameter.
            if forms.is_open(written, |form| by != By::End && form.is_echo()) {
                self.takes(&forms);
                self.given(call, call.missing());
            }
        }
        Ok(())
    }

    /// The functions that a call can mean, when it can say something in this way. They are empty when nobody knows
    /// them.
    fn testing(&mut self, call: Node<'l>, by: By) -> Reply<Option<Forms>> {
        let function = called(call);
        if call.parent().kind() == Kind::EXPRESSION_STATEMENT && !self.is_written(function)? {
            return Ok(None);
        }
        let forms = self.forms(call)?;
        // Then types say whether it finds out something.
        self.seen.is_typed |= !forms.are_written();
        let can_test = match forms.is_empty() {
            true => !self.is_of_library(function)? && !self.is_mute(function)?,
            false if by == By::End => forms.can_end(self.checker)?,
            false => forms.can_test(by, self.checker)?,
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
            // What an import means is declared elsewhere, also in `const kit = require("kit")`.
            let symbol = symbol?.filter(|symbol| !symbol.flags.has(symbols::ALIAS));
            for one in symbol.iter().flat_map(|symbol| &symbol.declarations) {
                let is_value = VALUES.contains(&one.kind()) || one.kind() == Kind::BINDING_ELEMENT;
                if !is_value || self.checker.is_library(one.file()) {
                    continue;
                }
                let file = self.checker.file_by(one.file())?;
                let value = file.node(one);
                let type_ = value.child(Part::Type);
                // `for (const check of checks)`
                let is_told = value.parent().parent().kind() == Kind::FOR_OF_STATEMENT;
                if type_.kind() == Kind::ANY_KEYWORD || type_.is_missing() && !is_told {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// `carts.push(cart);`, `canvas.focus();`: nobody knows this function when only the small library is there. But
    /// it is one of the library, and those say nothing about a value, except for [`SPEAKING`].
    fn is_mute(&self, function: Node<'l>) -> Reply<bool> {
        let name = function.child(Part::Name).text();
        if function.kind() != Kind::PROPERTY_ACCESS_EXPRESSION || SPEAKING.contains(&&*name) {
            return Ok(false);
        }
        let of = function.child(Part::Expression);
        // Both are asked at once.
        let (type_, known) = (self.checker.type_at(self.file, of), self.symbol(function));
        let Some(type_) = type_?.filter(|type_| is_known(Some(type_))) else {
            return self.is_only_in_library(of);
        };
        // `checks.first` of a `Record<"first", Check>` is none of the library.
        if known?.is_some() || self.checker.makes(&type_, &name)? {
            return Ok(false);
        }
        let Some(symbol) = self.checker.symbol_of(&type_)? else {
            return Ok(false);
        };
        for one in &symbol.declarations {
            // `interface Window { cart: Cart }` in the repository adds to a type of the library.
            let adds = || {
                let is_known = pinned::in_library(&symbol.name);
                Ok(is_known && holds_for_everyone(self.checker, one)?)
            };
            if !self.checker.is_built_in(one.file()) && !adds()? {
                return Ok(false);
            }
        }
        Ok(!symbol.declarations.is_empty())
    }

    /// Is this of a type that nobody declares here and the library does, like `canvas: HTMLElement`? What such a
    /// type has is of one, too: `canvas.style`.
    fn is_only_in_library(&self, value: Node<'l>) -> Reply<bool> {
        let mut value = plain(value);
        let is_declared = |symbol: &Symbol| !symbol.declarations.is_empty();
        let symbol = loop {
            if let Some(symbol) = self.symbol(value)?.filter(is_declared) {
                break symbol;
            }
            value = plain(owner(value));
            if value.is_missing() {
                return Ok(false);
            }
        };
        for one in &symbol.declarations {
            let file = self.checker.file_by(one.file())?;
            let type_ = file.node(one).child(Part::Type);
            let words = std::iter::once(type_).chain(type_.below());
            let mut words = words.filter(|word| word.is_word()).peekable();
            if words.peek().is_none() {
                return Ok(false);
            }
            for word in words {
                let named = self.checker.symbol_at(&file, word.end() - 1)?;
                if named.is_some_and(|named| is_declared(&named))
                    || !pinned::in_library(&word.text())
                {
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

    /// Behind `if (isFull(shelf))` a property can be the one that `Full` declares anew, and in the other branch
    /// everything is missing that is full. When a type has fallen away there, the compiler has compared it.
    /// `property`: only this one matters, and that is what it means. Without it all of the value matters.
    pub fn narrowed(&mut self, value: Node<'l>, property: Option<(&str, &[Symbol])>) -> Reply<()> {
        let tests = self.about(value);
        let Some(way) = way(value).filter(|_| !tests.is_empty()) else {
            return Ok(());
        };
        let variable = self.variable(root(value))?;
        let variable = variable.as_ref();
        let tests = self.same(tests, variable)?;
        for test in &tests {
            self.by_test(test, &way);
        }
        let tests = self.saying(tests)?;
        // All of them are asked at once, here and below.
        let says = tests
            .iter()
            .map(|test| self.says(self.file.tree.node(test.node)));
        let says: Vec<_> = says.collect();
        let says: Reply<Vec<_>> = says.into_iter().collect();
        let says = tests.into_iter().zip(says?);
        let says = says.filter_map(|(test, says)| Some((test, says?)));
        let mut says: Vec<_> = says.collect();
        if says.is_empty() {
            return Ok(());
        }
        let before = self.untested(value, variable)?;
        if let Some((name, found)) = property.filter(|(_, found)| !found.is_empty()) {
            let had = self.checker.named_in(before.clone(), name)?;
            let is_shared = says.iter().map(|(_, says)| {
                let theirs = self.checker.named_in(Some(says.clone()), name)?;
                self.is_shared(found.iter().chain(&had).chain(&theirs))
            });
            let is_shared: Vec<_> = is_shared.collect();
            let is_shared: Reply<Vec<_>> = is_shared.into_iter().collect();
            let mut is_shared = is_shared?.into_iter();
            says.retain(|_| !is_shared.next().unwrap_or_default());
        }
        if says.is_empty() {
            return Ok(());
        }
        for (test, _) in &says {
            self.ends(test, value, variable);
        }
        // `isCase(cart) && cart.kind === FULL`: what they find can have parts.
        self.pick(value);
        if before.is_none() {
            // Nobody knows what has fallen away.
            self.seen.guess();
        }
        let now = self.checker.type_at(self.file, value)?;
        let types: Vec<_> = before.into_iter().chain(now).collect();
        let pairs = says.into_iter();
        let pairs = pairs.map(|(_, says)| [types.clone(), vec![says]]);
        self.compare(pairs.collect(), &[value]);
        Ok(())
    }

    /// The type that a value has where no test says anything about it.
    fn untested(&self, value: Node<'l>, variable: Option<&Symbol>) -> Reply<Option<Type>> {
        let symbol = match plain(value) {
            this if this.kind() == Kind::THIS_KEYWORD => {
                let Some(class) = this.above().find(|outer| is_class(*outer)) else {
                    return Ok(None);
                };
                let class = self.checker.type_at(self.file, class)?;
                let class = class.map_or(Ok(None), |class| self.checker.symbol_of(&class))?;
                return class.map_or(Ok(None), |class| self.checker.declared(&class));
            }
            _ if value.parent().kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT => variable.cloned(),
            named => self.symbol(named)?,
        };
        match symbol {
            Some(symbol) => self.checker.type_of(&symbol),
            None => self.element(plain(value)),
        }
    }

    /// What the list in `carts[0]` holds.
    fn element(&self, value: Node<'l>) -> Reply<Option<Type>> {
        if value.kind() != Kind::ELEMENT_ACCESS_EXPRESSION {
            return Ok(None);
        }
        let list = self.checker.type_at(self.file, owner(value))?;
        let indexes = list.map_or(Ok(Vec::new()), |list| self.checker.indexes(&list))?;
        let index = indexes.into_iter().find(|index| index.fits("0"));
        Ok(index.map(|index| index.value_type))
    }

    /// Without calls like `cart.show();`, which only look like a test of what has the function.
    pub fn saying<'t>(&mut self, tests: Vec<&'t Test>) -> Reply<Vec<&'t Test>> {
        let is_blind = self.seen.is_blind;
        // All of them are asked at once.
        let tests = tests.into_iter().map(|test| {
            let node = self.file.tree.node(test.node);
            let says = test.by != By::Itself || self.testing(node, test.by)?.is_some();
            Ok(says.then_some(test))
        });
        let tests: Vec<_> = tests.collect();
        self.seen.is_blind = is_blind;
        let tests: Reply<Vec<_>> = tests.into_iter().collect();
        Ok(tests?.into_iter().flatten().collect())
    }

    /// The compiler compares what a call gives with what the functions take. That is how it chooses one of them,
    /// and how it finds out what stands for a type parameter. When it finds nothing in a value of which it does not
    /// know the type, it takes what the type parameter extends, or what is expected of the call.
    pub fn fits(&mut self, call: Node<'l>, forms: &Forms) -> Reply<()> {
        let depth = forms.depth(|file| self.checker.is_built_in(file));
        let is_compared = forms.is_compared() || depth > 1;
        if !is_compared && depth == 0 {
            return Ok(());
        }
        // Whatever does not need another answer is asked at once, here and below.
        let given = given(call);
        let types = given.iter();
        let types = types.map(|one| self.checker.type_at(self.file, one.value));
        let types: Vec<_> = types.collect();
        if !is_compared {
            for type_ in types {
                let type_ = type_?;
                if !is_known(type_.as_ref()) {
                    self.seen.guess();
                }
                self.typed(type_.as_ref())?;
            }
            return Ok(());
        }
        let Some(chosen) = self.checker.called_at(self.file, call)? else {
            return Ok(());
        };
        let mut takers = forms.takers();
        takers.retain(|taker| chosen.declaration.as_ref() != Some(taker));
        let takes: Vec<_> = takers.iter().map(|taker| self.written(taker)).collect();
        let mut functions = vec![self.filled(&chosen)?];
        for takes in takes {
            functions.push(takes?);
        }
        let mut pairs = Vec::new();
        // Behind `...carts` nobody knows the number of a value.
        let mut is_spread = false;
        for (one, type_) in given.iter().zip(types) {
            is_spread |= one.value.kind() == Kind::SPREAD_ELEMENT;
            let type_ = type_?;
            if !is_known(type_.as_ref()) {
                self.seen.guess();
            }
            self.typed(type_.as_ref())?;
            let type_ = Vec::from_iter(type_);
            for takes in &functions {
                let taken = takes.iter().enumerate().filter(|(at, takes)| {
                    *at == one.number
                        || takes.has_rest && *at < one.number
                        || is_spread && *at > one.number
                });
                let taken = taken.flat_map(|(_, takes)| &takes.types);
                let taken = match one.path.first() {
                    Some(name) => self.named(taken, name)?,
                    None => taken.cloned().collect(),
                };
                pairs.push([type_.clone(), taken]);
            }
        }
        let values: Vec<_> = given.into_iter().map(|one| one.value).collect();
        self.compare(pairs, &values);
        Ok(())
    }

    /// What a function takes, with the types that the compiler has put into it for a call.
    fn filled(&self, function: &Signature) -> Reply<Vec<Takes>> {
        let parameters = self.checker.parameters(function)?;
        let types = parameters.iter().map(|one| self.checker.type_of(one));
        let types: Vec<_> = types.collect();
        let takes = parameters.iter().zip(types).map(|(one, type_)| {
            let has_rest = match one.declarations.first() {
                Some(at) => has_rest(self.checker.file_by(at.file())?.node(at)),
                None => false,
            };
            self.taken(type_?, has_rest)
        });
        let takes: Vec<_> = takes.collect();
        takes.into_iter().collect()
    }

    /// What a function takes, as somebody has written it.
    fn written(&self, function: &Handle) -> Reply<Vec<Takes>> {
        let file = self.checker.file_by(function.file())?;
        let takes = parameters(file.node(function)).map(|one| {
            let type_ = self.checker.type_at(&file, one)?;
            self.taken(type_, has_rest(one))
        });
        let takes: Vec<_> = takes.collect();
        takes.into_iter().collect()
    }

    fn taken(&self, type_: Option<Type>, has_rest: bool) -> Reply<Takes> {
        let types = match type_ {
            Some(type_) if has_rest => self.checker.arguments(&type_)?,
            type_ => type_.into_iter().collect(),
        };
        Ok(Takes { types, has_rest })
    }

    /// The types of the property with this name. Several children of a tag are a list.
    fn named<'t>(&self, of: impl Iterator<Item = &'t Type>, name: &str) -> Reply<Vec<Type>> {
        let mut found = Vec::new();
        for one in of {
            for property in self.checker.declared_in(Some(one.clone()), name)? {
                let Some(type_) = self.checker.type_of(&property)? else {
                    continue;
                };
                if name == CHILDREN {
                    found.extend(self.checker.arguments(&type_)?);
                }
                found.push(type_);
            }
        }
        Ok(found)
    }

    /// A call of `load: (() => Cart) | (() => Order)` makes one type from what all of them return.
    fn results(&mut self, call: Node<'l>, forms: &Forms) -> Reply<()> {
        if forms.all.len() < 2 && !forms.has_more {
            return Ok(());
        }
        let called = called(call);
        let type_ = self.checker.type_at(self.file, called)?;
        let Some(type_) = type_.filter(|type_| type_.flags.has(types::UNION)) else {
            return Ok(());
        };
        let mut all = Vec::new();
        for function in self.functions(call, Some(type_))? {
            all.extend(self.checker.result(&function)?);
        }
        let whole = self.checker.type_at(self.file, call)?;
        self.dropped(&all, whole.as_slice(), &[called])
    }

    /// The type that a test finds.
    pub fn says(&self, test: Node<'l>) -> Reply<Option<Type>> {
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

/// Does this parameter take all values from there on?
fn has_rest(parameter: Node) -> bool {
    !parameter.child(Part::DotDotDotToken).is_missing()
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use tsrs_vfs::bundled;

    use super::*;

    #[test]
    fn functions_of_the_library_that_speak() {
        let library = bundled::lib_path();
        let mut found = BTreeSet::new();
        for name in bundled::LIB_NAMES {
            let text = bundled::embedded_file(&format!("{library}/{name}")).unwrap();
            assert!(!text.contains("): asserts "), "{name}");
            let speaks = |line: &&str| {
                let result = line.rsplit_once("): ").map_or("", |(_, result)| result);
                result.contains(" is ") || result == "never;"
            };
            let lines = text.lines().filter(speaks);
            let names = lines.map(|line| line.trim().split(['<', '(']).next().unwrap());
            found.extend(names.map(str::to_owned));
        }
        assert_eq!(found.into_iter().collect::<Vec<_>>(), SPEAKING);
    }
}
