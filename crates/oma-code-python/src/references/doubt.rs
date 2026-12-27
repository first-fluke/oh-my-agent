//! Places that `ty` says nothing about: a value without a type, the name of an argument, a name between quotes.
//! What stands around them can tell more.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use oma_code_core::{ProjectPath, Refusal, SourceText, Why};

use super::classes::{Way, Whose};
use super::{Left, Search};
use crate::definition::{
    UNREACHED, nowhere, relevant_dead_conditions, typed, unknown, unreached, unreached_types,
};
use crate::kin::SETS_FIELDS;
use crate::meaning::write_behind;
use crate::mentions::{Asked, Look, Mention, Scope};
use crate::tokens::{Kind, Role, Tokens, name_at};
use crate::ty::{Spot, Target, Ty, Type};

/// Functions of Python that take arguments with any names, by their modules. They write the names in a text, or compare them
/// with their own.
const SHOWS_NAMES: [(&str, &str); 7] = [
    ("builtins", "format"),
    ("importlib.metadata", "entry_points"),
    ("importlib.metadata", "select"),
    ("string", "format"),
    ("string", "safe_substitute"),
    ("string", "substitute"),
    ("unittest.case", "subTest"),
];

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
                // The standard module has no such attribute. Check the import
                // order again before dismissing the project file of that name.
                Look::Name if let Some(module) = hidden_module(self.asked, &end) => {
                    let file = &self.asked.declared[0].path;
                    let message = format!("`{module}` can be a module of Python or {file} here");
                    doubts.push((Left::new(mention, Why::Undecided, message), None));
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
        let mut kept = Vec::new();
        for ((mention, called), led) in asked.into_iter().zip(ty.definitions(&spots)?) {
            let tokens = self.files.tokens(&mention.spot.path)?;
            let led = led.unwrap_or_default();
            let is_outside = self.is_outside(&led)?;
            let in_pattern = tokens.in_pattern(mention.token);
            let way = if in_pattern {
                Way::Attribute
            } else if tokens.is(called, "cls") {
                Way::AnyCall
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
                kept.push((Left::new(mention, Why::Text, message), value));
            } else if whose != Whose::Other
                && !(is_outside && in_pattern)
                && !shows_names(called, &led)
            {
                let (why, mut message) = unknown(&tokens, mention.spot.offset);
                if !led.is_empty() {
                    let name = tokens.text(mention.token);
                    message = format!("`{called}` has no parameter `{name}`, but may take any");
                }
                doubts.push((Left::new(mention, why, message), None));
            }
        }
        let values = kept.iter().filter_map(|(_, value)| value.clone());
        let mut led = ty.definitions(&values.collect::<Vec<_>>())?.into_iter();
        for (left, value) in kept {
            let led = value.as_ref().and_then(|_| led.next()?.ok());
            // `partial(add, total=1)` keeps it for `add`.
            match self.parameter(&led.unwrap_or_default())? {
                Some(parameter) if self.asked.declared.contains(&parameter) => {
                    self.uses.insert(left.mention.spot);
                }
                Some(_) => {}
                None => doubts.push((left, value)),
            }
        }
        Ok(doubts)
    }

    /// The parameter with the asked name, when a name leads to a function that has one. Decorators can make another function
    /// of it.
    fn parameter(&self, led: &[Target]) -> Result<Option<Spot>, Refusal> {
        let [Target::Inside(spot)] = led else {
            return Ok(None);
        };
        let tokens = self.files.tokens(&spot.path)?;
        let function = tokens.at(spot.offset);
        let function = function.filter(|function| tokens.decorators(*function).is_empty());
        let parameter = function.and_then(|function| tokens.taking(function, &self.asked.name));
        Ok(parameter.map(|at| Spot::new(&spot.path, tokens.range(at).start)))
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
        let mut led = led.iter();
        led.any(|one| matches!(one, Target::Inside(class) if self.asked.owns(class)))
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
            let is_declaring = self.asked.is_declared_in(&mention.spot.path);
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
        let mut names = Vec::new();
        for mention in &others {
            let Spot { path, offset } = &mention.spot;
            let tokens = self.files.tokens(path)?;
            let class = tokens.class_around(mention.token);
            let (before, behind) = asking(mention.look, class.map(|class| tokens.text(class)));
            let name = name_at(tokens.source().as_str(), *offset);
            names.push((path, before, name.to_owned() + behind));
        }
        let ends = write_behind(ty, self.files, names)?;
        let mut led = ty.definitions(&ends)?;
        self.count_above(&ends, &mut led);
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

    /// Whose member is it, by the type of the value in front? Without such a value `ty` can only say that the program
    /// never comes here.
    pub(super) fn by_types(
        &mut self,
        ty: &mut Ty,
        untyped: Vec<Doubt>,
    ) -> Result<Vec<Left>, Refusal> {
        let asked = self.asked;
        let mut spots = Vec::new();
        for (left, value) in &untyped {
            let own = typed(self.files, &left.mention.spot)?;
            spots.extend([value.as_ref().unwrap_or(&own).clone(), own]);
        }
        let mut types = ty.types(&spots)?.into_iter();
        let mut types = types
            .by_ref()
            .map(|types| types.unwrap_or_else(|_| vec![Type::Any]));
        let (mut still, mut never, mut declared) = (Vec::new(), Vec::new(), Vec::new());
        for (left, value) in untyped {
            let values = types.next().unwrap_or_default();
            let own = types.next().unwrap_or_default();
            let tokens = self.files.tokens(&left.mention.spot.path)?;
            let is_exact = self.exact.contains(&left.mention.spot);
            let way = match (tokens.role_of(left.mention.token), is_exact) {
                (Role::Argument, true) => Way::Call,
                (Role::Argument, false) => Way::AnyCall,
                (_, true) => Way::OfClass,
                (_, false) => Way::Attribute,
            };
            // `ty` does not say what `self` and `cls` are.
            if !values.iter().any(|one| matches!(one, Type::Class(_)))
                && let Some(value) = &value
                && let Some(class) = self.class_of_self(value)?
            {
                match self.whose(ty, &class, way)? {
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
            let Some(value) = value else {
                still.push(left);
                continue;
            };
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
                    Target::Inside(class) => self.whose(ty, class, way)?,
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
                Scope::File(_) | Scope::Parameter | Scope::Local => true,
            };
            if is_open {
                still.push(left);
            }
        }
        still.extend(self.by_declared_types(ty, declared)?);
        still.extend(self.in_unreached(ty, never)?);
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
        if !self.asked.is_member() {
            return Ok(untyped.into_iter().map(|(left, _)| left).collect());
        }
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
            let above = &self.asked.kin.above.classes;
            let is_ours = |one: &Type| match one {
                Type::Class(Target::Inside(class)) => {
                    self.asked.owns(class) || above.contains(class)
                }
                _ => false,
            };
            if !types.is_empty() && types.iter().all(is_ours) {
                self.uses.insert(left.mention.spot);
            } else {
                still.push(left);
            }
        }
        Ok(still)
    }

    /// Whose member is it in code that the program never comes to?
    fn in_unreached(&mut self, ty: &mut Ty, never: Vec<Left>) -> Result<Vec<Left>, Refusal> {
        let spots: Vec<_> = never.iter().map(|left| left.mention.spot.clone()).collect();
        let mut still = Vec::new();
        let mut all = unreached(ty, self.files, &spots)?;
        self.count_above(&spots, &mut all);
        for (mut left, led) in never.into_iter().zip(all) {
            let led = led.unwrap_or_default();
            let ours = led.iter().filter(|target| self.is_ours(target)).count();
            if !led.is_empty() && ours == led.len() {
                self.uses.insert(left.mention.spot);
            } else if led.is_empty() || ours > 0 || self.lost(&led)?.is_some() {
                left.message = UNREACHED.to_owned();
                still.push(left);
            }
        }
        Ok(still)
    }

    /// Names in unreachable code whose static declarations mix several branches (e.g. `if PY2: from old import X as T`
    /// / `else: from new import Y as T`). Re-evaluate their type with the branch made reachable so only the branch
    /// that actually runs there counts.
    pub(super) fn in_unreached_mixed(
        &mut self,
        ty: &mut Ty,
        items: Vec<(Left, Vec<Target>)>,
    ) -> Result<Vec<Left>, Refusal> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let spots: Vec<_> = items
            .iter()
            .map(|(left, _)| left.mention.spot.clone())
            .collect();
        let mut still = Vec::new();
        for ((mut left, led), tdefs) in items
            .into_iter()
            .zip(unreached_types(ty, self.files, &spots)?)
        {
            let tdefs = tdefs.unwrap_or_default();
            if self.targets_overlap(&tdefs, &led) {
                let ours = tdefs.iter().filter(|target| self.is_ours(target)).count();
                if ours == tdefs.len() && ours > 0 {
                    self.uses.insert(left.mention.spot);
                } else if ours > 0 {
                    left.message = UNREACHED.to_owned();
                    still.push(left);
                }
            } else {
                left.message = UNREACHED.to_owned();
                still.push(left);
            }
        }
        Ok(still)
    }

    /// Do `tdefs` from `textDocument/typeDefinition` identify one or more of the static declarations in `led`?
    pub(super) fn targets_overlap(&self, tdefs: &[Target], led: &[Target]) -> bool {
        !tdefs.is_empty()
            && tdefs.iter().any(|td| {
                led.contains(td) || (self.is_ours(td) && led.iter().any(|one| self.is_ours(one)))
            })
    }

    /// Mentions in living code that `ty` resolved to something else, when a dead branch (e.g. `if PY2:`) could have
    /// supplied a value or alias of ours instead. Short-circuits in memory by receiver/target scope before touching
    /// `ty`, probes only branches that can affect those targets, and batches rewrites across all unguarded mentions.
    pub(super) fn in_dead_branches(
        &mut self,
        ty: &mut Ty,
        mentions: Vec<Mention>,
    ) -> Result<Vec<Left>, Refusal> {
        let mut live = Vec::new();
        let mut initial_targets: BTreeMap<ProjectPath, Vec<(Option<usize>, String)>> =
            BTreeMap::new();
        // Module-qualified receiver accesses like `compat.tool.close()`: `(file, mod_name, member_name)`.
        let mut mod_accesses: Vec<(ProjectPath, String, String)> = Vec::new();
        for mention in mentions {
            let path = &mention.spot.path;
            let tokens = self.files.tokens(path)?;
            if tokens.role_of(mention.token) == Role::Import
                && tokens.import_alias_target(mention.token).is_some()
            {
                continue;
            }
            let scope = tokens.enclosing_def(mention.token);
            let target = if tokens.before(mention.token) == "." && mention.token >= 2 {
                let prev = mention.token - 2;
                let base = if tokens.is(prev, ")") {
                    tokens
                        .bracket(prev)
                        .and_then(|open| open.checked_sub(1))
                        .filter(|at| tokens.kind(*at) == Some(Kind::Name))
                } else if tokens.kind(prev) == Some(Kind::Name) {
                    Some(prev)
                } else {
                    None
                };
                let Some(base) = base else { continue };
                let name = tokens.text(base);
                if matches!(name, "self" | "cls") {
                    continue;
                }
                if tokens.before(base) == "." {
                    if base >= 2 && tokens.is(base - 2, "self") {
                        // `self.tool.close()` -> check assignments to `self.tool` in this file.
                        Some((scope, name.to_owned()))
                    } else {
                        let root = tokens.value(mention.token - 1);
                        let root_name = tokens.text(root);
                        if tokens.kind(root) == Some(Kind::Name)
                            && !matches!(root_name, "self" | "cls")
                        {
                            mod_accesses.push((
                                path.clone(),
                                root_name.to_owned(),
                                name.to_owned(),
                            ));
                            Some((scope, root_name.to_owned()))
                        } else {
                            None
                        }
                    }
                } else {
                    Some((scope, name.to_owned()))
                }
            } else {
                Some((scope, tokens.text(mention.token).to_owned()))
            };
            if let Some(target) = target {
                initial_targets
                    .entry(path.clone())
                    .or_default()
                    .push(target);
                live.push(mention);
            }
        }
        if live.is_empty() {
            return Ok(Vec::new());
        }
        // Expand targets in memory: local probing includes parameter annotations (`def f(x: T)`), while cross-file
        // import lookup only follows direct receivers and assignments (avoiding `ty.definitions` on every type
        // annotation in the project).
        let mut targets: BTreeMap<ProjectPath, Vec<(Option<usize>, String)>> = BTreeMap::new();
        let mut import_targets: BTreeMap<ProjectPath, Vec<(Option<usize>, String)>> =
            BTreeMap::new();
        for (path, init) in &initial_targets {
            let tokens = self.files.tokens(path)?;
            targets.insert(path.clone(), tokens.expand_targets(init, true));
            import_targets.insert(path.clone(), tokens.expand_targets(init, false));
        }
        // Only follow non-foreign project imports whose bound name is in `import_targets` (skipping local variables,
        // parameters, attributes, live `if TYPE_CHECKING:` imports, and stdlib/third-party imports completely).
        let mut origin_spots: Vec<Spot> = Vec::new();
        let mut origin_meta: Vec<(ProjectPath, String)> = Vec::new();
        let mut seen_origins: BTreeSet<(Spot, String)> = BTreeSet::new();
        let mut push_origin = |spot: Spot, from_file: &ProjectPath, orig_name: &str| {
            if seen_origins.insert((spot.clone(), orig_name.to_owned())) {
                origin_spots.push(spot);
                origin_meta.push((from_file.clone(), orig_name.to_owned()));
            }
        };
        for (path, file_targets) in &import_targets {
            let tokens = self.files.tokens(path)?;
            let wanted_names: BTreeSet<&str> =
                file_targets.iter().map(|(_, n)| n.as_str()).collect();
            for import in tokens.imports() {
                if tokens.in_live_type_checking(import.all.start) {
                    continue;
                }
                if import.is_from() {
                    let mod_tok = import
                        .module
                        .last()
                        .copied()
                        .or_else(|| (import.dots > 0).then_some(import.all.start + 1));
                    if import.star {
                        if let Some(mod_tok) = mod_tok
                            && !self.files.is_foreign(&tokens, import.all.end - 1)?
                        {
                            let spot = Spot::new(path, tokens.range(mod_tok).start);
                            for name in &wanted_names {
                                push_origin(spot.clone(), path, name);
                            }
                        }
                        continue;
                    }
                    for (parts, alias) in &import.names {
                        let bound_tok = alias.unwrap_or(parts[0]);
                        let bound_name = tokens.text(bound_tok);
                        if !wanted_names.contains(bound_name)
                            || self.files.is_foreign(&tokens, bound_tok)?
                        {
                            continue;
                        }
                        let orig_name = tokens.text(parts[0]);
                        if let Some(mod_tok) = mod_tok {
                            push_origin(
                                Spot::new(path, tokens.range(mod_tok).start),
                                path,
                                orig_name,
                            );
                        }
                        push_origin(
                            Spot::new(path, tokens.range(parts[0]).start),
                            path,
                            orig_name,
                        );
                    }
                } else {
                    for (parts, alias) in &import.names {
                        let bound_tok = alias.unwrap_or(parts[0]);
                        let bound_name = tokens.text(bound_tok);
                        let Some(&last_part) = parts.last() else {
                            continue;
                        };
                        if self.files.is_foreign(&tokens, bound_tok)? {
                            continue;
                        }
                        for (acc_path, mod_name, member_name) in &mod_accesses {
                            if acc_path == path && mod_name == bound_name {
                                push_origin(
                                    Spot::new(path, tokens.range(last_part).start),
                                    path,
                                    member_name,
                                );
                            }
                        }
                    }
                }
            }
        }
        let mut depends_on: BTreeMap<ProjectPath, BTreeSet<ProjectPath>> = BTreeMap::new();
        if !origin_spots.is_empty() {
            let mut extra_targets: BTreeMap<ProjectPath, Vec<(Option<usize>, String)>> =
                BTreeMap::new();
            for ((from_file, orig_name), led) in
                origin_meta.into_iter().zip(ty.definitions(&origin_spots)?)
            {
                for target in led.unwrap_or_default() {
                    let target_path = match target {
                        Target::Inside(spot) => spot.path,
                        Target::Module(path) => path,
                        Target::Outside(..) => continue,
                    };
                    depends_on
                        .entry(from_file.clone())
                        .or_default()
                        .insert(target_path.clone());
                    extra_targets
                        .entry(target_path)
                        .or_default()
                        .push((None, orig_name.clone()));
                }
            }
            for (path, init) in extra_targets {
                let tokens = self.files.tokens(&path)?;
                let expanded = tokens.expand_targets(&init, false);
                targets.entry(path).or_default().extend(expanded);
            }
        }
        let dead = relevant_dead_conditions(ty, self.files, &targets)?;
        if dead.is_empty() {
            return Ok(Vec::new());
        }
        // Only keep mentions whose own file or resolved origin file actually has a dead condition.
        live.retain(|mention| {
            let path = &mention.spot.path;
            dead.contains_key(path)
                || depends_on
                    .get(path)
                    .is_some_and(|deps| deps.iter().any(|dep| dead.contains_key(dep)))
        });
        if live.is_empty() {
            return Ok(Vec::new());
        }
        // Precompute canonical dead keys per file so each mention only keeps enclosing conditions that match a dead
        // branch key (never touching live type-narrowing conditions).
        let mut dead_keys: BTreeMap<ProjectPath, BTreeSet<Vec<String>>> = BTreeMap::new();
        for (path, ranges) in &dead {
            let tokens = self.files.tokens(path)?;
            let keys = dead_keys.entry(path.clone()).or_default();
            for range in ranges {
                let (key, _) = tokens.condition_key(range.clone());
                if !key.is_empty() {
                    keys.insert(key.into_iter().map(str::to_owned).collect());
                }
            }
        }
        type Enclosing = Vec<(Vec<String>, bool)>;
        let mut unguarded: Vec<Mention> = Vec::new();
        let mut guarded: BTreeMap<(ProjectPath, Enclosing), Vec<Mention>> = BTreeMap::new();
        for mention in live {
            let path = mention.spot.path.clone();
            let mut enclosing = Vec::new();
            if let Some(keys) = dead_keys.get(&path) {
                let tokens = self.files.tokens(&path)?;
                for (range, truth) in tokens.branch_conditions(mention.token).0 {
                    let (key, negated) = tokens.condition_key(range);
                    let owned: Vec<String> = key.into_iter().map(str::to_owned).collect();
                    if keys.contains(&owned) {
                        let req = (owned, truth ^ negated);
                        if !enclosing.contains(&req) {
                            enclosing.push(req);
                        }
                    }
                }
            }
            if enclosing.is_empty() {
                unguarded.push(mention);
            } else {
                guarded.entry((path, enclosing)).or_default().push(mention);
            }
        }
        let mut saved: BTreeMap<ProjectPath, Arc<SourceText>> = BTreeMap::new();
        let mut neutralized: BTreeMap<ProjectPath, Arc<SourceText>> = BTreeMap::new();
        for (dead_path, ranges) in &dead {
            let original = ty.text(dead_path)?;
            let tokens = self.files.tokens(dead_path)?;
            let edits: Vec<_> = ranges.iter().map(|r| (r.clone(), None)).collect();
            let rewritten = Arc::new(SourceText::new(
                tokens.replace_conditions(original.as_str(), &edits),
            ));
            ty.write(dead_path, rewritten.clone())?;
            saved.insert(dead_path.clone(), original);
            neutralized.insert(dead_path.clone(), rewritten);
        }
        let mut open = Vec::new();
        if !unguarded.is_empty() {
            self.collect_dead_branch_matches(ty, unguarded, &mut open)?;
        }
        for ((group_path, enclosing), mentions) in guarded {
            if let Some(ranges) = dead.get(&group_path) {
                let tokens = self.files.tokens(&group_path)?;
                let mut edits = Vec::with_capacity(ranges.len());
                for range in ranges {
                    let (key, negated) = tokens.condition_key(range.clone());
                    let forced_truth = enclosing
                        .iter()
                        .find(|(ek, _)| {
                            ek.len() == key.len() && ek.iter().zip(&key).all(|(a, b)| a == b)
                        })
                        .map(|(_, truth)| *truth ^ negated);
                    edits.push((range.clone(), forced_truth));
                }
                let rewritten = tokens.replace_conditions(saved[&group_path].as_str(), &edits);
                ty.write(&group_path, Arc::new(SourceText::new(rewritten)))?;
            }
            self.collect_dead_branch_matches(ty, mentions, &mut open)?;
            if let Some(neut) = neutralized.get(&group_path) {
                ty.write(&group_path, neut.clone())?;
            }
        }
        for (path, text) in saved {
            ty.write(&path, text)?;
        }
        Ok(open)
    }

    fn collect_dead_branch_matches(
        &self,
        ty: &mut Ty,
        mentions: Vec<Mention>,
        open: &mut Vec<Left>,
    ) -> Result<(), Refusal> {
        let spots: Vec<_> = mentions.iter().map(|m| m.spot.clone()).collect();
        let led_all = ty.definitions(&spots)?;
        let mut mixed_indices = Vec::new();
        let mut mixed_spots = Vec::new();
        let mut matched = vec![false; mentions.len()];
        let can_narrow_by_type =
            (self.asked.is_class || self.asked.is_function) && !self.asked.is_member();
        for (idx, (mention, led)) in mentions.iter().zip(&led_all).enumerate() {
            let led = led.as_deref().unwrap_or_default();
            let has_ours = led.iter().any(|target| self.is_ours(target));
            if !has_ours {
                continue;
            }
            let has_others = led.iter().any(|target| !self.is_ours(target));
            if has_others && can_narrow_by_type {
                mixed_indices.push(idx);
                mixed_spots.push(mention.spot.clone());
            } else {
                matched[idx] = true;
            }
        }
        if !mixed_spots.is_empty() {
            for (idx, tdefs) in mixed_indices
                .into_iter()
                .zip(ty.type_definitions(&mixed_spots)?)
            {
                let led = led_all[idx].as_deref().unwrap_or_default();
                let tdefs = tdefs.unwrap_or_default();
                if self.targets_overlap(&tdefs, led) {
                    matched[idx] = tdefs.iter().any(|target| self.is_ours(target));
                } else {
                    matched[idx] = true;
                }
            }
        }
        for (mention, is_match) in mentions.into_iter().zip(matched) {
            if is_match {
                let message =
                    "the value can come from a branch that `ty` takes for unreachable".to_owned();
                open.push(Left::new(mention, Why::Undecided, message));
            }
        }
        Ok(())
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

/// A module target points to the start of its stub, a member to its own declaration.
fn hidden_module(asked: &Asked, led: &[Target]) -> Option<String> {
    let [Target::Outside(path, at)] = led else {
        return None;
    };
    if (at.line(), at.column()) != (1, 1) {
        return None;
    }
    standard(path).filter(|module| asked.hidden_by(module))
}

/// The module of Python that this stub is for.
fn standard(path: &Path) -> Option<String> {
    let stem = path.strip_prefix("stdlib").ok()?.with_extension("");
    let name = stem.to_str()?.replace(['/', '\\'], ".");
    let module = name.strip_suffix(".__init__").unwrap_or(&name);
    Some(module.to_owned())
}

/// Is this a function of Python that only shows the names of its arguments, as `subTest(total=1)` does?
fn shows_names(called: &str, led: &[Target]) -> bool {
    let is_one = |target: &Target| match target {
        Target::Outside(path, _) => {
            standard(path).is_some_and(|module| SHOWS_NAMES.contains(&(module.as_str(), called)))
        }
        Target::Inside(_) | Target::Module(_) => false,
    };
    !led.is_empty() && led.iter().all(is_one)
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
        _ => return (String::new(), ""),
    };
    (before, "): ...")
}
