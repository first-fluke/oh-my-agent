//! Modules that a file uses by their whole names without importing them itself.
//!
//! A package has each of its modules as soon as anything has imported it. So `shop.cart.Cart()` runs behind
//! `import shop.order` and `from shop import cart`. But `ty` knows `shop.cart` only in a file that says
//! `import shop.cart` itself.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use oma_code_core::{ProjectPath, Refusal, SourceText};

use crate::files::Files;
use crate::tokens::{Role, Tokens};
use crate::ty::{Said, Spot, Target, Ty};

/// Where the names at these places lead. A file in which one leads nowhere goes to `ty` once more, with an import for each of
/// these modules at its end. It stands in a function, so it gives no name to the file.
pub fn definitions(
    ty: &mut Ty,
    files: &Files,
    spots: &[Spot],
) -> Result<Vec<Said<Vec<Target>>>, Refusal> {
    let mut all = ty.definitions(spots)?;
    let mut nowhere = BTreeMap::<_, Vec<_>>::new();
    for (number, (spot, led)) in spots.iter().zip(&all).enumerate() {
        if led.as_ref().is_ok_and(Vec::is_empty) {
            nowhere.entry(&spot.path).or_default().push(number);
        }
    }
    let mut again = Vec::new();
    for (path, numbers) in nowhere {
        let modules = modules(files, path)?;
        if !modules.is_empty() {
            let tokens = files.tokens(path)?;
            let modules = Vec::from_iter(modules).join(", ");
            let text = format!("{}\ndef __(): import {modules}\n", tokens.source().as_str());
            ty.write(path, Arc::new(SourceText::new(text)))?;
            again.extend(numbers);
        }
    }
    let spots: Vec<_> = again.iter().map(|number| spots[*number].clone()).collect();
    for (number, led) in again.into_iter().zip(ty.definitions(&spots)?) {
        all[number] = led;
    }
    Ok(all)
}

/// Their whole names, as far as nothing else can be meant.
fn modules(files: &Files, path: &ProjectPath) -> Result<BTreeSet<String>, Refusal> {
    let tokens = files.tokens(path)?;
    let texts = |parts: &[usize]| Vec::from_iter(parts.iter().map(|part| tokens.text(*part)));
    // What the file calls by a name, with its whole name. Behind dots nobody knows that one.
    let mut known = BTreeMap::<_, Vec<_>>::new();
    for import in tokens.imports().iter().filter(|import| import.dots == 0) {
        for (parts, alias) in &import.names {
            let module = match alias {
                None if !import.is_from() => &parts[..1],
                _ => &parts[..],
            };
            let module = [texts(&import.module), texts(module)].concat();
            let name = tokens.text(alias.unwrap_or(parts[0]));
            known.entry(name).or_default().push(module);
        }
    }
    let mut all = BTreeSet::new();
    for token in 0..tokens.len() {
        let modules = known.get(tokens.text(token)).into_iter().flatten();
        for module in modules.filter(|_| tokens.role_of(token) == Role::Name) {
            let mut parts = module.clone();
            let mut dot = token + 1;
            while tokens.is(dot, ".") && has(files, &parts, tokens.text(dot + 1))? {
                parts.push(tokens.text(dot + 1));
                dot += 2;
            }
            if parts.len() > module.len() {
                all.insert(parts.join("."));
            }
        }
    }
    Ok(all)
}

/// Is there a module with this name in a package, and does the package leave the name to it?
fn has(files: &Files, package: &[&str], name: &str) -> Result<bool, Refusal> {
    let mut is_there = false;
    for folder in files.tree()?.around(package, name) {
        for file in files.folders.files_of(folder) {
            if is_taken(&*files.tokens(&file)?, package, name) {
                return Ok(false);
            }
        }
        is_there = true;
    }
    Ok(is_there)
}

/// Can the `__init__.py` of a package make something else of this name than its module?
fn is_taken(tokens: &Tokens, package: &[&str], name: &str) -> bool {
    let itself = [package, &[name]].concat();
    let is_imported = tokens.imports().iter().any(|import| {
        let around = if import.dots == 1 { package } else { &[] };
        let mut names = import.names.iter();
        // `from . import cart` gives the module itself, and `from . import prices as cart` does not.
        let gives_other = |(parts, alias): &(Vec<usize>, Option<usize>)| {
            let given = tokens.text(alias.unwrap_or(parts[0]));
            let module = import
                .module
                .iter()
                .chain(parts)
                .map(|part| tokens.text(*part));
            let module = around.iter().copied().chain(module);
            given == "__getattr__" || given == name && !module.eq(itself.iter().copied())
        };
        import.star || names.any(gives_other)
    });
    is_imported
        || (0..tokens.len()).any(|token| {
            let is_same = tokens.is(token, name) || tokens.is(token, "__getattr__");
            is_same && matches!(tokens.role_of(token), Role::Name | Role::Declared)
        })
}
