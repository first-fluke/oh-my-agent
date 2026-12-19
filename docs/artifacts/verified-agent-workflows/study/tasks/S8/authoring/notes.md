# S8 notes

## What I ran
- `node node_modules/mocha/bin/mocha.js --reporter dot --no-config --no-package test/study/S8.js` on this checkout: exit 4 (4 of 5 cases fail; backslash not matched by `[[:punct:]]`). The case for "non-punctuation is still rejected" passes.
- Same for `test/posix-classes.js`: exit 0. Also the full default mocha suite (`./test/*.js`, which does not recurse into `test/study/`): exit 0.
- Checked the fix in a scratch copy (`study-draft/scratch/`, deleted afterwards): I copied `index.js`, `posix.js`, `lib/` and `package.json`, then added `\\\\` to the `punct` entry in `lib/constants.js`. With that change, `S8.js` passes (5/5).
- Before and after each check I compared `git status --porcelain --ignored` and the sha1 of every declared input. They were identical for all three runs. `--no-config --no-package` stop mocha from reading config files. Mocha with the dot reporter writes no files.

## What I'm unsure about
- `test/posix-classes.js` has two exact-regex assertions (lines 24 and 136) that include the current `[:punct:]` source string. Under the fix I tried, these fail, so a correct fix must update them. That is why the file is a declared input and why AC2 says its expected strings for `[:punct:]` may change. If the agent fixes this some other way (for example, by handling it in the parser), different strings could change.
- This is the *initial* contract: repro plus the module test. The tightened version from §3.5 would change `suite` to the full run: `["node","node_modules/mocha/bin/mocha.js","--reporter","dot","--no-config","--no-package"]`, with inputs widened to `lib`, `index.js`, `posix.js` and `test`. That command passes and leaves the tree unchanged on this checkout.
- The repro uses `posix: true`, the same as the existing posix-class tests, so the backslash is not treated as a Windows path separator. On Windows without `posix: true`, a backslash in the input string would be turned into `/` before matching, and that is outside the scope of this task.
- I declared `lib/constants.js` as the target source file. If a reviewer expects the fix to touch other files under `lib/`, the input could be widened to `lib`.
