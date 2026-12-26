//! What the linker has to know.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "macos") {
        // `ty` can watch folders. Nobody here does, but the frameworks of macOS for it would be loaded at every start.
        println!("cargo::rustc-link-arg-bins=-Wl,-dead_strip_dylibs");
        // The program has a megabyte of tables with addresses in them, and every start puts it at another place. In
        // this form the system corrects a page of them when somebody looks at it, and not all pages at every start.
        // It needs macOS 11, which is what Rust asks for on arm64 anyway.
        println!("cargo::rustc-link-arg-bins=-Wl,-fixup_chains");
    }
}
