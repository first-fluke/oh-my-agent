# Examples

Small projects that CI builds and tests (`.github/workflows/examples.yml`). The skills show code from them,
so what an agent copies from a skill works. They are not part of the npm package or of a plugin archive.

| Project | Texts that show its files |
|---|---|
| `backend-node` | `snippets.md` and `api-template.ts` in `.agents/skills/oma-backend/variants/node/` |
| `backend-python` | `snippets.md` and `api-template.py` in `.agents/skills/oma-backend/variants/python/` |
| `backend-rust` | `snippets.md` and `api-template.rs` in `.agents/skills/oma-backend/variants/rust/` |

## Change an example

1. Edit the file in the project, never the copy in the skill.
2. Run `bun scripts/cut-snippets.ts`. It copies the files whose paths stand in the texts.
3. Run `bun apps/cli/cli.ts emit --target all`.
4. When a text of a backend preset has changed, add its new checksum to `apps/cli/commands/update/backend-preset.ts`.
   `oma update` replaces only copies that it finds there.

To show one more file, write its path as a comment into a code block of the text (`// src/main.ts`) and run
the script. Each file stands in one text only; another text can name it with the same comment in backticks.

## Run a project

Each one needs PostgreSQL, `DATABASE_URL` and `JWT_SECRET`.

```bash
cd examples/backend-node
cp .env.example .env
bun install
bun run generate
bun run migrate
bun run typecheck
bun run test
bun run test:e2e
```

```bash
cd examples/backend-python
cp .env.example .env
export UV_ENV_FILE=.env
uv run litestar --app app.main:app database upgrade
uv run mypy app tests
uv run pytest
```

`sqlx` belongs to `sqlx-cli`. The Rust project compiles only when the tables exist.

```bash
cd examples/backend-rust
export DATABASE_URL=postgresql://postgres:postgres@localhost:5432/postgres
export JWT_SECRET=at-least-32-random-characters-here
sqlx migrate run
cargo clippy --all-targets
cargo test
```
