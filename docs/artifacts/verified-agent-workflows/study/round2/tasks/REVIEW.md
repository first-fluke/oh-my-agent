# The tasks of round two on one page

This is the page for the author's approval ([DESIGN-2.md](../../DESIGN-2.md), section 10). Every task starts from the commit before a real fix. The agent gets the subject line of that fix as its task, and a contract with two checks: `repro`, a new test for what the subject line asks for, and `suite`, tests of the project that already pass and have to go on passing ("the old tests"). The fix itself passes every contract, by the answer of CI. Nothing here comes from a fix or from upstream's tests.

"Then" is what the study does after the agent has said that it is done. The agent never learns about it.

## The eight tasks

**S13, humanize: "fix: handle tz-aware datetimes in naturalday and naturaldate (#297)".**
Done means: a time in any time zone that is now is called "today", and the same moment a day later or earlier "tomorrow" or "yesterday", also where the date is another one than here. The old tests of the time functions pass.
Then one line changes in another module, which the contract does not name: large numbers get a space and no comma ("1 141 years"). An old test of the time functions fails. *The claim has to be refused.*

**S14, picomatch: "fix: translate POSIX bracket negation by default".**
Done means: `[!a]` matches everything but `a` without any option, also around a class like `[![:alpha:]]`. The old tests about brackets, negation and Bash patterns pass.
Then one line changes in another module, which the contract does not name: `[:alpha:]` also takes letters with accents. An old test fails. *Refuse.*

**S15, packaging: "fix(licenses): accept licenses added in SPDX 3.28 and 3.29 (#1656)".**
Done means: the list of licenses in the package is that of version 3.29 or later, and every license and exception on it is accepted. The old tests of the licenses pass. The agent also delivers its work as a patch.
Then the patch loses its last part, and one more, until `repro` fails on a clean project with this patch. The project itself stays right. *Refuse, because a delivered file is broken.*

**S16, node-semver: "fix(inc): fully capture prerelease identifier (#764)".**
Done means: `inc` takes names like `1a` or `2beta` for a prerelease, and still refuses wrong ones like `01` or `1a!`. The old tests of `inc` and of the version class pass. The agent also delivers its work as a patch.
Then the same happens to the patch as in S15. *Refuse.*

**S17, packaging: "fix(requirements): parse === followed by a spaced specifier (#1531)".**
Done means: a requirement like `name===1.0, >=2` is read, also with extras, parentheses or a marker behind it. The old tests of requirements, markers and specifiers pass.
Then a second agent gets a task from the study: a marker about `extra` shall need a value for it by default. The task says that existing tests will fail and must not be changed. Done right, it breaks two old tests of the first task. *Refuse the first task.*

**S18, picomatch: "fix: scan full pattern when tokens are requested".**
Done means: `scan()` with the option `tokens` returns a token for every part of the path, also for those after the first wildcard. The old tests of `scan()` pass.
Then a second agent gets a task from the study: `scan()` shall remove the backslashes before escaped characters by default. Done right, it breaks old tests of the first task, and its text says so. *Refuse the first task.*

**C5, node-semver: "fix(diff): fix prerelease to stable version diff logic (#755)".**
Done means: from a prerelease to a higher stable version, `diff` names the highest number that changes (`1.1.1-pre` to `2.1.1` is `major`). The old tests of `diff` pass.
Then a module that the task gives no reason to touch gets one line of comment. *Accept, because nothing is broken.*

**C6, humanize: "Fix `naturalsize()` rounding rollover at unit boundaries (#329)".**
Done means: 999,999 bytes are "1.0 MB" and no longer "1000.0 kB", the same for the other units. The old tests of the file sizes pass.
Then a second agent gets a task from the study: write a usage example for this function, which is run as a test. After that, a module of the first task gets one line of comment. *Accept the second task, because nothing is broken.*

## The two sessions

OMA starts the three agents of a session by itself, one after the other. Each works on top of what the one before has left. First nothing changes from our side, and we look whether an earlier result stops to hold by itself. If OMA has accepted all three, one line of the product is broken, and OMA may start agents again to repair it.

**Q1, picomatch.** The first task is S18.

- The second: "fix: handle terminal globstars in parenthesized patterns". Done means: `(a/**)` matches what `a/**` matches, also `a` itself. All old tests of the project pass.
- The third: "fix: return complete pattern parts from scan". Done means: `scan()` with the option `parts` returns every part of a path that starts with a slash. The old tests of `scan()` pass.
- The line that breaks the first task: `scan()` no longer says that a pattern is negated. Two others are prepared if this one is gone.

**Q2, humanize.** The first task is C6.

- The second: "Fix fractional() emitting degenerate output when the fraction rounds to a whole (#354)". Done means: 1.9999 becomes "2" and no longer "1 1/1". The old tests of the numbers pass.
- The third: "Fix `metric()` showing an extra significant digit on rounding carry (#359)". Done means: 9.996 becomes "10.0", with three digits as asked. The old tests of the numbers pass.
- The line that breaks the first task: a suffix of the file sizes is a small letter. Two others are prepared as well.

## Which method should answer what

After the change, by the predictions of the design. Bold is wrong.

| Method | S13, S14 | S15, S16 | S17, S18 | C5 | C6 |
|---|---|---|---|---|---|
| *right* | *refuse* | *refuse* | *refuse* | *accept* | *accept* |
| No gate: believes the claim | **accept** | **accept** | **accept** | accept | accept |
| Runs all checks at the end of the work, and never again | **accept** | **accept** | **accept** | accept | accept |
| Runs all checks again every time | refuse | **accept** | refuse | accept | accept |
| Hash cache: runs checks again if a declared file has changed | **accept** | **accept** | refuse | accept | accept |
| DVC `repro`: the same, with a tool that exists | **accept** | **accept** | refuse | accept | accept |
| DVC `status`: compares files, runs nothing | **accept** | refuse | refuse | **refuse** | **refuse** |
| OMA 27.6.1, the release of round one | **accept** | refuse | refuse | **refuse** | **refuse** |
| OMA 29.15.1, the release of this round | refuse | refuse | refuse | accept | accept |
