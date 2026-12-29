//! What a name leads to, as far as the loaded files say it.
//!
//! For most names the compiler says it at once. A key of an object means the property of the type that is
//! expected there, and there it says only the type. Nothing here says what a type is.

use oma_code_core::Why;
use rustc_hash::FxHashSet as HashSet;

use super::made::{Made, Unseen, Unseens};
use crate::doubt::Doubts;
use crate::expected::is_unsaid;
use crate::inferred::is_beside;
use crate::pinned::{Kind, Part, symbols, types};
use crate::program::{Checker, File, Handle, Reply, Symbol, Type};
use crate::property::{Bound, Proposed, UNSAID};
use crate::role::{Role, import_path, is_import_path, is_pattern, key};
use crate::tree::Node;
use crate::walk::{Behind, WITHOUT_DECLARATION, Walk};

pub const NO_NAME: &str =
    "no name of the program stands here, but a word of the language, a number, a text or a comment";

/// One thing that a name means. `{ total }` is a key and a variable, all other names mean one.
#[derive(Debug, Default)]
pub struct Meaning {
    /// Where it is declared, as far as the compiler knows it.
    pub declared: Vec<Handle>,
    /// Several parts of a union have a declaration of their own.
    pub is_mixed: bool,
    /// The name makes a variable itself, too: `{ total }` in a pattern.
    pub is_new: bool,
    /// The type has every name, and this is where it says so.
    pub is_any: bool,
    /// See [`Unseens::why`].
    pub unseen: Option<Unseen>,
    pub instead: Instead,
    /// Why there can be more declarations than these.
    pub doubt: Option<Doubt>,
}

impl Meaning {
    /// The name can mean this or the other one.
    fn or(mut self, other: Self) -> Self {
        self.is_mixed |= other.is_mixed || !self.declared.is_empty();
        let is_new = |one: &Handle| !self.declared.contains(one);
        let new: Vec<_> = other.declared.into_iter().filter(is_new).collect();
        self.declared.extend(new);
        self.unseen = self.unseen.max(other.unseen);
        self.doubt = self.doubt.or(other.doubt);
        self
    }

    /// Can something that is missing say more about the type from which the name is taken?
    pub fn is_unseen(&self, checker: Checker, behind: &Behind, is_last: bool) -> bool {
        let counts = |unseen: Unseen| !unseen.is_mild() || behind.has_more(checker, is_last);
        self.unseen.is_some_and(counts)
    }
}

/// What there is to show when no declaration is known.
#[derive(Debug, Default)]
pub enum Instead {
    #[default]
    Nothing,
    /// The name itself: a key that nobody expects is its own declaration.
    Itself,
    /// The key of `{ total }`: the variable says all there is.
    Variable,
    /// The import that leads nowhere.
    Import(Vec<Handle>),
}

/// Why nobody knows a declaration.
#[derive(Debug)]
pub struct Doubt {
    pub why: Why,
    pub message: String,
    /// It does not come from something that is missing: somebody wrote `any`, and that has no properties.
    pub is_final: bool,
}

impl Doubt {
    pub fn new(why: Why, message: impl Into<String>) -> Self {
        Self {
            why,
            message: message.into(),
            is_final: false,
        }
    }

    /// Does no name of the program stand here?
    pub fn is_none(&self) -> bool {
        [Why::NoName, Why::Text].contains(&self.why)
    }
}

/// A name in a project that is loaded.
#[derive(Clone, Copy)]
pub struct Lead<'l> {
    pub checker: Checker<'l>,
    pub file: &'l File,
    pub name: Node<'l>,
    /// It went from this name.
    pub walk: &'l Walk<'l>,
    pub unseens: &'l Unseens,
}

impl<'l> Lead<'l> {
    pub fn meanings(self) -> Reply<Vec<Meaning>> {
        Ok(match Role::of(self.name) {
            Role::Key(object) => {
                let mut all = vec![match is_pattern(object) {
                    true => self.assigned(object)?,
                    false => self.expected(object, &mut Vec::new())?,
                }];
                let entry = self.entry(object);
                if entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
                    all[0].instead = Instead::Variable;
                    let value = self.checker.shorthand_value(self.file, entry)?;
                    all.push(self.through(value)?);
                }
                all
            }
            Role::Attribute(attributes) => vec![self.expected(attributes, &mut Vec::new())?],
            Role::Taken(pattern) => {
                let type_ = self.checker.type_at(self.file, pattern)?;
                vec![Meaning {
                    is_new: self.name.parent().child(Part::Name) == self.name,
                    instead: Instead::Itself,
                    ..self.needed(type_)?
                }]
            }
            Role::Property(left) | Role::Indexed(left) => vec![self.property(left)?],
            Role::Name | Role::Value | Role::Told(_) => vec![self.named()?],
        })
    }

    /// Does the compiler take the name for an import? In JavaScript `const { total } = require("./cart")` is one, and means
    /// the same as what it leads to. After `await import("./cart")` it is a new variable.
    pub fn is_import(self) -> Reply<bool> {
        let symbol = self.checker.symbol_at(self.file, self.name.end() - 1)?;
        Ok(symbol.is_some_and(|symbol| symbol.flags.has(symbols::ALIAS)))
    }

    /// The part of an object or a pattern that has the name.
    fn entry(self, of: Node<'l>) -> Node<'l> {
        let mut above = self.name.above();
        let entry = above.find(|outer| outer.parent() == of);
        entry.unwrap_or(self.name.missing())
    }

    /// The declarations of the property with this name, for each part of a type that has some of its own, and
    /// [`Unseens::why`].
    fn properties(self, of: Option<Type>) -> Reply<(Vec<Vec<Handle>>, Option<Unseen>)> {
        let name = self.name.text();
        let (mut found, mut unseen) = (Vec::new(), None);
        let mut parts = Vec::from_iter(of);
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) {
                parts.extend(self.checker.parts(&part)?.into_iter().rev());
            } else if !part.flags.has(types::ANY)
                && !part.flags.has(types::UNKNOWN)
                && let Some(property) = self.checker.property(&part, &name)?
            {
                if property.is_combined() {
                    unseen = unseen.max(self.unseens.why(self.checker, &name, &part)?);
                }
                let mut declared = property.declarations;
                if declared.is_empty() {
                    // A mapped type makes it.
                    declared = Made::find(self, &part)?.names;
                }
                if !declared.is_empty() && !found.contains(&declared) {
                    found.push(declared);
                }
            }
        }
        Ok((found, unseen))
    }

    /// The names that lead to what this one means, those that are near to it first.
    pub fn names(self) -> Vec<&'l Handle> {
        self.walk.names(&Handle::new(self.file, self.name))
    }

    /// The same for a property that every part has to have, because somebody takes it out.
    fn needed(self, of: Option<Type>) -> Reply<Meaning> {
        let (found, unseen) = self.properties(of.clone())?;
        let of = of.filter(|of| of.flags.has(types::UNION) && !found.is_empty());
        let mut doubt = None;
        if let Some(of) = of {
            let name = self.name.text();
            let why = self.doubts().vague_value(&of, &name)?;
            let message = format!("one part of a union has no `{name}`, or nobody knows it");
            doubt = why.map(|why| Doubt::new(why, message));
        }
        Ok(Meaning {
            is_mixed: found.len() > 1,
            declared: found.concat(),
            unseen,
            doubt,
            ..Meaning::default()
        })
    }

    fn doubts(self) -> Doubts<'l> {
        Doubts {
            checker: self.checker,
            for_everyone: true,
        }
    }

    /// A key or an attribute means the property of the type that is expected there. `way`: the keys that led to this one.
    fn expected(self, object: Node<'l>, way: &mut Vec<Handle>) -> Reply<Meaning> {
        let mut meaning = self.told(object, way)?;
        let is_early = !self.checker.has_everything();
        if is_early && meaning.doubt.is_none() && self.checker.has_more_around(self.file, object)? {
            // Only the whole project says what else it has to fit.
            meaning.doubt = Some(Doubt::new(Why::Undecided, UNSAID));
        }
        for of in self.checker.more_at(self.file, object, true)? {
            let (found, unseen) = self.properties(Some(of))?;
            meaning = meaning.or(Meaning {
                declared: found.concat(),
                unseen,
                ..Meaning::default()
            });
        }
        Ok(meaning)
    }

    /// The same by what the compiler says.
    fn told(self, object: Node<'l>, way: &mut Vec<Handle>) -> Reply<Meaning> {
        let entry = self.entry(object);
        let itself = Handle::new(self.file, entry);
        let is_beside = |one: &Handle| is_beside(self.file, entry, one);
        let expected = self.checker.expected_at(self.file, object)?;
        let (mut found, mut unseen) = self.properties(expected.clone())?;
        if self.checker.is_partly_missing(self.file, object)? {
            unseen = unseen.max(Some(Unseen::Unknown(Why::Missing)));
        }
        let mut beside = Vec::new();
        for declared in &mut found {
            beside.extend(declared.extract_if(.., |one| is_beside(one)));
        }
        found.retain(|declared| !declared.is_empty());
        let is_made = found.is_empty() || !beside.is_empty();
        let mut is_settled = expected.is_none() || !is_made && found.len() == 1;
        if is_made {
            // `freeze({ total: 1 })`: the type can be made from the object itself. Then what the object has to fit says what
            // the key means.
            let unseens = Some(self.unseens);
            let fits = self
                .checker
                .fits(self.file, entry, expected.as_ref(), unseens)?;
            is_settled |= fits.all.is_none();
            for mut fit in fits.all.into_iter().flatten() {
                unseen = unseen.max(fit.unseen);
                let declared = &mut fit.property.declarations;
                declared.retain(|one| !is_beside(one));
                if !declared.is_empty() && !found.contains(declared) {
                    found.push(declared.clone());
                }
            }
        }
        let beyond = unseen.take_if(|unseen| *unseen == Unseen::Beyond);
        let mut meaning = Meaning {
            is_mixed: found.len() > 1,
            declared: found.concat(),
            unseen,
            instead: Instead::Itself,
            ..Meaning::default()
        };
        if beyond.is_some() {
            meaning.doubt = Some(Doubt {
                is_final: true,
                ..Doubt::new(Why::Undecided, UNSAID)
            });
        }
        let is_early = meaning.is_mixed && !self.checker.has_everything();
        if is_early && meaning.doubt.is_none() && object.above().any(is_unsaid) {
            // Only the whole project says which of several types behind `[name]` the object has to fit anyway.
            meaning.doubt = Some(Doubt::new(Why::Undecided, UNSAID));
            return Ok(meaning);
        }
        if is_settled {
            return Ok(meaning);
        }
        if !beside.contains(&itself) {
            // `make(() => is_full ? { total: 1 } : { total: 2 })`: nothing is left of the second object in the type. Then its
            // key can mean what the one means that stands there.
            way.push(itself);
            for one in beside {
                if !way.contains(&one) {
                    let entry = self.file.node(&one);
                    let name = key(entry);
                    let other = Self { name, ..self }.expected(entry.parent(), way)?;
                    meaning = meaning.or(other);
                }
            }
        }
        if !found.is_empty() && self.checker.told_at(self.file, object)?.is_none() {
            // Where the compiler does not say all that it expects, it does not propose all either. And only the whole project
            // says which parts of a union take the object.
            if !self.checker.has_everything() {
                meaning.doubt = Some(Doubt::new(Why::Undecided, UNSAID));
            }
            return Ok(meaning);
        }
        // What else stands in the object says which part of a union it is. And where the type is made from the
        // object, as for `register({ total: 1 })`, the property is the key itself.
        match self.checker.proposed(self.file, self.name)? {
            Proposed::By(proposed) => {
                let is_combined = proposed.is_combined();
                let mut proposed = proposed.declarations;
                proposed.retain(|one| !is_beside(one));
                if is_made {
                    proposed.retain(|one| !meaning.declared.contains(one));
                    if !proposed.is_empty() && !self.checker.is_next(self.file, object)? {
                        meaning.is_mixed |= !meaning.declared.is_empty();
                        meaning.declared.extend(proposed);
                    }
                } else if !proposed.is_empty() {
                    meaning.declared = proposed;
                    meaning.unseen = meaning.unseen.filter(|_| is_combined);
                }
            }
            Proposed::Unknown if is_made && (found.is_empty() || meaning.unseen.is_some()) => {
                meaning.doubt = Some(Doubt {
                    is_final: true,
                    ..Doubt::new(Why::Undecided, UNSAID)
                });
            }
            Proposed::Unknown | Proposed::No => {}
        }
        Ok(meaning)
    }

    /// `({ total } = cart)`: the compiler has no symbol for this key, so the type that is taken apart says what it means.
    /// Which part of a list it is only the compiler's own search knows. That goes on to the variable, and from a union
    /// to properties of other types.
    fn assigned(self, object: Node<'l>) -> Reply<Meaning> {
        let taken = self.checker.taken_apart(self.file, object)?;
        if let [of] = &*taken.exact
            && !taken.is_partial
        {
            return Ok(Meaning {
                instead: Instead::Itself,
                ..self.needed(Some(of.clone()))?
            });
        }
        let mut possible = Vec::new();
        for of in [taken.exact, taken.defaults, taken.loose].concat() {
            possible.extend(self.properties(Some(of))?.0.concat());
        }
        let entry = self.entry(object);
        let mut declared = self.checker.meant(self.file, self.name)?;
        let mut others = vec![Handle::new(self.file, entry)];
        if entry.kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT {
            let value = self.checker.shorthand_value(self.file, entry)?;
            others.extend(value.into_iter().flat_map(|value| value.declarations));
        }
        declared.retain(|declared| !others.contains(declared));
        if declared.iter().any(|one| possible.contains(one)) {
            declared.retain(|one| possible.contains(one));
        }
        Ok(Meaning {
            is_mixed: declared.len() > 1,
            declared,
            instead: Instead::Itself,
            ..Meaning::default()
        })
    }

    /// `cart.total`, `Shop.Cart`, `Cart["total"]`
    fn property(self, left: Node<'l>) -> Reply<Meaning> {
        let symbol = self.checker.symbol_at(self.file, self.name.end() - 1)?;
        let is_combined = symbol.as_ref().is_some_and(Symbol::is_combined);
        let mut meaning = self.through(symbol)?;
        if meaning.declared.len() == 1 && !is_combined {
            return Ok(meaning);
        }
        let type_ = self.checker.type_at(self.file, left)?;
        if !meaning.declared.is_empty() {
            let Some(type_) = type_ else {
                return Ok(meaning);
            };
            meaning.is_mixed = meaning.declared.len() > 1 && type_.flags.has(types::UNION);
            if is_combined {
                let name = self.name.text();
                meaning.unseen = self.unseens.why(self.checker, &name, &type_)?;
            }
            return Ok(meaning);
        }
        // A parameter that gets its type from the call around it has no symbol when nobody has asked for the
        // type before.
        let mut meaning = self.needed(type_.clone())?;
        if meaning.declared.is_empty() {
            self.allowed(&mut meaning, type_)?;
        }
        Ok(meaning)
    }

    /// `[name: string]: number` declares every name, and a mapped type can make this one.
    fn allowed(self, meaning: &mut Meaning, of: Option<Type>) -> Reply<()> {
        let mut parts = Vec::from_iter(of);
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) {
                parts.extend(self.checker.parts(&part)?);
                continue;
            }
            let unseen = self.unseens.why(self.checker, &self.name.text(), &part)?;
            meaning.unseen = meaning.unseen.max(unseen);
            let made = Made::find(self, &part)?;
            meaning.is_any |= made.is_any;
            meaning.declared.extend(made.best());
        }
        Ok(())
    }

    fn named(self) -> Reply<Meaning> {
        let symbol = self.checker.named_at(self.file, self.name)?;
        let mut meaning = self.through(symbol)?;
        let outer = self.name.parent();
        match outer.kind() {
            // `import { total as sum } from "./gone"`
            Kind::IMPORT_SPECIFIER | Kind::EXPORT_SPECIFIER => meaning.instead = Instead::Itself,
            Kind::BREAK_STATEMENT | Kind::CONTINUE_STATEMENT => {
                let is_label = |outer: &Node| {
                    let label = outer.child(Part::Label);
                    outer.kind() == Kind::LABELED_STATEMENT && label.text() == self.name.text()
                };
                let label = self.name.above().find(is_label);
                let label = label.map(|outer| Handle::new(self.file, outer));
                meaning.declared.extend(label);
            }
            // `[start: number, end: number]`
            Kind::LABELED_STATEMENT | Kind::NAMED_TUPLE_MEMBER => {
                meaning.declared.push(Handle::new(self.file, outer));
            }
            _ => {}
        }
        Ok(meaning)
    }

    /// What a symbol stands for, through imports.
    fn through(self, symbol: Option<Symbol>) -> Reply<Meaning> {
        let Some(symbol) = symbol else {
            return Ok(Meaning::default());
        };
        if !symbol.flags.has(symbols::ALIAS) {
            return Ok(Meaning {
                declared: self.values(symbol.declarations)?,
                ..Meaning::default()
            });
        }
        let target = self.checker.aliased(&symbol)?;
        let declared = target.map_or(Vec::new(), |target| target.declarations);
        Ok(Meaning {
            declared: self.values(declared)?,
            instead: Instead::Import(symbol.declarations),
            ..Meaning::default()
        })
    }

    /// A key of `module.exports = { close }` only hands on the function.
    fn values(self, declared: Vec<Handle>) -> Reply<Vec<Handle>> {
        let keys = [
            Kind::PROPERTY_ASSIGNMENT,
            Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
        ];
        let mut found = Vec::new();
        let mut seen = HashSet::default();
        let mut queue = declared;
        queue.reverse();
        while let Some(one) = queue.pop() {
            if !seen.insert(one.clone()) {
                continue;
            }
            if keys.contains(&one.kind()) {
                let file = self.checker.file_by(one.file())?;
                let entry = file.node(&one);
                let value = match self.checker.exported_by(&file, entry)? {
                    Some(value) if value.flags.has(symbols::ALIAS) => {
                        self.checker.aliased(&value)?
                    }
                    value => value,
                };
                let value = value.map_or(Vec::new(), |value| value.declarations);
                if !value.is_empty() {
                    queue.extend(value);
                    continue;
                }
            }
            found.push(one);
        }
        Ok(found)
    }

    /// Why nothing declares what the name means here. Nothing when it stands for itself, like a key where every
    /// key is allowed.
    pub fn doubt(self, instead: &Instead) -> Reply<Option<Doubt>> {
        let (name, doubts) = (self.name.text(), self.doubts());
        let why;
        let what = match Role::of(self.name) {
            _ if matches!(instead, Instead::Import(_)) => return Ok(self.lost(instead)),
            // `{ total }`: this is about the variable.
            Role::Key(_) if matches!(instead, Instead::Nothing) => return Ok(self.lost(instead)),
            // `data-total` needs no declaration.
            Role::Attribute(_) if name.contains('-') => return Ok(None),
            Role::Name | Role::Value | Role::Told(_) => return Ok(self.lost(instead)),
            Role::Property(left) | Role::Indexed(left) => {
                return self.unknown(left).map(Some);
            }
            Role::Key(object) if is_pattern(object) => {
                why = Some(Why::Undecided);
                "nobody knows what this pattern takes apart"
            }
            Role::Key(object) if self.takes_every_name(object)? => return Ok(None),
            Role::Key(object) => {
                why = doubts.vague_context(self.file, object, Some(&name))?;
                "nobody knows what is expected of this object, or it is nothing with this key"
            }
            Role::Attribute(attributes) => {
                why = doubts.vague_attribute(self.file, attributes, &name)?;
                "nobody knows what this tag takes, or it takes nothing with this name"
            }
            Role::Taken(pattern) => {
                why = doubts.vague_pattern(self.file, pattern, &name)?;
                "nobody knows what this pattern takes apart, or it has nothing with this name"
            }
        };
        let itself = match instead {
            Instead::Variable => "the variable",
            _ => "the name itself",
        };
        Ok(why.map(|why| Doubt {
            is_final: why == Why::Untyped,
            ..Doubt::new(why, format!("{what}; so this is only {itself}"))
        }))
    }

    /// Can a file that is not loaded declare this name, although everything on the way is there? It can add to a
    /// class and to an interface, but not to `Record<string, Cart>`.
    pub fn can_grow(self, behind: &Behind) -> Reply<bool> {
        if !behind.can_grow {
            return Ok(false);
        }
        let of = match Role::of(self.name) {
            Role::Key(object) if !is_pattern(object) => {
                match self.checker.bound(self.file, object)? {
                    Bound::By(bound) => Some(bound),
                    _ => self.checker.expected_at(self.file, object)?,
                }
            }
            Role::Attribute(attributes) => self.checker.expected_at(self.file, attributes)?,
            Role::Property(of) | Role::Indexed(of) | Role::Key(of) | Role::Taken(of) => {
                self.checker.type_at(self.file, of)?
            }
            Role::Name | Role::Value | Role::Told(_) => return Ok(false),
        };
        let name = self.name.text();
        let mut parts = Vec::from_iter(of);
        let mut is_closed = !parts.is_empty();
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) {
                parts.extend(self.checker.parts(&part)?);
                continue;
            }
            let mut indexes = self.checker.indexes(&part)?.into_iter();
            let index = indexes.find(|index| index.fits(&name));
            is_closed &= match index.map(|index| index.declaration) {
                None => false,
                Some(None) => true,
                Some(Some(declared)) => {
                    let file = self.checker.file_by(declared.file())?;
                    let holder = file.node(&declared).parent();
                    holder.kind() == Kind::TYPE_LITERAL
                }
            };
        }
        Ok(!is_closed)
    }

    /// Can the object have any key, as for `Record<string, Cart>`? Then nothing else declares the key.
    fn takes_every_name(self, object: Node) -> Reply<bool> {
        let name = self.name.text();
        let expected = self.checker.expected_at(self.file, object)?;
        let mut parts = Vec::from_iter(expected);
        while let Some(part) = parts.pop() {
            if part.flags.has(types::UNION) {
                parts.extend(self.checker.parts(&part)?);
                continue;
            }
            let indexes = self.checker.indexes(&part)?;
            if indexes.iter().any(|index| index.fits(&name)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Why does nobody know this property of a value or of a type?
    fn unknown(self, left: Node) -> Reply<Doubt> {
        let name = self.name.text();
        let nobody = format!("nothing declares `{name}`");
        let Some(type_) = self.checker.type_at(self.file, left)? else {
            return Ok(Doubt::new(Why::Undecided, nobody));
        };
        Ok(match self.doubts().vague_value(&type_, &name)? {
            Some(why @ (Why::Untyped | Why::Undecided)) => Doubt {
                is_final: why == Why::Untyped && type_.flags.has(types::ANY),
                ..Doubt::new(
                    why,
                    format!("nobody knows of which type it is what has `{name}`"),
                )
            },
            why => Doubt::new(why.unwrap_or(Why::Undecided), nobody),
        })
    }

    /// Why does a name that needs no type lead nowhere?
    fn lost(self, instead: &Instead) -> Option<Doubt> {
        let name = match self.name.kind() {
            Kind::THIS_KEYWORD | Kind::THIS_TYPE => "this".into(),
            Kind::SUPER_KEYWORD => "super".into(),
            _ => self.name.text(),
        };
        let path = match instead {
            Instead::Import(lines) => lines.iter().find_map(|line| {
                let is_here = line.file() == self.file.key;
                is_here.then(|| import_path(self.file.node(line)))?
            }),
            Instead::Itself => import_path(self.name),
            Instead::Nothing | Instead::Variable => None,
        };
        let is_word = WITHOUT_DECLARATION.contains(&&*name)
            || self.name.parent().kind() == Kind::META_PROPERTY;
        let (why, message) = match path {
            _ if is_import_path(self.name) => {
                (Why::Missing, format!("there is no module `{name}`"))
            }
            Some(path) => {
                let message = format!("`{name}` comes from `{path}`, and nobody finds it there");
                (Why::Missing, message)
            }
            None if is_word => (Why::NoName, NO_NAME.to_owned()),
            None if Role::of(self.name).is_text() => match self.name.is_quoted() {
                true => (Why::Text, NO_NAME.to_owned()),
                false => (Why::NoName, NO_NAME.to_owned()),
            },
            None if matches!(instead, Instead::Itself) => return None,
            None => (Why::Undecided, format!("nothing declares `{name}`")),
        };
        Some(Doubt::new(why, message))
    }
}
