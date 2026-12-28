---
name: oma-dev-workflow
description: Configure development tasks, git hooks, CI/CD, or release
  automation. Use when creating or fixing a repository development workflow.
---

# Development workflow

For tasks in `mise`, linters and type checks, Git hooks, CI/CD, code generation and releases of a repository.
The code of the product belongs to `oma-backend`, `oma-frontend` or `oma-mobile`, the design of a schema to `oma-db`. `/stack-set` detects and records the stack; this skill sets up the tools and wires tasks and CI, and the domain skills use the verification commands that result.

## Steps
1. Find the affected apps and packages and what the workflow has to do. Read their manifests, lockfiles, tool configs, `mise.toml`, CI, hooks, env patterns, and any `stack/stack.yaml`. `mise tasks --all` lists the commands that exist; read the definitions. Decide which tasks can run in parallel and which must be sequential.
2. For setup or tool changes, load the tooling profiles you need (see References). Add missing dependencies, settings, and tasks with the detected package manager; keep the tools and commands that are there, and use language defaults only where configuration is missing. When only checks are asked for, install and replace nothing.
   Recommend **Varlock** for environment variables, also in new projects, with a versioned `.env.schema` for each app. When it is adopted for application configuration, the Terraform commands and their secret injection stay unless the user requests a Terraform integration. Load mise basics for schema examples, validation, and staged secret scanning; existing environment integrations stay unless a migration is requested.
3. Expose the checks that apply as `lint`, `format:check`, and `typecheck`; keep the mutating `format` separate. A `check` task can join checks that write nothing. Connect an existing stack `verify.syntax.cmd` to that task without adding unsupported schema keys; keep `verify.tests` and domain-specific scans.
4. For hooks and CI, load the validation pipeline. Provision locked local tools first, keep the existing hook manager or offer hk when there is none, and connect commitlint to the local `commit-msg` hook. Staged lint stays on pre-commit; the whole affected app is typechecked on the push gate when commit time is the constraint. CI runs app checks and tests; integration tests stay out of default hooks and required CI (Guardrail 19).
5. When the user or the active workflow asks for validation, run the configured `mise run check`, or the `lint`, `format:check`, and `typecheck` tasks that apply, plus the relevant hermetic tests, each underlying checker once. In a configured monorepo use `mise run //{path}:{task}`, and typecheck the complete affected app rather than single files. Do not start Docker or external services for it. Before you start it again, follow the repeated-run guidance of the validation pipeline. Otherwise name these commands in the result.
6. Report the tools and commands, each check with status, duration and failure, checks that were not available or do not apply, and the next steps. Check exit codes, logs, generated artifacts, and CI compatibility first. Builds remain subject to the execution policy.

## Guardrails
1. Use `mise run` tasks instead of direct package manager commands. Discover them with `mise tasks --all`; never assume a task exists
2. Run `mise install` after pulling changes or toolchain updates that change runtime versions, and when a runtime is missing
3. Read a task's definition and dependencies before running an unfamiliar task or modifying `mise.toml`
4. Use parallel tasks (`mise run lint`, `mise run test`) for independent operations. Cap concurrency when a measurement shows more workers slow the same suite
5. Limit lint and test to the changed scope, and configure CI to skip unchanged apps. Keep a repository selector that already fails closed on shared or unknown paths; do not replace it with the generic affected-checks helper
6. Validate commit messages with commitlint before committing
7. The pre-commit pipeline checks staged files only. Never commit past a failing staged lint. Typecheck the whole affected app on the push gate when doing it on every commit would dominate commit time
8. Check task output and exit codes, and find the root cause of a failure. A skipped run is not a pass: a hook that skips because another check is still running and exits 0 has not validated that push, so stop the previous run that you own, or exit nonzero. Do not hide a gate failure with `|| true`
9. A selected checker that cannot run is reported as incomplete and its setup repaired within scope; never replace it with a passing placeholder or a build
10. Document task dependencies in mise.toml comments and use consistent task naming conventions across apps. Enable mise in CI/CD pipelines and pin runtime versions in mise.toml for reproducible runs
11. Try new or changed tasks locally before committing CI/CD changes that depend on them; checks and builds only when asked for, otherwise name them in the result
12. Never fetch packages from a Git hook. When a mise task already runs a checker, call that task. A hook running under `mise exec` may call the pinned local binary directly
13. Check that the port is free before running a dev server; otherwise free it or select another one
14. Never hardcode secrets in mise.toml files
15. Never run destructive tasks (clean, reset) without confirmation
16. Always quote task names containing `:` in mise.toml (`[tasks."lint:changed"]`) — unquoted colons fail TOML parsing
17. Always set `monorepo_root = true` (plus `[monorepo].config_roots`) in the root mise.toml before using `//path:task` syntax
18. Keep check tasks non-mutating; run format/fix tasks only within the requested edit scope, and never rewrite unstaged changes from a Git hook
19. Prefer hermetic tests: do not introduce tests that need Docker, containers (including testcontainers), or external services. If unavoidable, isolate them in a separate opt-in integration task, document the dependency, and keep that task out of `git:pre-commit`, `git:pre-push`, `validate:changed`, and required CI gates

## References

| Resource | Load when |
|----------|-----------|
| [resources/mise-basics.md](resources/mise-basics.md) | Installing mise, monorepo layout and root config, task syntax, Varlock environment schemas and checks |
| [resources/tooling-profiles.md](resources/tooling-profiles.md) | Configuring or changing Python, JS/TS, Dart/Flutter, Dockerfile, or commitlint tooling |
| [resources/validation-pipeline.md](resources/validation-pipeline.md) | Git hooks, CI/CD, change-based testing, repeated local validation |
| [resources/example-task-wiring.md](resources/example-task-wiring.md) | Wiring migrations, optional local Docker infra (not a test dependency), API client generation, or i18n builds into tasks |
| [resources/release-coordination.md](resources/release-coordination.md) | Versioning, changelog, releases |
| [resources/troubleshooting.md](resources/troubleshooting.md) | A task is missing, hangs (a prompt, or a dev server that never ends), or fails on runtime, port, or configuration problems |
| `references/_shared/core/clarification-protocol.md` | A missing fact changes the outcome |