# Validation Pipeline

Use the project's existing app commands. The examples name web, api and mobile;
adapt that list to the repository. Shared packages, root configuration and unknown
paths conservatively trigger every app. Select tools and nonmutating commands from
[tooling-profiles.md](tooling-profiles.md). Build, package and install tasks remain
subject to the execution policy.

## Repeated local validation

Group local validation runs by repository, branch, worktree directory, and the
same pipeline/app scope. Within that scope, keep only the latest invocation:

- Before starting a replacement, identify the running invocation it supersedes.
  Establish which invocation is newest so an older invocation cannot cancel a
  newer one when reruns arrive together.
- Stop the previous invocation and its owned child processes, and confirm they
  have exited before starting the replacement.
- Limit cancellation to the verified validation run. If ownership or shutdown
  cannot be confirmed, report the limitation rather than terminate unrelated
  processes or start overlapping checks. Avoid blanket process-name termination.
- Record superseded runs as canceled, never passed. A canceled Git-hook check
  must return a nonzero status. Discard partial or stale results and use only the
  latest completed run that checks the current working tree.
- Skipping the new run and exiting 0 because some `pytest`, `vitest`, or hook
  process is still alive is a false pass. Exit nonzero unless this invocation
  checked the current tree.
- A wall-clock budget may leave remaining work running only when the hook itself
  exits nonzero. The next run of the same content may reuse a recorded pass. A
  recorded failure blocks that content.
- Do not append `|| true` to a gate so a scheduler continues. Continuing after a
  failure is allowed only when the runner still returns the aggregate nonzero
  status. A direct invocation of the same gates must fail the same way.

## Commitlint setup

Inspect the package manager, lockfile, commitlint config and hook manager first.
Keep existing configuration and integrate with existing hooks. Install
`@commitlint/cli` and `@commitlint/config-conventional` as local development
dependencies through the detected package manager; pin resolved versions and commit
its lockfile. Install those locked dependencies during local environment setup.
Do not fetch commitlint during the hook (`npx -y`, `bunx`, `pnpm dlx`). A
repository that already pins its package manager and commitlint calls that
local binary. An extra mise task is optional when the hook already runs under
`mise exec`.

For an npm repository, a one-time setup task can run:

```bash
npm install --save-dev --save-exact @commitlint/cli @commitlint/config-conventional
```

Use the corresponding local execution command behind mise tasks:

| Package manager | Local commitlint command |
|-----------------|--------------------------|
| npm | `npm exec --no -- commitlint` |
| pnpm | `pnpm exec commitlint` |
| Yarn | `yarn exec commitlint` |
| Bun | `bun run commitlint` |

The task examples below use `./node_modules/.bin/commitlint` for an npm repository.
Adapt them to the detected manager, including Yarn PnP. A missing dependency or
config is an error; never replace commitlint with a successful no-op. When
commitlint is requested in a Python/Dart-only repository, explicitly provision a
pinned Node runtime with mise and a repository-local package manifest/lockfile for
these development tools. Report that prerequisite instead of silently adding a
runtime when commitlint was not requested.

```javascript
// commitlint.config.cjs — keep an existing project config when present.
module.exports = {
  extends: ['@commitlint/config-conventional'],
};
```

## Local hooks

A project that has a hook manager (husky, lefthook, the pre-commit framework, hk)
keeps it: add the tasks below to its configuration. Without one, offer hk. When the
user wants no further tool, write plain hook files.

### hk

[hk](https://hk.jdx.dev) sets up all hooks from one file and runs the steps of a hook
in parallel. Pin it with `mise use --pin hk` and let every `mise install` install the
hooks:

```toml
[hooks]
postinstall = "hk install --mise"
```

```pkl
// hk.pkl. `hk:` is the schema of the installed version, for hk newer than 2.14.
amends "hk:/Config.pkl"

hooks {
  ["commit-msg"] {
    steps {
      // OMA's own check. Leave it out in a project without .githooks/commit-msg.
      ["co-author-guard"] { check = "sh .githooks/commit-msg {{commit_msg_file}}" }
      ["commitlint"] { check = "mise run git:commit-msg -- {{commit_msg_file}}" }
    }
  }
  ["pre-commit"] {
    steps {
      ["lint"] { check = "mise run git:pre-commit" }
    }
  }
  ["pre-push"] {
    steps {
      ["validate"] { check = "mise run git:pre-push" }
    }
  }
}
```

- `hk validate` checks the file. `depends = "<step>"` puts steps in an order.
- Write `hooks`, not top-level `steps`: with those, hk stashes unstaged work during a
  commit, also what other agents are editing in the same folder.
- Before Git 2.54, `core.hooksPath` hides the hooks that hk writes, and OMA sets it to
  `.githooks`. Run `git config --unset core.hooksPath` once the `co-author-guard` step
  is in the file.
- Without JavaScript tooling, hk can check the message itself, and no Node is needed:
  `import "hk:/Builtins.pkl"` and `["message"] = Builtins.check_conventional_commit`.

### Plain hook files

Resolve the actual Git hooks directory so linked worktrees work. The block below
rewrites its own hooks on every `mise install`, so a changed command reaches
everybody. Any other hook stays as it is and is named in a warning: add the command
to it.

```toml
[hooks]
postinstall = '''
  dir=$(git rev-parse --git-path hooks) || exit 1
  mark="# installed by mise.toml"
  put() {
    if [ -e "$1" ] && ! grep -qF "$mark" "$1"; then
      echo "Existing hook: $1; integrate it instead of overwriting." >&2
      return 0
    fi
    mkdir -p "$(dirname "$1")"
    printf '#!/bin/sh\n%s\nexec %s\n' "$mark" "$2" > "$1"
    chmod +x "$1"
  }
  msg="$dir/commit-msg"
  # OMA's hook also runs every executable file in commit-msg.d.
  if grep -qs "Managed by oh-my-agent" "$msg"; then msg="$dir/commit-msg.d/commitlint"; fi
  put "$msg" 'mise run git:commit-msg -- "$1"'
  put "$dir/pre-commit" 'mise run git:pre-commit'
  put "$dir/pre-push" 'mise run git:pre-push'
'''
```

A linked worktree can share these hooks with other worktrees. If a hook manager set
core.hooksPath, use its installation process instead. OMA sets it to `.githooks`,
which this block handles.

## Test boundaries

The default pipeline is hermetic: no Docker, no containers (including
testcontainers), no shared external database, and no network dependency. Prefer
in-process fakes, embedded engines the app owns, or fixtures at the real data
boundary.

Do not route a container-dependent test into the default suite because it is
convenient. Such a test belongs to an opt-in integration task, which stays out of
`git:pre-commit`, `git:pre-push`, `validate:changed`, and the required CI check
step. Run it manually or from a separate scheduled job, and document the service
it needs next to the task.

Place checks by cost. Pre-commit lints staged files and does not rewrite
unstaged work. Typecheck runs the affected app's project configuration, on the
push gate when that check would dominate commit time. Do not pass individual
filenames to `tsc` or pyrefly.

Keep a selector the repository already uses when it fails closed: shared or
unknown paths run the full suite, and the base is the merge-base with the target
branch. That includes carve-outs a path list cannot see, such as generated
specs, an import graph, or config files a test runner ignores. Copy
[affected-checks.py](affected-checks.py) only when the repository has no such
selector. Do not replace app task flags with a raw `bunx` or `uv` command that
can drift from them.

Cap hook concurrency to a measured limit. More workers can make the same suite
slower. The parallel `depends` examples below are not an instruction to use
every core.

When using the helper, copy it to `.mise/scripts/affected-checks.py`. It uses
NUL-delimited Git paths and argv subprocess calls. Adapt `APPS` and `CHECK_APPS`
to the repository: include only apps with applicable checks, such as excluding a
Dockerfile-only target from `typecheck`. Do not create passing placeholder tasks.
App checks run against the working tree; staged paths select which apps to check.
The `typecheck` task still uses the app's project configuration, not a list of
changed filenames. Do not run formatters that silently rewrite unstaged files.

Define each app's required `check` task as an aggregate of its applicable lint,
typecheck and `format:check` tasks, as shown in the tooling profiles. Include
`format:check` only when a project formatter check is configured; never use a
mutating `format` task in hooks or CI. Shared dependencies in the aggregate run
once, so Dart lint/typecheck aliases can share one analyzer task. Missing required
tasks and failures in configured checks must fail validation.

The helper invokes app tasks only. If the Dockerfile profile defines a root
`lint:dockerfile` task, add that task once to the dependencies of `git:pre-commit`
and `validate:changed`, and run `mise run lint:dockerfile` once in the CI checks
step. This also covers root/shared Dockerfiles. Omit those additions when the
repository has no configured Dockerfile check.

```toml
[tasks."git:commit-msg"]
description = "Validate a commit message"
usage = 'arg "<file>"'
run = './node_modules/.bin/commitlint --edit "$usage_file"'

[tasks."git:pre-commit"]
description = "Lint apps affected by staged changes"
run = "python3 .mise/scripts/affected-checks.py --staged --kind lint"

[tasks."git:pre-push"]
description = "Check and test the complete branch change"
run = "mise run validate:changed"

[tasks."check:changed"]
# Set CHECK_BASE to this project's target branch. Missing/unavailable base runs all apps.
run = 'python3 .mise/scripts/affected-checks.py --base "${CHECK_BASE:-origin/main}" --kind check'

[tasks."lint:changed"]
run = 'python3 .mise/scripts/affected-checks.py --base "${CHECK_BASE:-origin/main}" --kind lint'

[tasks."typecheck:changed"]
run = 'python3 .mise/scripts/affected-checks.py --base "${CHECK_BASE:-origin/main}" --kind typecheck'

[tasks."test:changed"]
run = 'python3 .mise/scripts/affected-checks.py --base "${CHECK_BASE:-origin/main}" --kind test'

[tasks."test:integration"]
description = "Run integration tests that need external services (opt-in)"
run = '<project integration test command>'

[tasks."validate:changed"]
depends = ["check:changed", "test:changed"]
```

`validate:changed` omits `test:integration` by design. Do not add it as a
dependency of a default gate.

Use the PR target's merge base, not HEAD~1. A documentation-only final commit must
not erase earlier feature changes from validation. Missing history must run
conservative checks rather than report an empty affected set.

## CI

Use full history and an explicit comparison base. App checks run on every
PR and once more after the merge, not on each push to a branch, which would check
the commits of a PR twice. They use the complete branch comparison and fall back to
all applicable apps if the base is missing, zero or unavailable. Commit messages are
validated by the local `commit-msg` hook.

Configure runtime/dependency provisioning using the repository's existing CI
setup before validation. This example expects locked dependencies to be installed.
The required CI job runs the hermetic suite; keep `test:integration` in a
separate, non-required job.

```yaml
name: CI
on:
  pull_request:
  push:
    branches: [main] # the default branch
permissions:
  contents: read
jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - uses: jdx/mise-action@v5
      # Insert the existing project dependency/cache setup here.
      - name: Check affected apps
        env:
          CHECK_BASE: ${{ github.event.pull_request.base.sha || github.event.before }}
        run: |
          set -eu
          python3 .mise/scripts/affected-checks.py --base "$CHECK_BASE" --kind check
          python3 .mise/scripts/affected-checks.py --base "$CHECK_BASE" --kind test
```

Commitlint reference: [installation](https://commitlint.js.org/guides/getting-started.html),
[local hooks](https://commitlint.js.org/guides/local-setup.html).
