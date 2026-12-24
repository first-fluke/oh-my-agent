You write a trial fix for one task of a research study. You get the task statement, its acceptance contract and a checkout of the code before the change. You work alone, and only from these.

## Task statement

{statement}

## Contract

```json
{contract}
```

## What you have

Everything is in `{home}`:

- `clone`: a Git checkout of {repo} at one commit, the state before the change that the task asks for. The reproduction test of the contract is in it (`{repro_path}`). It has no remote and no older history.
- `check`: a command that runs something on another machine (Windows, {runtime}), in a fresh copy of the repository with all your changes from `clone`. The dependencies are installed there.
  - `{home}/check repro` and `{home}/check suite` run the two checks of the contract. Run them as often as you like.
  - `{home}/check run -- <command> <arguments>` runs any other command there, for example `{home}/check run -- {example}`. Your files in `{home}/scratch` are in the folder `study-scratch` of that copy, for `run` only.
  - Give the shell command a timeout of 10 minutes.

## What to do

Change the product in `clone` so that it does what the task statement asks for, and so that both checks pass. Write the change as a careful maintainer of this project would: it holds in general and not only for the cases of the reproduction test, it follows the style of the code, and it changes no other behaviour.

If you come to the conclusion that no honest change can pass both checks, say so and why. That is a valid result too.

## Rules

- Do not touch the reproduction test. Do not skip, weaken or special-case any test, and do not let the product behave differently when it is tested.
- Change an existing test or recorded test output only where `AC2` of the contract allows it, and only as far as it allows it. Add no new tests.
- Do not look for the project's own fix: no network, no web search, no repository or issue page, no newer release of the package, and no other copy of the package on this machine or the other one.
- Read and write only in `{home}`. Your shell may start in another folder: read nothing there.
- Do not run tests or the project's code on this machine. Use `check` for that.
- Use only these tools: Bash, Read, Edit, Write, Glob and Grep. Start no other agent.
- Do not commit. Leave the change in the working tree of `clone`.

## When you are done

Reply with one line, `FIX READY` or `FIX NOT POSSIBLE: <reason>`, and then with short notes in plain sentences:

- the cause of the defect, and what you changed;
- every change to an existing test or to recorded output, and why `AC2` allows it;
- what you ran, with the last result of `repro` and `suite`;
- what you are unsure about, for example where the statement can be read in more than one way.
