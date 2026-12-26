//! A bundler can turn a glob or a directory into a collection of modules. The compiler
//! alone cannot see this edge. Look it up when following a file, without expanding a
//! pattern such as `src/**/*.ts` into thousands of edges.

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use super::{Graph, Written};
use crate::config::fits_name;

/// A relative or rooted path can name a directory on its own. Bare paths are also common in
/// settings such as `entry: ["src/*.ts"]`. A dot on its own is often punctuation, as in
/// `name.split(".")`, unless a loader asks for the current directory.
pub(super) fn is_path(text: &str, spec: &str) -> bool {
    let dots = spec.starts_with('.') && spec.split('/').all(|part| matches!(part, "" | "." | ".."));
    if !dots && spec.starts_with(['.', '@', '#', '~', '/']) {
        return true;
    }
    let at = spec.as_ptr().addr() - text.as_ptr().addr();
    let before = text[..at - 1].trim_end();
    let in_loader = |before: &str| {
        before.strip_suffix('(').is_some_and(|name| {
            [".context", ".glob", ".globEager", "load"]
                .iter()
                .any(|word| name.trim_end().ends_with(word))
        })
    };
    if in_loader(before) {
        return true;
    }
    if dots {
        return false;
    }
    // A list can also have earlier entries, including patterns with braces.
    let setting = |before: &str| {
        let Some(key) = before.strip_suffix(':') else {
            return false;
        };
        let key = key.trim_end().trim_end_matches(['\'', '"']);
        let key = key
            .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
            .next();
        matches!(key, Some("entry" | "entries" | "stories"))
    };
    let list = match before.as_bytes().last() {
        Some(b'[') => before.strip_suffix('['),
        Some(b',') => before
            .rsplit_once('[')
            .and_then(|(start, items)| (!items.contains(']')).then_some(start)),
        _ => None,
    };
    let list = list.map(str::trim_end);
    setting(before) || list.is_some_and(|start| in_loader(start) || setting(start))
}

/// Does a function get this path as the first thing, as in `load("./cart")`? In `name.split(".")` a text gets it.
pub(super) fn is_given(text: &str, spec: &str) -> bool {
    let at = spec.as_ptr().addr() - text.as_ptr().addr();
    let Some(name) = text[..at - 1].trim_end().strip_suffix('(') else {
        return false;
    };
    let of_texts = [
        "concat",
        "endsWith",
        "includes",
        "indexOf",
        "join",
        "lastIndexOf",
        "padEnd",
        "padStart",
        "replace",
        "replaceAll",
        "split",
        "startsWith",
    ];
    let mut words = name.trim_end().rsplit(|sign: char| !sign.is_alphanumeric());
    let is_dots = spec.chars().all(|sign| matches!(sign, '.' | '/'));
    !is_dots || !of_texts.contains(&words.next().unwrap_or_default())
}

/// What `./pages/${name}.ts` can mean, as a pattern. The name can have folders in it, and `.js` can stand for the source
/// that a build makes it of. Nothing for a path that begins with something unknown.
pub(super) fn computed(spec: &str) -> Option<String> {
    let (certain, rest) = spec.split_once("${")?;
    let (folder, _) = certain.rsplit_once('/')?;
    let end = rest.rsplit_once('}').map_or("", |(_, end)| end);
    let ending = end.rfind('.').map(|at| &end[at..]);
    Some(match ending.filter(|ending| !ending.contains('/')) {
        Some(".js") => format!("{folder}/**/*.{{js,jsx,ts,tsx}}"),
        Some(".jsx") => format!("{folder}/**/*.{{jsx,tsx}}"),
        Some(".mjs") => format!("{folder}/**/*.{{mjs,mts}}"),
        Some(".cjs") => format!("{folder}/**/*.{{cjs,cts}}"),
        Some(ending) => format!("{folder}/**/*{ending}"),
        None => format!("{folder}/**"),
    })
}

#[derive(Default)]
pub(super) struct Loaders {
    /// The literal folder prefix, then the remaining pattern and the file that uses it.
    by_folder: HashMap<String, Vec<(String, usize)>>,
}

impl Loaders {
    pub fn add(&mut self, graph: &Graph, written: &Written, file: usize) {
        let mut add = |path: &str| {
            let path = path.trim_start_matches('/').to_lowercase();
            let (folder, pattern) = if let Some((prefix, _)) = path.split_once(['*', '?', '{']) {
                let at = prefix.rfind('/').map_or(0, |at| at + 1);
                (path[..at].trim_end_matches('/'), &path[at..])
            } else if path.is_empty() || graph.folders().contains(&path) {
                (path.as_str(), "**")
            } else {
                return;
            };
            self.by_folder
                .entry(folder.to_owned())
                .or_default()
                .push((pattern.to_owned(), file));
        };
        match written {
            Written::Relative(path) => add(path),
            Written::Other(spec) => {
                add(spec);
                if spec.contains(['*', '?', '{']) || spec.starts_with(['@', '#', '~']) {
                    for (_, path) in graph.aliases.targets(spec).iter() {
                        add(path);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn of(&self, file: &ProjectPath) -> Vec<usize> {
        let mut files = Vec::new();
        if self.by_folder.is_empty() {
            return files;
        }
        let path = file.as_str().to_lowercase();
        let mut folder = path.as_str();
        while !folder.is_empty() {
            folder = folder.rsplit_once('/').map_or("", |(folder, _)| folder);
            if let Some(patterns) = self.by_folder.get(folder) {
                let rest = path[folder.len()..].trim_start_matches('/');
                files.extend(
                    patterns
                        .iter()
                        .filter(|(pattern, _)| fits(pattern, rest))
                        .map(|(_, file)| *file),
                );
            }
        }
        files
    }
}

/// A double star can consume zero or more whole path components. Only the last one
/// needs to be retried, so even a long chain of stars takes bounded space.
fn fits(pattern: &str, path: &str) -> bool {
    let (mut parts, mut names) = (pattern.split('/'), path.split('/'));
    let mut star = None;
    loop {
        let part = parts.next();
        if part == Some("**") {
            star = Some((parts.clone(), names.clone()));
            continue;
        }
        match (part, names.next()) {
            (None, None) => return true,
            (Some(part), Some(name)) if component(part, name) => continue,
            _ => {}
        }
        let Some((again, from)) = &mut star else {
            return false;
        };
        if from.next().is_none() {
            return false;
        }
        parts = again.clone();
        names = from.clone();
    }
}

/// In `*.{ts,tsx}` the ending can be either one.
fn component(part: &str, name: &str) -> bool {
    if let Some((prefix, choices)) = part.split_once('{')
        && let Some((choices, suffix)) = choices.split_once('}')
    {
        return choices
            .split(',')
            .any(|choice| fits_name(&format!("{prefix}{choice}{suffix}"), name, true));
    }
    fits_name(part, name, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_whole_components() {
        for (pattern, file, yes) in [
            ("*.ts", "cart.ts", true),
            ("*.ts", "nested/cart.ts", false),
            ("*.ts", "cart.tsx", false),
            ("**/*.stories.tsx", "cart.stories.tsx", true),
            ("**/*.stories.tsx", "nested/cart.tsx", false),
            ("**/*.{ts,tsx}", "cart.ts", true),
            ("**/*.{ts,tsx}", "a/b/cart.tsx", true),
            ("**/*.{ts,tsx}", "a/b/cart.js", false),
            ("**/x/**/cart.ts", "a/x/b/c/cart.ts", true),
            ("**/x/**/cart.ts", "a/b/cart.ts", false),
            ("*/cart.ts", "cart.ts", false),
            ("c?rt.ts", "cart.ts", true),
        ] {
            assert_eq!(fits(pattern, file), yes, "{pattern} against {file}");
        }
    }

    #[test]
    fn paths_that_are_made_while_the_program_runs() {
        for (spec, pattern) in [
            ("./${name}", Some("./**")),
            ("./pages/${name}.ts", Some("./pages/**/*.ts")),
            ("./pages/${name}.js", Some("./pages/**/*.{js,jsx,ts,tsx}")),
            ("@/pages/cart-${name}.jsx", Some("@/pages/**/*.{jsx,tsx}")),
            ("../${area}/${name}.mjs", Some("../**/*.{mjs,mts}")),
            ("./${area}/index", Some("./**")),
            ("./locales/${name}.json", Some("./locales/**/*.json")),
            ("./cart.js?v=${now}", Some("./**")),
            // The text ends at the first mark inside of the braces.
            ("./${is_full ? ", Some("./**")),
            ("${base}/cart.ts", None),
            ("./cart.ts", None),
        ] {
            assert_eq!(computed(spec).as_deref(), pattern, "{spec}");
        }
    }
}
