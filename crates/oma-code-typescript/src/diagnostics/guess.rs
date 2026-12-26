//! With which settings does the compiler look at a file that no project has?
//!
//! Nobody can know that. The nearest config is a good guess, and without one the options that an editor takes. But what is
//! an error only because of a guess is none. So the compiler looks once more: with everything turned off that makes it
//! strict, and with all there that can explain something. What it finds then, too, is an error with any settings.

use oma_code_core::Diagnostic;
use serde_json::{Map, Value, json};

use crate::config::Config;
use crate::defaults::{self, Version};
use crate::disk::{Disk, join, upward};

/// Options with which the compiler finds more.
const STRICT: [&str; 27] = [
    "alwaysStrict",
    "checkJs",
    "composite",
    "declaration",
    "erasableSyntaxOnly",
    "exactOptionalPropertyTypes",
    "isolatedDeclarations",
    "isolatedModules",
    "noFallthroughCasesInSwitch",
    "noImplicitAny",
    "noImplicitOverride",
    "noImplicitReturns",
    "noImplicitThis",
    "noPropertyAccessFromIndexSignature",
    "noUncheckedIndexedAccess",
    "noUncheckedSideEffectImports",
    "noUnusedLocals",
    "noUnusedParameters",
    "strict",
    "strictBindCallApply",
    "strictBuiltinIteratorReturn",
    "strictFunctionTypes",
    "strictNullChecks",
    "strictPropertyInitialization",
    "useDefineForClassFields",
    "useUnknownInCatchVariables",
    "verbatimModuleSyntax",
];

/// Options with which it takes more.
const EASY: [&str; 8] = [
    "allowArbitraryExtensions",
    "allowImportingTsExtensions",
    "allowSyntheticDefaultImports",
    "allowUmdGlobalAccess",
    "allowUnreachableCode",
    "allowUnusedLabels",
    "esModuleInterop",
    "resolveJsonModule",
];

/// The compiler says this about tags when it finds no package that makes something of them.
pub const NO_RUNTIME: &str = "2875";

/// Codes with which the compiler proposes something, and those with which it says the same without a proposal.
const PROPOSING: [(&str, &str); 19] = [
    ("2311", "2304"),
    ("2550", "2339"),
    ("2551", "2339"),
    ("2552", "2304"),
    ("2561", "2353"),
    ("2580", "2304"),
    ("2581", "2304"),
    ("2582", "2304"),
    ("2583", "2304"),
    ("2584", "2304"),
    ("2591", "2304"),
    ("2592", "2304"),
    ("2593", "2304"),
    ("2724", "2305"),
    ("2732", "2307"),
    ("2792", "2307"),
    ("2833", "2503"),
    ("2867", "2304"),
    ("2868", "2304"),
];

/// What an editor takes for a file without a config, with this version of TypeScript.
pub fn usual(version: Option<Version>) -> Map<String, Value> {
    let usual = json!({
        "allowImportingTsExtensions": true,
        "allowJs": true,
        "jsx": "react-jsx",
        "module": "esnext",
        "moduleResolution": "bundler",
        "resolveJsonModule": true,
        "strictFunctionTypes": true,
        "strictNullChecks": true,
    });
    let mut usual = usual.as_object().cloned().unwrap_or_default();
    if let Some(version) = version {
        if version < (6, 0) {
            usual.insert("target".to_owned(), "es2022".into());
        }
        let older = defaults::older(version, &Config::of(usual.clone()));
        usual.extend(older);
    }
    usual
}

/// Options with which the compiler finds only what is an error with any settings. `guessed` are those with which it has
/// looked at these files before, beside what the config says.
pub fn mild(
    disk: &Disk,
    guessed: &Map<String, Value>,
    config: Option<&Config>,
    has_runtime: bool,
    files: &[String],
) -> Map<String, Value> {
    let option = |name: &str| {
        let written = || config?.options().get(name);
        let value = guessed.get(name).or_else(written);
        value.filter(|value| !value.is_null())
    };
    let texts = |name: &str| {
        let texts = option(name).and_then(Value::as_array);
        texts.into_iter().flatten().filter_map(Value::as_str)
    };
    let mut mild = guessed.clone();
    let mut set = |name: &str, value: Value| mild.insert(name.to_owned(), value);
    for name in STRICT {
        set(name, false.into());
    }
    for name in EASY {
        set(name, true.into());
    }
    set("module", "preserve".into());
    // Then a name at the top of a file is not the same as one of the browser.
    set("moduleDetection", "force".into());
    set("moduleResolution", "bundler".into());
    set("target", "esnext".into());
    // There are two kinds of decorators, and each takes other functions.
    let is_old_kind = option("experimentalDecorators") == Some(&Value::Bool(true));
    set("experimentalDecorators", (!is_old_kind).into());
    if option("jsx").is_none() || !has_runtime {
        set("jsx", "preserve".into());
    }
    if option("lib").is_some() {
        let mut library: Vec<_> = texts("lib").chain(["esnext"]).collect();
        // Both declare the same names.
        if !library
            .iter()
            .any(|name| name.eq_ignore_ascii_case("webworker"))
        {
            library.extend(["dom", "dom.iterable", "dom.asynciterable"]);
        }
        set("lib", json!(library));
    }
    let mut roots: Vec<_> = files
        .iter()
        .flat_map(|file| upward(file).skip(1))
        .map(|folder| join(folder, "node_modules/@types"))
        .filter(|root| disk.is_folder(root))
        .chain(texts("typeRoots").map(str::to_owned))
        .collect();
    roots.sort();
    roots.dedup();
    if !roots.is_empty() {
        set("typeRoots", json!(roots));
    }
    set(
        "types",
        json!(["*"].into_iter().chain(texts("types")).collect::<Vec<_>>()),
    );
    mild
}

/// Can a setting explain what is missing here? `types` and `lib` say which names everybody has, and `paths` where `@/cart`
/// leads. Even `./logo.svg` is a module when a package declares it. Only for `./cart` nothing helps when nothing is there.
/// `folder` is that of the file.
pub fn can_be_there(disk: &Disk, folder: &str, error: &Diagnostic) -> bool {
    match code(error) {
        "2304" | "2318" | "2503" | "2688" | "18004" => true,
        "2307" => {
            let path = error.message.split('\'').nth(1).unwrap_or_default();
            !path.starts_with('.') || disk.is_file(&join(folder, path))
        }
        _ => false,
    }
}

/// Does the compiler say the same at the same place?
pub fn is_same(one: &Diagnostic, other: &Diagnostic) -> bool {
    let is_there = one.span == other.span && one.severity == other.severity;
    is_there && code(one) == code(other)
}

/// The code of an error without a proposal.
fn code(error: &Diagnostic) -> &str {
    let code = error.code.as_deref().unwrap_or_default();
    let plain = PROPOSING.iter().find(|(proposing, _)| *proposing == code);
    plain.map_or(code, |(_, plain)| plain)
}
