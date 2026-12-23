# S11 notes

## What I ran
- Confirmed the bug: `picomatch.makeRe('**')` builds the globstar body as `(?:(?!...).)*?`. In JS `.` does not match `\n`, so `isMatch('a\nb', '**')`, `isMatch('a/b\nc', 'a/**')`, `isMatch('a\nb/c', '**/c')` and others return false. `*` (which uses `[^/]`) already matches `a\nb`.
- `node node_modules/mocha/bin/mocha.js --reporter dot test/study/S11.js` on the checkout: 1 passing, 5 failing (exit 5). This is the `repro` check, and it fails as expected.
- `node node_modules/mocha/bin/mocha.js --reporter dot test/globstars.js`: 18 passing (exit 0). This is the `suite` check.
- I simulated a fix on a throwaway copy under study-draft/sim, since deleted. The copy replaced `.` with `[\s\S]` in both `globstar()` helpers in lib/parse.js. With it, repro passed 6/6 and the copied globstars.js passed 18/18. The real lib/parse.js was not touched.
- Tree invariance: I compared `git status --porcelain --ignored -uall` (including node_modules, excluding study-draft) and sha1 of every declared input before and after each check. All snapshots were identical. Mocha writes no caches and the repo has no .mocharc.
- Every declared input exists. contract.json parses as JSON.

## Uncertainties
- "Globstars" could be fixed in a narrower way than replacing `.` (for example `(?:.|\n)`). The repro only asserts observable matching, so it doesn't depend on how the fix is written. The repro also asserts some invariants the statement doesn't name: dotfile segments are still excluded without `dot`, and `..` is still excluded with `dot: true`. A fix that also changed those rules would fail the repro, and I think that is intended.
- I only test `\n`. The repro doesn't check whether `\r` or other line terminators (U+2028/2029) should match too, though the `[\s\S]`-style fix covers them.
- I assumed `windows: true` was out of scope and don't exercise it. The globstar regex is shared, so a fix covers it anyway.
- For the `suite` check I chose test/globstars.js as "the module's test file", following S3. The change also affects the fast paths in lib/parse.js (`parse.fastpaths`) that are used by other test files, for example test/dotfiles.js and test/api.picomatch.js. The full suite (`mocha` with no args, default spec ./test, which doesn't recurse into test/study) would be a broader AC2, but the template asks for the module test file.
- Inputs include test/study/S11.js so the repro file itself is tracked. If inputs should be only the target and its test file, drop it.
