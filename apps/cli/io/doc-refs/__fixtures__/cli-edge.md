---
title: CLI edge case fixture
---

# CLI Disambiguation

Unknown first token, so not a script claim: `fakecmd && bun run other`

Commands in a fenced block are examples:

```bash
oma docs verify --json
npm run example
```

Not a script: `oma docs verify`

A script after a known binary: `git status && bun run lint`

Not a command, just a file-like token: `src/some-file.ts`
