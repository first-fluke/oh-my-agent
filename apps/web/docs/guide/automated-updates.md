---
title: "Guide: Automated Updates"
sidebar_label: Automatic Updates
description: Configure the OMA GitHub Action, understand its inputs and outputs, and see exactly what CI updates preserve or replace.
---

# Guide: Automated Updates

## Overview

The oh-my-agent GitHub Action (`first-fluke/oma-update-action@v1`) automatically updates your project's agent skills by running `oma update` in CI. It supports two modes: creating a pull request for review, or committing directly to a branch.

---

## Quick setup

<!-- oma-docs:ignore-start -->
Add this file to your project as `.github/workflows/update-oh-my-agent.yml`:
<!-- oma-docs:ignore-end -->

```yaml
name: Update oh-my-agent

on:
  schedule:
    - cron: '0 9 * * 1'  # Every Monday at 9am UTC
  workflow_dispatch:        # Allow manual trigger

permissions:
  contents: write
  pull-requests: write

jobs:
  update:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7

      - uses: first-fluke/oma-update-action@v1
```

That is the minimal configuration. When an installed component changes, the action should finish with `updated=true`, a version output, and a pull request. When no file changes, it finishes with `updated=false` and no PR.

---

## All action inputs

| Input | Type | Required | Default | Description |
|:------|:-----|:---------|:--------|:-----------|
| `mode` | string | No | `"pr"` | How to apply changes. `"pr"` creates a pull request. `"commit"` pushes directly to the base branch. |
| `base-branch` | string | No | `"main"` | Base branch for the PR (in `pr` mode) or the target branch for direct commits (in `commit` mode). It does not change what is checked out; set `actions/checkout` `ref:` to the same branch. |
| `force` | string | No | `"false"` | Pass `--force` to `oma update`. When `"true"`, overwrites user-customized config files (`oma-config.yaml`, `mcp.json`). Normally these are preserved. The `stack/` directories are always preserved. |
| `pr-title` | string | No | `"chore(deps): update oh-my-agent skills"` | Custom title for the pull request. Only used in `pr` mode. |
| `pr-labels` | string | No | `"dependencies,automated"` | Comma-separated labels to add to the PR. Only used in `pr` mode. |
| `commit-message` | string | No | `"chore(deps): update oh-my-agent skills"` | Custom commit message. Used in both modes (as the PR commit message or the direct commit message). |
| `token` | string | No | `${{ github.token }}` | GitHub token for creating PRs. Use a Personal Access Token (PAT) if you need the PR to trigger other workflows (the default `GITHUB_TOKEN` does not trigger workflow runs on PRs it creates). |

---

## All action outputs

| Output | Type | Description | Available |
|:-------|:-----|:-----------|:----------|
| `updated` | string | `"true"` if changes were detected after running `oma update`. `"false"` if already up to date. | Always |
| `version` | string | The oh-my-agent version after the update. Read from `.agents/skills/_version.json`. | When `updated` is `"true"` |
| `pr-number` | string | The pull request number. | Only in `pr` mode when a PR is created |
| `pr-url` | string | The full URL of the created pull request. | Only in `pr` mode when a PR is created |

---

## Detailed examples

### Example 1: default PR mode

The most common setup. Creates a PR every Monday if updates are available.

```yaml
name: Update oh-my-agent

on:
  schedule:
    - cron: '0 9 * * 1'
  workflow_dispatch:

permissions:
  contents: write
  pull-requests: write

jobs:
  update:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7

      - uses: first-fluke/oma-update-action@v1
        id: update

      - name: Summary
        if: steps.update.outputs.updated == 'true'
        run: |
          echo "Updated to version ${{ steps.update.outputs.version }}"
          echo "PR: ${{ steps.update.outputs.pr-url }}"
```

**What happens:**
- Checks out the repository.
- Installs Bun, then installs oh-my-agent globally.
- Runs `oma update --ci`.
- Checks if `.agents/` or `.claude/` have changes.
- If changes exist, uses `peter-evans/create-pull-request@v8` to create a PR on branch `chore/update-oh-my-agent`.
- The PR is labeled `dependencies,automated` and includes the new version number in the body.

### Example 2: direct commit mode with PAT

For teams that want updates applied immediately without a PR review step. Uses a PAT so the commit can trigger downstream workflows.

```yaml
name: Update oh-my-agent (Direct)

on:
  schedule:
    - cron: '0 6 * * *'  # Daily at 6am UTC
  workflow_dispatch:

permissions:
  contents: write

jobs:
  update:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          ref: develop
          token: ${{ secrets.OH_MY_AGENT_PAT }}

      - uses: first-fluke/oma-update-action@v1
        with:
          mode: commit
          token: ${{ secrets.OH_MY_AGENT_PAT }}
          commit-message: "chore: auto-update oh-my-agent skills"
          base-branch: develop
```

**What happens:**
- Checks out `develop` using a PAT. `ref: develop` is required: `base-branch` only sets the push target, and the action pushes whatever `HEAD` the checkout produced.
- Runs `oma update --ci`.
- If changes exist, configures git as `github-actions[bot]` and commits directly to `develop`.
- The PAT ensures the commit triggers any workflows that listen for pushes on `develop`.

**Important:** Use `secrets.OH_MY_AGENT_PAT` (a Fine-Grained PAT with Contents: Write permission) instead of `github.token`. The default `GITHUB_TOKEN` creates commits that do not trigger other workflows, which can break CI pipelines that expect push events.

### Example 3: conditional notification

Update with Slack notification when a new version is available.

```yaml
name: Update oh-my-agent

on:
  schedule:
    - cron: '0 9 * * 1'
  workflow_dispatch:

permissions:
  contents: write
  pull-requests: write

jobs:
  update:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7

      - uses: first-fluke/oma-update-action@v1
        id: update

      - name: Notify Slack
        if: steps.update.outputs.updated == 'true'
        uses: slackapi/slack-github-action@v4
        with:
          webhook: ${{ secrets.SLACK_WEBHOOK }}
          webhook-type: incoming-webhook
          payload: |
            {
              "text": "oh-my-agent updated to v${{ steps.update.outputs.version }}. PR: ${{ steps.update.outputs.pr-url }}"
            }

      - name: Skip notification
        if: steps.update.outputs.updated == 'false'
        run: echo "Already up to date, no notification needed."
```

**Key pattern:** Use `steps.update.outputs.updated == 'true'` to conditionally run downstream steps only when an actual update occurred. This prevents noise from "no changes" runs.

### Example 4: force mode with custom labels

For projects that want to reset all config files to defaults on update.

```yaml
name: Update oh-my-agent (Force)

on:
  workflow_dispatch:  # Manual trigger only for force updates

permissions:
  contents: write
  pull-requests: write

jobs:
  update:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7

      - uses: first-fluke/oma-update-action@v1
        with:
          force: 'true'
          pr-title: "chore(deps): force-update oh-my-agent skills (reset configs)"
          pr-labels: "dependencies,automated,force-update"
          commit-message: "chore(deps): force-update oh-my-agent skills"
```

**Warning:** Force mode overwrites `oma-config.yaml` and `mcp.json`. Use this only when you want to reset these two files to their defaults. It does not replace the `stack/` directories. For regular updates, omit the `force` input.

---

## How it works under the hood

The action is a [composite action](https://docs.github.com/en/actions/creating-actions/creating-a-composite-action) maintained in `apps/update-action/action.yml` and available at the existing `action/action.yml` entry point. It first validates that `mode` is `pr` or `commit`, then runs the steps below and finishes with a pull request or a direct commit:

```mermaid
flowchart TD
  validate["Validate inputs: mode is pr or commit"] --> bun["Setup Bun"]
  bun --> install["bun install -g oh-my-agent"]
  install --> update["oma update --ci (plus --force when force is true)"]
  update --> changes{"Changes in .agents/ or .claude/?"}
  changes -->|no| noop(["updated=false"])
  changes -->|"yes, mode: pr"| pr["peter-evans/create-pull-request@v8"]
  changes -->|"yes, mode: commit"| commit["git add .agents/ .claude/, commit, push to base-branch"]
```

### Step 1: setup Bun

```yaml
- uses: oven-sh/setup-bun@v2
```

Installs the Bun runtime, which is required to run the oh-my-agent CLI.

### Step 2: install oh-my-agent

```bash
bun install -g oh-my-agent
```

Installs the CLI globally from the npm registry. This gives access to the `oma` command.

### Step 3: run oma update

```yaml
- name: Run oma update
  shell: bash
  env:
    FORCE: ${{ inputs.force }}
  run: |
    FLAGS="--ci"
    if [ "$FORCE" = "true" ]; then
      FLAGS="$FLAGS --force"
    fi
    oma update $FLAGS
```

Inputs reach the script through `env:` rather than `${{ }}` interpolation inside `run:`, which keeps an input value from being executed as shell code.

The `--ci` flag runs the update in non-interactive mode (skips all prompts, outputs plain text instead of spinner animations). The `--force` flag, when enabled, overwrites user-customized config files.

What `oma update --ci` does internally:

1. Takes its own version as the release to install (`npx oh-my-agent@25.9.0 update` installs 25.9.0).
2. Compares with the local version in `.agents/skills/_version.json`.
3. If versions match, exits with "Already up to date."
4. Otherwise downloads that release's `agent-skills.tar.gz` asset and verifies its checksum before extracting it. A release without the asset stops the run.
5. Preserves user-customized files: `oma-config.yaml` and `mcp.json` (unless `--force`), and the stack directories (also with `--force`). Files of a backend preset in `stack/` that you never edited are replaced by the current version.
6. Copies new files over the existing `.agents/` directory.
7. Restores preserved files.
8. Updates vendor adaptations (hooks, settings, agent definitions) for the vendors in the config's `vendors:` list (an empty list means none). Without a `vendors:` list, it updates only vendors whose project directories already exist.
9. Refreshes CLI symlinks.

The action invokes `oma update --ci` without `--with-new-skills`. That refreshes the installed skill set and reports newly available skills; run `oma update --with-new-skills` deliberately when a project should add new skills as part of the update.

### Step 4: check for changes

```bash
if [ -n "$(git status --porcelain .agents/ .claude/ 2>/dev/null)" ]; then
  echo "updated=true" >> "$GITHUB_OUTPUT"
  if [ -f ".agents/skills/_version.json" ]; then
    VERSION=$(jq -r '.version' .agents/skills/_version.json)
    echo "version=$VERSION" >> "$GITHUB_OUTPUT"
  fi
else
  echo "updated=false" >> "$GITHUB_OUTPUT"
fi
```

Checks if `oma update` actually changed any files in `.agents/` or `.claude/`. Sets the `updated` and `version` outputs accordingly. Changes outside those two directories (for example `.codex/` or `AGENTS.md`) do not set `updated=true`.

After this, depending on the `mode` input:

- **`pr` mode:** Uses `peter-evans/create-pull-request@v8` to create a PR on branch `chore/update-oh-my-agent`. The PR includes the new version number, a link to the oh-my-agent repo, and the configured labels. If the branch already exists (from a previous unclosed PR), it updates the existing PR.

- **`commit` mode:** Configures git as `github-actions[bot]`, stages `.agents/` and `.claude/`, commits with the configured message, and pushes to the base branch.

---

## See also

- [Global install](./global-install.md): `oma update --global` and CI caveats for user-wide installs
- [Configuration reference](./configuration-reference.md#update-and-ownership-rules): which config files `oma update` preserves
- [Existing project integration](./integration.md): the files `oma update` refreshes in a project
