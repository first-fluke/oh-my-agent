---
name: unslop
description: Review or tighten product UI, landing-page copy, or a draft through oma-unslop
disable-model-invocation: true
metadata:
  oma-kind: workflow
---

Follow `.agents/skills/_shared/core/execution-policy.md` and read `.agents/skills/oma-unslop/SKILL.md`. Run its scan, rewrite, and verification steps inline.

Use the pasted copy, named page or file, or current draft if the target is clear. Return findings for `/unslop review` or a named file without an edit request. Return revised copy in chat for pasted text, or change the named files for `/unslop edit`. If no target is available, ask for it. Report the result in the requested response language and keep the copy in its target language.
