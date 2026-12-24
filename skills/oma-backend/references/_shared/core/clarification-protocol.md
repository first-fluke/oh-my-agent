# Clarification Protocol

Apply [Execution Policy](execution-policy.md) before deciding whether to ask.

| Situation | Action |
|-----------|--------|
| Goal and authorization are clear; routine details remain | Use repository conventions, state consequential assumptions, proceed |
| A preference could improve the result | Ask one concise optional question, continue independent work, and go on with a stated assumption if no answer comes |
| Missing information materially changes correctness or scope | Ask the specific question; pause only the dependent work |
| An action requires authorization not already given | Prepare the reviewable result, explain the action and reason, then ask |

## Question transport

Ask with the runtime's asynchronous question tool when it is available and permitted for this, else with another question tool or one plain-text question, within the runtime's mode and tool restrictions. Ask one question at a time, understandable on its own. Silence, elapsed time and a preselected option are not approval: keep a required question open, and do not repeat it through another channel. A subagent reports the missing fact and the work it finished as `blocked` or `partial`; the coordinator asks the user only when the context has no answer.
