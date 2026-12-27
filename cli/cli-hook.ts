// The entry of bin/cli-hook.js, which bin/cli.js asks first for `oma hook …`:
// the hooks that a host starts, and nothing else. One starts on every event of
// an agent, and reading the bundle of the whole CLI took most of its time. What
// cannot be imported from here cannot slow a hook down.
export { runInstalledHook } from "./commands/hook/run.js";
