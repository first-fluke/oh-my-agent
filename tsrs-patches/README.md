# TypeScript memory experiments

These are independent experiments against the published tsrs 7.1.0 crates pinned by #1585. The Windows comparison uses 54376f221. No patch is applied to the project on this branch.

To reproduce, copy the relevant unpacked crate directories to an empty scratch directory, keeping their version suffix. From there run `git apply --check /path/to/01-source-slots.patch` and then apply it. Point `[patch.crates-io]` in the scratch Cargo workspace at each changed directory. Let Cargo update the scratch lockfile and confirm it selected those paths. Use a fresh copy for each individual comparison. Patches 01, 02 and 03 also apply together in that order.

| Patch | Changed source lines in 7.1.0 | Change | Risk to check |
|---|---|---|---|
| 01 | tsrs_ast/src/identifier.rs, source text table and its four readers, +24 / -10 | Allocate a segment of 1,024 slots when first needed. Keep indices and addresses stable. | Additional lookup on identifier access. Untouched static pages may already cost little on other systems. |
| 02 | tsrs_module/src/cache.rs and src/packagejson/cache.rs, two constructors, +2 / -2 | Allocate the 16 KiB and 4 KiB regions from ordinary 1 MiB slabs. | Long-lived metadata can keep a slab shared with shorter-lived objects alive. |
| 03 | tsrs_core/src/arena.rs and tsrs_project/src/parsecache.rs, growth and first allocations, +9 / -9 | Use 256 KiB regular slabs, smaller initial chunks and bounded growth. A single larger allocation still gets the room it needs. | More allocations and region lookups. Smaller chunks may lose the benefit of huge pages or use compressed address space less efficiently. |
| 04 | tsrs_parser/src/lib.rs and src/parser_1.rs, tsrs_project/src/parsecache.rs, +8 / -5 | Borrow text from a file handle pinned until exit. | This deliberately leaks one handle per parsed file version. Test only in a process serving one question. Never use this trial in a persistent language server. |

Each patch contains line numbers for the pinned sources. All experiments keep the answer protocol and the representation of returned syntax trees unchanged.
