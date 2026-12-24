//! What the compiler loads for the same configs is the measure.

use super::*;
use crate::complete::Complete;
use crate::config::Configs;
use crate::disk::Disk;
use crate::graph::scan;
use crate::own::Own;
use crate::traps::write;

/// Runs with the graph of a repository, which is written like those in `traps/`.
fn with_graph(text: &str, check: impl FnOnce(&Disk, &Graph)) {
    let (project, _) = write(text);
    let context = project.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let configs = Configs::new(&disk, &own, true);
    let scanned = scan(&context, None).unwrap();
    let graph = Graph::new(&context, &disk, &own, &configs, scanned);
    check(&disk, &graph);
    context.finish();
}

/// Asks for the files of all projects, and the compiler, too.
fn have_the_same(text: &str) {
    with_graph(text, |disk, graph| {
        let complete = Complete::load(graph.context, disk);
        assert_eq!(complete.differences(graph.configs, graph), [""; 0]);
    });
}

/// Every way to import something, and what only looks like one. A name with `no` in it is not in the project.
#[test]
fn a_project_has_what_its_files_import() {
    have_the_same(include_str!("imports.txt"));
}

/// The same import can lead elsewhere in another project.
#[test]
fn what_a_config_says_about_imports() {
    have_the_same(include_str!("configs.txt"));
}

#[test]
fn paths_in_code() {
    for (text, expected) in [
        ("import a from 'b'; export * from \"c\"", vec!["b", "c"]),
        (
            "import('a'); f.import('b'); import.meta('c')",
            vec!["a", "b"],
        ),
        (
            "import a = require('b'); import type c = require('d')",
            vec!["b", "d"],
        ),
        ("import * as a from 'b' with { type: 'json' }", vec!["b"]),
        ("'import(\"a\")'; \"import('b')\"; `import('c')`", vec![]),
        (
            "`${import('a')} import('b') ${`${import('c')}`}`; import('d')",
            vec!["a", "c", "d"],
        ),
        ("`${{ a: { b: import('c') } }} import('d')`", vec!["c"]),
        ("`\\`${import('a')}\\${import('b')}`", vec!["a"]),
        ("a = /import('b')/; c = 1 / import('d') / 2", vec!["d"]),
        ("a = /[/`]/; import('b')", vec!["b"]),
        ("a = /\\/`/; import('b')", vec!["b"]),
        ("return /`/; import('a')", vec!["a"]),
        ("a[0] / 2; f() / 2; '`' / 2; import('b')", vec!["b"]),
        ("<a>'</a>; import('b')\nimport('c')", vec!["c"]),
        ("// import('a')\n/* import('b') */ import('c')", vec!["c"]),
    ] {
        assert_eq!(imported(text, false), expected, "{text}");
    }
    let text = "const a = require('b'); import c = require('d')";
    assert_eq!(imported(text, false), ["d"]);
    assert_eq!(imported(text, true), ["b", "d"]);
}

/// The files that hold for one without an import.
fn around(graph: &Graph, file: &str) -> String {
    let around = graph.around(&ProjectPath::new(file).unwrap()).unwrap();
    let files = around.files.iter().map(ToString::to_string);
    files.collect::<Vec<_>>().join(" ")
}

/// A test knows what the setup of the tests brings, although no config lists the two.
#[test]
fn files_that_no_config_lists() {
    let text = r#"
=== tsconfig.json
{ "include": ["src"] }
=== src/a.ts
import "../shared/b";
=== shared/b.d.ts
=== src/kinds.d.ts
=== test/setup.d.ts
import "./deep/kit";
=== test/deep/kit.d.ts
=== test/c.ts
export {};
=== lib/tsconfig.json
{ "files": [] }
=== lib/d.ts
export {};
=== lib/kinds.d.ts
"#;
    with_graph(text, |_, graph| {
        let of_project = "shared/b.d.ts src/kinds.d.ts";
        assert_eq!(around(graph, "src/a.ts"), of_project);
        // It has come in by an import.
        assert_eq!(around(graph, "shared/b.d.ts"), of_project);
        let all = "shared/b.d.ts src/kinds.d.ts test/deep/kit.d.ts test/setup.d.ts";
        assert_eq!(around(graph, "test/c.ts"), all);
        assert_eq!(around(graph, "lib/d.ts"), "lib/kinds.d.ts");
    });
}

/// Files without any config are taken for one project.
#[test]
fn files_without_a_config() {
    let text =
        "\n=== a/one.d.ts\n=== b/two.ts\nexport {};\n=== c/tsconfig.json\n{}\n=== c/three.d.ts\n";
    with_graph(text, |_, graph| {
        assert_eq!(around(graph, "b/two.ts"), "a/one.d.ts");
        assert_eq!(around(graph, "c/three.d.ts"), "c/three.d.ts");
    });
}

/// Where the config says less than the compiler would read in it, an import can lead to every file.
#[test]
fn a_config_with_a_gap() {
    let text = r#"
=== web/tsconfig.json
{ "extends": "strictest", "files": ["a.ts"] }
=== web/a.ts
import "~kinds";
=== web/deep/kinds.d.ts
=== web/other.d.ts
=== app/tsconfig.json
{ "extends": "strictest", "files": ["a.ts"] }
=== app/a.ts
import "./b";
=== app/b.ts
export {};
=== app/kinds.d.ts
"#;
    with_graph(text, |_, graph| {
        assert_eq!(
            around(graph, "web/a.ts"),
            "web/deep/kinds.d.ts web/other.d.ts"
        );
        assert_eq!(around(graph, "app/a.ts"), "");
    });
}
