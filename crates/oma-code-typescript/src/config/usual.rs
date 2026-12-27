//! The `paths` in a config that a tool makes, for as long as the tool has not run.
//!
//! The config of an app with SvelteKit extends `./.svelte-kit/tsconfig.json`, and Git ignores that. So a new worktree
//! lacks it, and then every import like `$lib/cart` leads nowhere. But what the tool writes there about its own short
//! paths is the same in every app, unless its settings say something else. That of a site with Docusaurus comes with a
//! package, which is not there either before somebody has installed it.
//!
//! So the usual paths count only when the settings can be read to the end. One thing nobody looks at here: the modules
//! that an app with Nuxt or WXT takes in. They could change the paths, too. But most apps have some, and they hardly
//! ever do that.

use std::borrow::Cow;

use serde_json::{Map, Value, json};

use super::settings::{self, Object, Settings, Unclear};
use crate::disk::{self, Disk, folder, join};
use crate::pinned::Kind;

/// The short path of SvelteKit.
const LIB: &str = "$lib";

/// Those that Nuxt and WXT have for the folder with the source, and those for the folder of the app.
const SOURCE: [&str; 2] = ["@", "~"];
const APP: [&str; 2] = ["@@", "~~"];

/// Another one of Nuxt.
const SHARED: &str = "#shared";

/// The one of Docusaurus, for the folder of the site.
const SITE: &str = "@site";

/// Each short path with the folders of the app to which it can lead.
type Paths = Vec<(&'static str, Vec<String>)>;

/// The `paths` that a tool writes into this config, each with where it leads. Nothing when no known tool makes it, or
/// when nobody can tell what its settings say about them.
pub fn paths(disk: &Disk, config: &str) -> Option<Map<String, Value>> {
    let made = folder(config)?;
    let app = folder(made)?;
    let paths = match disk::name(made) {
        ".svelte-kit" => kit(disk, app),
        ".nuxt" => source_and_app(disk, app, "nuxt"),
        ".wxt" => source_and_app(disk, app, "wxt"),
        // `@docusaurus/tsconfig` is a package. No setting changes its path, because the bundler has that by itself.
        "@docusaurus" => {
            let mut settings = settings::files(disk, app, &["docusaurus.config"]);
            settings
                .next()
                .map(|_| vec![(SITE, vec![".".to_owned()])])
                .ok_or(Unclear)
        }
        _ => return None,
    };
    let mut out = Map::new();
    for (path, folders) in paths.ok()? {
        let folders: Vec<_> = folders.iter().map(|folder| join(app, folder)).collect();
        let inside: Vec<_> = folders.iter().map(|folder| join(folder, "*")).collect();
        out.insert(path.to_owned(), json!(folders));
        out.insert(format!("{path}/*"), json!(inside));
    }
    Some(out)
}

/// Is this the config that comes with Docusaurus? It says where `@site` leads, but seen from the package, so it only fits
/// a site that sets `baseUrl`. The bundler goes to the folder of the site in any case.
pub fn is_of_site(config: &str) -> bool {
    config.starts_with("@docusaurus/")
}

/// The one of SvelteKit.
fn kit(disk: &Disk, app: &str) -> Result<Paths, Unclear> {
    let own = Settings::find(disk, app, &["svelte.config"])?;
    // Since version 2.62 the settings can also stand here, in `sveltekit({ files: {…} })`.
    let vite = Settings::find(disk, app, &["vite.config"])?;
    let mut all = Vec::new();
    if let Some(own) = &own {
        all.push(own.exported("@sveltejs/kit")?.inner("kit")?);
    }
    if let Some(vite) = &vite {
        all.push(vite.given_to("sveltekit", "@sveltejs/kit")?);
    }
    for settings in all {
        let is_other = settings
            .inner("files")?
            .has(|name| ["lib", "src"].contains(&name))?
            || settings.inner("alias")?.has(|name| is_in(name, LIB))?
            || settings.inner("typescript")?.has(|name| name == "config")?;
        if is_other {
            return Err(Unclear);
        }
    }
    Ok(vec![(LIB, vec!["src/lib".to_owned()])])
}

/// Those of Nuxt and WXT, which read their settings with the same loader.
fn source_and_app(disk: &Disk, app: &str, tool: &str) -> Result<Paths, Unclear> {
    let is_nuxt = tool == "nuxt";
    if has_lines(disk, app, tool) {
        return Err(Unclear);
    }
    let names = [
        format!("{tool}.config"),
        format!(".config/{tool}"),
        format!(".config/{tool}.config"),
    ];
    let settings = Settings::find(disk, app, &names.each_ref().map(String::as_str))?;
    let layers = join(app, "layers");
    let has_layers = is_nuxt && disk.is_folder(&layers);
    let (mut source, mut can_be_new) = (None, false);
    if let Some(settings) = &settings {
        let own = settings.exported(tool)?;
        // A local layer can leave all the usual paths alone, but every layer must say so.
        if has_layers {
            check_layers(disk, &layers, own, &names.each_ref().map(String::as_str))?;
        }
        if changes_paths(own, has_layers)? {
            return Err(Unclear);
        }
        source = own.text("srcDir")?.map(Cow::into_owned);
        can_be_new = own.has(|name| name == "future")?;
    } else if has_layers {
        return Err(Unclear);
    }
    let sources = match source {
        Some(folder) => vec![folder],
        None if is_nuxt => usual_sources(disk, app, can_be_new)?,
        None => vec![".".to_owned()],
    };
    let mut paths: Vec<_> = SOURCE.map(|path| (path, sources.clone())).into();
    paths.extend(APP.map(|path| (path, vec![".".to_owned()])));
    if is_nuxt {
        paths.push((SHARED, vec!["shared".to_owned()]));
    }
    Ok(paths)
}

fn changes_paths(own: Object, checked_layers: bool) -> Result<bool, Unclear> {
    Ok(
        own.has(|name| leads_on(name) && !(checked_layers && name == "extends"))?
            || own.inner("dir")?.has(|name| name == "shared")?
            || renames(own)?
            || renames(own.inner("nitro")?)?,
    )
}

/// Only literal children of the local layers folder count. Nuxt can also take a layer that nobody listed.
fn check_layers(disk: &Disk, layers: &str, own: Object, names: &[&str]) -> Result<(), Unclear> {
    if std::fs::symlink_metadata(layers)
        .map_err(|_| Unclear)?
        .is_symlink()
    {
        return Err(Unclear);
    }
    let mut children = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(layers).map_err(|_| Unclear)? {
        let entry = entry.map_err(|_| Unclear)?;
        let kind = entry.file_type().map_err(|_| Unclear)?;
        if kind.is_symlink() {
            return Err(Unclear);
        }
        if kind.is_dir() {
            children.insert(entry.file_name().into_string().map_err(|_| Unclear)?);
        }
    }
    let entries = own.entries()?;
    let mut lists = entries.iter().filter(|(key, _)| key == "extends");
    let (_, list) = lists.next().ok_or(Unclear)?;
    if lists.next().is_some() || list.kind() != Kind::ARRAY_LITERAL_EXPRESSION {
        return Err(Unclear);
    }
    for path in list.children() {
        if !path.is_quoted() {
            return Err(Unclear);
        }
        let path = path.text();
        let child = path.strip_prefix("./layers/").ok_or(Unclear)?;
        if !children.remove(child) {
            return Err(Unclear);
        }
        let folder = join(layers, child);
        // Nuxt can make a short path inside a layer local to that layer, instead of local to the app.
        let inside = disk.inside(&folder).ok_or(Unclear)?;
        for file in disk.files().iter().filter(|file| file.is_within(&inside)) {
            if matches!(
                file.extension(),
                Some("ts" | "js" | "vue" | "tsx" | "jsx" | "mts" | "mjs")
            ) {
                let text = disk.text(&disk.full(file)).map_err(|_| Unclear)?;
                if text.as_str().contains("~/") || text.as_str().contains("@/") {
                    return Err(Unclear);
                }
            }
        }
        let config = Settings::find(disk, &folder, names)?.ok_or(Unclear)?;
        let layer = config.exported("nuxt")?;
        if has_lines(disk, &folder, "nuxt")
            || disk.is_folder(&join(&folder, "layers"))
            || layer.has(|key| matches!(key, "srcDir" | "future"))?
            || changes_paths(layer, false)?
        {
            return Err(Unclear);
        }
    }
    children.is_empty().then_some(()).ok_or(Unclear)
}

/// Does this entry lead to more settings, or does it move the whole app? `$development` and others like it hold settings
/// for one way to run it.
fn leads_on(name: &str) -> bool {
    let names = ["extends", "hooks", "root", "rootDir", "theme"];
    names.contains(&name) || name.starts_with('$') && name != "$meta"
}

/// Do these settings say something about one of the usual paths, by themselves or in what they add to a config?
fn renames(settings: Object) -> Result<bool, Unclear> {
    let mut is_other = settings.inner("alias")?.has(|name| {
        let mut usual = SOURCE.iter().chain(&APP).chain([&SHARED]);
        usual.any(|path| is_in(name, path))
    })?;
    let typescript = settings.inner("typescript")?;
    for (name, _) in typescript.entries()? {
        // `tsConfig`, and `serverTsConfig` beside it
        if name.ends_with("sConfig") {
            let options = typescript.inner(&name)?.inner("compilerOptions")?;
            is_other |= options.has(|name| name == "paths")?;
        }
    }
    Ok(is_other)
}

/// Does a file like `.nuxtrc` say something about it, in the folder of the app or above that? The tool looks into the
/// home folder, too, but what stands there is not about this project.
fn has_lines(disk: &Disk, app: &str, tool: &str) -> bool {
    let is_about = |line: &str| {
        // `typescript.tsConfig.compilerOptions.paths`
        let name = line
            .split(['.', '[', '='])
            .next()
            .unwrap_or_default()
            .trim();
        let names = ["alias", "dir", "future", "nitro", "srcDir"];
        leads_on(name) || names.contains(&name) || line.contains("sConfig")
    };
    let folders = std::iter::successors(Some(app), |at| folder(at));
    let mut folders = folders.take_while(|at| at.len() >= disk.root().len());
    folders.any(|at| {
        let text = disk.text(&join(at, &format!(".{tool}rc")));
        text.is_ok_and(|text| text.as_str().lines().any(is_about))
    })
}

/// Where the source of an app with Nuxt lies when nobody says it: in the app itself up to version 3, and since then in its
/// folder `app`, when there is something in that. When nobody knows the version it can be both. That is enough as long as
/// they have nothing in common, because then an import finds something in only one of them.
fn usual_sources(disk: &Disk, app: &str, can_be_new: bool) -> Result<Vec<String>, Unclear> {
    let [outer, inner] = [app, &join(app, "app")].map(|folder| {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let names = entries.map(|entry| entry.file_name().to_string_lossy().into_owned());
        names.collect::<Vec<_>>()
    });
    // These two lie there in every version.
    let is_source = |name: &&String| {
        *name != "spa-loading-template.html" && !name.starts_with("router.options")
    };
    let mut source = inner.iter().filter(is_source).peekable();
    let folders: &[&str] = match version(disk, app, "nuxt") {
        _ if source.peek().is_none() => &["."],
        Some(4..) => &["app"],
        Some(..4) if !can_be_new => &["."],
        _ => {
            // `~/cart` finds the file `cart.ts` and the folder `cart`.
            let bare = |name: &String| name.split('.').next().map(str::to_owned);
            let outer = outer.iter().filter(|name| *name != "app");
            let outer: Vec<_> = outer.map(bare).collect();
            if source.any(|name| outer.contains(&bare(name))) {
                return Err(Unclear);
            }
            &["app", "."]
        }
    };
    Ok(folders.iter().map(|folder| (*folder).to_owned()).collect())
}

/// The main version of a package that an app asks for: 4 for `"^4.1.0"`. Nothing when it can be one of several.
fn version(disk: &Disk, app: &str, package: &str) -> Option<u32> {
    let text = disk.text(&join(app, "package.json")).ok()?;
    let said: Value = serde_json::from_str(text.as_str()).ok()?;
    let lists = ["dependencies", "devDependencies"];
    let range = lists
        .iter()
        .find_map(|list| said[*list][package].as_str())?;
    let number = range.strip_prefix(['^', '~']).unwrap_or(range);
    let main = number.split('.').next()?.parse().ok();
    main.filter(|_| !number.contains([' ', '|']))
}

/// Is this the short path, or something in it like `$lib/server`?
fn is_in(name: &str, path: &str) -> bool {
    let rest = name.strip_prefix(path);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// Where the short paths of an app lead that has these files: `@ -> src`. Nothing when nobody can tell.
    fn leads(made: &str, files: &[(&str, &str)]) -> Vec<String> {
        let files: Vec<_> = files
            .iter()
            .map(|(path, text)| (format!("web/{path}"), *text))
            .collect();
        let mut files: Vec<_> = files.iter().map(|(path, text)| (&**path, *text)).collect();
        files.push(("web/a.ts", ""));
        let project = Project::new(&files);
        let context = project.context();
        let disk = Disk::new(&context);
        let app = join(disk.root(), "web");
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
        let leads = |files: &[(&str, &str)]| leads(".svelte-kit", files);
        let vite = |given: &str| {
            let import = "import { sveltekit } from '@sveltejs/kit/vite';";
            format!("{import} export default {{ plugins: [sveltekit({given})] }};")
        };
        let plain = "import adapter from '@sveltejs/adapter-auto';
            // The files in src/lib.
            const config = { kit: { adapter: adapter(), alias: { $ui: './src/lib/ui' } } };
            export default config;";
        for files in [
            vec![],
            vec![("svelte.config.js", plain)],
            vec![("vite.config.ts", &*vite(""))],
            vec![("vite.config.ts", &vite("{ files: { hooks: 'src/hooks' } }"))],
            vec![("svelte.config.js", plain), ("vite.config.ts", &vite(""))],
        ] {
            assert_eq!(leads(&files), ["$lib -> src/lib"], "{files:?}");
        }
        for other in [
            "files: { lib: 'src/shared' }",
            "files: { src: 'web' }",
            "files",
            "alias: { $lib: 'src/shared' }",
            "alias: { '$lib/server': 'src/server' }",
            "alias: { ...paths }",
            "typescript: { config: change }",
            "...base",
        ] {
            let own = format!("export default {{ kit: {{ {other} }} }};");
            let vite = vite(&format!("{{ {other} }}"));
            assert!(leads(&[("svelte.config.js", &own)]).is_empty(), "{other}");
            assert!(leads(&[("vite.config.ts", &vite)]).is_empty(), "{other}");
            let both = [("svelte.config.js", plain), ("vite.config.ts", &*vite)];
            assert!(leads(&both).is_empty(), "{other}");
        }
        let elsewhere = "export { default } from '../vite.config';";
        assert!(leads(&[("vite.config.ts", elsewhere)]).is_empty());
    }

    #[test]
    fn docusaurus() {
        let settings = ("docusaurus.config.js", "export default { title: 'Shop' };");
        assert_eq!(leads("@docusaurus", &[settings]), ["@site -> "]);
        // Then the site lies somewhere else.
        assert!(leads("@docusaurus", &[]).is_empty());
    }

    /// All short paths of WXT or Nuxt, when the source lies in this folder.
    fn all(tool: &str, source: &str) -> Vec<String> {
        let mut all = vec![
            format!("@ -> {source}"),
            "@@ -> ".to_owned(),
            format!("~ -> {source}"),
            "~~ -> ".to_owned(),
        ];
        if tool == "nuxt" {
            all.insert(0, "#shared -> shared".to_owned());
        }
        all
    }

    #[test]
    fn wxt_and_nuxt() {
        let long = "import { defineConfig } from 'TOOL';
            const pages = list({ alias: { '@': 'x' } });
            // srcDir: 'old'
            export default defineConfig({
                modules: ['@shop/module'], srcDir: \"src\", $meta: { name: 'shop' },
                alias: { '@ui': '@/ui', shared: './shared' }, dir: { pages: 'views' },
                typescript: { strict: true, tsConfig: { compilerOptions: { types: [] } } },
                vite: () => ({ resolve: { alias: { '@': 'x' } }, srcDir: 'y' }),
            });";
        for tool in ["wxt", "nuxt"] {
            let made = format!(".{tool}");
            let config = format!("{tool}.config.ts");
            let long = long.replace("TOOL", tool);
            let leads = |files: &[(&str, &str)]| leads(&made, files);
            assert_eq!(leads(&[]), all(tool, ""));
            for (text, source) in [
                ("export default defineConfig({});", ""),
                ("export default { srcDir: './src/' }", "src"),
                (&*long, "src"),
            ] {
                assert_eq!(leads(&[(&*config, text)]), all(tool, source), "{text}");
                let hidden = [
                    format!(".config/{tool}.ts"),
                    format!(".config/{tool}.config.js"),
                ];
                for hidden in &hidden {
                    assert_eq!(leads(&[(&**hidden, text)]), all(tool, source), "{text}");
                }
            }
            for other in [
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
                "dir: { shared: 'common' }",
                "extends: ['./base']",
                "hooks: { 'prepare:types': change }",
                "nitro: { alias: { '~': './x' } }",
                "$production: {}",
                "...shared",
                "typescript: { tsConfig: { compilerOptions: { paths: { '~/*': ['x'] } } } }",
                "typescript: { nodeTsConfig: shared }",
            ] {
                let text = format!("export default defineConfig({{ modules: [], {other} }});");
                assert!(leads(&[(&*config, &text)]).is_empty(), "{other}");
            }
            let text = "export default merge(shared, { srcDir: 'src' });";
            assert!(leads(&[(&*config, text)]).is_empty());
            let two = [(&*config, "export default {};"), (".config/TOOL.ts", "")];
            let two = two.map(|(path, text)| (path.replace("TOOL", tool), text));
            let two = two.each_ref().map(|(path, text)| (&**path, *text));
            assert!(leads(&two).is_empty());
        }
        assert!(leads(".other", &[]).is_empty());
    }

    #[test]
    fn lines_with_settings() {
        for (lines, is_other) in [
            ("srcDir=src/", true),
            ("modules[]=shop\nextends[]=./base", true),
            ("alias.@=./shared", true),
            ("typescript.tsConfig.compilerOptions.paths.~=x", true),
            (
                "imports.autoImport=false\ntypescript.includeWorkspace=true",
                false,
            ),
            ("setups.@shop/module=\"1.0.0\"", false),
        ] {
            let expected = if is_other { vec![] } else { all("nuxt", "") };
            assert_eq!(leads(".nuxt", &[(".nuxtrc", lines)]), expected, "{lines}");
            // It counts for all apps below it.
            assert_eq!(
                leads(".nuxt", &[("../.nuxtrc", lines)]),
                expected,
                "{lines}"
            );
        }
    }

    #[test]
    fn a_local_layer_can_leave_the_paths_alone() {
        let main = (
            "nuxt.config.ts",
            "export default defineNuxtConfig({ extends: ['./layers/shop'] });",
        );
        let file = "layers/shop/nuxt.config.ts";
        let shop = (
            file,
            "import { defineNuxtConfig } from 'nuxt/config'; export default defineNuxtConfig({ css: ['shop.css'] });",
        );
        assert_eq!(leads(".nuxt", &[main, shop]), all("nuxt", ""));
        let extra = ("layers/more/nuxt.config.ts", "export default {};");
        assert!(leads(".nuxt", &[main, shop, extra]).is_empty());
        let local = (
            "layers/shop/app/Item.vue",
            "<script>import row from '~/cart'</script>",
        );
        assert!(leads(".nuxt", &[main, shop, local]).is_empty());
        for entry in [
            "srcDir: 'src'",
            "extends: ['./other']",
            "alias: { '~': '/other' }",
            "nitro: { alias: { '@': 'elsewhere' } }",
            "typescript: { tsConfig: { compilerOptions: { paths: {} } } }",
            "...more",
        ] {
            let config = format!("export default {{ {entry} }}");
            assert!(
                leads(".nuxt", &[main, (file, &config)]).is_empty(),
                "{entry}"
            );
        }
        for path in [
            "other",
            "'./layers/missing'",
            "'./layers/../shop'",
            "'./layers/shop', 'external'",
        ] {
            let config = format!("export default {{ extends: [{path}] }}");
            assert!(
                leads(".nuxt", &[("nuxt.config.ts", &config), shop]).is_empty(),
                "{path}"
            );
        }
    }

    #[test]
    fn the_folder_app_of_nuxt() {
        let page = ("app/pages/a.vue", "");
        let router = ("app/router.options.ts", "");
        let new = "future: { compatibilityVersion: 4 }";
        for (range, settings, file, source) in [
            ("^4.1.0", "", page, "app"),
            ("4", "", page, "app"),
            ("4.x", "", router, ""),
            ("~3.17.0", "", page, ""),
            ("3", "", router, ""),
            ("^3.12.0", new, page, "app or "),
            ("^3.0.0 || ^4.0.0", "", page, "app or "),
            ("3||4", "", page, "app or "),
            ("catalog:", "", page, "app or "),
            ("^3.12.0", "srcDir: 'web'", page, "web"),
        ] {
            let package = format!(r#"{{ "devDependencies": {{ "nuxt": "{range}" }} }}"#);
            let settings = format!("export default defineNuxtConfig({{ {settings} }});");
            let files = [
                ("package.json", &*package),
                ("nuxt.config.ts", &settings),
                file,
            ];
            assert_eq!(leads(".nuxt", &files), all("nuxt", source), "{range}");
        }
        assert_eq!(leads(".nuxt", &[page]), all("nuxt", "app or "));
        // Then `~/pages/a` finds something in both, and only the version says which one it means.
        assert!(leads(".nuxt", &[page, ("pages/b.vue", "")]).is_empty());
        assert!(leads(".nuxt", &[page, ("pages.ts", "")]).is_empty());
        // Each folder in there is an app by itself, and this one takes its settings from it.
        let layer = ("layers/base/nuxt.config.ts", "");
        assert!(leads(".nuxt", &[layer]).is_empty());
    }
}
