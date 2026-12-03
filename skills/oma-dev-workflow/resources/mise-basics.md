# mise Basics

Load when installing or verifying mise, laying out monorepo task files, writing
task definitions, setting up Varlock environment schemas, or formatting a workflow report.
Paths such as `apps/api` are placeholders; use the repository's actual layout.

## Prerequisites

Reuse an existing `mise` installation. If it is missing, install it with a package manager supported by your platform. For example, with Homebrew already installed:

```bash
brew install mise
```

For other platforms, use a package-manager method from the [official installation guide](https://mise.jdx.dev/installing-mise.html). Do not pipe a remote installation script directly into a shell.

Follow the [shell setup guide](https://mise.jdx.dev/shell-setup.html) for your current shell when activation is needed. Check for existing activation before editing shell configuration, and use `mise` from `PATH` rather than assuming `~/.local/bin/mise`.

```bash
# Verify mise is available
mise --version

# Install all runtimes defined in mise.toml
mise install

# Verify installation
mise list
```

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

**Root-level tasks:**
```bash
mise run lint        # Lint all apps (parallel)
mise run test        # Test all apps (parallel)
mise run dev         # Start all dev servers
mise run build       # Production builds
```

**App-specific tasks:**
```bash
# Syntax: mise run //{path}:{task}
mise run //apps/api:dev
mise run //apps/api:test
mise run //apps/web:build
```

Task names containing `:` are quoted in TOML: `[tasks."gen:api"]`.

## Common Task Patterns

| Task Type | Purpose | Example |
|-----------|---------|---------|
| `dev` | Start development server | `mise run //apps/api:dev` |
| `build` | Production build | `mise run //apps/web:build` |
| `test` | Run test suite | `mise run //apps/api:test` |
| `lint` | Run linter | `mise run lint` |
| `format` | Format code | `mise run format` |
| `format:check` | Check formatting without writes | `mise run format:check` |
| `typecheck` | Type checking | `mise run typecheck` |
| `check` | Aggregate applicable non-emitting checks | `mise run check` |
| `migrate` | Database migrations | `mise run //apps/api:migrate` |

## Task Dependencies

Define dependencies in `mise.toml`:

```toml
[tasks.build]
depends = ["lint", "test"]
run = "echo 'Building after lint and test pass'"

[tasks.dev]
depends = ["//apps/api:dev", "//apps/web:dev"]
```

## Parallel vs Sequential Execution

**Parallel (independent tasks):**
```bash
# Runs all lint tasks simultaneously (via depends)
mise run lint

# mise-native parallel execution of multiple tasks
mise run lint ::: test
```

**Sequential (dependent tasks):**
```bash
# Runs in order: lint → test → build
mise run lint && mise run test && mise run build
```

**Mixed approach:**
```bash
# Start dev servers in background
mise run //apps/api:dev &
mise run //apps/web:dev &
wait
```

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

## Output Templates

When setting up development environment:
1. Runtime installation verification (`mise list`)
2. Dependency installation commands per app
3. Varlock environment schemas (`.env.schema`), local overrides, and validation commands
4. Development server startup commands
5. Common task quick reference

When running tasks:
1. Command executed with full path
2. Expected output summary
3. Duration and success/failure status
4. Next recommended actions

When troubleshooting:
1. Diagnostic commands (`mise config`, `mise doctor`)
2. Common issue solutions
3. Port/process conflict resolution
4. Cleanup commands if needed
