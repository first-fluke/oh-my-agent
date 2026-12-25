//! What a config of an older TypeScript means by the options that it leaves out.
//!
//! Versions 6 and 7 changed that: `strict` is on, nobody gets all of `@types`, and so on. The compiler here is a
//! 7, so by itself it reports what the project's own compiler never does. It is told what the older one would
//! take, as `computedOptions` in its source says. An option that is written in the config counts as before.

use serde_json::{Map, Value, json};

use crate::config::Config;
use crate::disk::{Disk, join, upward};

/// Major and minor.
pub type Version = (u32, u32);

/// Switches that mean something else since a version when nobody writes them, and what they were before.
const TURNED: [(Version, &str, bool); 5] = [
    ((6, 0), "libReplacement", true),
    ((6, 0), "noUncheckedSideEffectImports", false),
    ((6, 0), "strict", false),
    // Parts of `strict` that came later.
    ((5, 6), "strictBuiltinIteratorReturn", false),
    ((4, 4), "useUnknownInCatchVariables", false),
];

/// Kinds of modules for which imports are found in the way of Node, `exports` of packages included.
pub const OF_NODE: [&str; 4] = ["node16", "node18", "node20", "nodenext"];

/// The version of TypeScript that the package around a config uses: the installed one, else the newest that
/// `package.json` allows. Nothing when neither says one.
pub fn version(disk: &Disk, config: &str) -> Option<Version> {
    let read = |path: String| -> Option<Value> {
        let text = disk.text(&path).ok()?;
        serde_json::from_str(text.as_str()).ok()
    };
    let folders = || upward(config).skip(1);
    let installed = folders().find_map(|folder| {
        let about = read(join(folder, "node_modules/typescript/package.json"))?;
        let mut parts = about.get("version")?.as_str()?.split('.').map(str::parse);
        Some((parts.next()?.ok()?, parts.next()?.ok()?))
    });
    let asked = || {
        folders().find_map(|folder| {
            let about = read(join(folder, "package.json"))?;
            let kinds = ["devDependencies", "dependencies", "peerDependencies"];
            let mut ranges = kinds
                .iter()
                .filter_map(|kind| about.get(kind)?.get("typescript"));
            ranges.find_map(|range| Some((newest(range.as_str()?)?, u32::MAX)))
        })
    };
    installed.or_else(asked)
}

/// The newest major version that a range allows: 5 for `^5.3`, `5.x`, `>=4.7 <6` and `4 || 5`. Nothing when it
/// also allows every version to come, or names none.
fn newest(range: &str) -> Option<u32> {
    // `npm:typescript@^5.4`
    let range = range.strip_prefix("npm:").map_or(range, |alias| {
        alias.rsplit_once('@').map_or("", |(_, range)| range)
    });
    let allowed = range.split("||").map(|one| {
        let (end, is_below) = match one.rsplit_once('<') {
            Some((_, end)) => (end, !end.starts_with('=')),
            None if one.contains('>') => return None,
            None => (one.rsplit(" - ").next()?, false),
        };
        let end = end.trim_start_matches(['^', '~', '=', 'v', ' ']);
        let mut parts = end.split('.').map(|part| part.trim().parse());
        let major: u32 = parts.next()?.ok()?;
        // `<6.0.0` allows no 6, but `<6.1` does.
        let is_whole = parts.all(|part| part.unwrap_or(0) == 0);
        major.checked_sub(u32::from(is_below && is_whole))
    });
    let allowed: Vec<_> = allowed.collect::<Option<_>>()?;
    allowed.into_iter().max()
}

/// The options that a config leaves out and that meant something else in this version than they do in 7.
pub fn older(version: Version, config: &Config) -> Map<String, Value> {
    let written = |name: &str| config.options().get(name).filter(|value| !value.is_null());
    let word = |name| Some(written(name)?.as_str()?.to_lowercase());
    let mut found = Map::new();
    let mut add = |name: &str, value: Value| {
        if written(name).is_none() {
            found.insert(name.to_owned(), value);
        }
    };
    for (since, name, was) in TURNED {
        if version < since {
            add(name, was.into());
        }
    }
    let is_old = version < (6, 0);
    let mut module = word("module");
    if is_old {
        add("types", json!(["*"]));
        let target = word("target").unwrap_or_else(|| {
            let target = match module.as_deref() {
                Some("node16" | "node18") => "es2022",
                Some("node20") => "es2023",
                Some("nodenext") => "esnext",
                _ => "es5",
            };
            target.to_owned()
        });
        let usual = if ["es3", "es5"].contains(&target.as_str()) {
            "commonjs"
        } else {
            "es2015"
        };
        module.get_or_insert_with(|| usual.to_owned());
        add("target", target.into());
        add("module", json!(module));
    }
    let finds_plainly = match word("moduleResolution").as_deref() {
        Some(way) => ["node", "node10", "classic"].contains(&way),
        None => {
            let module = module.as_deref().unwrap_or_default();
            is_old && module != "preserve" && !OF_NODE.contains(&module)
        }
    };
    if version < (7, 0) {
        if finds_plainly {
            for name in [
                "resolveJsonModule",
                "resolvePackageJsonExports",
                "resolvePackageJsonImports",
            ] {
                add(name, false.into());
            }
        }
        if written("baseUrl").is_some() {
            // With what is written in `paths`.
            found.insert("paths".to_owned(), json!(config.paths()));
        }
    }
    found
}

/// Does a program of this version hold files that lie beside the folder of the config, without a word? Since
/// version 6 that folder is the `rootDir` of every project.
pub fn has_no_root(version: Version, config: &Config) -> bool {
    let options = config.options();
    let is_composite = options.get("composite") == Some(&Value::Bool(true));
    version < (6, 0) && !is_composite && !options.contains_key("rootDir")
}

#[cfg(test)]
mod tests;
