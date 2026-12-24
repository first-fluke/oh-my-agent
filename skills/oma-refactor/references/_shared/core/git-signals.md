# Git Signals

Change and risk patterns from Git history. The skill that refers to this file says how to read them.

```bash
# Files that change most, without lock files, snapshots and generated files
git log --format= --name-only --no-renames --since="1 year ago" \
  | grep -vE '^$|-lock\.(json|yaml)$|\.lock(b|file|\.hcl|\.json)?$|go\.sum$|\.snap$|\.min\.|generated' \
  | sort | uniq -c | sort -nr | head -20

# Files that bug fixes touch most
git log -i -E --grep="fix|bug|broken" --format= --name-only --no-renames \
  | grep -v '^$' | sort | uniq -c | sort -nr | head -20

# Commits per author; add --since="6 months ago" to see who is still active.
# Keep HEAD: without it and without a terminal, shortlog reads standard input and prints nothing.
git shortlog -sn --no-merges HEAD

# Commits per month
git log --format='%ad' --date=format:'%Y-%m' | sort | uniq -c

# Reverts and emergency fixes
git log --oneline --since="1 year ago" -i -E --grep="revert|hotfix|emergency|rollback"
```

- Squash merges credit one author with the work of several.
- Bug files and emergency fixes are only as reliable as the commit messages.
- A renamed file counts under both names; `git log --follow -- <file>` shows the history of one file.
- Keep `--no-renames`. In a partial clone (`git config --get-regexp partialclonefilter` prints a line) Git downloads old file contents commit by commit when a command compares them. `-S`, `-G`, `-p` and `--numstat` compare them too: name one file there.
