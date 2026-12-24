# What the lint cannot judge

Run `oma skill lint --skill <name>` first. Repair every `fail`; repair a `warn` or give the reason why it stays. Then go through these points.

## Choice

- The `description` has the ability, concrete cases, and the exclusion that matters, because it is read before the skill is loaded. Lists of suppliers or methods, costs and output details belong into a reference.
- `oma skill audit` (or `oma doctor`) after a change of a description. `FAIL` (75 % alike or more): rewrite one of the two so that cases or limits differ. `WARN` (60 % or more) is fine for related fields when the descriptions name the difference.

## Content

- Without the sentence, an agent would do something else. Otherwise the sentence goes.
- The steps can be carried out without searching for commands, flags or paths again.
- Failures are those of this field, with the reason and a remedy: "a headless run calculates no formulas, so write the values", not "be careful".
- The harmful actions of this field are named and forbidden: "never `terraform apply` without a plan that somebody has read".
- Conditions, branches, side effects, and what counts as done, partly done and failed are clear, each in one place.
- Examples that stay show a form that a program reads.
- A `checklist.md` holds only points that a command or a file can prove: a passed validator, a path that exists, a rendered page. Nothing asks the agent to judge its own answer again.

## Once

- One place owns each procedure, rule and output format. What the runtime injects is not copied into every agent definition.
- Each reference stands once, with the case that needs it, without a reading list above the same links.
- Nested references load nothing without a condition, ask for no approval twice, and name no other coverage targets and no old result paths.
- Copies made by the generator are no duplicates; check them through the generator.

## References

- They lie one step from `SKILL.md`, not at the end of a chain.
- What only one provider needs is in `resources/`.
