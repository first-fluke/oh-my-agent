# Selected prose-style skills

Use this resource when the canonical workflow in the translation skill selects
an external style pass: long prose, or a user who asks for one. Select from the
**target** BCP 47 primary language subtag, case-insensitively. Source language
and English code snippets do not select this route.

| Target | Skill | Upstream |
|---|---|---|
| `en`, including `en-US` and `en-GB` | `humanizer` | [blader/humanizer](https://github.com/blader/humanizer) |
| `ko`, including `ko-KR` | `humanize-korean` | [epoko77-ai/im-not-ai](https://github.com/epoko77-ai/im-not-ai) |

## Load the skill

**English.** Load `humanizer` as
[external-skill.md](../references/_shared/runtime/external-skill.md) describes:

```bash
bunx skills@1.12.2 use blader/humanizer@772ddef05eaca885ea74a24eb3ff56c96a200a3b --skill humanizer
```

**Korean.** Each runtime package of `humanize-korean` reads scripts or references
outside its own folder, so it needs the complete repository. Reuse a complete
checkout or an installation made by upstream's installer. When neither exists,
set `STYLE_SKILL_CHECKOUT` to a new scratch or task-cache folder and get the
reviewed commit once:

```bash
git clone https://github.com/epoko77-ai/im-not-ai.git "$STYLE_SKILL_CHECKOUT"
git -C "$STYLE_SKILL_CHECKOUT" checkout 06e8c3d63007343b04bc2640420b551dce3d27c0
```

Read the entry of the runtime in full, resolve symlinks to physical paths, and
check that the files and scripts it names exist before running one. Take the entry
from this table; a search by name can find the package of another runtime.
Upstream's [installation guide](https://github.com/epoko77-ai/im-not-ai/blob/06e8c3d63007343b04bc2640420b551dce3d27c0/INSTALL.md)
describes each package.

| Runtime | Entry relative to the checkout |
|---|---|
| Codex | `codex/skills/humanize-korean/SKILL.md` |
| Claude Code | `skills/humanize-korean/SKILL.md` |
| GitHub Copilot | `copilot/skills/humanize-korean/SKILL.md` |

In a runtime that the table does not name, do not assume the subagents of Claude
Code or the gates of Codex.

**Fallback.** When the skill, its files or a supported runtime is missing, load
`../references/_shared/core/anti-ai-prose.md` with `anti-ai-patterns.md` and the target
profile, apply them as the style diagnostics, complete the supported translation
checks, and state that the external style pass was unavailable. Do not claim that
it ran, and do not use the pattern catalog of another language.

## Execute within the translation boundary

- **English:** the translated draft is Humanizer's case "writing inside another
  task": it checks privately and returns only the finished text. Deliver that text
  in the form the translation task asks for.
- **Korean:** run the matching upstream contract, including its routing, role
  references and deterministic gates. Put input copies and intermediate artifacts
  in a writable scratch working directory. Missing or failing gates are not a
  verified style pass; preserve the safe draft and report the limit. Keep gate
  diagnostics and runtime banners out of translated document content. After the
  gates, use the final prose body as the candidate translation; retain upstream
  summary blocks and gate evidence in scratch rather than the delivered content.
- **Fidelity:** preserve source claims, qualifications, names, numbers, citations,
  emotional force, glossary terms and intended voice. Upstream permissions to add
  reactions, delete content or reorganize a document do not expand this task's
  scope. Content deletion or structural adaptation needs existing user authority.
- **Protected content:** pass editable prose as data. Preserve placeholders, locale
  keys, code, commands, paths, links, headings, table/list structure and untouched
  diff-sync sections. Recheck these against the source after the style pass.
- **Review:** keep proposed rewrites in scratch or memory and return supported
  findings. Do not edit source or target files. Accept zero findings.
- **Execution:** respect the current host's authorization, budgets, tool limits and
  language profile. Reuse bundles; do not reinstall, refresh or launch another
  interactive coding agent for each translation. Persistent installation follows
  the upstream guide and the already authorized scope. Keep the resolved bundle
  fixed for the run and record its revision or version when available.
