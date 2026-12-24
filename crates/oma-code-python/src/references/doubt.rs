//! Places that `ty` says nothing about: a value without a type, the name of an argument, a name between quotes.
//! What stands around them can tell more.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use oma_code_core::{ProjectPath, Refusal, SourceText, Why};

use super::classes::{Way, Whose};
use super::{Left, Search};
use crate::definition::{nowhere, unknown};
use crate::mentions::{Look, Mention, Scope};
use crate::tokens::{Role, Tokens, in_name};
use crate::ty::{Spot, Target, Ty, Type};

/// Functions that set fields of any class by the names of their arguments.
const SETS_FIELDS: [&str; 4] = ["replace", "evolve", "partial", "partialmethod"];

/// What nobody knows yet, and the value whose type can tell it: `cart` in `cart.total`.
type Doubt = (Left, Option<Spot>);

impl Search<'_> {
    /// What about the names that `ty` does not know?
    pub(super) fn look_around(
        &mut self,
        ty: &mut Ty,
        mentions: Vec<Mention>,
    ) -> Result<Vec<Doubt>, Refusal> {
        let mut doubts = Vec::new();
        let (mut asked, mut arguments) = (Vec::new(), Vec::new());
        for mention in mentions {
            let tokens = self.files.tokens(&mention.spot.path)?;
            let token = mention.token;
            let end = match (mention.look, tokens.role_of(token)) {
                (Look::Key | Look::Type | Look::Text, _) => {
                    let bracket = tokens.bracket(token);
                    bracket.filter(|bracket| tokens.is(*bracket, "["))
                }
                (_, Role::Attribute) => Some(token - 1),
                (_, Role::Argument) => {
                    arguments.push(mention);
                    continue;
                }
                (_, Role::Import) => {
                    if !self.files.is_foreign(&tokens, token)? {
                        let message = nowhere(&tokens, mention.spot.offset).unwrap_or_default();
                        doubts.push((Left::new(mention, Why::Missing, message), None));
                    }
                    continue;
                }
                _ => None,
            };
            let chain = end.map(|end| tokens.chain(end)).unwrap_or_default();
            // The begin of `package.module.name`, and the last name before ours.
            let spot = |token: &usize| Spot::new(&mention.spot.path, tokens.range(*token).start);
            let ends = chain.last().map(spot).zip(chain.first().map(spot));
            asked.push((mention, ends));
        }
        let ends = asked.iter().filter_map(|(_, ends)| ends.clone());
        let ends: Vec<_> = ends.flat_map(<[_; 2]>::from).collect();
        let mut led = ty.definitions(&ends)?.into_iter();
        for (mention, ends) in asked {
            let tokens = self.files.tokens(&mention.spot.path)?;
            let (why, message) = unknown(&tokens, mention.spot.offset);
            let Some((_, last)) = ends else {
                match mention.look {
                    Look::Text => doubts.push((Left::text(mention), None)),
                    // Nothing that is called takes a type.
                    Look::Type => {}
                    _ => doubts.push((Left::new(mention, why, message), None)),
                }
                continue;
            };
            let mut led = led.by_ref().map(Result::unwrap_or_default);
            let (begin, end) = (
                led.next().unwrap_or_default(),
                led.next().unwrap_or_default(),
            );
            match mention.look {
                // With its packages hidden `ty` does not know that this takes a type.
                Look::Type | Look::Text if self.is_import(&begin)? => {
                    let message = "nobody knows here whether this text is a type".to_owned();
                    doubts.push((Left::new(mention, Why::Missing, message), None));
                }
                Look::Text => doubts.push((Left::text(mention), None)),
                Look::Type => {}
                // `Colour["RED"]`
                Look::Key if self.is_owner(&end) => {
                    self.uses.insert(mention.spot);
                }
                // No package knows a type of this project, as long as nothing is called on the way.
                _ if self.is_outside(&begin)? => {}
                Look::Key => doubts.push((Left::text(mention), Some(last))),
                _ => doubts.push((Left::new(mention, why, message), Some(last))),
            }
        }
        doubts.extend(self.arguments(ty, arguments)?);
        Ok(doubts)
    }

    /// Names of arguments that no parameter has: what is called there takes any, or nobody knows it.
    fn arguments(&mut self, ty: &mut Ty, mentions: Vec<Mention>) -> Result<Vec<Doubt>, Refusal> {
        let mut doubts = Vec::new();
        let (mut asked, mut spots) = (Vec::new(), Vec::new());
        for mention in mentions {
            let path = &mention.spot.path;
            let tokens = self.files.tokens(path)?;
            match tokens.called(mention.token) {
                Some(called) => {
                    spots.push(Spot::new(path, tokens.range(called).start));
                    asked.push((mention, called));
                }
                None => {
                    let (why, message) = unknown(&tokens, mention.spot.offset);
                    doubts.push((Left::new(mention, why, message), None));
                }
            }
        }
        for ((mention, called), led) in asked.into_iter().zip(ty.definitions(&spots)?) {
            let tokens = self.files.tokens(&mention.spot.path)?;
            let led = led.unwrap_or_default();
            let is_outside = self.is_outside(&led)?;
            let in_pattern = tokens.in_pattern(mention.token);
            let way = if in_pattern {
                Way::Attribute
            } else {
                Way::Call
            };
            // `Cart(total=1)`: whatever makes the class, this is its member.
            let whose = match self.class_at(&tokens, &mention.spot.path, called, &led)? {
                Some(class) => self.whose(ty, &class, way)?,
                None => Whose::Unknown,
            };
            let called = tokens.text(called);
            if whose == Whose::Ours {
                self.uses.insert(mention.spot);
            } else if is_outside && SETS_FIELDS.contains(&called) {
                let message = format!("`{called}` takes the names of all fields");
                let value = subject(&tokens, &mention);
                doubts.push((Left::new(mention, Why::Text, message), value));
            } else if whose != Whose::Other && !(is_outside && in_pattern) {
                let (why, mut message) = unknown(&tokens, mention.spot.offset);
                if !led.is_empty() {
                    let name = tokens.text(mention.token);
                    message = format!("`{called}` has no parameter `{name}`, but may take any");
                }
                doubts.push((Left::new(mention, why, message), None));
            }
        }
        Ok(doubts)
    }

    /// The class of the project that a name means, by what it leads to. In a method `cls` is the one around it.
    fn class_at(
        &self,
        tokens: &Tokens,
        path: &ProjectPath,
        name: usize,
        led: &[Target],
    ) -> Result<Option<Spot>, Refusal> {
        if tokens.is(name, "cls") {
            return Ok(class_around(tokens, path, name));
        }
        let [Target::Inside(spot)] = led else {
            return Ok(None);
        };
        Ok(self.is_class(spot)?.then(|| spot.clone()))
    }

    pub(super) fn is_class(&self, spot: &Spot) -> Result<bool, Refusal> {
        let tokens = self.files.tokens(&spot.path)?;
        let token = tokens.at(spot.offset);
        Ok(token.is_some_and(|token| tokens.before(token) == "class"))
    }

    /// Is one of these the class that has the asked member?
    fn is_owner(&self, led: &[Target]) -> bool {
        matches!(&self.asked.scope, Scope::Member(owner) if led.iter().any(|one| owner.is(one)))
    }

    /// Names that are given as text. No type leads there, so they are named, except where it is clear what has them.
    pub(super) fn in_texts(
        &mut self,
        ty: &mut Ty,
        mentions: Vec<Mention>,
    ) -> Result<Vec<Doubt>, Refusal> {
        let mut doubts = Vec::new();
        let mut others = Vec::new();
        for mention in mentions {
            let tokens = self.files.tokens(&mention.spot.path)?;
            let name = &tokens.source().as_str()[tokens.content(mention.token)];
            let mut declared = self.asked.declared.iter();
            let is_declaring = declared.any(|spot| spot.path == mention.spot.path);
            match mention.look {
                Look::Member => {
                    let value = subject(&tokens, &mention);
                    doubts.push((Left::text(mention), value));
                }
                Look::Decorator => {
                    let class = class_around(&tokens, &mention.spot.path, mention.token);
                    if let Some(class) = class
                        && let Whose::Ours | Whose::Unclear =
                            self.whose(ty, &class, Way::Attribute)?
                    {
                        doubts.push((Left::text(mention), None));
                    }
                }
                Look::Listed if is_declaring && name == self.asked.name => {
                    self.uses.insert(mention.spot);
                }
                Look::Value if !self.can_be_seen(&mention.spot.path) => {}
                _ => others.push(mention),
            }
        }
        // A name in `__all__` means what it means at the end of the file, and one for pytest what a fixture gets that
        // asks for it. So this gets written there.
        let mut texts = BTreeMap::new();
        let mut ends = Vec::new();
        for mention in &others {
            let path = &mention.spot.path;
            let tokens = self.files.tokens(path)?;
            let source = tokens.source().as_str();
            let text = texts.entry(path).or_insert_with(|| format!("{source}\n"));
            let class = tokens.class_around(mention.token);
            let (before, behind) = asking(mention.look, class.map(|class| tokens.text(class)));
            text.push_str(&before);
            ends.push(Spot::new(path, text.len()));
            let name = source[mention.spot.offset..].split(|c| !in_name(c)).next();
            text.push_str(name.unwrap_or_default());
            text.push_str(behind);
        }
        for (path, text) in texts {
            ty.write(path, Arc::new(SourceText::new(text)))?;
        }
        let led = ty.definitions(&ends)?;
        for ((mention, end), led) in others.into_iter().zip(ends).zip(led) {
            let led = led.unwrap_or_default();
            if led.iter().any(|target| self.is_ours(target)) {
                if mention.look == Look::Value {
                    doubts.push((Left::text(mention), None));
                } else {
                    self.uses.insert(mention.spot);
                }
            } else if led.is_empty() || led == [Target::Inside(end)] || self.lost(&led)?.is_some() {
                let message = "nobody knows here where this name comes from".to_owned();
                doubts.push((Left::new(mention, Why::Missing, message), None));
            }
        }
        Ok(doubts)
    }

    /// Whose member is it, by the type of the value in front?
    pub(super) fn by_types(
        &mut self,
        ty: &mut Ty,
        untyped: Vec<(Left, Spot)>,
    ) -> Result<Vec<Left>, Refusal> {
        let asked = self.asked;
        let spots = untyped
            .iter()
            .flat_map(|(left, value)| [value, &left.mention.spot]);
        let spots: Vec<_> = spots.cloned().collect();
        let mut types = ty.types(&spots)?.into_iter();
        let mut types = types
            .by_ref()
            .map(|types| types.unwrap_or_else(|_| vec![Type::Any]));
        let (mut still, mut never, mut declared) = (Vec::new(), Vec::new(), Vec::new());
        for (left, value) in untyped {
            let values = types.next().unwrap_or_default();
            let own = types.next().unwrap_or_default();
            // `ty` does not say what `self` and `cls` are.
            if !values.iter().any(|one| matches!(one, Type::Class(_)))
                && let Some(class) = self.class_of_self(&value)?
            {
                match self.whose(ty, &class, Way::Attribute)? {
                    Whose::Ours => {
                        self.uses.insert(left.mention.spot);
                        continue;
                    }
                    Whose::Other => continue,
                    Whose::Unknown | Whose::Unclear if asked.scope == Scope::Module => continue,
                    Whose::Unknown | Whose::Unclear | Whose::Any => {}
                }
            }
            if [&values, &own]
                .iter()
                .any(|types| types.contains(&Type::Never))
            {
                never.push(left);
                continue;
            }
            let classes = values.iter().map(|one| match one {
                Type::Class(class) => Some(class),
                Type::Any | Type::Object | Type::Never | Type::Other => None,
            });
            let classes = classes.collect::<Option<Vec<_>>>().unwrap_or_default();
            if classes.is_empty() {
                declared.push((left, value));
                continue;
            }
            let mut whose = Vec::new();
            for class in classes {
                whose.push(match class {
                    Target::Inside(class) => self.whose(ty, class, Way::Attribute)?,
                    Target::Module(_) | Target::Outside(..) => Whose::Unknown,
                });
            }
            let can_be = |one| whose.contains(&one);
            if can_be(Whose::Ours) {
                self.uses.insert(left.mention.spot);
                continue;
            }
            let is_open = match &asked.scope {
                // Nothing else than a dictionary has the key of one.
                Scope::Member(owner) if owner.is_dictionary => false,
                // `getattr(base, "total")` asks for what only some classes below have. And an attribute without
                // a type can come from a class that nobody knows.
                Scope::Member(_) => {
                    let is_untyped = own.contains(&Type::Any) || own.contains(&Type::Object);
                    let is_unsure = left.why == Why::Text || is_untyped;
                    let is_open = can_be(Whose::Any) || can_be(Whose::Unclear);
                    is_open || can_be(Whose::Unknown) && is_unsure
                }
                // It belongs to a module, and this is none. But it can stand for one.
                Scope::Module => can_be(Whose::Any),
                Scope::Parameter | Scope::Local => true,
            };
            if is_open {
                still.push(left);
            }
        }
        still.extend(self.by_declared_types(ty, declared)?);
        still.extend(self.without_exits(ty, never)?);
        Ok(still)
    }

    fn class_of_self(&self, value: &Spot) -> Result<Option<Spot>, Refusal> {
        let tokens = self.files.tokens(&value.path)?;
        let token = tokens.at(value.offset);
        let token = token.filter(|token| matches!(tokens.text(*token), "self" | "cls"));
        Ok(token.and_then(|token| class_around(&tokens, &value.path, token)))
    }

    /// Where a value without a type was put into something that is declared with one, `ty` goes on without a type.
    fn by_declared_types(
        &mut self,
        ty: &mut Ty,
        untyped: Vec<(Left, Spot)>,
    ) -> Result<Vec<Left>, Refusal> {
        let Scope::Member(owner) = &self.asked.scope else {
            return Ok(untyped.into_iter().map(|(left, _)| left).collect());
        };
        let values: Vec<_> = untyped.iter().map(|(_, value)| value.clone()).collect();
        let mut still = Vec::new();
        for ((left, _), led) in untyped.into_iter().zip(ty.definitions(&values)?) {
            let led = led.unwrap_or_default().into_iter();
            let spots = led.filter_map(|target| match target {
                Target::Inside(spot) => Some(spot),
                Target::Module(_) | Target::Outside(..) => None,
            });
            let types = ty.types(&spots.collect::<Vec<_>>())?.into_iter();
            let types: Vec<_> = types.flat_map(Result::unwrap_or_default).collect();
            let is_ours = |one: &Type| matches!(one, Type::Class(class) if owner.is(class));
            if !types.is_empty() && types.iter().all(is_ours) {
                self.uses.insert(left.mention.spot);
            } else {
                still.push(left);
            }
        }
        Ok(still)
    }

    /// `ty` gives no type to code that the program never comes to, and it takes more for that than there is: what
    /// stands behind an `assert` that it holds to be false, for example. So it gets these files once more, without
    /// the statements that leave a function early. After this it can say nothing else about them.
    fn without_exits(&mut self, ty: &mut Ty, never: Vec<Left>) -> Result<Vec<Left>, Refusal> {
        let spots: Vec<_> = never.iter().map(|left| left.mention.spot.clone()).collect();
        for path in spots.iter().map(|spot| &spot.path).collect::<BTreeSet<_>>() {
            let text = self.files.tokens(path)?.without_exits();
            ty.write(path, Arc::new(SourceText::new(text)))?;
        }
        let mut still = Vec::new();
        for (mut left, led) in never.into_iter().zip(ty.definitions(&spots)?) {
            let led = led.unwrap_or_default();
            let ours = led.iter().filter(|target| self.is_ours(target)).count();
            if !led.is_empty() && ours == led.len() {
                self.uses.insert(left.mention.spot);
            } else if led.is_empty() || ours > 0 || self.lost(&led)?.is_some() {
                left.message = "`ty` thinks that the program never comes here".to_owned();
                still.push(left);
            }
        }
        Ok(still)
    }

    /// When a method sets an attribute that its class inherits, `ty` takes that for a new one of this class, and
    /// leads there from all its objects. But an object has only one with this name.
    pub(super) fn find_inherited<'t>(
        &mut self,
        ty: &mut Ty,
        led: impl Iterator<Item = &'t Target>,
    ) -> Result<(), Refusal> {
        if !self.asked.is_member() {
            return Ok(());
        }
        let mut seen = BTreeSet::new();
        for target in led {
            if let Target::Inside(spot) = target
                && seen.insert(spot)
                && !self.is_ours(target)
            {
                let tokens = self.files.tokens(&spot.path)?;
                if let Some(token) = tokens.at(spot.offset)
                    && tokens.role_of(token) == Role::Attribute
                    && let Some(class) = tokens.class_around(token)
                {
                    let name = tokens.text(class);
                    let class = Spot::new(&spot.path, tokens.range(class).start);
                    match self.whose(ty, &class, Way::Attribute)? {
                        Whose::Ours => {
                            self.uses.insert(spot.clone());
                        }
                        Whose::Unclear => {
                            let why =
                                format!("nobody knows all classes that `{name}` is made from");
                            self.unclear.insert(spot.clone(), why);
                        }
                        Whose::Other | Whose::Unknown | Whose::Any => {}
                    }
                }
            }
        }
        Ok(())
    }

    fn is_import(&self, led: &[Target]) -> Result<bool, Refusal> {
        for target in led {
            if let Target::Inside(spot) = target {
                let tokens = self.files.tokens(&spot.path)?;
                let token = tokens.at(spot.offset);
                if token.is_some_and(|token| tokens.import_at(token).is_some()) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Does all of this lie in packages, whether they are there or not?
    fn is_outside(&self, led: &[Target]) -> Result<bool, Refusal> {
        for target in led {
            let is_outside = match target {
                Target::Outside(..) => true,
                Target::Module(_) => false,
                Target::Inside(spot) => self.is_foreign(spot)?,
            };
            if !is_outside {
                return Ok(false);
            }
        }
        Ok(!led.is_empty())
    }

    /// Does the import at this place lead out of the project?
    pub(super) fn is_foreign(&self, spot: &Spot) -> Result<bool, Refusal> {
        let tokens = self.files.tokens(&spot.path)?;
        let token = tokens.at(spot.offset);
        token.map_or(Ok(false), |token| self.files.is_foreign(&tokens, token))
    }
}

fn class_around(tokens: &Tokens, path: &ProjectPath, token: usize) -> Option<Spot> {
    let class = tokens.class_around(token)?;
    Some(Spot::new(path, tokens.range(class).start))
}

fn subject(tokens: &Tokens, mention: &Mention) -> Option<Spot> {
    let value = tokens.subject(mention.token)?;
    Some(Spot::new(&mention.spot.path, tokens.range(value).start))
}

/// Code that uses a name at the end of a file, before the name and behind it.
fn asking(look: Look, class: Option<&str>) -> (String, &'static str) {
    const IMPORT: &str = "from pytest import fixture";
    let before = match (look, class) {
        (Look::Request | Look::Value, None) => format!("{IMPORT}\n@fixture\ndef more("),
        (Look::Request | Look::Value, Some(class)) => {
            format!("{IMPORT}\nclass TestMore({class}):\n    @fixture\n    def more(self, ")
        }
        _ => return (String::new(), "\n"),
    };
    (before, "): ...\n")
}
