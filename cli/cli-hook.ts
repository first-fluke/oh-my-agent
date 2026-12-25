#!/usr/bin/env node
// The entry of bin/cli-hook.js, which bin/cli.js loads for `oma hook …`: the
// root program with the hook commands and nothing else. A hook starts on every
// event of an agent, and reading the bundle of the whole CLI took most of its
// time. What cannot be imported from here cannot slow a hook down.
import { registerHook } from "./commands/hook/command.js";
import { createRootProgram, runProgram } from "./root-program.js";

const program = createRootProgram();
registerHook(program);
await runProgram(program);
