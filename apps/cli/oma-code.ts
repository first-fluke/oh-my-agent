#!/usr/bin/env node
// The command `oma-code`, which `apps/cli/package.json` puts on the PATH. Hosts start
// `oma-code mcp`: their files are committed and cannot name a place on one
// computer.
import { runOmaCode } from "./io/oma-code-command.ts";

await runOmaCode(process.argv.slice(2));
