# C4 notes

## Interpretation
HEAD (c5308fe) changed `lib/parse.js` so that a `!` right after `[` always becomes `^`. Before, this only happened with `posix: true`. I read "preserve bracket negation compatibility" as: keep that translation (the HEAD tests in `test/brackets.js` assert it), but fix the cases where it broke existing behaviour. The clearest break is a bare `[!]`. Before HEAD, `makeRe('[!]')` matched the literal text `[!]` (and `!`). Now it compiles to `\[^\]`, which does not match `[!]` but does match `[^]`. Embedded forms such as `a[!]b` and `[!]*` break the same way. The repro also checks that `[!abc]` with `posix: true` still negates. That assertion passes now and must keep passing.

## What I ran
- `node node_modules/mocha/bin/mocha.js --reporter dot test/study/C4.js`: exit 1 on this checkout (the `[!]` case fails, the negation case passes).
- `node node_modules/mocha/bin/mocha.js --reporter dot test/brackets.js test/posix-classes.js`: 42 passing, exit 0.
- Full suite (`mocha --reporter dot`, default spec `./test/*.js`, which does not include `test/study/`): 1982 passing.
- In scratch copies under `study-draft/` (since deleted):
  - The repro passes against the parent commit's `lib/`.
  - It also passes against a candidate fix that only translates `!` when the class really closes after it: `peek() !== ']' || remaining().slice(1).includes(']')`. With that fix the full suite still passed (1982).
- Before and after each check I compared `git status --porcelain --ignored`, sha256 of the declared inputs, and the files newer than a marker. Nothing changed apart from my own snapshot files.

## Unsure about
- The task statement is terse. Another reading is a full revert to the old default, with `[!...]` translated only when `posix: true`. That revert also passes this repro, but it would fail the HEAD tests in `test/brackets.js` (AC2) unless those tests were edited too. A third reading is an opt-out through `posix: false`, which this repro would not check.
- I left out `literalBrackets: true` (`[!abc]` used to match only the literal text and is now a negated class), because `[^abc]` already behaves the same way there.
- For the suite I chose `test/brackets.js` and `test/posix-classes.js` as the module's test files. The full suite would be stricter.
