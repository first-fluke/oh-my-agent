//! `oma-code <operation> --json` answers one question. `oma-code mcp` serves the same questions over
//! stdio. Both follow; until then this only tells its version and which engines are built in.

use oma_code_core::{Engine, Language};
use oma_code_syntax as _;

/// The engine that answers for a language.
fn engine(language: Language) -> &'static dyn Engine {
    match language {
        Language::TypeScript => &oma_code_typescript::TypeScript,
        Language::Python => &oma_code_python::Python,
        Language::Dart => &oma_code_dart::Dart,
    }
}

fn main() {
    println!("oma-code {}", env!("CARGO_PKG_VERSION"));
    for language in Language::ALL {
        println!("{}", engine(language).language());
    }
}
