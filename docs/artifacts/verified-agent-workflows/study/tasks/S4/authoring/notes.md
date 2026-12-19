# S4 draft notes

## What I found
- On this checkout, `**` next to a literal already acts like `*` on the general parse path
  (`a/**b`, `a**/b`, `a/**.js`, `**b`). The bug is in the fast path for a pattern that
  *starts* with `**` followed by `.ext` (`parse.fastpaths` in `lib/parse.js`, where the default
  `/^(.*?)\.(\w+)$/` case calls `create('**')`, which returns a globstar). So `**.js` matches
  `a/b.js` and `a/b/c.js`, and `*.js` does not. This also happens with `dot`, `strictSlashes`,
  `windows` and a leading `./`. With `fastpaths: false`, `**.js` already behaves like `*.js`.
- The repro tests these cases (they fail now). It also guards the cases that already work and
  checks that `**` alone in a segment is still a globstar (these pass now).

## What I ran
- `node node_modules/mocha/bin/mocha.js --reporter dot test/study/S4.js`: exit 5, 2 passing, 5 failing.
- `node node_modules/mocha/bin/mocha.js --reporter dot test/globstars.js test/stars.js`: exit 0, 36 passing.
- For each check, I compared `git status --porcelain --ignored` and sha256 of every file under
  the declared inputs before and after (`study-draft/check.sh`). Both were identical, and
  `node_modules/.cache` was not created. Mocha writes no files.
- I checked that every declared input exists.
- To check the repro is reachable, I simulated a fix (`study-draft/simfix.js`, a mocha `--require`
  that skips `fastpaths` when `**` is not followed by `/` or the end of the pattern). Repro plus
  suite: 43 passing.

## Unsure about
- Scope of "adjacent to a literal": I left out `**` next to braces or extglobs (`a/**{b,c}`,
  `a/**@(b)`, `a/@(b)**`). These also cross `/` today, but they are not literals, and the fix for
  #99 may not cover them.
- I dropped `b.js/` from the equivalence fixtures. The fast path adds an optional trailing slash
  for `*.js` and the general parser does not, so a correct fix could still disagree there.
- `bash: true` is left out on purpose, because with it `*` crosses `/` too.
- Inputs: the target is `lib/parse.js`. I declared every runtime module (`index.js`, all of `lib/`),
  because the checks load them and the fix could land in `lib/picomatch.js`. The shared helpers
  (`lib/utils.js`, `lib/constants.js`) are the likely overlap with the sibling task. Suite = 
  `test/globstars.js` + `test/stars.js`, because there is no dedicated `parse` test file. A
  full-suite run would also cover `api.picomatch.js`'s fastpath behaviour.
