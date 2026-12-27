//! What names mean, also where `ty` says nothing about them, or something else.
//!
//! Then it gets the files once more, with more code behind their text, or in words that mean the same to Python. Every name
//! stays where it is.

use std::collections::{BTreeMap, BTreeSet};
use std::slice;
use std::sync::Arc;

use oma_code_core::{ProjectPath, Refusal, SourceText};
use rustc_hash::FxHashMap as HashMap;

use crate::files::Files;
use crate::mentions::imports;
use crate::submodules;
use crate::tokens::{Role, name_at};
use crate::ty::{Said, Spot, Target, Ty, is_stub};

/// Where some names lead.
pub type Led = Vec<Said<Vec<Target>>>;

/// Where the names at these places lead.
pub fn definitions(ty: &mut Ty, files: &Files, spots: &[Spot]) -> Result<Led, Refusal> {
    let mut all = ty.definitions(spots)?;
    with_modules(ty, files, spots, &mut all)?;
    in_modules(ty, files, spots, &mut all)?;
    above(ty, files, spots, &mut all)?;
    behind_packages(ty, files, &mut all)?;
    Ok(all)
}

/// `shop.cart.Cart()` in a file that does not import `shop.cart` itself. So it gets an import of each such module.
fn with_modules(ty: &mut Ty, files: &Files, spots: &[Spot], all: &mut Led) -> Result<(), Refusal> {
    let mut numbers = nowhere(all);
    let paths = numbers.iter().map(|at| &spots[*at].path);
    let mut imports = BTreeMap::new();
    for path in paths.collect::<BTreeSet<_>>() {
        let modules = Vec::from_iter(submodules::modules(files, path)?).join(", ");
        if !modules.is_empty() {
            // It stands in a function, so it gives no name to the file.
            imports.insert(path, format!("def __(): import {modules}"));
        }
    }
    numbers.retain(|at| imports.contains_key(&spots[*at].path));
    let imports = imports.into_iter();
    write_behind(
        ty,
        files,
        imports.map(|(path, code)| (path, String::new(), code)),
    )?;
    again(ty, spots, &numbers, all, |ty, spots| ty.definitions(spots))
}

/// `cart` in `shop.cart.Cart()`: `ty` leads from a module only when it is asked for the type. And `routes.users` where it
/// knows the module `routes`, but nothing in it, because modules import everything from each other in a circle: that is what
/// the name means at the end of the module.
fn in_modules(ty: &mut Ty, files: &Files, spots: &[Spot], all: &mut Led) -> Result<(), Refusal> {
    let (mut names, mut places, mut values) = (Vec::new(), Vec::new(), Vec::new());
    for number in nowhere(all) {
        let Spot { path, offset } = &spots[number];
        let tokens = files.tokens(path)?;
        let Some(name) = tokens.at(*offset) else {
            continue;
        };
        if tokens.role_of(name) != Role::Attribute {
            continue;
        }
        // Only an import gives a module.
        let chain = tokens.chain(name - 1);
        if let (Some(value), Some(begin)) = (chain.first(), chain.last())
            && imports(&tokens, tokens.text(*begin))
        {
            names.push((number, tokens.text(name).to_owned()));
            places.push(spots[number].clone());
            values.push(Spot::new(path, tokens.range(*value).start));
        }
    }
    let modules = ty.modules(&places)?;
    let values = ty.definitions(&values)?;
    let (mut numbers, mut codes) = (Vec::new(), Vec::new());
    for ((number, name), (module, value)) in names.into_iter().zip(modules.into_iter().zip(&values))
    {
        if let Some(module) = module {
            all[number] = Ok(vec![module]);
        } else if let Ok([Target::Module(path)]) = value.as_deref() {
            numbers.push(number);
            codes.push((path, String::new(), name));
        }
    }
    let ends = write_behind(ty, files, codes)?;
    for (number, led) in numbers.into_iter().zip(ty.definitions(&ends)?) {
        // When the module has nothing with this name, it can be that of a function of Python.
        if led.iter().flatten().any(|target| target.path().is_some()) {
            all[number] = led;
        }
    }
    Ok(())
}

/// `super().total`: `ty` says nothing about a property there, or a variable of the class. Another class that is made from the
/// same ones has the same.
fn above(ty: &mut Ty, files: &Files, spots: &[Spot], all: &mut Led) -> Result<(), Refusal> {
    let (mut asked, mut codes) = (Vec::new(), Vec::new());
    for number in nowhere(all) {
        let Spot { path, offset } = &spots[number];
        let tokens = files.tokens(path)?;
        let name = tokens.at(*offset);
        let Some((name, class)) = name.and_then(|name| Some((name, tokens.super_of(name)?))) else {
            continue;
        };
        let Some(bases) = tokens.bases(class).into_iter().collect::<Option<Vec<_>>>() else {
            continue;
        };
        if bases.is_empty() {
            continue;
        }
        let Some(head) = tokens.head(class) else {
            continue;
        };
        let made = &tokens.source().as_str()[head.clone()];
        let bases = bases.into_iter().map(|base| tokens.range(base).start);
        // From the end of the head to each base in it.
        let Some(bases) = bases
            .map(|base| Some((base, head.end.checked_sub(base)?)))
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        asked.push((number, bases));
        let name = tokens.text(name).to_owned();
        codes.push((
            path,
            format!("class __{made}"),
            format!(":\n def __(_): _.{name}"),
        ));
    }
    let mut places = Vec::new();
    for (end, (_, bases)) in write_behind(ty, files, codes)?.iter().zip(&asked) {
        let Spot { path, offset } = end;
        places.push(Spot::new(path, offset + ":\n def __(_): _.".len()));
        // They have to mean the same there.
        for (base, from_end) in bases {
            places.extend([*base, offset - from_end].map(|place| Spot::new(path, place)));
        }
    }
    let mut led = ty.definitions(&places)?.into_iter();
    for (number, bases) in asked {
        let member = led.next();
        let bases: Vec<_> = led.by_ref().take(2 * bases.len()).collect();
        if let Some(member) = member
            && bases.chunks(2).all(|two| two[0] == two[1])
        {
            all[number] = member;
        }
    }
    Ok(())
}

/// `from shop import cart` where `shop/__init__.py` has `from .cart import Cart`: that has loaded the module, and `ty` ends
/// there. So it is asked once more from this place.
fn behind_packages(ty: &mut Ty, files: &Files, all: &mut Led) -> Result<(), Refusal> {
    let mut ends = BTreeSet::new();
    for target in all.iter().flatten().flatten() {
        if let Target::Inside(spot) = target
            && spot.path.name().starts_with("__init__.")
        {
            let tokens = files.tokens(&spot.path)?;
            let name = tokens.at(spot.offset);
            let import = name.and_then(|name| tokens.import_at(name));
            if import.is_some_and(|import| import.module.iter().any(|part| Some(*part) == name)) {
                ends.insert(spot.clone());
            }
        }
    }
    if ends.is_empty() {
        return Ok(());
    }
    let ends = Vec::from_iter(ends);
    let led = ty.definitions(&ends)?.into_iter();
    let led = led.map(Result::unwrap_or_default);
    let further: HashMap<_, _> = ends.into_iter().map(Target::Inside).zip(led).collect();
    for led in all.iter_mut().flatten() {
        let next = led.iter().flat_map(|target| match further.get(target) {
            Some(next) if !next.is_empty() => &next[..],
            _ => slice::from_ref(target),
        });
        *led = next.cloned().collect();
    }
    Ok(())
}

/// `ty` leads to the name of a class from everywhere in its body, also where the class does not have it yet. So it is
/// asked once more what these names mean in the module. That is at other `spots`, behind the text of the file.
pub fn of_modules(
    ty: &mut Ty,
    files: &Files,
    spots: &mut [Spot],
    all: &mut Led,
) -> Result<(), Refusal> {
    let (mut numbers, mut names) = (Vec::new(), Vec::new());
    for (number, (spot, led)) in spots.iter().zip(&*all).enumerate() {
        if is_of_module(files, spot, led.as_deref().unwrap_or_default())? {
            let tokens = files.tokens(&spot.path)?;
            let name = name_at(tokens.source().as_str(), spot.offset);
            numbers.push(number);
            names.push((&spot.path, String::new(), name.to_owned()));
        }
    }
    let ends = write_behind(ty, files, names)?;
    let led = ty.definitions(&ends)?;
    for ((number, end), led) in numbers.into_iter().zip(ends).zip(led) {
        if led.as_ref().is_ok_and(|led| !led.is_empty()) {
            (spots[number], all[number]) = (end, led);
        }
    }
    Ok(())
}

/// Does this name in the body of a class mean that of the module, and not the one of the class that it `led` to? Nobody
/// runs a stub, so its classes have all their names from the start.
pub fn is_of_module(files: &Files, spot: &Spot, led: &[Target]) -> Result<bool, Refusal> {
    if is_stub(&spot.path) {
        return Ok(false);
    }
    let tokens = files.tokens(&spot.path)?;
    let own = led.iter().filter_map(|target| match target {
        Target::Inside(own) if own.path == spot.path => tokens.at(own.offset),
        _ => None,
    });
    let own: Vec<_> = own.collect();
    let name = tokens.at(spot.offset);
    Ok(name.is_some_and(|name| tokens.is_of_module(name, &own)))
}

/// Asks once more about calls that lead to several things.
///
/// From a call `ty` also leads to the function that is called in the end. When a variable or a decorator gives that
/// function, the name is something else, and it stays when the function gets another one. So `ty` gets such a call in
/// other brackets: then it says only what the name is.
pub fn without_calls(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
    all: &mut Led,
    is_unclear: impl Fn(&[Target]) -> bool,
    ask: impl FnOnce(&mut Ty, &[Spot]) -> Result<Led, Refusal>,
) -> Result<(), Refusal> {
    let (mut numbers, mut calls) = (Vec::new(), BTreeMap::<_, Vec<_>>::new());
    for (number, (spot, led)) in spots.iter().zip(&*all).enumerate() {
        if led.as_deref().is_ok_and(&is_unclear) {
            let tokens = files.tokens(&spot.path)?;
            let name = tokens.at(spot.offset);
            if let Some(name) = name.filter(|name| tokens.is(name + 1, "(")) {
                numbers.push(number);
                calls.entry(&spot.path).or_default().push(name);
            }
        }
    }
    let mut before = Vec::new();
    for (path, names) in calls {
        let text = ty.text(path)?;
        let other = files.tokens(path)?.without_calls(text.as_str(), &names);
        ty.write(path, Arc::new(SourceText::new(other)))?;
        before.push((path, text));
    }
    again(ty, spots, &numbers, all, ask)?;
    for (path, text) in before {
        ty.write(path, text)?;
    }
    Ok(())
}

/// Writes code behind the text of files, in two parts, and gives back where the second one begins. What `ty` has got there
/// before stays, and nothing is there twice.
pub fn write_behind<'p>(
    ty: &mut Ty,
    files: &Files,
    codes: impl IntoIterator<Item = (&'p ProjectPath, String, String)>,
) -> Result<Vec<Spot>, Refusal> {
    let mut texts = BTreeMap::new();
    let mut places = Vec::new();
    for (path, before, code) in codes {
        let own = files.tokens(path)?.source().as_str().len();
        let known = ty.text(path)?;
        let text = texts
            .entry(path)
            .or_insert_with(|| known.as_str().to_owned());
        // The last line of the file can go on in the next one.
        let lines = format!("\n\n{before}{code}\n");
        let start = text[own..].find(&lines).map_or(text.len(), |at| own + at);
        if start == text.len() {
            text.push_str(&lines);
        }
        places.push(Spot::new(path, start + 2 + before.len()));
    }
    for (path, text) in texts {
        if ty.text(path)?.as_str() != text {
            ty.write(path, Arc::new(SourceText::new(text)))?;
        }
    }
    Ok(places)
}

/// Asks once more about some of the places.
fn again(
    ty: &mut Ty,
    spots: &[Spot],
    numbers: &[usize],
    all: &mut Led,
    ask: impl FnOnce(&mut Ty, &[Spot]) -> Result<Led, Refusal>,
) -> Result<(), Refusal> {
    for (number, led) in numbers.iter().zip(ask(ty, &some(spots, numbers))?) {
        all[*number] = led;
    }
    Ok(())
}

pub fn some(spots: &[Spot], numbers: &[usize]) -> Vec<Spot> {
    numbers.iter().map(|at| spots[*at].clone()).collect()
}

/// The numbers of those that lead nowhere.
fn nowhere(all: &Led) -> Vec<usize> {
    let all = all.iter().enumerate();
    let nowhere = all.filter(|(_, led)| led.as_deref() == Ok(&[]));
    nowhere.map(|(number, _)| number).collect()
}
