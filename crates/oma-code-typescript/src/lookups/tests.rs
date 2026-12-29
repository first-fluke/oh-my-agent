use std::collections::BTreeSet;

use oma_code_core::testing::Project;
use rustc_hash::FxHashSet as HashSet;
use serde_json::json;
use tsrs_core::ModuleKind;

use super::*;
use crate::config::Options;
use crate::disk::{Disk, upward};
use crate::engine::{Engine, Sources};
use crate::given::{Files, Written};
use crate::trail::Parts;

/// `work` gets the files of a repository, what tells the compiler about them, and the path of its root.
fn with(files: &[(&str, &str)], work: impl FnOnce(&Files, &Sources, &str)) {
    let project = Project::new(files);
    let context = project.context();
    let disk = Disk::new(&context);
    let files = Arc::new(Files::new(&context, disk.folders()));
    let engine = Engine::start(&context, &files, 25).unwrap();
    let (asked, mut parts) = (HashSet::default(), Parts::default());
    let walked = engine.walk("", &asked, &mut parts, |tools| {
        work(&files, tools.sources, disk.root());
        Ok(())
    });
    walked.unwrap();
}

const FILES: [(&str, &str); 28] = [
    ("tsconfig.json", ""),
    (
        "package.json",
        r##"{"name": "shop", "exports": {"./x": "./src/x.ts", "./y": ["./src/part/far/index.js", "./src/x.ts"]},
            "imports": {"#in": "./src/x.ts"}}"##,
    ),
    ("kit.ts", ""),
    ("kit/index.ts", ""),
    ("src/kit.ts", ""),
    ("src/x.ts", ""),
    ("src/kit/index.ts", ""),
    ("src/kit/kit.d.ts", ""),
    ("src/deep/down/kit.tsx", ""),
    ("src/deep/kit/package.json", r#"{"main": "./main.ts"}"#),
    ("src/deep/kit/main.ts", ""),
    (
        "src/part/package.json",
        r##"{"name": "part", "imports": {"#in": "./in.ts"}}"##,
    ),
    ("src/part/in.ts", ""),
    ("src/part/far/index.js", ""),
    ("src/inner/node_modules/kit/index.d.ts", ""),
    ("src/inner/far/x.ts", ""),
    (
        "node_modules/kit/package.json",
        r#"{"name": "kit", "version": "1.0.0", "exports": {".": {"import": "./new.d.mts", "require": "./old.d.cts"}, "./sub": "./far/sub.d.ts"}}"#,
    ),
    ("node_modules/kit/new.d.mts", ""),
    ("node_modules/kit/old.d.cts", ""),
    ("node_modules/kit/far/sub.d.ts", ""),
    ("node_modules/kit/node_modules/low/index.d.ts", ""),
    ("node_modules/low/index.d.ts", ""),
    ("node_modules/low/far/index.js", ""),
    ("node_modules/@acme/ui/index.tsx", ""),
    ("node_modules/@types/plain/index.d.ts", ""),
    ("node_modules/plain/index.js", ""),
    ("node_modules/loose.ts", ""),
    ("mapped/one.ts", ""),
];

const NAMES: &str = r"kit kit/ kit/sub kit/far/sub kit/../low low low/far @acme/ui plain loose gone shop shop/x shop/y part
#in #gone to/one src/x /kit . ./ .. ../ ./. ./kit/.. ../.. ./kit ./kit/ ./kit.ts ./kit.js ./kit/index ../kit ../kit/ ../kit/. .\kit
../far/x ./x ../x.js ./index ./gone ../../../../../../../../../../kit";

/// All that the compiler has from a lookup.
fn said(led: &Led) -> String {
    let (led, _) = led.as_ref().unwrap();
    let wrong = led.resolution_diagnostics.iter();
    let wrong: Vec<_> = wrong.map(|one| one.code()).collect();
    let is = [
        led.is_external_library_import,
        led.resolved_using_ts_extension,
        led.resolved_using_extra_extensions,
        led.is_custom_resolution,
    ];
    let [to, by, or] = [
        led.resolved_file_name,
        led.original_path,
        led.alternate_result,
    ];
    let (ending, package) = (led.extension(), led.package_id);
    format!("{to} {by} {or} {ending} {is:?} {package:?} {wrong:?}")
}

/// Files in folders of all kinds get what the compiler finds for each of them by itself, whoever asks first.
#[test]
fn everybody_gets_the_same() {
    with(&FILES, |files, sources, root| {
        let region = Region::new(64 << 10);
        let _scope = region.enter();
        let folders = FILES.iter().flat_map(|(file, _)| {
            let folders = upward(file).skip(1);
            folders.map(|folder| join(root, folder))
        });
        let mut folders = Vec::from_iter(BTreeSet::from_iter(folders));
        for options in [
            r#""module": "preserve""#,
            r#""module": "preserve", "allowJs": true, "rootDirs": ["src", "src/deep", "mapped"]"#,
            r#""module": "esnext", "moduleResolution": "bundler", "allowImportingTsExtensions": true,
                "paths": {"to/*": ["./mapped/*"], "kit/far/*": ["./src/*"]}"#,
            r#""module": "nodenext", "outDir": "src/part""#,
        ] {
            let config = join(root, "tsconfig.json");
            files.write(&config, &format!(r#"{{"compilerOptions": {{{options}}}}}"#));
            let (line, _) = sources.line(&config, true).unwrap();
            let theirs = ResolverOptions::new(sources, line.compiler_options().unwrap());
            let theirs = new_resolver(theirs);
            for new in ["one.ts", "two.ts"] {
                files.write(&join(root, new), "");
                let ours = sources.lookups(&line).unwrap();
                for name in NAMES.split_whitespace() {
                    for mode in [ModuleKind::ES_NEXT, ModuleKind::COMMON_JS] {
                        for folder in &folders {
                            let ask = |resolver: &dyn Resolver| {
                                let file = join(folder, "asks.ts");
                                said(&resolver.resolve_module_name(name, &file, mode, None))
                            };
                            assert_eq!(ask(&ours), ask(&theirs), "{name} in {folder}: {options}");
                        }
                    }
                }
                folders.reverse();
            }
        }
    });
}

/// Whoever comes for the same project gets what is known already, as long as no file comes or goes.
#[test]
fn how_long_it_is_known() {
    let files = [
        ("tsconfig.json", "{}"),
        ("other/tsconfig.json", "{}"),
        (
            "upon/tsconfig.json",
            r#"{"references": [{"path": "../other"}]}"#,
        ),
        ("package.json", "{}"),
        ("base.jsonc", "{}"),
        ("a.ts", ""),
        ("a.d.ts", ""),
    ];
    with(&files, |files, sources, root| {
        let at = |path| join(root, path);
        // Each load has a config of its own.
        let mut written = Written::default();
        let config = json!({"extends": "./tsconfig.json"});
        written.config(&at("tsconfig.oma1.json"), config, Options::default());
        files.prepare(written, false);
        let of = |config| {
            let (line, _) = sources.line(&at(config), true).unwrap();
            sources.lookups(&line)
        };
        let mut last = of("tsconfig.json").unwrap();
        let mut is_known = |config| {
            let next = of(config).unwrap();
            let is_known = Arc::ptr_eq(&last.0, &next.0);
            last = next;
            is_known
        };
        assert!(is_known("tsconfig.oma1.json"));
        let write = |path| files.write(&at(path), "new");
        let hide = |path| files.hide(&at(path));
        let steps: [(&dyn Fn(&'static str), _, _); 11] = [
            (&write, "a.ts", true),
            (&write, "a.d.ts", true),
            (&write, "b.ts", false),
            (&write, "b.ts", true),
            (&hide, "b.ts", false),
            (&hide, "b.ts", true),
            (&hide, "a.ts", false),
            (&hide, "a.ts", true),
            (&write, "a.ts", false),
            // They can say where imports lead.
            (&write, "package.json", false),
            (&write, "base.jsonc", false),
        ];
        for (number, (step, path, stays)) in steps.into_iter().enumerate() {
            step(path);
            assert_eq!(is_known("tsconfig.json"), stays, "{number}: {path}");
        }
        assert!(!is_known("other/tsconfig.json"));
        assert!(of("upon/tsconfig.json").is_none());
    });
}
