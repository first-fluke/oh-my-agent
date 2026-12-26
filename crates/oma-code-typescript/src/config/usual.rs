//! The `paths` in a config that a tool makes, for as long as the tool has not run.
//!
//! The config of an app with SvelteKit extends `./.svelte-kit/tsconfig.json`, and Git ignores that. So a new worktree
//! lacks it, and then every import like `$lib/cart` leads nowhere. But what the tool writes there about its own short
//! paths is the same in every app, unless the settings of the tool say something else. That of a site with Docusaurus
//! comes with a package, which is not there either before somebody has installed it.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use crate::disk::{self, Disk, folder, join};
use crate::statements::{Reader, Token};

/// The short paths of SvelteKit, and what in its settings can change where they lead: `files: { lib: "src/shared" }`,
/// `alias: { "$lib/server": "src/server" }`, `typescript: { config }`.
const LIB: &str = "$lib";
const CHANGING: [&str; 4] = [LIB, "files", "lib", "typescript"];

/// Those that WXT and Nuxt have for the folder with the source, and those for the folder of the app.
const SOURCE: [&str; 2] = ["@", "~"];
const APP: [&str; 2] = ["@@", "~~"];

/// Another one of Nuxt.
const SHARED: &str = "#shared";

/// The one of Docusaurus, for the folder of the site.
const SITE: &str = "@site";

/// The `paths` that a tool writes into this config, each with where it leads. Nothing when no known tool makes it, or
/// when its settings can say something else about them.
pub fn paths(disk: &Disk, config: &str) -> Option<Map<String, Value>> {
    let made = folder(config)?;
    let app = folder(made)?;
    let mut paths = Map::new();
    let mut add = |path: &str, folders: &[&str]| {
        let folders: Vec<_> = folders.iter().map(|folder| join(app, folder)).collect();
        let inside: Vec<_> = folders.iter().map(|folder| join(folder, "*")).collect();
        paths.insert(path.to_owned(), json!(folders));
        paths.insert(format!("{path}/*"), json!(inside));
    };
    let tool = disk::name(made);
    match tool {
        ".svelte-kit" => {
            let text = settings(disk, app, "svelte");
            let mut tokens = tokens(&text);
            if tokens.any(|token| CHANGING.iter().any(|name| is(token, name))) {
                return None;
            }
            add(LIB, &["src/lib"]);
        }
        ".wxt" | ".nuxt" => {
            let text = settings(disk, app, &tool[1..]);
            let entries = entries(&text)?;
            let is_named = |name: &&str| entries.contains_key(*name);
            if ["root", "rootDir"].iter().any(is_named) || is_renamed(&entries) {
                return None;
            }
            // Up to version 3 of Nuxt the source lies in the app itself, and since then in `app`, when that is there.
            let has_folder = tool == ".nuxt" && disk.is_folder(&join(app, "app"));
            let source = match entries.get("srcDir").map(Vec::as_slice) {
                Some([Token::Sign(':'), Token::Text(folder)]) if !folder.contains("${") => {
                    vec![*folder]
                }
                Some(_) => return None,
                None if has_folder => vec!["app", "."],
                None => vec!["."],
            };
            SOURCE.iter().for_each(|path| add(path, &source));
            APP.iter().for_each(|path| add(path, &["."]));
            if tool == ".nuxt" {
                add(SHARED, &["shared"]);
            }
        }
        // `@docusaurus/tsconfig` is a package. No setting changes its path, because the bundler has that by itself.
        "@docusaurus" if !settings(disk, app, "docusaurus").is_empty() => add(SITE, &["."]),
        _ => return None,
    }
    Some(paths)
}

/// The text of `svelte.config.js` for `svelte`. Empty when there is none, and then everything is as usual.
fn settings(disk: &Disk, app: &str, tool: &str) -> String {
    let endings = ["ts", "js", "mjs", "mts", "cjs"];
    let files = endings.map(|ending| join(app, &format!("{tool}.config.{ending}")));
    let text = files.iter().find_map(|file| disk.text(file).ok());
    text.map_or(String::new(), |text| text.as_str().to_owned())
}

fn tokens(text: &str) -> impl Iterator<Item = Token<'_>> {
    let mut reader = Reader { text, at: 0 };
    std::iter::from_fn(move || Some(reader.token()).filter(|token| *token != Token::End))
}

/// Is this the name, or a path in it like `$lib/server`?
fn is(token: Token, name: &str) -> bool {
    let (Token::Word(text) | Token::Text(text)) = token else {
        return false;
    };
    let rest = text.strip_prefix(name);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The entries of the object in `export default defineConfig({ srcDir: "src" })`, each with what stands behind its
/// name. Nothing when the words do not show what is in it.
fn entries(text: &str) -> Option<HashMap<&str, Vec<Token<'_>>>> {
    let mut out = HashMap::new();
    if text.is_empty() {
        return Some(out);
    }
    let mut reader = Reader { text, at: 0 };
    let mut before = [Token::End; 2];
    loop {
        let token = reader.token();
        let is_function = |name: &str| name.starts_with("define") && name.ends_with("Config");
        match (before, token) {
            (_, Token::End) => return None,
            ([_, Token::Word("default")], Token::Sign('{')) => break,
            ([Token::Word(name), Token::Sign('(')], Token::Sign('{')) if is_function(name) => {
                break;
            }
            _ => before = [before[1], token],
        }
    }
    loop {
        let name = match reader.token() {
            Token::Word(name) | Token::Text(name) => name,
            Token::Sign('}') => return Some(out),
            Token::Sign(',') => continue,
            // `...shared`
            _ => return None,
        };
        let (mut value, mut depth) = (Vec::new(), 0);
        loop {
            let mut ahead = reader.clone();
            let token = ahead.token();
            match token {
                Token::End => return None,
                Token::Sign(',' | '}') if depth == 0 => break,
                Token::Sign('(' | '[' | '{') => depth += 1,
                Token::Sign(')' | ']' | '}') => depth -= 1,
                _ => {}
            }
            value.push(token);
            reader = ahead;
        }
        out.insert(name, value);
    }
}

/// Does one of the entries about paths say something about the usual ones, or can nobody tell what it says?
fn is_renamed(entries: &HashMap<&str, Vec<Token>>) -> bool {
    let own = || SOURCE.iter().chain(&APP).chain([&SHARED]);
    let about = ["alias", "typescript"];
    let mut about = about.iter().filter_map(|name| entries.get(name));
    about.any(|value| {
        let is_object = value.starts_with(&[Token::Sign(':'), Token::Sign('{')]);
        let dots = [Token::Sign('.'); 3];
        // `"@": "./shared"`, but not `"@ui": "@/ui"`. And nobody knows the name in `[name]: "./shared"`.
        let mut pairs = value.windows(2);
        let is_said = |name: Token| own().any(|own| is(name, own)) || name == Token::Sign(']');
        !is_object
            || value.windows(dots.len()).any(|three| three == dots)
            || pairs.any(|pair| pair[1] == Token::Sign(':') && is_said(pair[0]))
    })
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// Where a short path leads: `@ -> src` for an app with this text as its settings.
    fn leads(tool: &str, settings: Option<&str>, others: &[&str]) -> Vec<String> {
        let file = format!("web/{tool}.config.ts");
        let mut files: Vec<_> = others.iter().map(|path| (*path, "")).collect();
        files.push(("web/package.json", "{}"));
        files.extend(settings.map(|text| (&*file, text)));
        let project = Project::new(&files);
        let context = project.context();
        let disk = Disk::new(&context);
        let app = join(disk.root(), "web");
        let made = match tool {
            "svelte" => ".svelte-kit".to_owned(),
            "docusaurus" => "@docusaurus".to_owned(),
            tool => format!(".{tool}"),
        };
        let paths = paths(&disk, &join(&app, &format!("{made}/tsconfig.json")));
        let paths = paths.unwrap_or_default().into_iter();
        let folders = paths.filter(|(path, _)| !path.ends_with("/*"));
        let show = |folder: &Value| {
            let folder = folder.as_str().unwrap().strip_prefix(&app).unwrap();
            folder.trim_start_matches('/').to_owned()
        };
        let show = |(path, folders): (String, Value)| {
            let folders: Vec<_> = folders.as_array().unwrap().iter().map(show).collect();
            format!("{path} -> {}", folders.join(" or "))
        };
        folders.map(show).collect()
    }

    #[test]
    fn sveltekit() {
        let text = "import adapter from '@sveltejs/adapter-auto';
            // The files in src/lib.
            const config = { kit: { adapter: adapter(), alias: { $ui: './src/lib/ui' } } };
            export default config;";
        for settings in [None, Some(text)] {
            assert_eq!(leads("svelte", settings, &[]), ["$lib -> src/lib"]);
        }
        for changing in [
            "files: { lib: 'src/shared' }",
            "files",
            "alias: { $lib: 'src/shared' }",
            "alias: { '$lib/server': 'src/server' }",
            "typescript: { config: change }",
        ] {
            let text = format!("export default {{ kit: {{ {changing} }} }};");
            assert!(leads("svelte", Some(&text), &[]).is_empty(), "{changing}");
        }
    }

    #[test]
    fn docusaurus() {
        let settings = Some("export default { title: 'Shop' };");
        assert_eq!(leads("docusaurus", settings, &[]), ["@site -> "]);
        // Then the site lies somewhere else.
        assert!(leads("docusaurus", None, &[]).is_empty());
    }

    #[test]
    fn wxt_and_nuxt() {
        let all = |source: &str| {
            [
                format!("@ -> {source}"),
                "@@ -> ".to_owned(),
                format!("~ -> {source}"),
                "~~ -> ".to_owned(),
            ]
        };
        let nuxt = |source: &str| {
            let mut all = all(source).to_vec();
            all.insert(0, "#shared -> shared".to_owned());
            all
        };
        for (settings, source) in [
            (None, ""),
            (Some("export default defineConfig({});"), ""),
            (Some("export default { srcDir: './src' }"), "src"),
            (
                Some(
                    "import { defineConfig } from 'wxt';
                    const pages = list({ alias: { '@': 'x' } });
                    // srcDir: 'old'
                    export default defineConfig({
                        modules: ['@wxt-dev/module-react'], srcDir: \"src\",
                        alias: { '@ui': '@/ui', shared: './shared' },
                        vite: () => ({ resolve: { alias: { '@': 'x' } }, srcDir: 'y' }),
                    });",
                ),
                "src",
            ),
        ] {
            assert_eq!(leads("wxt", settings, &["web/app/a.ts"]), all(source));
        }
        assert_eq!(leads("nuxt", None, &[]), nuxt(""));
        let config = Some("export default defineNuxtConfig({ pwa: { srcDir: 'worker' } })");
        assert_eq!(leads("nuxt", config, &["web/app/a.ts"]), nuxt("app or "));
        for changing in [
            "srcDir: folder",
            "srcDir",
            "srcDir: `${name}`",
            "rootDir: '..'",
            "root: 'web'",
            "alias: { '@': './shared' }",
            "alias: { '~/ui': './ui' }",
            "alias: { [name]: './ui' }",
            "alias: { ...shared }",
            "alias: shared",
            "alias",
            "...shared",
            "typescript: { tsConfig: { compilerOptions: { paths: { '~/*': ['x'] } } } }",
        ] {
            let text = format!("export default defineConfig({{ modules: [], {changing} }});");
            for tool in ["wxt", "nuxt"] {
                assert!(leads(tool, Some(&text), &[]).is_empty(), "{changing}");
            }
        }
        // Nobody can tell what this one says.
        let text = Some("export default merge(shared, { srcDir: 'src' });");
        assert!(leads("wxt", text, &[]).is_empty());
        assert!(leads("other", None, &[]).is_empty());
    }
}
