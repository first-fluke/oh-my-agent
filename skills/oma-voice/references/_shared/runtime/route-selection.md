# Route Selection Record

When a skill chooses among alternative routes (an upstream supplier skill, vendor or provider, engine, backend or mode), record the choice and why. Hooks record only which skill was routed (`skill.routed`).

Record once per selection, after choosing and before you load or run the route, and again only when a later operation selects another one. Do not record a forced single option, a handoff to another specialist skill, or a choice the CLI makes without your judgement.

```bash
oma state emit "decision.made" '{"subject":"<domain>.route-selection","instanceId":"<request or artifact revision>:<operation>","decision":"<selected route>: <supplier/vendor/engine and operation>","rationale":"<matched routing rule, explicit user request, or observed availability>","alternatives":["<other routes considered>"]}' --category routing
```

- `subject`: the one the skill names, e.g. `design.route-selection`.
- `decision`: the route and operation, specific enough to replay.
- `rationale`: the routing rule that matched, the user's request, or the availability, auth or cost fact that decided it.
- `alternatives`: the viable routes that you did not choose.
- `--category routing` files the record in the live workflow session, or in a `skill-routing` session created for it.

If `oma` is unavailable or the emit fails, go on and state the route and reason in the result. A missing record never blocks the work.
