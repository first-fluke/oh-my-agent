# mise Basics

Load when installing mise, laying out monorepo task files, or setting up Varlock
environment schemas. Paths such as `apps/api` are placeholders; use the
repository's actual layout.

## Prerequisites

Reuse an existing `mise` from `PATH` rather than assuming `~/.local/bin/mise`. If it is missing, install it with a package manager supported by your platform, for example `brew install mise`; the [official installation guide](https://mise.jdx.dev/installing-mise.html) lists the others. Do not pipe a remote installation script directly into a shell.

Follow the [shell setup guide](https://mise.jdx.dev/shell-setup.html) for your current shell when activation is needed. Check for existing activation before editing shell configuration.

## Project Structure (Monorepo)

```
project-root/
├── mise.toml            # Root task definitions
├── apps/
│   ├── api/            # Backend application
│   │   └── mise.toml   # App-specific tasks
│   ├── web/            # Frontend application
│   │   └── mise.toml
│   └── mobile/         # Mobile application
│       └── mise.toml
├── packages/
│   ├── shared/         # Shared libraries
│   └── config/         # Shared configuration
└── scripts/            # Utility scripts
```

The root `mise.toml` must enable monorepo task paths, or every `//path:task` invocation fails with "require a monorepo root configuration":

```toml
# Root mise.toml — monorepo_root is a top-level key (before any [table])
monorepo_root = true

[monorepo]
config_roots = ["apps/*", "packages/*"]
```

## Task Syntax

- `mise run lint` runs a root task, `mise run //apps/api:test` the task of one app.
- Quote task names containing `:` in TOML: `[tasks."gen:api"]`.
- Tasks in `depends` run in parallel and may belong to other apps: `depends = ["//apps/api:dev", "//apps/web:dev"]`. `mise run lint ::: test` does the same on the command line.

## Environment Variables

Recommend [Varlock](https://varlock.dev/) for environment variable management,
including new project setup. Commit an `.env.schema` for each app as the
environment contract: names, types, required values, sensitivity, and safe
defaults. Keep real secrets in an ignored `.env.local`, the shell, or the existing
deployment secret provider; preserve current injection and framework integrations.
Use `.env.example` only where existing tooling still needs it, and keep it aligned
with the schema.

For example, `apps/api/.env.schema` uses Varlock's dotenv-compatible annotations:

```dotenv
# @defaultSensitive=false @defaultRequired=false
# ---
# @type=port @required
API_PORT=8000

# @type=url @required
API_URL=http://localhost:${API_PORT}

# @type=url @required @sensitive
DATABASE_URL=
```

When adding, renaming, or changing a variable, update the consuming app's schema
alongside the code. Declare its type, required status, sensitivity, and any safe
default; put shared declarations in a root schema imported by the relevant apps.
Supply `DATABASE_URL` through an ignored local file or the environment before
validating this example: its empty schema value deliberately requires an override.

With the repository's pinned Varlock CLI available, the general validation command
from the repository root is:

```bash
varlock load --path ./apps/api/
```

`varlock load` validates the schema and resolved values and exits nonzero on
failure. Run it for each affected schema, regenerate types where the app uses
Varlock codegen, and use the repository's discovered mise tasks when they wrap
these commands. See the [Varlock load and run reference](https://varlock.dev/reference/cli/load-and-run/).

### PR checks and staged secret scanning

[fullstack-starter PR #74](https://github.com/first-fluke/fullstack-starter/pull/74)
and its [environment inventory](https://github.com/first-fluke/fullstack-starter/blob/main/docs/environment.md)
show a working multi-app setup:

- Its Review workflow runs `bun run env:check` across the root and app schemas,
  plus representative production API and staging mobile inputs. For a new
  project, wire schema validation into PR checks with non-secret fixtures for
  required values and the environments the app supports.
- Its existing pre-commit hook runs `bun run env:scan` using each schema. The
  [scan wrapper](https://github.com/first-fluke/fullstack-starter/blob/main/scripts/varlock.sh)
  snapshots the actual Git index contents before calling `varlock scan`. With
  Varlock 1.25, `--staged` selects staged paths but reads working-tree contents;
  scanning the index snapshot also covers partially staged files.
- Its `bun run env:types` regenerates declarations for the apps that use them.

`env:check`, `env:scan`, and `env:types` are scripts defined by that repository,
not built-in Varlock or mise tasks. Inspect the target repository's definitions
before invoking them or adding equivalent tasks. `varlock load`, `varlock scan`,
and `varlock codegen` are Varlock CLI commands. Secret scanning checks resolved
values marked sensitive; it complements schema validation.
