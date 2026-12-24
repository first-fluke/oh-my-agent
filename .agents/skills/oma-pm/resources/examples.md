# PM Agent - Examples

Both plans show executable acceptance contracts for a sample project that
already has Bun test scripts. Before dispatch, replace the sample paths and
commands with the project's own checks and confirm that they cover the stated
criteria; they are not toolchain defaults. Keep the injected session ID. The
other plan fields are in `task-template.json`.

## Example 1: Two tasks that run at the same time

**Input**: "Add email and password login"

Both tasks have the same priority and share one workspace, so each declares
`inputs`. Without it, a task's checks cover the whole tree, and an edit by the
other task makes them stale.

```json
{
  "session_id": "sample-login-plan",
  "tasks": [
    {
      "id": "task-1",
      "agent": "backend",
      "title": "Login API",
      "priority": 1,
      "dependencies": [],
      "scope": ["src/api/auth/", "tests/api/"],
      "inputs": ["src/api", "tests/api", "docs/plans/contracts/login.md", "package.json", "bun.lock"],
      "task": "Add POST /api/auth/login as docs/plans/contracts/login.md says, with password hashing and the project's rate limit.",
      "acceptance_criteria": [
        { "id": "AC1", "description": "A wrong password gives 401" },
        { "id": "AC2", "description": "Too many attempts give 429" }
      ],
      "required_checks": [
        { "id": "check-1", "criteria": ["AC1", "AC2"], "command": ["bun", "run", "test", "--", "tests/api/login.test.ts"], "cwd": "." }
      ],
      "test_approach": "tdd"
    },
    {
      "id": "task-2",
      "agent": "frontend",
      "title": "Login form",
      "priority": 1,
      "dependencies": [],
      "scope": ["src/web/auth/", "tests/web/"],
      "inputs": ["src/web", "tests/web", "docs/plans/contracts/login.md", "package.json", "bun.lock"],
      "task": "Add the login form against docs/plans/contracts/login.md. Show the error on 401 and 429.",
      "acceptance_criteria": [
        { "id": "AC1", "description": "A rejected login shows an error and keeps the typed email" }
      ],
      "required_checks": [
        { "id": "check-2", "criteria": ["AC1"], "command": ["bun", "run", "test", "--", "tests/web/login.test.ts"], "cwd": "." }
      ]
    }
  ]
}
```

## Example 2: A task that waits for another

**Input**: "Add comments to blog posts"

```json
{
  "session_id": "sample-comments-plan",
  "tasks": [
    {
      "id": "task-1",
      "agent": "backend",
      "title": "Comments API",
      "priority": 1,
      "dependencies": [],
      "scope": ["src/api/comments/", "migrations/", "tests/api/"],
      "task": "Add paginated comments on posts as docs/plans/contracts/comments.md says. Creating needs a login; only the owner can delete.",
      "acceptance_criteria": [
        { "id": "AC1", "description": "Anyone can list comments, page by page" },
        { "id": "AC2", "description": "Deleting another user's comment gives 403" }
      ],
      "required_checks": [
        { "id": "check-1", "criteria": ["AC1", "AC2"], "command": ["bun", "run", "test", "--", "tests/api/comments.test.ts"], "cwd": "." }
      ]
    },
    {
      "id": "task-2",
      "agent": "frontend",
      "title": "Comment section",
      "priority": 2,
      "dependencies": ["task-1"],
      "scope": ["src/web/comments/", "tests/web/"],
      "task": "Show, add and delete comments as docs/plans/contracts/comments.md says.",
      "acceptance_criteria": [
        { "id": "AC1", "description": "A new comment appears without a page reload" }
      ],
      "required_checks": [
        { "id": "check-2", "criteria": ["AC1"], "command": ["bun", "run", "test", "--", "tests/web/comments.test.ts"], "cwd": "." }
      ]
    }
  ]
}
```
