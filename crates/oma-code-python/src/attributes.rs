//! Attributes that the methods of a class set, and those of a class above it as well.

use std::collections::BTreeMap;
use std::sync::Arc;

use oma_code_core::{Refusal, SourceText};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::files::Files;
use crate::meaning::{Led, some};
use crate::tokens::{Role, Tokens};
use crate::ty::{Spot, Target, Ty};

/// Classes with all that are above them, in the order in which Python looks for a member.
type Lines = BTreeMap<Spot, Vec<Spot>>;

/// Attributes and methods by their names, with whether the method always sets them and the places of the `=`.
type Setting = HashMap<(String, String), (bool, Vec<usize>)>;

/// Where the members at these places lead in a class that has `self.cart = Order()` while one above it has
/// `self.cart = Cart()` in a method with the same name. `ty` takes such an attribute for either of both, and only for a
/// `Cart` when every `Order` is one. So the class above loses its own while this `ask`s, except for the attribute with this
/// name. Gives back each place that leads somewhere then, by its number.
pub fn by_own(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
    except: &str,
    ask: impl Fn(&mut Ty, &[Spot]) -> Result<Led, Refusal>,
) -> Result<Vec<(usize, Vec<Target>)>, Refusal> {
    let mut classes = BTreeMap::<_, Vec<_>>::new();
    for (number, Spot { path, offset }) in spots.iter().enumerate() {
        let tokens = files.tokens(path)?;
        let Some(name) = tokens.at(*offset) else {
            continue;
        };
        // What `self` has itself is known.
        let is_member = tokens.role_of(name) == Role::Attribute && !tokens.is_of_self(name);
        if let Some((class, method)) = tokens.method_around(name).filter(|_| is_member) {
            let class = Spot::new(path, tokens.range(class).start);
            let places = classes.entry(class).or_default();
            places.push((number, tokens.value(name - 1), method));
        }
    }
    let (mut all, mut lines) = (Vec::new(), Lines::new());
    for (class, mut places) in classes {
        let tokens = files.tokens(&class.path)?;
        places.retain(|(.., method)| tokens.of_self(*method).next().is_some());
        if places.is_empty() {
            continue;
        }
        let (mut names, mut twice) = (HashSet::default(), HashSet::default());
        let mut texts = BTreeMap::new();
        for class in line(ty, files, &class, &mut lines)? {
            for ((name, method), (always, signs)) in set(files, &class, except)? {
                let key = (name.clone(), method);
                if !names.contains(&key) {
                    if always {
                        names.insert(key);
                    }
                    continue;
                }
                let known = ty.text(&class.path)?;
                let mut changed = false;
                for sign in signs {
                    let span = if known.as_str().get(sign..sign + 2) == Some("= ") {
                        Some(sign..sign + 2)
                    } else if sign > 0 && known.as_str().get(sign - 1..sign + 1) == Some(" =") {
                        Some(sign - 1..sign + 1)
                    } else {
                        None
                    };
                    if let Some(span) = span {
                        let text = texts
                            .entry(class.path.clone())
                            .or_insert_with(|| known.as_str().to_owned());
                        text.replace_range(span, "==");
                        changed = true;
                    }
                }
                if changed {
                    twice.insert(name);
                }
            }
        }
        let is_twice = |name: usize| twice.contains(tokens.text(name));
        // Another value than `self.cart` can come from it as well.
        places.retain(|(_, value, method)| match tokens.text(*value) {
            "self" => is_twice(value + 2),
            _ => tokens.of_self(*method).any(is_twice),
        });
        if places.is_empty() {
            continue;
        }
        let mut before = Vec::new();
        for (path, text) in texts {
            before.push((path.clone(), ty.text(&path)?));
            ty.write(&path, Arc::new(SourceText::new(text)))?;
        }
        let numbers: Vec<_> = places.into_iter().map(|(number, ..)| number).collect();
        let led = ask(ty, &some(spots, &numbers))?.into_iter();
        let led = numbers.into_iter().zip(led.map(Result::unwrap_or_default));
        all.extend(led.filter(|(_, led)| !led.is_empty()));
        for (path, text) in before {
            ty.write(&path, text)?;
        }
    }
    Ok(all)
}

/// The attributes that the methods of a class set, each with the name of the method, whether it always runs in that
/// method, and the places of the `=` behind it.
fn set(files: &Files, class: &Spot, except: &str) -> Result<Setting, Refusal> {
    let tokens = files.tokens(&class.path)?;
    let mut all = Setting::default();
    let Some(class) = tokens.at(class.offset) else {
        return Ok(all);
    };
    for name in tokens.of_self(class) {
        let is_set = tokens.before(name - 2).is_empty() && tokens.is(name + 1, "=");
        if is_set
            && !tokens.is(name, except)
            && let Some((owner, method)) = tokens.method_around(name)
            && owner == class
        {
            let always = tokens.above(name).next() == Some(method);
            let method = method + usize::from(tokens.is(method, "async")) + 1;
            let names = [name, method].map(|name| tokens.text(name).to_owned());
            let (is_always, signs) = all.entry(names.into()).or_default();
            *is_always |= always;
            signs.push(tokens.range(name + 1).start);
        }
    }
    Ok(all)
}

fn line(ty: &mut Ty, files: &Files, class: &Spot, lines: &mut Lines) -> Result<Vec<Spot>, Refusal> {
    if let Some(known) = lines.get(class) {
        return Ok(known.clone());
    }
    // Until more is known, so that a circle ends.
    lines.insert(class.clone(), Vec::new());
    let tokens = files.tokens(&class.path)?;
    let bases = tokens.at(class.offset).map(|name| tokens.bases(name));
    let mut can_be_own = false;
    for base in bases.into_iter().flatten() {
        can_be_own |= base.is_none_or(|base| !is_foreign(files, &tokens, base));
    }
    let mut line = Vec::new();
    if can_be_own {
        for base in ty.bases(class)?.unwrap_or_default() {
            if let Target::Inside(base) = base {
                let above = self::line(ty, files, &base, lines)?;
                // What two bases have in common comes behind both.
                line.retain(|one| !above.contains(one));
                line.extend(above);
            }
        }
    }
    line.insert(0, class.clone());
    lines.insert(class.clone(), line.clone());
    Ok(line)
}

/// Does an import say that a class comes from Python or from a package? For most classes that saves a question, but to list
/// the files of the project only for this costs more.
fn is_foreign(files: &Files, tokens: &Tokens, class: usize) -> bool {
    if !files.has_searched() {
        return false;
    }
    let begin = tokens.value(class + 1);
    let names = tokens.imports().iter().flat_map(|import| &import.names);
    let mut given = names.map(|(parts, alias)| alias.unwrap_or(parts[0]));
    let given = given.find(|given| tokens.text(*given) == tokens.text(begin));
    given.is_some_and(|given| files.is_foreign(tokens, given).unwrap_or_default())
}
