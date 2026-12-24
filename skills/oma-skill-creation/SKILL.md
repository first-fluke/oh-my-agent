---
name: oma-skill-creation
description: Create or revise OMA skills and their references. Use for skill
  routing, execution contracts, conditional loading, and authoring validation.
---

# Writing OMA skills

Write only what a model cannot know by itself: paths, commands, markers, settings, decisions of this project, and the skill that takes over. Leave out the goal, lists of triggers, inputs and outputs, and general good practice. A skill has to do better than no skill on its evaluation tasks, and a longer text better than the shorter one.

## Steps
1. Read the skill, what it loads, and the rules of the repository. Find out which entry points run on their own and what the runtime already adds to the prompt. In an existing skill, keep the detail that works and the edits of the user, and change only what was asked for. A new skill starts from `resources/skill-template.md`; read one similar skill for the detail of its field.
2. Write the frontmatter: `name`, and a `description` with the ability, the cases that need it, and the neighbour it is mixed up with. A model sees nothing else when it chooses.
3. Write one procedure, in the order in which it runs, with the real files, commands, flags and outputs. Add its branches, the failures of this field with a remedy that can be carried out, the side effects, and the actions that do harm here.
4. Say everything once. Entry points that run on their own get a short pointer to a shared rule, not a copy.
5. Move long or rare detail to `resources/` and name each file once, with the case that needs it (`references/_shared/core/context-loading.md`). The body of `SKILL.md` stays below 500 lines.
6. Run `oma skill lint --skill <name>` and `git diff --check`; after a change of a description also `oma skill audit`. `resources/validation-checklist.md` has what they cannot judge.
7. Report the changes, the checks and what is still open, also a check whose tool was missing. Whether a text helps, or saves tokens, shows only a measurement: `resources/prompt-evaluation.md`.

## Rules
- Keep examples and schemas that a program reads. Files that `oma verify` shall find are declared as `outputs:` (see the template). No decorative report layouts, and no order to review one's own answer: name a validator that runs, or the evidence that is needed.
- Large data goes through a tool that returns a summary or a path.
- No README, changelog or install guide inside a skill. User data and credentials are no examples.
- Copies for other tools come from the generator of the repository; do not edit them. Commits and publishing need the user's word (`references/_shared/core/execution-policy.md`).
- Not here: installing skills of others (skill installer), Codex plugins (plugin tools), code of an application (its specialist), requirements (`oma-pm`).