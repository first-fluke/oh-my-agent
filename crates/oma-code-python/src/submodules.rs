//! Modules that a file uses by their whole names without importing them itself.
//!
//! A package has each of its modules as soon as anything has imported it. So `shop.cart.Cart()` runs behind
//! `import shop.order` and `from shop import cart`. But `ty` knows `shop.cart` only in a file that says
//! `import shop.cart` itself.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use oma_code_core::{ProjectPath, Refusal, SourceText};

use crate::around::is_name;
use crate::files::Files;
use crate::tokens::{Role, Tokens};
use crate::ty::{Said, Spot, Target, Ty};

/// The modules of one file, by the offsets at which the imports begin that give their first names. Their own names are
/// those behind the dots of the import.
pub type Further = BTreeMap<usize, BTreeSet<Vec<String>>>;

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
            let source = tokens.source().as_str();
            // The last line of the file can go on in the next one.
            let text = format!("{source}\n\ndef __(): import {modules}\n");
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

/// Their whole names, as far as nothing else can be meant. The files remember which import counts for each of them.
fn modules(files: &Files, path: &ProjectPath) -> Result<BTreeSet<String>, Refusal> {
    let tokens = files.tokens(path)?;
    let texts = |parts: &[usize]| Vec::from_iter(parts.iter().map(|part| tokens.text(*part)));
    // What the file calls by a name: a module, or what an import takes from one.
    let mut known = BTreeMap::<_, Vec<_>>::new();
    for import in tokens.imports() {
        for (parts, alias) in &import.names {
            let (module, taken) = match alias {
                _ if import.is_from() => (&import.module[..], &parts[..]),
                None => (&parts[..1], &[][..]),
                Some(_) => (&parts[..], &[][..]),
            };
            let name = tokens.text(alias.unwrap_or(parts[0]));
            let named = (import, texts(module), texts(taken));
            known.entry(name).or_default().push(named);
        }
    }
    // Such a name, and those behind it.
    let mut chains = BTreeSet::new();
    for token in 0..tokens.len() {
        let dots = (token + 1..).step_by(2);
        let dots = dots.take_while(|dot| tokens.is(*dot, "."));
        let chain: Vec<_> = dots.map(|dot| tokens.text(dot + 1)).collect();
        let name = tokens.text(token);
        if !chain.is_empty() && known.contains_key(name) && tokens.role_of(token) == Role::Name {
            chains.insert((name, chain));
        }
    }
    let mut all = BTreeSet::new();
    let mut further = Further::new();
    for (name, chain) in chains {
        for (import, module, taken) in &known[name] {
            for package in packages(path, import.dots) {
                let mut parts = [&package[..], module].concat();
                let least = parts.len() + taken.len();
                for name in taken.iter().chain(&chain) {
                    if !has(files, &parts, name)? {
                        break;
                    }
                    parts.push(name);
                }
                if parts.len() > least {
                    let own = parts[package.len()..].iter();
                    let own = own.map(|part| (*part).to_owned()).collect();
                    let begin = tokens.range(import.all.start).start;
                    further.entry(begin).or_default().insert(own);
                    all.insert(parts.join("."));
                }
            }
        }
    }
    files.further.borrow_mut().insert(path.clone(), further);
    Ok(all)
}

/// The names that a package can have that is named by so many dots. Only `ty` knows from which folder around it they count.
fn packages(path: &ProjectPath, dots: usize) -> Vec<Vec<&str>> {
    if dots == 0 {
        return vec![vec![]];
    }
    let parts: Vec<_> = path.as_str().split('/').rev().skip(dots).collect();
    let names = parts.iter().take_while(|name| is_name(name));
    let all = (1..=names.count()).map(|count| parts[..count].iter().rev().copied().collect());
    all.collect()
}

/// Is there a module with this name in a package, and does the package leave the name to it?
fn has(files: &Files, package: &[&str], name: &str) -> Result<bool, Refusal> {
    // Nobody can import a file with the name of a keyword, and an import of it would be an error.
    if !is_name(name) {
        return Ok(false);
    }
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

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;
    use crate::testing::path;

    /// Such a name in an import would be an error, and nobody could rely on the others in it.
    #[test]
    fn names_that_no_import_can_have() {
        let project = Project::new(&[
            ("shop/__init__.py", ""),
            ("shop/cart.py", ""),
            ("shop/class.py", ""),
            ("shop/match.py", ""),
            (
                "main.py",
                "import shop\nshop.cart, shop.class, shop.match\n",
            ),
        ]);
        let context = project.context();
        let files = Files::new(&context);
        let found = modules(&files, &path("main.py")).unwrap();
        assert_eq!(Vec::from_iter(found), ["shop.cart", "shop.match"]);
        for (file, dots, names) in [
            ("main.py", 1, &[][..]),
            ("shop/main.py", 1, &["shop"]),
            ("shop/main.py", 2, &[]),
            (
                "src/shop/goods/main.py",
                1,
                &["goods", "shop.goods", "src.shop.goods"],
            ),
            ("src/shop/goods/__init__.py", 2, &["shop", "src.shop"]),
            ("my-app/shop/main.py", 1, &["shop"]),
            ("lambda/shop/main.py", 1, &["shop"]),
        ] {
            let path = path(file);
            let found = packages(&path, dots)
                .into_iter()
                .map(|parts| parts.join("."));
            assert_eq!(found.collect::<Vec<_>>(), names, "{file} {dots}");
        }
    }
}
