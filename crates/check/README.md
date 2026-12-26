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
