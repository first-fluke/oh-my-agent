//! What the linker has to know.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "macos") {
        // `ty` and `tsrs` can watch folders. Nobody here does, but the frameworks of macOS for it would be loaded at
        // every start. A library of which the program needs nothing is not loaded, see also src/unwatched.rs.
        println!("cargo::rustc-link-arg-bins=-Wl,-dead_strip_dylibs");
        // The system sets an address in the constants when somebody reads there, and not all of them at every start. The
        // tables of a compiler are full of them.
        println!("cargo::rustc-link-arg-bins=-Wl,-fixup_chains");
    }
}
