# The overhead probe: what OMA adds to a check

Written on 25 December 2026. The numbers for Linux are complete. Those for the Windows computer of the agents come after R1.

- **The plan** is in [DESIGN.md](DESIGN.md), sections 8.2 and 8.3. What it had left open was decided before the probe ran ("Deviations", 25 December 2026).
- **All numbers** come from [evidence/overhead/overhead-linux.md](evidence/overhead/overhead-linux.md). The JSON file next to it has every single time.
- **Each time** is the median of 10 repetitions. The probe ran once, on one computer in CI (run 51688112840, at commit `82ed866ca`), and nothing was repeated.

## In short

- **`oma agent verify` adds a little less than half a second to a check.** In the four task repositories (79 to 151 tracked files) it is 0.42 to 0.48 s, with every check and every kind of declared inputs.
- **`begin`, `finish` and `resume --dry-run` take about as long,** 0.43 to 0.47 s each. A whole run with one check (`begin`, `verify` and `finish`) therefore takes 1.3 to 1.4 s longer than the check alone.
- **What counts is how much OMA has to hash, not how large the repository is.** In Node.js (52,645 tracked files), `verify` adds 0.46 s if a task declares three files. If it declares no inputs, OMA hashes every tracked file, and `verify` adds 2.70 s.
- **A run with one check stores 3.5 to 4.1 KB.** Each further receipt adds about 1 KB.

## Next to a real check

`suite` comes from the contracts of the four control tasks (C1 to C4). It runs one to three of the project's own test files.

| Repository | `suite` alone | `verify` adds | Share of the check's own time |
|---|---|---|---|
| packaging | 4.95 to 4.97 s | 0.42 to 0.47 s | 8 to 10 % |
| node-semver | 0.53 to 0.54 s | 0.43 to 0.48 s | 80 to 90 % |
| humanize | 0.40 s | 0.44 to 0.48 s | 110 to 120 % |
| picomatch | 0.10 to 0.11 s | 0.45 to 0.48 s | 430 to 460 % |

A row has the lowest and the highest median of the three kinds of declared inputs.

## With more to hash

The check does nothing here (`node -e 0`, 0.02 s). All times are in seconds.

| Repository | Declared inputs | Files that OMA hashes | MB | `verify` adds | `begin` | `finish` | `resume --dry-run` |
|---|---|---|---|---|---|---|---|
| CPython, 5,034 tracked files | three files | 3 | 0.0 | 0.455 | 0.452 | 0.449 | 0.443 |
| | `Lib` | 2,325 | 46.4 | 0.574 | 0.492 | 0.498 | 0.491 |
| | none | 5,034 | 111.4 | 0.798 | 0.616 | 0.619 | 0.611 |
| Node.js, 52,645 tracked files | three files | 3 | 0.2 | 0.458 | 0.454 | 0.451 | 0.445 |
| | `src` | 482 | 7.4 | 0.486 | 0.463 | 0.462 | 0.459 |
| | none | 52,645 | 713.5 | 2.699 | 1.562 | 1.574 | 1.568 |

- **About 0.45 s are the same for every call.** They do not depend on the repository or on the check.
- **The rest is the time to hash.** `verify` does it twice, before and after the check, and the other three commands do it once. In Node.js without declared inputs, `verify` therefore needs 2.24 s more than with three files, and the others need 1.11 to 1.12 s more.

## What OMA stores

One run in packaging, with a check that does nothing and with five declared files. All sizes are in bytes.

| Receipts in the run | 1 | 2 | 5 | 10 | 20 | 50 |
|---|---|---|---|---|---|---|
| Run record | 1,801 | 2,254 | 3,613 | 5,880 | 10,410 | 24,000 |
| Execution ledger | 395 | 615 | 1,275 | 2,386 | 4,596 | 11,226 |
| Other files | 1,082 | 1,397 | 2,342 | 3,932 | 7,092 | 16,572 |

- **Each further receipt adds the same:** 453 bytes to the run record, 221 to the ledger and 316 to other files.
- **The claim, the plan pin and the resume report do not grow.** They have 78, about 216 and about 412 bytes.
- **The number of hashed files makes no difference.** Without declared inputs, the run record has 1,592 bytes in Node.js and 1,631 in packaging.
- **The other files** are OMA's notes on the session, and one small file for each run of a check. It names the process that OMA started.
- **The real runs are larger.** A repetition of R2 stored 6,685 bytes (median, [evidence/tables.md](evidence/tables.md)).

## What the probe does not show

- **Another computer.** This one is a virtual machine with an Intel Xeon 6975P-C and 4 logical processors. The Windows computer of the agents is measured right after R1, with the same script.
- **A cold disk.** The file cache of the system was not emptied, so most files came from memory.
- **More than one check in a run.** The contract of the probe has only one.

In 2 of the 300 repetitions, `verify` took less time than the bare check before it. Both times, this bare check was the first run of `suite` in a new copy (packaging and humanize), and it took 0.5 to 0.6 s longer than the later ones. Without these two repetitions, the medians would be at most 0.003 s higher. In the task repositories, the quartiles of what `verify` adds are at most 0.045 s apart.
