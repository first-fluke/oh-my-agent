# Change selection runs (Amendment 6)

Every dispatch of the selection job is kept here, including the ones that do not count, so the difference between them can be audited. Each run directory holds only what may be published:

- `manifest.public.json`: repository, slot, kind, base SHA and task statement;
- `manifest.sealed.sha256`: the SHA-256 of the sealed manifest. The sealed file itself (fix SHAs and held-out test files) was only a workflow artifact until all contracts were final. It was published after them, as `tasks/manifest.sealed.json` (Amendment 25);
- `log-excerpt.txt`: the job's output lines. Candidates are listed by base SHA with pass/fail, plus per-repository counts and the seal hash. A run that failed has only its error lines.

| Run | Script | Status |
|---|---|---|
| 50467902925 | `main` at 6abc4fa17 | Failed at import (`select.py` shadowed the standard-library `select` module). Selected nothing. |
| 50468006190 | branch head 7d7743c3d | **Void.** Criterion (iv) admitted commits by an issue reference alone, which the design text does not allow (S10, C1, S5). |
| 50469001241 | branch head 1ffac2867 (criterion (iv) on the subject only) | **Counts.** Its outputs are also at `tasks/manifest.public.json` and `tasks/manifest.sealed.sha256`. |
