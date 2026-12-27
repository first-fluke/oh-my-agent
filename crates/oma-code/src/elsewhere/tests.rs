use oma_code_core::{Position, Severity, Span};

use super::*;

fn path(text: &str) -> ProjectPath {
    ProjectPath::new(text).unwrap()
}

/// Errors, each as `src/a.ts:3 2339 It has no total.`
fn errors(lines: &[impl AsRef<str>]) -> Vec<Diagnostic> {
    let error = |line: &str| {
        let (place, said) = line.split_once(' ').unwrap();
        let (file, line) = place.split_once(':').unwrap();
        let (code, message) = said.split_once(' ').unwrap();
        let at = Position::new(line.parse().unwrap(), 1).unwrap();
        Diagnostic {
            path: path(file),
            span: Span { from: at, to: at },
            severity: Severity::Error,
            code: Some(code.to_owned()),
            message: message.to_owned(),
            doubt: None,
        }
    };
    lines.iter().map(|line| error(line.as_ref())).collect()
}

/// What an agent reads when these errors are new.
fn broken(changed: &[&str], lines: &[impl AsRef<str>]) -> String {
    let changed: Vec<_> = changed.iter().map(|text| path(text)).collect();
    let errors = errors(lines);
    let report = Report {
        changed: changed.iter().collect(),
        is_compared: true,
        errors: errors.iter().collect(),
        ..Report::default()
    };
    report.text().unwrap()
}

#[test]
fn one_message_stands_above_all_its_files() {
    let said = broken(
        &["src/cart.ts"],
        &[
            "tests/cart.test.ts:9 2339 It has no `sum`.",
            "lib/tax/rate.ts:4 2339 It has no `sum`.",
            "src/page.ts:12 2339 It has no `sum`.",
            "src/page.ts:3 2339 It has no `sum`.",
            // Two in one line.
            "src/page.ts:12 2339 It has no `sum`.",
            "src/shop/list.ts:1 2339 It has no `sum`.",
        ],
    );
    let expected = "\
This change also breaks 4 other files that use what has changed: 6 new errors, the nearest first:
error 2339: It has no `sum`.
  src/page.ts:3, 12
  src/shop/list.ts:1
  lib/tax/rate.ts:4
  tests/cart.test.ts:9";
    assert_eq!(said, expected);

    let said = broken(&["src/cart.ts"], &["src/page.ts:3 2339 It has no `sum`."]);
    let expected = "\
This change also breaks 1 other file that uses what has changed: 1 new error:
error 2339: It has no `sum`.
  src/page.ts:3";
    assert_eq!(said, expected);
}

/// In the first file nothing is new after the first message, so another one stands in front of the second.
#[test]
fn a_message_with_a_file_that_has_no_place_yet() {
    let mut lines = vec![
        "src/page.ts:1 1 One.".to_owned(),
        "src/page.ts:2 2 Two.".to_owned(),
        "src/page.ts:3 3 Three.".to_owned(),
        "src/page.ts:4 4 Four.".to_owned(),
        "src/tax/rate.ts:5 5 Five.".to_owned(),
    ];
    let expected = "\
This change also breaks 2 other files that use what has changed: 5 new errors, the nearest first:
error 1: One.
  src/page.ts:1
error 2: Two.
  src/page.ts:2
error 5: Five.
  src/tax/rate.ts:5
2 more errors in these files.";
    assert_eq!(broken(&["src/cart.ts"], &lines), expected);

    // What is wrong in more files comes first, and then there is no room for any other file.
    lines.extend((1..9).map(|number| format!("src/tax/{number}.ts:7 6 Six.")));
    lines.extend((1..9).map(|number| format!("src/page.ts:{number} 6 Six.")));
    let expected = "\
This change also breaks 10 other files that use what has changed: 21 new errors, the nearest first:
error 6: Six.
  src/page.ts:1, 2, 3, 4, 5 and 3 more
  src/tax/1.ts:7
  src/tax/2.ts:7
  src/tax/3.ts:7
  src/tax/4.ts:7
  src/tax/5.ts:7
  src/tax/6.ts:7
  src/tax/7.ts:7
2 more files: src/tax/8.ts, src/tax/rate.ts.";
    assert_eq!(broken(&["src/cart.ts"], &lines), expected);
}

#[test]
fn only_the_first_line_of_a_message() {
    let long = "é".repeat(161);
    let said = broken(
        &["src/cart.ts"],
        &[
            format!("src/a.ts:1 2345 {long}\n  Because of this."),
            format!("src/b.ts:1 2345 {long}\n  Because of that."),
        ],
    );
    let expected = format!(
        "\
This change also breaks 2 other files that use what has changed: 2 new errors, the nearest first:
error 2345: {}…
  src/a.ts:1
  src/b.ts:1",
        "é".repeat(160)
    );
    assert_eq!(said, expected);
}

#[test]
fn where_the_files_lie_that_have_no_room() {
    let lines = |folders: &[(&str, usize)]| {
        let files = folders.iter().flat_map(|(folder, files)| {
            let file = |number| format!("{folder}{number:02}.ts:1 1 One.");
            (0..*files).map(file).collect::<Vec<_>>()
        });
        files.collect::<Vec<_>>()
    };
    let last = |folders: &[(&str, usize)]| {
        let said = broken(&["src/cart.ts"], &lines(folders));
        said.lines().last().unwrap().to_owned()
    };
    let hint = "`code_diagnostics` with one of these folders names them.";
    // The first eight are named with their lines.
    assert_eq!(
        last(&[("src/", 8), ("src/a/", 4)]),
        "4 more files: src/a/00.ts, src/a/01.ts, src/a/02.ts, src/a/03.ts."
    );
    assert_eq!(
        last(&[("src/", 8), ("src/a/b/", 3), ("src/a/c/", 4), ("", 1)]),
        format!("8 more files: src/a/c (4), src/a/b (3), . (1). {hint}")
    );
    // Four folders at most, as deep as that goes.
    assert_eq!(
        last(&[
            ("src/", 8),
            ("src/a/b/", 1),
            ("src/a/c/", 2),
            ("src/a/d/", 3),
            ("lib/a/", 1),
            ("lib/b/", 1)
        ]),
        format!("8 more files: src/a (6), lib/a (1), lib/b (1). {hint}")
    );
    assert_eq!(
        last(&[
            ("src/", 8),
            ("a/", 1),
            ("b/", 5),
            ("c/", 1),
            ("d/", 3),
            ("e/", 1)
        ]),
        format!("11 more files: b (5), d (3), a (1), elsewhere (2). {hint}")
    );
}

#[test]
fn tests_come_last_unless_only_they_have_changed() {
    let files = |changed: &[&str], files: &[&str]| {
        let lines: Vec<_> = files
            .iter()
            .map(|file| format!("{file}:1 1 One."))
            .collect();
        let said = broken(changed, &lines);
        let files = said.lines().skip(2);
        let files = files.map(|line| line.trim().trim_end_matches(":1").to_owned());
        files.collect::<Vec<_>>()
    };
    let tests = [
        "src/__tests__/a.ts",
        "src/a.spec.ts",
        "src/a_test.dart",
        "src/test-utils/a.ts",
        "src/test/a.ts",
        "src/test_a.py",
    ];
    for test in tests {
        let far = "far/away/from/here/b.ts";
        assert_eq!(files(&["src/cart.ts"], &[test, far]), [far, test]);
        assert_eq!(files(&["src/a.test.ts"], &[test, far]), [test, far]);
        // One of the two is no test.
        let both = ["src/a.test.ts", "src/cart.ts"];
        assert_eq!(files(&both, &[test, far]), [far, test]);
    }
    let others = ["src/contest.ts", "src/latest/a.ts", "src/testing.ts"];
    assert_eq!(
        files(&["src/cart.ts"], &others),
        ["src/contest.ts", "src/testing.ts", "src/latest/a.ts"]
    );
    // The nearest of the changed files counts.
    assert_eq!(
        files(&["a/b/c.ts", "x.ts"], &["a/d.ts", "a/b/e/f.ts", "y.ts"]),
        ["y.ts", "a/b/e/f.ts", "a/d.ts"]
    );
}

#[test]
fn what_nobody_had_time_for() {
    let changed = path("src/cart.ts");
    let files = ["a.ts", "b/1.ts", "b/2.ts", "c/1.ts", "c/2.ts"].map(path);
    let files: Vec<_> = files.iter().collect();
    let some = |report| Report {
        changed: vec![&changed],
        is_compared: true,
        files: 12,
        ..report
    };
    assert_eq!(some(Report::default()).text(), None);
    let left = some(Report {
        unseen: files.clone(),
        undecided: files[..1].to_vec(),
        has_more: true,
        ..Report::default()
    });
    let expected = "\
1 more file has errors, and there was no time left to find out whether they are new: a.ts.
There was no time left to look at 5 of the 12 files that use what has changed: b (2), c (2), . (1). \
`code_diagnostics` with one of these folders looks there.
There was no time left to find all files that use what has changed.";
    assert_eq!(left.text().unwrap(), expected);
    let one = Report {
        files: 1,
        unseen: files[..1].to_vec(),
        ..some(Report::default())
    };
    let expected = "There was no time left to look at the 1 file that uses what has changed: a.ts.";
    assert_eq!(one.text().unwrap(), expected);
}

#[test]
fn without_an_earlier_text() {
    let errors = errors(&["src/a.ts:1 1 One.", "src/b.ts:1 1 One."]);
    let changed = path("src/cart.ts");
    let all = Report {
        changed: vec![&changed],
        errors: errors.iter().collect(),
        files: 2,
        ..Report::default()
    };
    let expected = "\
Found 2 errors in 2 other files that use something of these, the nearest first:
error 1: One.
  src/a.ts:1
  src/b.ts:1";
    assert_eq!(all.text().unwrap(), expected);
}
