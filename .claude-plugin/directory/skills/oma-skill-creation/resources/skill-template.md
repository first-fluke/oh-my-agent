# Template for a skill

````markdown
---
name: oma-{name}
description: "{The ability in one sentence.} Use for {the cases}; {the neighbouring case} uses {other skill}."
---

# {Title}

{What wins when two rules collide, or the one rule that everything else serves.}

## Steps
1. `{command or file}`. {What its result decides.}
2. {Next step, with real paths and flags.}

## Rules
- {Decision, marker, setting or limit of this project.}
- {Failure that happens here}: {what to do then}.
- {Action that does harm here}: only when {condition}.

## Hand over
- {Case}: `{other skill}`.
- {Case that needs more}: `resources/{file}.md`.
````

No heading is required. Leave out a part that has nothing to say, and choose other headings
where they fit better. A step stays only when an agent would do something else without it.

## Files that `oma verify` looks for

Declare them in a YAML block in `SKILL.md`:

```yaml
outputs:
  - name: plan
    description: PM task breakdown
    artifact: ".agents/results/plan-*.json"
    required: true
```

`oma verify agent <agent-type>` reads the first such block of the skill `oma-<agent-type>`
and fails when a required file is missing. `artifact` starts at the project folder and may
contain `**`; `required` is false unless it is set. The file only has to exist, so name the
command that checks its content in the steps. No command reads the block of any other skill.
