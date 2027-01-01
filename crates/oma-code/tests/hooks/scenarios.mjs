// Each scenario runs in a fresh project. Changes to cart.ts between events
// stand in for the host running a tool. No command in a payload is executed.
import { HOOK_VARIANTS } from "../../../../apps/cli/platform/hooks-composer/variants.ts";
import { withDiagnosticFeedbackHookEvents } from "../../../../apps/cli/platform/hooks-composer/diagnostic-feedback.ts";
import { withLifecycleHookEvents } from "../../../../apps/cli/platform/hooks-composer/lifecycle.ts";
import { withQwenHookEvents } from "../../../../apps/cli/vendors/qwen/hooks.ts";
import {
  STANDALONE_HOOK_SCRIPTS,
  STANDALONE_HOOK_VENDORS,
} from "../../../../packages/hook-core/standalone-hooks.ts";
import { nativeEventToKind } from "../../../../packages/hook-core/adapters.ts";
const hosts = Object.fromEntries(
  Object.values(HOOK_VARIANTS).map((variant) => {
    const { vendor, events } = withLifecycleHookEvents(
      withDiagnosticFeedbackHookEvents(withQwenHookEvents(variant)),
    );
    return [
      vendor,
      Object.fromEntries(
        Object.keys(events).map((event) => [event, nativeEventToKind(vendor, event) ?? "other"]),
      ),
    ];
  }),
);

const bridges = STANDALONE_HOOK_VENDORS;
const scripts = STANDALONE_HOOK_SCRIPTS;

export const CONFIGS = {
  code: "providers:\n  code_intelligence: oma-code\n  semantic_memory: agentmemory\n",
  none: null,
  broken: "providers: [\n",
  invalid: "providers:\n  semantic_memory: other\n",
  schema: "providers:\n  code_intelligence: oma-code\n  honcho:\n    workspace_id: team\n",
  off: "providers:\n  semantic_memory: none\n  code_intelligence_guard: off\ndiagnostic_feedback:\n  enabled: false\nrole_guard:\n  enabled: false\n",
};

// ---- what a host sends
const SHELL = {
  claude: "Bash",
  codex: "Bash",
  qwen: "run_shell_command",
  kiro: "execute_bash",
  grok: "run_terminal_command",
  cursor: "Shell",
  copilot: "bash",
  minimax: "bash",
  antigravity: "run_command",
  kimi: "Shell",
  commandcode: "shell",
  qoder: "Bash",
};
const EDIT = {
  claude: "Edit",
  codex: "apply_patch",
  qwen: "edit",
  kiro: "fs_write",
  grok: "search_replace",
  cursor: "Write",
  copilot: "edit",
  minimax: "edit",
  antigravity: "replace_file_content",
  kimi: "StrReplaceFile",
  commandcode: "edit",
  qoder: "Edit",
};
const tool = (vendor, name, input) =>
  vendor === "antigravity"
    ? { toolCall: { name, args: input } }
    : vendor === "copilot"
      ? { toolName: name, toolArgs: JSON.stringify(input) }
      : vendor === "grok"
        ? { toolName: name, toolInput: input }
        : { tool_name: name, tool_input: input };
export const shell = (vendor, command) =>
  tool(
    vendor,
    SHELL[vendor] ?? "bash",
    vendor === "antigravity" ? { CommandLine: command } : { command },
  );
const edit = (vendor, file) =>
  vendor === "codex"
    ? tool(vendor, "apply_patch", { patch: `*** Update File: ${file}\n` })
    : tool(vendor, EDIT[vendor] ?? "edit", {
        file_path: `<project>/${file}`,
        path: `<project>/${file}`,
        old_string: "a",
        new_string: "b",
      });
const change = (text) => ({ change: text });

export function* scenarios() {
  const say =
    (vendor, args, event) =>
    (fields, extra = {}) => ({
      args,
      payload: {
        session_id: "one",
        hook_event_name: event,
        cwd: "<project>",
        ...(vendor === "cursor" ? { conversation_id: "one", workspace_roots: ["<project>"] } : {}),
        ...fields,
      },
      ...extra,
    });
  for (const [vendor, events] of Object.entries(hosts)) {
    const step = (event) => say(vendor, ["run", "--vendor", vendor, "--event", event], event);
    const preEvent = Object.keys(events).find((name) => events[name] === "pre_tool");
    for (const [event, kind] of Object.entries(events)) {
      const now = step(event),
        before = step(preEvent);
      const name = `${vendor} ${event}`;
      const typical = [];
      if (kind === "prompt") {
        yield {
          name: `${name} hello`,
          steps: [now({ prompt: "hello" }), now({ prompt: "hello again" })],
        };
        yield { name: `${name} workflow`, steps: [now({ prompt: "ultrawork this" })] };
        yield {
          name: `${name} skill`,
          steps: [
            now({ prompt: "Build a React component for the login page with the frontend skill" }),
          ],
        };
        yield {
          name: `${name} start`,
          steps: [now({ source: "startup" }), now({ source: "compact" })],
        };
        typical.push(now({ prompt: "ultrawork this" }));
      }
      if (kind === "pre_tool") {
        for (const command of [
          "ls",
          "rg total",
          "rg total && npm test",
          "git add .env",
          "npm test",
          "git commit -m 'feat: x'",
          "echo $'a' > b.ts",
        ])
          yield { name: `${name} ${command}`, steps: [now(shell(vendor, command))] };
        yield {
          name: `${name} grep tool`,
          steps: [
            now(
              tool(vendor, vendor === "copilot" || vendor === "minimax" ? "grep" : "Grep", {
                pattern: "total",
              }),
            ),
          ],
        };
        yield {
          name: `${name} role`,
          steps: [
            now({
              ...edit(vendor, "cart.ts"),
              agent_type: "qa-reviewer",
              agentType: "qa-reviewer",
              agent_id: "a1",
            }),
          ],
        };
        typical.push(now(shell(vendor, "rg total")), now(shell(vendor, "git add .env")));
      }
      if (kind === "post_tool") {
        yield {
          name: `${name} make`,
          steps: [
            before(shell(vendor, "make")),
            change("make"),
            now(shell(vendor, "make")),
            before(shell(vendor, "make")),
            now(shell(vendor, "make")),
          ],
        };
        yield {
          name: `${name} make after ls`,
          steps: [before(shell(vendor, "ls")), change("make"), now(shell(vendor, "make"))],
        };
        yield {
          name: `${name} READS`,
          steps: [
            before(shell(vendor, "make")),
            now(shell(vendor, "make")),
            before(shell(vendor, "ls")),
            change("somebody"),
            now(shell(vendor, "ls")),
            before(shell(vendor, "make")),
            now(shell(vendor, "make")),
          ],
        };
        yield {
          name: `${name} edit`,
          steps: [
            before(edit(vendor, "cart.ts")),
            change("edit"),
            now({ ...edit(vendor, "cart.ts"), tool_response: { success: true } }),
          ],
        };
        yield {
          name: `${name} skill`,
          steps: [
            now(
              tool(vendor, vendor === "minimax" ? "read" : "Read", {
                file_path: "<project>/.agents/skills/oma-frontend/SKILL.md",
              }),
            ),
            now(tool(vendor, "Skill", { skill: "oma-frontend" })),
          ],
        };
        typical.push(before(shell(vendor, "make")), change("make"), now(shell(vendor, "make")));
      }
      if (kind === "stop") {
        yield {
          name: `${name} with a workflow`,
          workflow: true,
          steps: [
            now({}),
            now({ last_assistant_message: "workflow done", response: "workflow done" }),
          ],
        };
        yield { name: `${name} without`, steps: [now({})] };
        typical.push(now({}));
      }
      if (kind === "other") {
        yield {
          name: `${name}`,
          steps: [
            now({
              agent_id: "a1",
              agent_type: "qa-reviewer",
              parent_session_id: "one",
              transcript_path: "<project>/none.jsonl",
            }),
          ],
        };
        typical.push(now({ agent_id: "a1", agent_type: "qa-reviewer" }));
      }
      yield {
        name: `${name} raw`,
        workflow: true,
        steps: ["", "null", "garbage", "[]", "{}"].map((raw) => ({ args: now({}).args, raw })),
      };
      const without = (one) => {
        if (!one.payload) return one;
        const { cwd, workspace_roots, ...payload } = one.payload;
        return { ...one, payload };
      };
      yield { name: `${name} without a folder`, workflow: true, steps: typical.map(without) };
      yield {
        name: `${name} from src`,
        workflow: true,
        steps: typical.map((one) =>
          one.payload
            ? { ...one, cwd: "src", payload: { ...one.payload, cwd: "<project>/src" } }
            : one,
        ),
      };
      if (["claude", "codex", "qwen", "cursor", "minimax"].includes(vendor))
        for (const config of Object.keys(CONFIGS))
          if (config !== "code")
            yield { name: `${name} config ${config}`, config, workflow: true, steps: typical };
    }
  }
  const forKind = { prompt: { prompt: "ultrawork this" }, stop: {} };
  for (const vendor of bridges) {
    for (const event of ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop"]) {
      const now = say(vendor, ["run", "--vendor", vendor, "--event", event, "--raw"], event);
      const fields =
        event === "Stop"
          ? [{}]
          : event.endsWith("ToolUse")
            ? [
                { tool_name: "bash", tool_input: { command: "git add .env" } },
                { tool_name: "bash", tool_input: { command: "npm test" } },
              ]
            : [{ prompt: "ultrawork this", source: "startup" }];
      yield {
        name: `${vendor} ${event} --raw`,
        workflow: event === "Stop",
        steps: fields.map((one) => now(one)),
      };
      yield {
        name: `${vendor} ${event} --raw without json`,
        steps: ["", "garbage"].map((raw) => ({ args: now({}).args, raw })),
      };
    }
    for (const [script, kinds] of Object.entries(scripts)) {
      const now = say(vendor, ["script", "--vendor", vendor, "--script", script], kinds[0]);
      const fields = forKind[kinds[0]]
        ? [forKind[kinds[0]]]
        : [shell(vendor, "git add .env"), shell(vendor, "rg total"), shell(vendor, "npm test")];
      yield {
        name: `${vendor} script ${script}`,
        workflow: kinds[0] === "stop",
        steps: fields.map((one) => now(one)),
      };
    }
  }
}
