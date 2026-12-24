# Measurement - Four Layers + Commands

> Operationalizes target selection and effect verification. All values are diagnostic proxies (Goodhart) - never evaluation KPIs.

## Layer 1 - Static structure: "where change is hard"

| Metric | Reading | Thresholds |
|--------|---------|-----------|
| McCabe V(G) = E - N + 2P (~ branch points + 1) | Number of independent paths; not a branch-coverage minimum | <=10 ok / 11-20 caution / 21-50 high risk / 50+ investigate risk |
| Cognitive Complexity | Human reading difficulty (nesting-weighted) | Primary indicator for the readability objective |
| CK suite (CBO, LCOM, WMC) | Coupling/cohesion at class/module boundary | Triggers for Move/Extract Class |
| Duplication % | Token/AST clone ratio | Duplicate Code smell, quantified |

```bash
# Use tools that are already installed; do not download one to measure.
radon cc -s -a <path>                 # Python: cyclomatic
lizard <path>                         # multi-language CC + NLOC + params
lizard -l <lang> --CCN 10 <path>      # one language, warn above CCN 10
```

## Layer 2 - Git forensics: "where change actually happens"

Commands: `../references/_shared/core/git-signals.md`. For a refactoring they show:

- Files that change most, and files that bug fixes touch most: where a change pays off. Layer 3 combines churn with complexity.
- Commits per author: ownership and bus factor.
- Commits per month: a trend only, never an absolute value.
- Reverts and emergency fixes: how far the safety net can be trusted.

Register bulk mechanical commits in `.git-blame-ignore-revs`.

**+ SATD signal** (admitted debt, independent of structure and history):

Use the configured code provider's content search for `TODO|FIXME|HACK|XXX`
within source files. Count findings per file without bypassing the project's code
search policy. Treat self-admitted debt as a signal, not a required refactor.

## Layer 3 - Hotspot: "what to fix first"

`hotspot = complexity (L1) x change frequency (L2)` - the quantified form of the economic property.

[hotspots.py](hotspots.py) ranks the 300 code files that changed most in the last
year by this product. It needs an already-installed `lizard`, installs nothing, and
never puts a file name into shell code. In a subfolder it ranks that folder only.

```bash
python3 <skill-directory>/resources/hotspots.py --repo . --limit 30
```

If lizard is unavailable, report that measurement gap rather than downloading it
as part of a scoped refactor.

## Layer 4 - Safety-net instrumentation: "where refactoring is safe NOW"

`net = breadth x strength x reliability` - if any factor is zero, there is no net.

| Dimension | Metric | Notes |
|-----------|--------|-------|
| Breadth | Coverage (statement < branch < condition < MC/DC) | Coverage measures *executed*, not *verified*. Prefer diff coverage gates over global targets |
| Strength | Mutation score (PIT / StrykerJS / mutmut) | The true measure of "will the net catch a behavior change" |
| Reliability | Flakiness rate | Non-deterministic tests destroy the "failure = behavior changed" signal; fix or quarantine first |

```bash
# Use the project's existing runner and coverage commands; examples:
vitest run --coverage              # TS/JS breadth
stryker run                        # TS/JS strength
pytest --cov=<pkg> --cov-report=term-missing
mutmut run                         # Python strength
flutter test --coverage           # Dart breadth (strength gap: compensate with assertion review)
```

Tier by layer: dense unit tests on the pure core, few integration/contract tests on the shell, MC/DC only for safety-critical modules.

When the net is missing, LLM-assisted test generation is viable for seeding characterization suites - prefer approaches guided by coverage or mutation feedback, and review generated assertions manually (generation quality is bounded by the feedback signal).
