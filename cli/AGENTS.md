<!-- OMA:START — managed by oh-my-agent. Do not edit this block manually. -->

# CLI instructions

Follow the repository-root instructions for authorization, completion, subagent dispatch, provider selection, and project rules. Paths below are relative to the repository root.
Use `.agents/skills/_shared/core/code-intelligence.md` for the configured provider and native fallback; this directory does not select a separate provider.

- **Subagents**: Same-vendor native dispatch via Codex custom agents in `.codex/agents/{name}.toml`; cross-vendor fallback via `oma agent spawn`. A native agent has your permissions: start a reviewer, who must not edit, with `oma agent spawn {agent} {prompt} {sessionId} --vendor codex --read-only`. A role file without `model` runs on your model: spawn `docs-curator` and `research-explorer` with the fastest model the spawn tool lists as available, and leave `model` unset otherwise. Never invent a model name. When available, call `close_agent` after collecting the completed agent's result and finishing any follow-up with it.
- Select tests from the affected CLI behavior. Run builds only when explicitly requested.

## Workflows

Run workflows only when explicitly requested or detected by a hook; never self-initiate. Read `.agents/skills/{name}/SKILL.md` for the selected workflow.

<!-- OMA:END -->
