# Release Coordination

Release Please workflow for automated versioning and releases. Load when the
repository uses [Release Please](https://github.com/googleapis/release-please)
or the user asks to set it up. Keep an existing release tool (semantic-release,
changesets) unless replacement was requested.

## Release Configuration

The action uses the manifest configuration below unless `release-type` is set on
the action itself, so keep the release type in the config file and leave that
input unset.

```json
// release-please-config.json
{
  "packages": {
    ".": {
      "release-type": "node"
    }
  }
}
```

```json
// .release-please-manifest.json
{
  ".": "1.0.0"
}
```

Use the release type that matches the package (`node`, `python`, `rust`, `simple`, ...). Add one `packages` entry per released path in a monorepo.

## GitHub Actions Workflow

```yaml
# .github/workflows/release-please.yml
name: Release Please

on:
  push:
    branches: [main]

permissions:
  contents: write
  pull-requests: write

jobs:
  release-please:
    runs-on: ubuntu-latest
    steps:
      - uses: googleapis/release-please-action@v5
        with:
          token: ${{ secrets.GITHUB_TOKEN }}
          config-file: release-please-config.json
          manifest-file: .release-please-manifest.json
```

Pull requests opened with the default `GITHUB_TOKEN` do not trigger other
workflows. When CI must run on the release PR, pass a token the project has
provisioned for that purpose instead.

## What Opens a Release PR

`feat` raises the minor version, `fix`, `perf` and `revert` the patch version, and `!`
after any type the major version. Java and Python packages also count `docs` and
`deps`. Other types alone open no release PR, unless `changelog-sections` in the
config shows them. Commitlint enforces the format, see
[validation-pipeline.md](validation-pipeline.md).

## Release Flow

1. Review the version and changelog in the release PR before merging through the
   project's normal merge policy. The action alone does not auto-merge release
   PRs or publish a package; those require explicit project automation.
2. After the merge, confirm the tag and GitHub release exist.
3. If a publish job follows the release, build and test from the release tag, not
   from the default branch HEAD.

## Mise Tasks for Release Management

```toml
# Root mise.toml
[tasks."release:check"]
description = "Show open release PRs and recent releases"
run = '''
#!/usr/bin/env bash
gh pr list --label "autorelease: pending" --state open
gh release list --limit 5
'''

[tasks."release:changelog"]
description = "List releasable commits since the last tag"
run = '''
#!/usr/bin/env bash
git log --pretty=format:"%s" $(git describe --tags --abbrev=0)..HEAD | grep -E "^(feat|fix|perf|revert)(\(.+\))?:|^[a-z]+(\(.+\))?!:"
'''

[tasks."release:verify"]
description = "Show the latest release and its assets"
run = "gh release view --json tagName,name,createdAt,assets"
```

The tasks need the GitHub CLI: `brew install gh` or `mise use gh`, not `bunx gh`
(the npm package `gh` is another program). Add the types that also count in this
project to the pattern of `release:changelog`.

When no release PR appears, check in order: releasable commits since the last
tag (`release:changelog`), both config files present at the paths the workflow
passes, and recent runs of the workflow (`gh run list --workflow=release-please.yml --limit 5`).
