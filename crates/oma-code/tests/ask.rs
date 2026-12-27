//! The program as others start it.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use oma_code_core::testing::Project;
use serde_json::{Value, json};

fn run(arguments: &[&str], input: &[u8]) -> Output {
    run_where(&[], arguments, input)
}

/// The same with these variables in the environment.
fn run_where(set: &[(&str, &str)], arguments: &[&str], input: &[u8]) -> Output {
    let mut program = Command::new(env!("CARGO_BIN_EXE_oma-code"));
    program.args(arguments).envs(set.iter().copied());
    program
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = program.spawn().unwrap();
    // The program reads all of it before it writes.
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn ask(project: &Project, input: &[u8]) -> Value {
    ask_where(&[], project, input)
}

fn ask_where(set: &[(&str, &str)], project: &Project, input: &[u8]) -> Value {
    let folder = project.root().path().to_str().unwrap();
    let output = run_where(set, &["ask", "--project", folder], input);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.find('\n'), Some(text.len() - 1));
    serde_json::from_str(&text).unwrap()
}

/// The places in an answer.
fn places(answer: &Value) -> Vec<String> {
    let found = answer["result"].as_array().into_iter().flatten();
    let places = found.map(|one| {
        let path = one["path"].as_str().unwrap();
        format!("{path}:{}:{}", one["line"], one["column"])
    });
    places.collect()
}

#[test]
fn a_reply_for_every_question() {
    let project = Project::new(&[("a.ts", "const größe = 1;\n"), ("b.md", "größe")]);
    let found = ask(
        &project,
        r#"{"operation": "search", "pattern": "größe"}"#.as_bytes(),
    );
    let first = json!({"path": "a.ts", "line": 1, "column": 7, "text": "const größe = 1;"});
    let second = json!({"path": "b.md", "line": 1, "column": 1, "text": "größe"});
    assert_eq!(
        found,
        json!({"status": "complete", "result": [first, second]})
    );

    let wrong = ask(&project, br#"{"operation": "search", "patern": "a"}"#);
    assert_eq!(
        (&wrong["status"], &wrong["reason"]),
        (&json!("refused"), &json!("invalidQuestion"))
    );
    let nothing = ask(&project, b"");
    assert_eq!(nothing["reason"], "invalidQuestion");
}

#[test]
fn a_question_about_python() {
    let project = Project::new(&[("cart.py", "total: int = 'one'\n")]);
    let found = ask(
        &project,
        br#"{"operation": "diagnostics", "paths": ["cart.py"]}"#,
    );
    let errors = found["result"].as_array().unwrap();
    let codes: Vec<_> = errors.iter().map(|error| &error["code"]).collect();
    assert_eq!(codes, ["invalid-assignment"], "{found}");
}

/// `total` is declared at the same place as the module, and is something else.
#[test]
fn a_python_module_and_what_stands_first_in_it() {
    let project = Project::new(&[
        ("cart.py", "total = 1\n"),
        ("main.py", "import cart\n\nprint(cart.total)\n"),
    ]);
    for question in [
        &br#"{"operation": "references", "path": "main.py", "line": 3, "column": 7}"#[..],
        br#"{"operation": "references", "path": "cart.py"}"#,
    ] {
        let module = ask(&project, question);
        assert_eq!(places(&module), ["main.py:1:8", "main.py:3:7"], "{module}");
        assert_eq!(
            module["note"],
            "These are the uses of the whole file cart.py"
        );
    }
    let total = ask(
        &project,
        br#"{"operation": "references", "path": "main.py", "line": 3, "column": 12}"#,
    );
    assert_eq!(places(&total), ["main.py:3:12"], "{total}");
}

/// Each part of a dotted name has a file of its own, and a folder without an `__init__.py` has none.
#[test]
fn a_python_package_and_a_folder() {
    let project = Project::new(&[
        ("shop/__init__.py", ""),
        ("shop/cart.py", ""),
        ("stall/cart.py", ""),
        ("web/cart.ts", ""),
        (
            "main.py",
            "import shop.cart, stall.cart\n\nshop.cart, stall.cart\n",
        ),
    ]);
    let at = |column: u32| {
        let question =
            json!({"operation": "references", "path": "main.py", "line": 1, "column": column});
        ask(&project, question.to_string().as_bytes())
    };
    for (column, file, uses) in [
        (8, "shop/__init__.py", ["main.py:1:8", "main.py:3:1"]),
        (13, "shop/cart.py", ["main.py:1:13", "main.py:3:6"]),
        (25, "stall/cart.py", ["main.py:1:25", "main.py:3:18"]),
    ] {
        let answer = at(column);
        assert_eq!(places(&answer), uses, "{answer}");
        let note = format!("These are the uses of the whole file {file}");
        assert_eq!(answer["note"], note);
    }
    let folder = at(19);
    let message = "nobody can tell which `stall` this is: stall is a folder without `__init__.py`, so no file stands \
                   for this name";
    assert_eq!(
        (&folder["reason"], &folder["message"]),
        (&json!("noSymbol"), &json!(message))
    );
    let whole = |path: &str| {
        let question = json!({"operation": "references", "path": path}).to_string();
        ask(&project, question.as_bytes())
    };
    assert_eq!(
        places(&whole("shop/__init__.py")),
        ["main.py:1:8", "main.py:3:1"]
    );
    for (path, message) in [
        (
            "shop",
            "shop is a folder, and this question needs a file: shop/__init__.py is that of the package",
        ),
        (
            "stall/",
            "stall/ is a folder, and this question needs a file. It has no `__init__.py`, so no file stands for it",
        ),
        ("web", "web is a folder, and this question needs a file"),
    ] {
        let answer = whole(path);
        assert_eq!(
            (&answer["reason"], &answer["message"]),
            (&json!("invalidQuestion"), &json!(message))
        );
    }
}

/// The line has both.
#[test]
fn a_python_module_and_a_variable_with_its_name() {
    let main = "from total import total\n\nprint(total)\n";
    for text in ["total = 1\n", "other = 1\ntotal = 2\n", "\ntotal = 1\n"] {
        let project = Project::new(&[("total.py", text), ("main.py", main)]);
        let answer = ask(
            &project,
            br#"{"operation": "references", "path": "main.py", "name": "total", "line": 1}"#,
        );
        let expected = ["main.py:1:6", "main.py:1:19", "main.py:3:7"];
        assert_eq!(places(&answer), expected, "{text}: {answer}");
    }
}

/// In every language a `\r` alone ends a line, and a comment with it.
#[test]
fn lines_that_end_with_a_carriage_return_alone() {
    for (files, uses) in [
        (
            [
                ("cart.ts", "// shop\nexport function total() {}\n"),
                (
                    "user.ts",
                    "// one\nimport { total } from './cart';\n// two\ntotal();\n",
                ),
            ],
            2,
        ),
        (
            [
                ("cart.py", "# shop\ndef total():\n    pass\n"),
                ("user.py", "# one\nfrom cart import total\n# two\ntotal()\n"),
            ],
            2,
        ),
        (
            [
                ("cart.dart", "// shop\nvoid total() {}\n"),
                (
                    "user.dart",
                    "// one\nimport 'cart.dart';\n// two\nfinal x = total();\n",
                ),
            ],
            1,
        ),
    ] {
        let [declaring, using] = files.map(|(path, _)| path);
        let questions = [
            json!({"operation": "references", "path": using, "line": 4, "name": "total"}),
            json!({"operation": "definition", "path": using, "line": 4, "name": "total"}),
            json!({"operation": "body", "path": declaring, "name": "total"}),
        ];
        let answers = |change: fn(&str) -> String| {
            let files = files.map(|(path, text)| (path, change(text)));
            let project =
                Project::new(&files.each_ref().map(|(path, text)| (*path, text.as_str())));
            questions
                .each_ref()
                .map(|question| ask(&project, question.to_string().as_bytes()))
        };
        let right = answers(str::to_owned);
        assert_eq!(
            right.each_ref().map(|answer| &answer["status"]),
            ["complete"; 3],
            "{right:?}"
        );
        assert_eq!(right[0]["result"].as_array().unwrap().len(), uses);
        assert_eq!(answers(|text| text.replace('\n', "\r")), right);
        assert_eq!(answers(|text| text.replacen('\n', "\r", 1)), right);
    }
}

#[test]
fn a_question_in_the_arguments() {
    let files = [("src/a.ts", "const größe = 1;\n"), ("b.md", "größe\n")];
    let project = Project::new(&files);
    project.write(".git/HEAD", "");
    let run = |folder: &str, arguments: &[&str]| {
        let mut program = Command::new(env!("CARGO_BIN_EXE_oma-code"));
        program.current_dir(project.root().path().join(folder));
        let output = program.args(arguments).output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        (output.status.code().unwrap(), text)
    };
    let both = "Complete: 2 matching lines in 2 files.\n\nb.md\n1:1: größe\n\nsrc/a.ts\n1:7: const größe = 1;\n";
    assert_eq!(run("src", &["search", "größe"]), (0, both.to_owned()));
    let here = "Complete: 1 matching line in 1 file.\n\nsrc/a.ts\n1:7: const größe = 1;\n";
    assert_eq!(run("src", &["search", "größe", "."]), (0, here.to_owned()));

    let (code, text) = run(".", &["files", "--limit", "1"]);
    assert!(text.starts_with("INCOMPLETE: 1 file, and 1 more that a larger `limit` shows."));
    assert_eq!(code, 0);
    let (code, text) = run(".", &["files", "--limit", "1", "--json"]);
    let reply: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((code, &reply["status"]), (0, &json!("incomplete")));

    let nothing = "No answer (noSuchFile): there is no src/b.md\n";
    assert_eq!(
        run("src", &["search", "größe", "b.md"]),
        (2, nothing.to_owned())
    );
}

/// What is not there takes nothing away from what is.
#[test]
fn several_things_in_one_question() {
    let project = Project::new(&[("src/a.ts", "const tax = 19;\nexport const total = tax;\n")]);
    let folder = project.root().path().to_str().unwrap();
    let run = |arguments: &[&str]| {
        let output = run(&[arguments, &["--project", folder]].concat(), b"");
        let text = String::from_utf8(output.stdout).unwrap();
        (output.status.code().unwrap(), text)
    };
    let (code, text) = run(&["search", "total", "src", "lib"]);
    let expected = "Complete except for 1 file: 1 matching line in 1 file, but there is no lib. Nothing else is missing.

src/a.ts
2:14: export const total = tax;
";
    assert_eq!((code, &*text), (0, expected));

    let (_, text) = run(&["search", "total", "src", "src/*.ts"]);
    let first = "Complete except for 1 file: 1 matching line in 1 file, but there is no src/*.ts (patterns belong into `globs`).";
    assert!(text.starts_with(first), "{text}");
    let (code, text) = run(&["diagnostics", "src/*.ts"]);
    let expected = "No answer (noSuchFile): there is no src/*.ts (`paths` takes no patterns)\n";
    assert_eq!((code, &*text), (2, expected));

    let (code, text) = run(&["body", "src/a.ts", "total", "tax", "gone"]);
    let expected = "Complete except for 1 place: 2 declarations in 1 file, but src/a.ts declares no `gone`; parameters, \
        imports and names of loops do not count. Nothing else is missing.

src/a.ts
2: exported variable total
export const total = tax;

1: variable tax
const tax = 19;
";
    assert_eq!((code, &*text), (0, expected));
    let (code, text) = run(&["body", "src/a.ts", "gone", "total, tax"]);
    let expected = "No answer (noSymbol): src/a.ts declares no `gone` and no `total, tax`; parameters, imports and names of \
        loops do not count. Several names are a list and not one text\n";
    assert_eq!((code, &*text), (2, expected));
}

#[test]
fn a_question_has_a_largest_size() {
    let project = Project::new(&[]);
    let earlier = "a".repeat(17 * 1024 * 1024);
    let question = json!({
        "operation": "diagnostics",
        "paths": ["a.ts"],
        "baseline": [{"path": "a.ts", "text": earlier}],
    });
    let reply = ask(&project, question.to_string().as_bytes());
    assert_eq!(reply["message"], "a question has at most 16 MB");
}

/// A compiler goes some calls deeper for each level of the code, and a full stack would end the process.
#[test]
fn code_with_many_levels() {
    const LEVELS: usize = 150_000;
    let deep = format!("{}1{}", "[".repeat(LEVELS), "]".repeat(LEVELS));
    let project = Project::new(&[("a.ts", &format!("const deep =\n{deep};\ndeep.length;\n"))]);
    let question = br#"{"operation": "definition", "path": "a.ts", "line": 3, "name": "deep"}"#;
    let declared = json!({"path": "a.ts", "line": 1, "column": 7, "text": "const deep ="});
    let expected = json!({"status": "complete", "result": [declared]});
    assert_eq!(ask(&project, question), expected);
}

/// This one makes the compiler write every file that it checks.
#[test]
fn a_setting_of_the_compiler_changes_nothing() {
    let project = Project::new(&[("a.ts", "export const total: string = 1;\n")]);
    let question = br#"{"operation": "diagnostics", "paths": ["a.ts"]}"#;
    let found = ask_where(&[("TSRS_TRACE_UNION_REDUCTION", "1")], &project, question);
    assert_eq!(found["result"][0]["code"], "2322", "{found}");
}

/// The library of TypeScript is a part of the program. A file of it goes to the temporary folder to be opened there.
#[test]
fn a_library_that_cannot_be_written() {
    let project = Project::new(&[("a.ts", "\"\".trim();\n"), ("file", "")]);
    let question = br#"{"operation": "definition", "path": "a.ts", "line": 1, "name": "trim"}"#;
    // Nothing can lie in a file.
    let folder = project.root().path().join("file");
    let set = ["TMPDIR", "TMP", "TEMP"].map(|name| (name, folder.to_str().unwrap()));
    let found = ask_where(&set, &project, question);
    assert_eq!(found["status"], "incomplete", "{found}");
    let declared = &found["partial"][0];
    assert_eq!(declared["text"], "    trim(): string;", "{found}");
    assert_eq!(declared["path"], "bundled:///libs/lib.es5.d.ts", "{found}");
    let why = found["open"][0]["message"].as_str().unwrap();
    assert!(
        why.starts_with("`lib.es5.d.ts` is a part of `oma-code` and cannot be written"),
        "{why}"
    );
}

#[test]
fn its_version_and_its_help() {
    let version = run(&["--version"], b"");
    let expected = format!("oma-code {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8(version.stdout).unwrap(), expected);
    assert!(
        run(&["--help"], b"")
            .stdout
            .starts_with(b"Answers questions")
    );
    let wrong = run(&["rename"], b"");
    assert_eq!(
        (wrong.status.code(), wrong.stdout.as_slice()),
        (Some(2), &b""[..])
    );
    assert!(
        wrong
            .stderr
            .starts_with(b"oma-code: `rename` is no command")
    );
}

#[test]
fn the_licences_of_its_libraries() {
    let licences = run(&["licenses"], b"");
    let expected = include_str!("../third-party-licenses.txt");
    assert_eq!(String::from_utf8(licences.stdout).unwrap(), expected);
}
