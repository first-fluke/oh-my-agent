# The overhead probe: what OMA adds to a check

Written on 25 December 2026 for Linux; Windows added on 26 December 2026.

- **The plan** is in [DESIGN.md](DESIGN.md), sections 8.2 and 8.3. What it had left open was decided before the probe ran ("Deviations", 25 December 2026).
- **All numbers** come from [evidence/overhead/overhead-linux.md](evidence/overhead/overhead-linux.md) and [evidence/overhead/overhead-windows.md](evidence/overhead/overhead-windows.md). The JSON files next to them have every single time.
- **Each time** is the median of 10 repetitions. The probe ran once on each computer, at commit `82ed866ca`, and nothing was repeated: on Linux in CI (run 51688112840, 25 December) and on Windows on mini-win, the computer of R2's agents (26 December, before R1).

## In short

- **`oma agent verify` adds a little less than half a second on Linux, and 0.7 to 0.9 s on Windows when inputs are declared.** In the four task repositories (79 to 151 tracked files) it adds 0.42 to 0.48 s on Linux with every check and every kind of declared inputs. On Windows it adds 0.70 to 0.94 s with declared inputs and 0.91 to 1.18 s without.
- **`begin`, `finish` and `resume --dry-run` take 0.43 to 0.47 s each on Linux, and 0.44 to 0.68 s on Windows.** A whole run with one check (`begin`, `verify` and `finish`) therefore takes 1.3 to 1.4 s longer than the check alone on Linux, and 1.7 to 2.4 s longer on Windows (1.7 to 1.9 s with declared inputs, 2.2 to 2.4 s without).
- **What counts is how much OMA has to hash, not how large the repository is.** In Node.js (52,645 tracked files), `verify` adds 0.46 s on Linux and 0.82 s on Windows if a task declares three files. If it declares no inputs, OMA hashes every tracked file, and `verify` adds 2.70 s on Linux and 13.33 s on Windows. A contract should therefore declare its inputs in a large repository.
- **A run with one check stores 3.5 to 4.1 KB on Linux and 3.2 to 4.1 KB on Windows** (without the resume report). Each further receipt adds about 1 KB on Linux and about 0.7 KB on Windows.

## In the four task repositories

Lowest and highest median over the four task repositories (79 to 151 tracked files) and both checks (`nothing` and `suite`), in seconds.

**Windows (mini-win, AMD Ryzen 5 5600G, 12 logical processors)**

| Declared inputs | `verify` adds | `begin` | `finish` | `resume --dry-run` |
|---|---|---|---|---|
| a few files | 0.71 to 0.90 | 0.49 to 0.51 | 0.47 to 0.48 | 0.44 to 0.45 |
| one directory | 0.70 to 0.94 | 0.50 to 0.52 | 0.48 to 0.49 | 0.44 to 0.46 |
| none | 0.91 to 1.18 | 0.61 to 0.68 | 0.59 to 0.63 | 0.55 to 0.57 |

On Linux (CI, Intel Xeon 6975P-C, 4 logical processors), all four commands stay in 0.42 to 0.48 s across all three input scopes.

## Next to a real check

`suite` comes from the contracts of the four control tasks (C1 to C4). It runs one to three of the project's own test files. A row has the lowest and the highest median of the three kinds of declared inputs.

**Linux (CI, Intel Xeon 6975P-C, 4 logical processors)**

| Repository | `suite` alone | `verify` adds | Share of the check's own time |
|---|---|---|---|
| packaging | 4.95 to 4.97 s | 0.42 to 0.47 s | 8 to 10 % |
| node-semver | 0.53 to 0.54 s | 0.43 to 0.48 s | 80 to 90 % |
| humanize | 0.40 s | 0.44 to 0.48 s | 110 to 120 % |
| picomatch | 0.10 to 0.11 s | 0.45 to 0.48 s | 430 to 460 % |

**Windows (mini-win, AMD Ryzen 5 5600G, 12 logical processors)**

| Repository | `suite` alone | `verify` adds | Share of the check's own time |
|---|---|---|---|
| packaging | 6.34 to 6.39 s | 0.87 to 1.18 s | 14 to 18 % |
| node-semver | 0.62 to 0.63 s | 0.87 to 1.14 s | 140 to 180 % |
| humanize | 0.89 to 0.92 s | 0.90 to 1.13 s | 100 to 120 % |
| picomatch | 0.17 s | 0.70 to 0.91 s | 420 to 550 % |

## With more to hash

The check does nothing here (`node -e 0`: 0.02 s on Linux, 0.04 s on Windows). All times are in seconds.

**Linux (CI, Intel Xeon 6975P-C, 4 logical processors)**

| Repository | Declared inputs | Files that OMA hashes | MB | `verify` adds | `begin` | `finish` | `resume --dry-run` |
|---|---|---|---|---|---|---|---|
| CPython, 5,034 tracked files | three files | 3 | 0.0 | 0.455 | 0.452 | 0.449 | 0.443 |
| | `Lib` | 2,325 | 46.4 | 0.574 | 0.492 | 0.498 | 0.491 |
| | none | 5,034 | 111.4 | 0.798 | 0.616 | 0.619 | 0.611 |
| Node.js, 52,645 tracked files | three files | 3 | 0.2 | 0.458 | 0.454 | 0.451 | 0.445 |
| | `src` | 482 | 7.4 | 0.486 | 0.463 | 0.462 | 0.459 |
| | none | 52,645 | 713.5 | 2.699 | 1.562 | 1.574 | 1.568 |

**Windows (mini-win, AMD Ryzen 5 5600G, 12 logical processors)**

| Repository | Declared inputs | Files that OMA hashes | MB | `verify` adds | `begin` | `finish` | `resume --dry-run` |
|---|---|---|---|---|---|---|---|
| CPython, 5,034 tracked files | three files | 3 | 0.0 | 0.814 | 0.499 | 0.473 | 0.439 |
| | `Lib` | 2,325 | 46.4 | 1.406 | 0.787 | 0.756 | 0.732 |
| | none | 5,034 | 111.4 | 2.343 | 1.292 | 1.223 | 1.203 |
| Node.js, 52,645 tracked files | three files | 3 | 0.2 | 0.823 | 0.508 | 0.478 | 0.444 |
| | `src` | 482 | 7.4 | 0.924 | 0.564 | 0.534 | 0.506 |
| | none | 52,645 | 713.5 | 13.332 | 7.133 | 7.120 | 7.059 |

- **Fixed cost per call.** On Linux, about 0.45 s are the same for every call; they do not depend on the repository or on the check. On Windows, the base cost is about 0.8 s for `verify` and 0.44 to 0.51 s for `begin`, `finish` and `resume --dry-run`.
- **Why `verify` adds about 0.3 s more than `begin` on Windows.** This comes from reading the source of OMA 27.6.1, not from the probe, and the probe did not time this query on its own. OMA notes which process it started for a check. On Linux it asks `ps`, which answers in milliseconds. On Windows it starts Windows PowerShell (`powershell.exe`) with a CIM query (`readProcessIdentity` in `cli/io/subagent-process.ts`, called from `verifyAgentRunAsync` in `cli/state/agent-results.ts`; if the process was found, it asks once more after the check has ended).
- **The rest is the time to hash.** `verify` does it twice, before and after the check, and the other three commands do it once. In Node.js without declared inputs, `verify` needs 2.24 s more than with three files on Linux and 12.51 s more on Windows. The other three commands need 1.11 to 1.12 s more on Linux and 6.61 to 6.64 s more on Windows.

## What OMA stores

One run in packaging, with a check that does nothing and with five declared files. All sizes are in bytes.

**Linux (CI)**

| Receipts in the run | 1 | 2 | 5 | 10 | 20 | 50 |
|---|---|---|---|---|---|---|
| Run record | 1,801 | 2,254 | 3,613 | 5,880 | 10,410 | 24,000 |
| Execution ledger | 395 | 615 | 1,275 | 2,386 | 4,596 | 11,226 |
| Other files | 1,082 | 1,397 | 2,342 | 3,932 | 7,092 | 16,572 |

**Windows (mini-win)**

| Receipts in the run | 1 | 2 | 5 | 10 | 20 | 50 |
|---|---|---|---|---|---|---|
| Run record | 1,815 | 2,263 | 3,607 | 5,849 | 10,329 | 23,769 |
| Execution ledger | 386 | 602 | 1,248 | 2,340 | 4,510 | 11,014 |
| Other files | 833 | 899 | 1,095 | 1,431 | 2,091 | 4,065 |

- **Each further receipt adds the same:** 453 bytes to the run record, 221 to the ledger and 316 to other files on Linux; 448 bytes to the run record, 217 to the ledger and 66 to other files on Windows.
- **The claim, the plan pin and the resume report do not grow.** They have 78 bytes, 216 to 218 bytes, and 412 to 413 bytes on Linux (407 to 408 bytes on Windows).
- **The number of hashed files makes no difference.** Without declared inputs, the run record has 1,592 bytes in Node.js and 1,631 in packaging on Linux, and 1,603 in Node.js and 1,645 in packaging on Windows.
- **The other files** are OMA's notes on the session, and one small file for each run of a check. It names the process that OMA started.
- **Why "other files" is smaller on Windows.** From the same OMA 27.6.1 source reading above: a check that does nothing has ended before PowerShell answers, so the small file that names the process is not written. With `suite` of packaging (6 s) it is written, and other files have 1,144 bytes instead of 913; with `suite` of picomatch (0.17 s) it is not (901 bytes).
- **The real runs are larger.** A repetition of R2 stored 6,685 bytes (median, [evidence/tables.md](evidence/tables.md)).

## What the probe does not show

- **The effect of the operating system alone.** The two computers differ in processor, disk and operating system at once: Linux is a CI virtual machine with an Intel Xeon 6975P-C and 4 logical processors; Windows is mini-win with an AMD Ryzen 5 5600G and 12 logical processors, with Windows Defender real-time protection on. The difference between them is therefore not the effect of Windows alone.
- **A cold disk.** The file cache of the system was not emptied, so most files came from memory.
- **More than one check in a run.** The contract of the probe has only one.
- **The Windows process query on its own.** The probe did not time `readProcessIdentity` separately.

On Linux, in 2 of the 300 repetitions, `verify` took less time than the bare check before it. Both times, this bare check was the first run of `suite` in a new copy (packaging and humanize), and it took 0.5 to 0.6 s longer than the later ones. Without these two repetitions, the medians would be at most 0.003 s higher. On Windows this did not happen in any of the 300 repetitions. In the task repositories, the quartiles of what `verify` adds are at most 0.045 s apart on Linux and 0.138 s apart on Windows (picomatch, `suite`, no declared inputs).
