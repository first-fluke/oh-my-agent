# C4 notes

## Interpretation
HEAD (c5308fe) made `[!` always translate to `[^` in `lib/parse.js` (previously gated on
`opts.posix`). Comparing HEAD against the parent's `lib/parse.js` (scratch copy, since deleted)
showed a regression for globs where `[!` is not followed by a closed class body:
`[!]`, `[!]*`, `foo[!]`, `a/[!]/b`, `[!\]` now compile to e.g. `^(?:\[^\]\/?)$` – a stray
`^` anchor mid-regex, so they match nothing (old default: `[!]` matched `!` and `[!]`).
I read "preserve bracket negation compatibility" as: keep `[!abc]` ≡ `[^abc]` (the HEAD fix)
but restore the old meaning of those degenerate forms.

## What I ran
- `node node_modules/mocha/bin/mocha.js --reporter dot test/study/C4.js` on HEAD: exit 4
  (4 of 5 tests fail; the `[!abc]` negation test passes).
- Same repro against the parent commit's parse.js: the 4 compat tests pass, the negation test
  fails, i.e. the repro needs both properties at once.
- A throwaway prototype fix (translate `!` only when a non-empty class body is closed after it)
  passed the repro and the full mocha suite (1982 passing), via a require redirect to a scratch
  copy; so the contract is satisfiable. Prototype and copy deleted; no fix is included.
- `node node_modules/mocha/bin/mocha.js --reporter dot test/brackets.js test/posix-classes.js`:
  42 passing, exit 0. Full suite on HEAD: 1982 passing (test/study is not picked up by the
  default spec, which is non-recursive).
- Before/after each check: `git status --porcelain --ignored`, sha1 of all declared inputs and
  a search for newly modified files: identical. Mocha writes nothing (no lint/nyc caches used).

## Uncertain
- The task statement is one line; the intended "compatibility" could be different (e.g. keeping
  the literal-bracket fallback `(?:\[!a\]|[!a])`, or the `opts.posix` interaction). I asserted
  only the clear breakage (never-matching regex) plus old behaviour for `[!]`/`[!\]`; I did not
  assert behaviour for `[!]]`, `[!-]`, `[!!]` where bash semantics and the old picomatch output differ.
- The stray-anchor test inspects `makeRe().source` for `\[^`; a fix producing an escaped `\[\^`
  passes, but one emitting a different regex shape for the same match semantics is also fine.
- "Module test file" for lib/parse.js: picked test/brackets.js plus test/posix-classes.js (both
  cover `[!`); the full suite could be used instead (also passes, also non-mutating).
