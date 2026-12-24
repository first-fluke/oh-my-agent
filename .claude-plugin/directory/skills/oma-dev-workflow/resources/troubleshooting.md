# Troubleshooting

## Task or Runtime Not Found

`mise tasks --all` lists the tasks of every app; without `--all` only those of the
root and of the current directory. `mise tasks <task-name>` shows where a task is
defined and what it depends on. `mise install` installs a missing runtime.

## Port Already in Use

```bash
# Inspect the owner and command before stopping a confirmed project process.
lsof -nP -iTCP:8000 -sTCP:LISTEN
# Set PROJECT_PID to the confirmed PID from that output.
ps -p "$PROJECT_PID" -o pid,ppid,user,command
kill -TERM "$PROJECT_PID" # escalate only if this same process does not stop
```

## Task Hangs

Look for a question that nobody answers. Options for mise stand before the task name:

```bash
mise run --verbose dev
MISE_DEBUG=1 mise run dev
```

`mise run --yes <task>` accepts the questions of mise, also the `confirm` that
protects a destructive task. Read the definition first.

## Clean State

```bash
# Stop this task with Ctrl-C in its terminal, or TERM its verified project PID.
# Inspect the versions selected by this project before changing toolchains.
mise ls --current
# Repair only the confirmed tool/version, if needed and authorized.
# Example: mise install node@<project-version>
# Do not blanket-kill other mise tasks or uninstall the user's shared runtimes.
```

## Debug Configuration

`mise config` lists the files in use, `mise doctor` finds common problems. `mise env`
prints the values of all variables, also secret ones; `mise env --json | jq 'keys'`
prints only the names.
