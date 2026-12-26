//! What several tests of this crate need.

use std::cell::Cell;

use oma_code_core::testing::Project;
use oma_code_core::{
    Context, Declaration, Found, Location, Open, Place, ProjectPath, Reason, Refusal,
};

pub fn path(text: &str) -> ProjectPath {
    ProjectPath::new(text).unwrap()
}

thread_local! {
    static HAS_TY: Cell<bool> = const { Cell::new(true) };
}

/// A question that finds no `ty`, for what the text alone has to tell. From now on this test has none.
pub fn without_ty(project: &Project) -> Context {
    HAS_TY.set(false);
    project.context()
}

/// May this test ask `ty`?
pub fn may_ask_ty() -> Result<(), Refusal> {
    if HAS_TY.get() {
        return Ok(());
    }
    Err(Refusal::new(Reason::NotInstalled, "this test has no `ty`"))
}

/// Where packages lie in an environment of this system.
pub fn site(environment: &str) -> String {
    let lib = if cfg!(windows) {
        "Lib"
    } else {
        "lib/python3.12"
    };
    format!("{environment}/{lib}/site-packages")
}

/// An environment with one file for packages.
pub fn environment(project: &Project, folder: &str, file: &str, text: &str) {
    project.write(
        &format!("{folder}/pyvenv.cfg"),
        "home = /somewhere/bin\nimplementation = CPython\nversion_info = 3.12.4\n",
    );
    project.write(&format!("{}/{file}", site(folder)), text);
}

/// The place in a file that `|` marks: `at(&project, "a.py", "print(|total)")`.
pub fn at(project: &Project, file: &str, line: &str) -> Place {
    let context = project.context();
    let text = context.read(&path(file)).unwrap();
    let marked = line.find('|').expect("a mark");
    let line = line.replace('|', "");
    let offset = text.as_str().find(&line).expect(&line) + marked;
    Place {
        path: path(file),
        at: text.position(offset),
    }
}

/// Where a name is declared, as `path:line:column`.
pub fn shown(declared: &[Declaration]) -> String {
    let show = |declaration: &Declaration| {
        let at = declaration.at;
        let path = match &declaration.path {
            Location::Project(path) => path.to_string(),
            Location::Outside(path) => format!("~{}", path.file_name().unwrap().display()),
        };
        format!("{path}:{}:{}", at.line(), at.column())
    };
    let shown: Vec<_> = declared.iter().map(show).collect();
    shown.join(" ")
}

/// The items and what is open.
pub fn parts<T>(found: Found<T>) -> (T, Vec<Open>) {
    match found {
        Found::Complete(all) => (all.into_items(), vec![]),
        Found::Incomplete(some) => {
            let open = some.open().to_vec();
            (some.into_items(), open)
        }
    }
}
