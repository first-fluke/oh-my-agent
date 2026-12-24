# Debug Agent - Self-Verification Checklist

Check the items that apply before submitting your fix.

## Fix Quality
- [ ] Root cause identified (not just symptom patched)
- [ ] Fix is minimal and focused (no unrelated changes)
- [ ] Edge cases handled (null, empty, boundary values)
- [ ] No new bugs introduced

## Regression Test
- [ ] Test written that reproduces the bug
- [ ] Test covers the specific triggering condition
- [ ] Checks asked for by the user or the active workflow: the test fails without the fix and passes with it
- [ ] Checks not asked for, broader suites included: commands given and reported as not run

## Similar Patterns
- [ ] Searched for same pattern elsewhere in codebase
- [ ] Reported or fixed similar occurrences
- [ ] Noted if systemic issue needs architectural fix

## Documentation
- [ ] Bug report saved to `.agents/results/bugs/` when the user or the active workflow asked for one, or for a CRITICAL/HIGH bug
- [ ] Root cause clearly explained
- [ ] Prevention advice included
- [ ] Files modified listed

## Security Check (if applicable)
- [ ] Fix doesn't introduce SQL injection, XSS, or auth bypass
- [ ] Sensitive data not exposed in error messages or logs
