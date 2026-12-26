# TypeScript memory experiments

These are independent experiments against the published tsrs 7.1.0 crates pinned by #1585. The Windows comparison uses 54376f221. No patch is applied to the project on this branch.

To reproduce, copy the relevant unpacked crate directories to an empty scratch directory, keeping their version suffix. From there run `git apply --check /path/to/01-source-slots.patch` and then apply it. Point `[patch.crates-io]` in the scratch Cargo workspace at each changed directory. Let Cargo update the scratch lockfile and confirm it selected those paths. Use a fresh copy for each individual comparison. Patches 01, 02 and 03 also apply together in that order.

| Patch | Changed source lines in 7.1.0 | Change | Risk to check |
|---|---|---|---|
| 01 | `tsrs_ast/src/identifier.rs` lines 37–42, 53, 63, 71, 80, +24 / -10 | Allocate a segment of 1,024 slots when first needed. Keep indices and addresses stable. | Additional lookup on identifier access. Untouched static pages may already cost little on other systems. |
| 02 | `tsrs_module/src/cache.rs` line 166 and `tsrs_module/src/packagejson/cache.rs` line 254, +2 / -2 | Allocate the 16 KiB and 4 KiB regions from ordinary 1 MiB slabs. | Long-lived metadata can keep a slab shared with shorter-lived objects alive. |
| 03 | `tsrs_core/src/arena.rs` lines 33, 46, 49, 258, 263, 271, 586 and `tsrs_project/src/parsecache.rs` lines 247, 250, +9 / -9 | Use 256 KiB regular slabs, smaller initial chunks and bounded growth. A single larger allocation still gets the room it needs. | More allocations and region lookups. Smaller chunks may lose the benefit of huge pages or use compressed address space less efficiently. |
| 04 | `tsrs_parser/src/parser_1.rs` line 322 and `tsrs_parser/src/lib.rs` line 13 and `tsrs_project/src/parsecache.rs` lines 211, 215, 220, +8 / -5 | Borrow text from a file handle pinned until exit. | This deliberately leaks one handle per parsed file version. Test only in a process serving one question. Never use this trial in a persistent language server. |

Each patch contains line numbers for the pinned sources. All experiments keep the answer protocol and the representation of returned syntax trees unchanged.

## Results on Windows

On a six-core Windows host with twelve logical processors, #1581 at eb1567bfd, #1585 at 54376f221 and all five experiments returned byte-identical replies to 208 questions, including all open places and reasons. The grading was unchanged with 206 right and two open. The builds used the same Rust release profile with 16 code generation units and LTO disabled. One run per build and question, rotating the order and reversing it on alternate cycles, makes small timing differences uncertain.

The first table compares each build to unmodified #1585. Each cell gives the median of individual ratios followed by the ratio of sums. Smaller is better. Time ends when the reply arrives. Cycles count the entire process tree. Windows Job Objects record the peak committed memory of the whole tree. Each single-process run uses the peak working set reported by Windows. For multiple processes the working set is the greater of the largest individual peak and the largest sampled sum of simultaneous working sets. That sum can count shared pages more than once and miss short peaks between samples. Shared image pages can make the working set larger than private commitment.

| Patch vs #1585 | Time | Committed | Working set | Cycles |
| --- | ---: | ---: | ---: | ---: |
| 01 | 1.006/1.094 | 0.809/0.911 | 1.000/1.001 | 1.004/1.012 |
| 02 | 1.001/1.041 | 0.582/0.568 | 0.998/0.998 | 0.998/1.002 |
| 03 | 1.007/1.008 | 0.889/0.909 | 1.002/0.996 | 1.010/1.013 |
| 04 | 1.004/1.008 | 0.998/0.995 | 0.994/0.948 | 1.001/1.001 |
| 01 + 02 + 03 | 1.010/1.172 | 0.251/0.366 | 1.005/0.995 | 1.010/1.028 |

The first three changes together reduced the sum of committed peaks by 63.4% and the sum of working sets by 0.5%. The module and package caches account for the largest change in commitment. Sharing parser input had the greatest effect on working set, at the cost of retaining handles.

Several isolated delays dominate the time sums. As a sensitivity check, I repeated every comparison twice on the 15 questions with a spread of more than 250 ms between #1585 and the five trial builds, including the slowest and fastest among all six. Replacing only those 15 times for each build with the median of three runs gives time ratios of 1.006/1.012 for 01, 1.001/1.002 for 02, 1.006/1.016 for 03, 1.001/1.000 for 04 and 1.009/1.018 for 01 + 02 + 03 across all 208. No reply changed on replay. Both tables keep the original run.

Each entry below counts questions that cost more than #1585, with counts by kind in parentheses. The order is definition, diagnostics, live, references, unused. Even the smallest measured increase counts.

| Patch | Time | Committed | Working set | Cycles |
| --- | ---: | ---: | ---: | ---: |
| 01 | 123 (6/13/17/76/11) | 24 (4/5/3/9/3) | 101 (9/12/13/59/8) | 122 (10/13/15/76/8) |
| 02 | 109 (11/9/12/70/7) | 0 (0/0/0/0/0) | 80 (7/11/12/39/11) | 89 (10/7/10/55/7) |
| 03 | 127 (6/15/17/79/10) | 32 (3/6/2/20/1) | 121 (14/4/22/66/15) | 139 (11/17/18/82/11) |
| 04 | 114 (8/14/16/65/11) | 83 (7/11/11/43/11) | 66 (10/0/15/33/8) | 105 (9/11/14/65/6) |
| 01 + 02 + 03 | 124 (6/18/14/77/9) | 0 (0/0/0/0/0) | 135 (16/5/26/71/17) | 139 (10/21/15/84/9) |

### Peak memory in MiB

The 21-question subset combines ten typical questions and eleven large ones. Each cell gives the median peak and the sum of question peaks in MiB. The sum is for comparing runs. Only one question ran at a time.

| Build | Questions | Committed | Working set |
| --- | ---: | ---: | ---: |
| #1581 | 21 | 367.9 / 9,321.0 | 135.0 / 5,133.0 |
| #1585 | 21 | 251.3 / 8,192.8 | 98.1 / 4,243.5 |
| 01 + 02 + 03 | 21 | 93.9 / 4,153.1 | 98.6 / 4,234.5 |
| #1581 | 208 | 131.2 / 47,173.9 | 51.9 / 21,068.5 |
| #1585 | 208 | 88.8 / 38,777.2 | 32.4 / 15,804.8 |
| 01 + 02 + 03 | 208 | 24.1 / 14,211.2 | 32.6 / 15,733.6 |

The following comparisons use the median of ratios and the ratio of sums again.

| Comparison | Questions | Time | Committed | Working set | Cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| #1585 vs #1581 | 21 | 0.796/0.740 | 0.851/0.879 | 0.783/0.827 | 0.787/0.740 |
| 01 + 02 + 03 vs #1585 | 21 | 1.007/1.261 | 0.374/0.507 | 1.003/0.998 | 1.021/1.044 |
| 01 + 02 + 03 vs #1581 | 21 | 0.817/0.933 | 0.257/0.446 | 0.792/0.825 | 0.800/0.773 |
| #1585 vs #1581 | 208 | 0.737/0.703 | 0.719/0.822 | 0.620/0.750 | 0.752/0.729 |
| 01 + 02 + 03 vs #1585 | 208 | 1.010/1.172 | 0.251/0.366 | 1.005/0.995 | 1.010/1.028 |
| 01 + 02 + 03 vs #1581 | 208 | 0.769/0.824 | 0.174/0.301 | 0.623/0.747 | 0.764/0.749 |
