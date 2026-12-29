// Expected decisions as well as parity: replaying every call cannot pass.
// Warm the session with a real first command, then reuse its exact state.
export function* foreground(pinned) {
  for (const vendor of ["claude", "codex"]) {
    const tool = (event, tool_name, tool_input, expect, extra = {}) => ({
      args: [
        "run",
        "--vendor",
        vendor,
        "--event",
        event,
        "--matcher",
        "Bash|Read|Grep|Glob|Edit|apply_patch",
      ],
      payload: { session_id: "one", cwd: "<project>", tool_name, tool_input, ...extra },
      expect,
    });
    const pre = (...args) => tool("PreToolUse", ...args);
    const post = (...args) => tool("PostToolUse", ...args);
    const bash = (command, expect = "quiet") => pre("Bash", { command }, expect);
    const read = (expect, extra) => post("Read", { file_path: "README.md" }, expect, extra);
    const warm = bash("git status", "node");
    const answer = { answer: "[OMA diagnostic feedback] delivered" };
    const mail = (step, entries) => ({ ...step, work: { mail: entries } });
    const main = { "@": answer };
    yield {
      name: vendor + " foreground",
      shipped: true,
      steps: [
        warm,
        ...[
          "git status --short",
          "git -C src diff --stat",
          "git log -1 --oneline",
          "git ls-files",
          "sed -n '1,30p' cart.ts | head",
          'Get-Content ".\\cart.ts" | Select-Object -First 5',
          "cd src && cat a.ts",
          "echo data > cart.ts",
          "cargo check",
          "python -c 'print(1)'",
          "rg -n total cart.ts",
          "grep -n total cart.ts",
          "gh pr view 1",
        ].map((s) => bash(s)),
        pre("PowerShell", { CommandLine: "Get-Content cart.ts" }, "quiet"),
        pre("Bash", { CommandLine: "git status" }, "quiet", { cwd: "<project>/src" }),
        pre("Grep", { pattern: "total" }, "deny"),
        { ...pre("Grep", {}, pinned ? "deny" : "node"), installed: true },
        pre("Glob", { pattern: "**/*.ts" }, "deny"),
        pre("Grep", {}, "node", { cursor_version: "1" }),
        { ...pre("Grep", {}, "node"), env: { OMA_HOOK_GLOBAL: "1" } },
        { ...pre("Glob", {}, "quiet"), env: { OMA_CODE_INTELLIGENCE_UNAVAILABLE: "1" } },
        { ...pre("Grep", {}, "node"), env: { OMA_CODE_BIN: "missing" } },
        pre("Grep", {}, "node", { cwd: "<project>/src" }),
        bash("rg --files", "deny"),
        bash("rg -n total .", "deny"),
        bash("grep -rn total .", "deny"),
        pre("Grep", { path: "src" }, "node"),
        pre("Glob", { pattern: "src/*.ts" }, "node"),
        ...[
          "git add .env",
          "git stage .env",
          "git commit -a",
          "git merge topic",
          "git push origin main",
          "gh pr merge 1",
          "gh api graphql",
          "git grep total",
          "grep total -r",
          "rg total && echo ok",
          "sh -c 'r\"g\" total'",
          "r\\g total",
          "r\\\ng total",
          "ls; $(rg total)",
          "find . -name x",
          "sudo fd x",
          "cat <<EOF\nrg total\nEOF",
        ].map((s) => bash(s, "node")),
        bash("npm test", process.platform === "win32" ? "quiet" : "node"),
        pre("Edit", { file_path: "README.md" }, "quiet"),
        post("Edit", { file_path: "README.md" }, "quiet"),
        pre("Write", { filePath: "new.rs" }, "quiet"),
        pre("Write", { TargetFile: "new.mts" }, "node"),
        pre("Write", { Path: "new.pyi" }, "node"),
        pre("Write", { notebook_path: "new.jsx" }, "node"),
        pre("MultiEdit", { path: "cart.ts" }, "node"),
        pre("NotebookEdit", { notebook_path: "a.ipynb" }, "quiet"),
        pre("Edit", { file_path: "README.md" }, "node", { agent_type: "qa-reviewer" }),
        pre("apply_patch", { command: "*** Delete File: README.md" }, "node", { agentType: "judge" }),
        pre("apply_patch", { patch: "*** Update File: README.md\n" }, "quiet"),
        pre(
          "apply_patch",
          { command: "*** Update File: README.md\r\n*** Add File: new.py\r\n" },
          "node",
        ),
        pre("Edit", { file_path: "cart.ts" }, "node"),
        { change: "error" },
        post("Edit", { file_path: "cart.ts" }, "node"),
        read("quiet"),
        post("Read", { paths: ["skill://oma-qa"] }, "node"),
        post("Read", { operations: [{ path: ".agents/skills/oma-frontend/SKILL.md" }] }, "node"),
        post("Skill", { skill: "oma-qa" }, "node"),
        post("Bash", { command: "cat .agents/skills/oma-qa/SKILL.md" }, "node"),
        {
          ...post("Bash", { command: "ls" }, "node"),
          args: ["run", "--vendor", vendor, "--event", "PostToolUse", "--background"],
        },
        ...(vendor === "claude"
          ? [tool("PostToolUseFailure", "Edit", { file_path: "README.md" }, "quiet")]
          : []),
      ],
    };
    yield {
      name: vendor + " diagnostic handoff",
      steps: [
        warm,
        mail(pre("Grep", {}, "deny"), main),
        { ...bash("git status", "node"), delivered: true },
        bash("git status"),
        mail(read("quiet"), { "@child": answer }),
        { ...read("node", { agent_id: "child" }), delivered: true },
        read("quiet", { agent_id: "child" }),
        mail(read("node", { agent_id: "child" }), { "@child": { parent: "@", closedAt: Date.now() } }),
        read("quiet", { agent_id: "child" }),
        mail(read("quiet"), { "@": { sent: "hash", stopUntil: 1 } }),
        {
          ...read("quiet"),
          work: { owner: { pid: 1, agents: ["@"] }, waiting: { pid: 2 }, ended: true },
        },
        {
          ...mail(read("node", { sessionId: "two", agent_id: "__proto__" }), { "@__proto__": answer }),
          profile: "24",
          delivered: true,
        },
        {
          ...mail(pre("Read", {}, "node", { session_id: null, conversation_id: "alt" }), main),
          delivered: true,
        },
        { ...mail(pre("Edit", { file_path: "README.md" }, "node"), main), delivered: true },
        {
          ...mail(pre("Bash", { command: "git diff" }, "node"), main),
          delivered: true,
          env: { OMA_DIAGNOSTIC_FEEDBACK: "0" },
        },
        {
          ...mail(read("node", { agent_id: "sub" }), { "@sub": answer }),
          delivered: true,
          profile: "9",
        },
        { ...read("node"), work: "{" },
      ],
    };
    yield {
      name: vendor + " disabled",
      config: "off",
      steps: [
        bash("git status"),
        bash("rg total"),
        pre("Grep", {}, "quiet"),
        pre("Edit", { file_path: "cart.ts" }, "quiet"),
        { ...mail(read("node"), main), delivered: true },
      ],
    };
    yield {
      name: vendor + " layered config",
      layers: [
        ["global", "oma-config.yaml", "providers:\n  code_intelligence: oma-code\n"],
        ["global", "oma-config.local.yaml", "providers:\n  code_intelligence_guard: off\n"],
        [
          "project",
          "oma-config.yaml",
          "scm:\n  merge_invariants:\n    - name: gate\n      base_branches: [main]\n",
        ],
        [
          "project",
          "oma-config.local.yaml",
          "providers:\n  code_intelligence_guard: block\ndiagnostic_feedback:\n  host_diagnostics: true\n",
        ],
      ],
      steps: [
        bash("git diff"),
        pre("Grep", {}, "deny"),
        bash("git merge topic", "node"),
        { ...bash("git status", "node"), env: { OMA_HOST_DIAGNOSTICS: "false" } },
      ],
    };
    for (const file of ["oma-config.local.yaml", "oma-config.cue", "oma-config.local.cue"]) {
      yield {
        name: vendor + " warning " + file,
        steps: [warm, { ...bash("git status", "node"), warning: file, global: file.endsWith(".cue") }],
      };
    }
  }
}
