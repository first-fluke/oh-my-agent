//! What the linker has to know.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // `ty` can watch folders. Nobody here does, but the frameworks of macOS for it would be loaded at every start.
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "macos") {
        println!("cargo::rustc-link-arg-bins=-Wl,-dead_strip_dylibs");
    }
}
