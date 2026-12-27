//! What the class or the interface of a member is made from, when the member can override the one that is asked about.
//!
//! The compiler does not say that something of it is missing: as long as nobody has loaded `Cart`,
//! `class Row implements Cart { total = 1 }` is a class like any other. So the walk goes up from each class and interface
//! that has a member with this name. It goes only where the asked member can be: nobody makes a type from another one that
//! lies in none of the files behind its imports.

use oma_code_core::ProjectPath;

use super::{Look, MOST_DECLARATIONS};
use crate::class::is_class;
use crate::kin::{has_heritage, heritage, home};
use crate::pinned::{Kind, Part};
use crate::program::{Handle, Reply, Symbol, Type};
use crate::role::Role;
use crate::tree::Node;
use crate::walk::{Choice, Lack, Step};
use crate::ways::Import;

/// What stands for a type by another name.
const ALIASES: [Kind; 2] = [
    Kind::TYPE_ALIAS_DECLARATION,
    Kind::JS_TYPE_ALIAS_DECLARATION,
];

/// Something from which a type is made.
#[derive(Default)]
struct Base {
    target: Option<Symbol>,
    /// The asked member can stand behind it.
    is_near: bool,
    /// It comes from a package or from the library, and that is not loaded.
    outside: Option<Lack>,
}

impl<'l> Look<'l, '_> {
    /// Goes on at the classes and interfaces that have these members.
    pub(super) fn belong<'s>(
        &mut self,
        members: impl IntoIterator<Item = &'s Symbol>,
    ) -> Reply<()> {
        let Some(kin) = self.walk.kin.clone() else {
            return Ok(());
        };
        let declared = members.into_iter().flat_map(|member| &member.declarations);
        let declared = declared.filter(|one| !kin.above.contains(*one));
        for one in declared.take(MOST_DECLARATIONS) {
            let file = self.checker.file_by(one.file())?;
            let home = home(file.node(one));
            if !home.is_missing() {
                self.climb(&Handle::new(&file, home))?;
            }
        }
        Ok(())
    }

    /// The same for the members with this name in a type.
    pub(super) fn belong_in(&mut self, of: Option<Type>, name: &str) -> Reply<()> {
        if self.walk.kin.is_none() {
            return Ok(());
        }
        let found = self.checker.declared_in(of, name)?;
        self.belong(&found)
    }

    /// The same for what the key of an object can mean. When the type of the object is made from the object itself, as for
    /// `freeze({ total: 1 })`, only what it has to fit says that.
    pub(super) fn belong_by_key(
        &mut self,
        object: Node<'l>,
        name: &str,
        found: &[Symbol],
        expected: Option<&Type>,
    ) -> Reply<()> {
        if self.walk.kin.is_none() {
            return Ok(());
        }
        self.belong(found)?;
        let suggested = self.suggested(object, name, found, expected)?;
        self.belong(&suggested.unwrap_or_default())
    }

    /// Goes on at what this type is made from.
    fn climb(&mut self, type_: &Handle) -> Reply<()> {
        if self.can_have(type_)? {
            self.seen.next.push(Step::Kin(type_.clone()));
        }
        Ok(())
    }

    /// Can the asked member stand behind this type?
    fn can_have(&self, type_: &Handle) -> Reply<bool> {
        let file = self.checker.file_by(type_.file())?;
        let kin = self.walk.kin.as_ref();
        Ok(kin.is_some_and(|kin| self.checker.can_be_made(&file, file.node(type_), kin)))
    }

    /// What is such a type made from, and what of that is missing?
    pub(super) fn kin(&mut self, type_: Node<'l>) -> Reply<()> {
        self.choose(Choice::Here);
        if !has_heritage(type_.kind()) {
            // `type Cart = Order & { total: number }`
            self.made_of(type_.child(Part::Type), false)?;
            return Ok(());
        }
        let name = type_.child(Part::Name);
        if !name.is_missing() {
            let others = self.checker.others(self.file, type_)?;
            let mut others = others.iter().take(MOST_DECLARATIONS);
            others.try_for_each(|one| self.climb(one))?;
            // Another file can say that it extends something.
            self.seen.declares.push(name.text().into_owned());
        }
        if self.file.path.is_none() {
            return Ok(());
        }
        for base in heritage(type_) {
            let is_extended = is_class(type_) && !base.parent().implements();
            self.made_of(base, is_extended)?;
            let known = self.checker.type_at(self.file, base)?;
            for (_, declared) in self.checker.classes_in(known)? {
                declared.iter().try_for_each(|one| self.climb(one))?;
            }
        }
        Ok(())
    }

    /// Goes on at what stands in this type. Can the asked member stand behind it? `is_extended`: a class extends it. Then
    /// it is a value, and what stands in `<>` behind it only says of which type its members are.
    fn made_of(&mut self, type_: Node<'l>, is_extended: bool) -> Reply<bool> {
        let joined = [
            Kind::INTERSECTION_TYPE,
            Kind::PARENTHESIZED_TYPE,
            Kind::UNION_TYPE,
        ];
        if joined.contains(&type_.kind()) {
            return self.any(type_, |look, part| look.made_of(part, false));
        }
        if type_.kind() == Kind::TYPE_LITERAL {
            // What it has it declares itself.
            return Ok(false);
        }
        let name = match type_.kind() {
            Kind::EXPRESSION_WITH_TYPE_ARGUMENTS => type_.child(Part::Expression),
            Kind::TYPE_REFERENCE => type_.children().next().unwrap_or(type_.missing()),
            _ => type_.missing(),
        };
        let Some(words) = words(name) else {
            return self.made_by(type_);
        };
        let mut base = Base::default();
        for word in words {
            let is_near = base.is_near;
            base = self.base(word)?;
            base.is_near |= is_near;
        }
        let declared = base.target.map_or(Vec::new(), |target| target.declarations);
        let (mut is_alias, mut is_packed) = (base.outside.is_some(), false);
        for one in declared.iter().take(MOST_DECLARATIONS) {
            if has_heritage(one.kind()) {
                self.climb(one)?;
            } else if ALIASES.contains(&one.kind()) {
                is_alias = true;
                match self.checker.path(one.file()) {
                    Some(_) => self.climb(one)?,
                    None => is_packed |= !self.checker.is_library(one.file()),
                }
            } else if is_extended {
                return self.made_by(type_);
            }
        }
        if is_extended || !is_alias {
            return Ok(base.is_near);
        }
        // `Pick<Cart, "total">`: such a name can take its members from what it is given.
        let given = type_.child(Part::TypeArguments);
        let is_given = self.any(given, |look, one| match one.kind() {
            Kind::TYPE_LITERAL => look.made_by(one),
            _ => look.made_of(one, false),
        })?;
        if is_given {
            self.seen.lacks.extend(base.outside);
            if is_packed {
                self.names(name);
            }
        }
        Ok(base.is_near || is_given)
    }

    fn any(
        &mut self,
        of: Node<'l>,
        mut look: impl FnMut(&mut Self, Node<'l>) -> Reply<bool>,
    ) -> Reply<bool> {
        let mut is_any = false;
        for part in of.children() {
            is_any |= look(self, part)?;
        }
        Ok(is_any)
    }

    /// The same for something that only the compiler works out, like `mixed(Basket)` and `Shop["cart"]`.
    fn made_by(&mut self, type_: Node<'l>) -> Reply<bool> {
        let words = std::iter::once(type_).chain(type_.below());
        let words = words.filter(|word| word.kind() == Kind::IDENTIFIER);
        let mut is_near = false;
        for word in words.filter(|word| Role::of(*word) == Role::Name) {
            is_near = is_near || self.base(word)?.is_near;
        }
        if is_near {
            self.names(type_);
        }
        Ok(is_near)
    }

    /// What this name means. Of what is missing there only that counts behind which the asked member can stand.
    fn base(&mut self, word: Node<'l>) -> Reply<Base> {
        let known = self.seen.lacks.len();
        let symbol = self.checker.symbol_at(self.file, word.end() - 1)?;
        let target = self.target(symbol, word)?;
        let mut base = Base::default();
        for lack in self.seen.lacks.split_off(known) {
            match &lack {
                Lack::File(import) if !self.is_missing(import)? => {}
                Lack::File(_) | Lack::Unknown => {
                    base.is_near = true;
                    self.seen.lacks.push(lack);
                }
                Lack::Global(name) | Lack::Plain(name) => {
                    self.seen.declares.push(name.clone());
                    base.outside = Some(lack);
                }
                Lack::Package(_) => base.outside = Some(lack),
                _ => {}
            }
        }
        let declared = target.iter().flat_map(|target| &target.declarations);
        for one in declared.filter(|one| self.checker.path(one.file()).is_some()) {
            base.is_near = base.is_near || self.can_have(one)?;
        }
        base.target = target;
        Ok(base)
    }

    /// Can the asked member stand behind an import that leads nowhere so far? What is missing is one of our files, or a
    /// config that nobody can read says where it leads.
    fn is_missing(&self, import: &Import) -> Reply<bool> {
        let (ways, kin) = (self.walk.ways, self.walk.kin.as_ref());
        let way = ways.follow(import);
        let mut files = way.files.iter().filter_map(|file| ways.inside(file));
        if files.any(|file| kin.is_none_or(|kin| kin.is_near(&file, &import.name))) {
            return Ok(!self.has_all(&way)?);
        }
        let importer = ways.inside(&import.file);
        let hides = |file: &ProjectPath| kin.is_some_and(|kin| kin.hiding.contains(file));
        Ok(!import.path.starts_with('.') && importer.is_some_and(|file| hides(&file)))
    }
}

/// The words of a plain name like `Cart` and `shop.Cart`.
fn words(name: Node) -> Option<Vec<Node>> {
    let (left, last) = match name.kind() {
        Kind::IDENTIFIER => return Some(vec![name]),
        Kind::QUALIFIED_NAME => (Part::Left, Part::Right),
        Kind::PROPERTY_ACCESS_EXPRESSION => (Part::Expression, Part::Name),
        _ => return None,
    };
    let mut words = words(name.child(left))?;
    words.push(name.child(last));
    Some(words)
}
