//! What several tests of this crate need.

use oma_code_core::testing::Project;
use oma_code_core::{Context, Found, Limits, Open, Place, ProjectPath, Tools};

pub fn path(text: &str) -> ProjectPath {
    ProjectPath::new(text).unwrap()
}

/// A question that finds no `ty`, for what the text alone has to tell.
pub fn without_ty(project: &Project) -> Context {
    let nowhere = Tools::in_folder("nowhere");
    Context::new(project.root().clone(), nowhere, Limits::default())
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
