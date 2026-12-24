# Cloudflare security-audit

A review of one change, or an audit of a codebase, with Cloudflare's `security-audit` skill.
Use it only when the user names it, or agrees to it after hearing what it costs. Without that, review by reading.

## Reviewed copy

Use one commit of the skill (repository `cloudflare/security-audit-skill`, MIT): the one checked out here.
Snyk and Socket flag this skill and the `skills` tool refuses it. Do not fetch it with that tool, and do not install it into a skills folder.

```bash
git clone https://github.com/cloudflare/security-audit-skill "$copy"   # a new folder outside the project
git -C "$copy" checkout ff8913ca900023b4b50b7d0db54fb9c321d7d29f
```

Before each use both checks hold; else stop:

- `git -C "$copy" rev-parse HEAD` prints the commit above.
- `git -C "$copy" status --porcelain` prints nothing.

Never pull. Read their instructions from this copy only. It needs `git` and Node 18 or later; `SKILL_DIR` is `$copy/skills/security-audit`.

## Which part

| Request | Follow | Before it starts |
|---|---|---|
| One change | `$SKILL_DIR/DIFF-REVIEW.md`: you are the reviewer, `OUT` is a new folder outside the project | One agent, some minutes |
| A codebase | `$SKILL_DIR/SKILL.md` and `UNIT-REVIEW.md` (their unit review) | Tell the user the number of agents, the model, the time and the cost, and wait for a yes |
| Six-phase audit | `$SKILL_DIR/SKILL.md`, only when the user asks for it by name | The same four, and a yes |

By Cloudflare's own measurements a full audit of a medium repository takes 1–2.5 hours and $17–51.

## OMA's rules stay

- Where their text differs from this skill or `../references/_shared/core/execution-policy.md`, ours win. Code of the target runs only in the sandbox of `validation.md`.
- Ask before `delegate/run-agents.cjs`, before `deps/scan-deps.cjs --yes` (it sends package names to public services), and before a change to a setting of an agent program or an MCP server.
- Give `run-agents.cjs` no command of your own: it runs without limits.
- Keep their files under `raw/cloudflare/` of the run, then normalize per `findings-contract.md`.
- A verdict of their second check, written by another agent than the reviewer, is the fresh review:

| Their verdict | OMA record |
|---|---|
| `confirmed` | `confirmed`, "not executed"; `needs_validation` when it holds only if a fact outside the repository is true |
| `refuted`, `not-security` | `rejected` |
| `unclear`, `primitive` | `needs_validation` |
| none | Goes to a fresh reviewer, as every candidate does |
