//! Compares the answers of this crate with the index of the Dart analyzer, which `compare/bin/index.dart` writes, or with
//! the findings of `dart analyze`, which `compare/bin/diagnostics.dart` writes.
//!
//! `compare definitions|references|diagnostics <root> <file.jsonl> [most differences to show] [ask only one of so many]`.
//! It ends with 1 when there is a difference.

mod definitions;
mod diagnostics;
mod index;
mod references;

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use oma_code_core::{Context, Engine, Limits, Operation, Root, Tools};
use oma_code_dart::Dart;

/// Deep trees need it.
const STACK: usize = 512 * 1024 * 1024;

fn main() -> ExitCode {
    let compare = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(compare)
        .expect("a thread");
    compare.join().expect("no panic")
}

fn compare() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [what, root, said, rest @ ..] = arguments.as_slice() else {
        eprintln!(
            "compare definitions|references|diagnostics <root> <file.jsonl> [most differences to show] [ask only one of so many]"
        );
        return ExitCode::from(2);
    };
    let number = |at: usize, usual: usize| {
        let given = rest.get(at).and_then(|text| text.parse().ok());
        given.unwrap_or(usual)
    };
    let root = Root::open(Path::new(root)).expect("the root");
    let limits = Limits {
        time: Duration::from_secs(6 * 3600),
        ..Dart.limits(Operation::Diagnostics)
    };
    let question = || {
        let tools = Tools::in_folder(Path::new("/").to_path_buf());
        Context::new(root.clone(), tools, limits)
    };
    let said = Path::new(said);
    let begin = Instant::now();
    let differences = if what == "diagnostics" {
        diagnostics::compare(question, said)
    } else {
        let context = question();
        let index = index::read(&context, said);
        match what.as_str() {
            "definitions" => definitions::compare(&context, &index.files),
            _ => references::compare(&context, &index, number(1, 1).max(1)),
        }
    };
    println!(
        "{:.1} s, {} differences",
        begin.elapsed().as_secs_f64(),
        differences.len()
    );
    for difference in differences.iter().take(number(0, 20)) {
        println!("{difference}");
    }
    ExitCode::from(u8::from(!differences.is_empty()))
}
