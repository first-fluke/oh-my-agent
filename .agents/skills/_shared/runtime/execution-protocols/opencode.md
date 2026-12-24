# Execution Protocol (opencode)

Follow [Execution Policy](../../core/execution-policy.md) and [Agent Result Contract](../result-contract.md). `oma agent spawn` injects both; native/custom-agent dispatch must read both before starting work. For coordination notes, read [Memory Protocol](../memory-protocol.md).

## Desktop MCP timeout recovery

When a long-lived Desktop MCP client is stuck, use the configured code-intelligence fallback in [Code Intelligence](../../core/code-intelligence.md); file-based state remains available. Repeated calls to the stuck client do not repair it. Report whether a full Desktop relaunch is needed; do not relaunch the app automatically.

`oma doctor` says what is wrong with the configured provider. Native search is only for paths outside this project or ignored paths. Do not switch providers or initialize/index a repository as an implicit recovery step.
