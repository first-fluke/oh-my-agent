# Known questions for `oma-code`

1,739 questions about six public repositories, with 1,885 answers, because a question with changes on disk is asked again after every change. The answers were
proven before any engine was built: two type checkers agree, or somebody read the code and wrote down the reason.

```sh
python crates/check/check.py prepare litestar           # fetch the repository at its commit and install its packages
python crates/check/check.py run --binary crates/target/release/oma-code --repo litestar
```

`prepare` needs git and what the repository is installed with: `bun` (typeorm, excalidraw, base), `uv` (litestar, opentelemetry-python, base), `flutter` 3.50.3
(localsend, base). Everything else needs Python 3.9 or newer and nothing more. Without a name all six are taken; `check.py --help` has the other options, among
them `--lang`, `--kind`, `--only` and `--part` for a few questions at a time. The repositories lie in `crates/check/trees`, which Git ignores.

| Repository | Languages | Answers | Licence |
|---|---|---|---|
| base (first-fluke/fullstack-starter) | TypeScript, Python, Dart | 332 | LicenseRef-MITNC-1.0 |
| typeorm | TypeScript | 222 | MIT |
| excalidraw | TypeScript | 294 | MIT |
| litestar | Python | 224 | MIT |
| opentelemetry-python | Python | 302 | Apache-2.0 |
| localsend | Dart | 511 | Apache-2.0 |

## What an answer gets

| Grade | |
|---|---|
| right | nothing false, nothing missing |
| wrong | something is false: a line that is no use, a name that the file does not have, an error that is none, "clean" for a broken file |
| silent | something is missing, and the answer claims to be complete |
| open | something is missing, and the answer says that it is not complete |
| refused | no answer, with a reason, or none within `--limit` seconds |
| form | there is no reply that can be read: a crash, other JSON, a path that is not relative with `/`, a line or column below 1, a column that is not at the name, a `text` that is not the line |

References and definitions are compared by line. Lines that a reader may count or not, such as imports, comments, the same member in a base class or generated
code that the project leaves out, are listed with every question as neutral. They are neither required nor wrong.

With `--many` all definitions are asked a second time, up to a hundred places in one question. Each place has to get the answer that it got alone.

## What is not right yet

`expected.json` names it, so that a pull request fails only when something gets worse:

```json
{ "dart-*": "any", "py-live-*": "any", "py-ref-0bea5cdf": "open" }
```

- A group, a beginning of ids with a star, stands for what is not built yet. Every answer is accepted there.
- A single question can be `open` or `refused`. A wrong answer, or one that leaves something out in silence, cannot be listed: once a language has taken its group
  out, each of them fails the run.
- The file only gets shorter. A line for a question that was right or better before fails the pull request, unless the question itself is new.
- It is never out of date. A listed question that is answered right fails the run, and so does a group in which everything was asked, something is right and
  nothing is wrong.

To bring it up to date, download the results of a run and let the script write the file:

```sh
gh run download <run> --pattern 'known-results-ubuntu-latest-*' --dir results
python crates/check/check.py judge results/*/*.jsonl --write
```

## Files

| | |
|---|---|
| `check.py` | the commands |
| `wire.py` | how `oma-code ask` is asked and answers. The only file to change when that changes |
| `grade.py` | compares an answer with the truth |
| `expected.py` | the rules of `expected.json` |
| `trees.py` | fetches and installs the repositories, changes files for a question and puts them back, also after a run that was killed |
| `tools.py`, `tools.json` | the pinned `tsrs` for some tests in Rust, in the folder that `OMA_CODE_TOOLS` names |
| `selftest.py` | gives the grader answers whose grade is known and does every change on disk. Run it on a new system before you believe a result |
| `questions.json.gz` | the questions |
| `repositories.json`, `patches/` | addresses, commits, installation; small patches that make a repository installable, and lock files for the two that use another package manager |

## The questions

They hold paths, line numbers, names and the lines that a question changes, and no source file of the repositories. They are data and not code to change by hand:
when one of them is wrong, tell whoever keeps the measure, with the line that proves it.

This is version 5. It differs from version 4 in ten lines of five questions that check out another commit: `ts-live-2ae29a8f`, `ts-live-d9910944`,
`py-live-3702ca61`, `dart-live-ccba388a` and `dart-live-f446eae0`. These lines hold the name only in a text, or as a key in the factory of a mock such as
`setTokens: vi.fn()` in `vi.mock("@/lib/auth/token", …)`. They were neutral in the first step already and had been forgotten for the other commit, where they
stand unchanged. A program then compared the steps of all questions with changes: these ten were the only ones.

Version 4 differed from version 3, with which the prototype was measured, in two lines of one question: `ts-ref-1304602e`
(`ColumnNumericOptions/precision` in typeorm) now lists `column-unsigned-numeric.output.ts:4` and `column-unsigned-numeric-string-computed-keys.output.ts:6` in
`packages/codemod/test/transforms/v1/fixtures/column-unsigned-numeric/` as neutral. These files import `typeorm` by the name of the package, which leads nowhere
without a build, and all other questions had such lines as neutral already. A program then applied the rule to all 159 questions about typeorm: these two lines
were the only ones that had been forgotten.

## What breaks in other files

This is another measure with a script of its own. One file has changed: what is wrong in other files now that was not wrong before? An agent wants to know that
after it has changed a declaration.

`elsewhere.json` names 81 changes in commits of ten public projects. Of each commit only the file with the declaration is put on top of the commit before, so that
everybody who uses it is broken, as after the first edit of a larger change. The truth is what the compiler reports in other files then and did not report before:
the `tsc` that the project has, the `ty` that `oma-code` has inside, and `dart analyze`. In 18 of them only a body changes, or something is added. Nobody can see
that from outside, and the right answer is nothing.

| | Projects | A parameter, a type or a field | Renamed or moved | Nobody can see it |
|---|---|---|---|---|
| TypeScript | excalidraw, playwright, vitest | 17 | 7 | 8 |
| Python | litestar, mypy, pip, sphinx | 15 | 6 | 5 |
| Dart | dartdoc, localsend, pub | 14 | 4 | 5 |

```sh
python crates/check/elsewhere.py prepare                                # once for each computer: about 2 GB and half an hour
python crates/check/elsewhere.py run --binary crates/target/release/oma-code --lang py
```

`prepare` fetches the projects, installs what they need, and asks their compilers. It needs git, `bun`, `uv` and Flutter 3.50.3, which has to be on the PATH, or
`OMA_CODE_DART` has the path of its `dart`.

`run` takes about a minute for each language. It asks as a hook does: one question about the changed file with its old text, right after the change, in a project
that somebody has asked about before. It counts which places are found, missed and wrong, and says how long the answer took and how much memory `oma-code` had,
together with all that it starts. The grades are those of the known questions. A place is a file, a line and a column. Another code there is only noted, because
two versions of a compiler can give the same mistake different ones. Two things are not judged: what an answer says about a file that no compiler has looked at,
and an error that was there before and only says something else now.

- `--also '{"…": true}'` puts more fields into the question, for an option that is still being built.
- `--direct` asks about the broken files themselves, before and after the change. That is what `oma-code` can find when it knows where to look.
- `--trees DIR` says where the projects lie, `--only` takes projects or beginnings of commits, and `--out` names the file for every single answer.

For one more change, write it into `elsewhere.json` with `"truth": [0, 0]`. `prepare` says how many errors in how many files belong there. When it finds other
numbers for a change than the ones written there, the compiler sees something else on this computer. The ones there are from Windows. `ty` comes to the same ones
when it is told to check for macOS or Linux; `tsc` and `dart analyze` have not been tried there.

| | |
|---|---|
| `elsewhere.py` | the commands and the grades |
| `elsewhere.json` | the projects with their addresses, licences and commits, and the changes |
| `elsewhere_compilers.py` | asks `tsc`, `ty` and `dart analyze` |
| `elsewhere_measure.py` | runs a program and says how long it took and how much memory it had |
| `elsewhere_test.py` | is the measure right? `elsewhere.py selftest` needs neither `oma-code` nor a network, and `code-tool.yml` runs it on each system |
