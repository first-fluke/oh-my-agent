import { describe, expect, it } from "vitest";
import { stampWorkflowWrapper } from "../../test/workflow-wrapper.js";
import { generatedWrapperWorkflow } from "./wrapper-ownership.js";

const routerBody = (name: string): string =>
  `---\nname: ${name}\ndescription: Workflow: ${name}\ndisable-model-invocation: true\n---\n\n# /${name}\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`;
const markedBody = (name: string): string =>
  `---\nname: ${name}\ndescription: Workflow: ${name}\n---\n<!-- oma:generated -->\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n`;
const copilotPrompt = (name: string): string =>
  `---\ndescription: Workflow: ${name}\nmode: agent\n---\n<!-- oma:generated -->\n\nRead and follow [.agents/workflows/${name}.md](../../.agents/workflows/${name}.md) step by step.\n`;
const piPrompt = (name: string): string =>
  `---\ndescription: Workflow: ${name}\n---\n<!-- oma:generated -->\n\nRead and follow \`.agents/workflows/${name}.md\` step by step.\n\nUser request:\n$ARGUMENTS\n`;

describe("generatedWrapperWorkflow", () => {
  it("recognizes signed Pi prompts using native Windows global paths", () => {
    const target = String.raw`C:\Users\tester\.agents\workflows\ralph.md`;
    const body = stampWorkflowWrapper(
      piPrompt("ralph").replace(".agents/workflows/ralph.md", target),
    );
    expect(generatedWrapperWorkflow(body)).toBe(target);
    expect(
      generatedWrapperWorkflow(
        body.replace("description: Workflow: ralph", "description: My policy"),
      ),
    ).toBeUndefined();
  });

  it("stamps LF and CRLF wrappers identically and verifies CRLF checkouts", () => {
    const lf = stampWorkflowWrapper(copilotPrompt("ralph"));
    const crlf = stampWorkflowWrapper(
      copilotPrompt("ralph").replace(/\n/g, "\r\n"),
    );
    const stamp = (text: string) =>
      text.match(/oma:wrapper-sha256=([a-f0-9]{64})/)?.[1];
    expect(stamp(crlf)).toBe(stamp(lf));
    const checkout = lf.replace(/\n/g, "\r\n");
    expect(generatedWrapperWorkflow(checkout)).toBe(
      ".agents/workflows/ralph.md",
    );
    expect(
      generatedWrapperWorkflow(
        checkout.replace("step by step", "step by step, carefully"),
      ),
    ).toBeUndefined();
  });

  it.each([
    ["Claude router", routerBody("ralph")],
    ["marked wrapper", markedBody("ralph")],
    [
      "marked wrapper that only the user starts",
      markedBody("ralph").replace(
        "\n---\n<!--",
        "\ndisable-model-invocation: true\n---\n<!--",
      ),
    ],
    ["Copilot prompt", copilotPrompt("ralph")],
    ["pi prompt", piPrompt("ralph")],
    ["CRLF checkout", routerBody("ralph").replace(/\n/g, "\r\n")],
  ])("recognizes the %s body and names its workflow", (_label, content) => {
    expect(generatedWrapperWorkflow(content)).toBe(
      ".agents/workflows/ralph.md",
    );
  });

  // Routers earlier releases wrote with a YAML-wrapped or a quoted description.
  it.each([
    [
      "orchestrate",
      "Automated CLI-based parallel agent execution that spawns subagents\n  via Gemini CLI, coordinates through MCP Memory, monitors progress, and runs\n  verification",
    ],
    [
      "ralph",
      "Ralph - persistent self-referential execution loop wrapping\n  ultrawork with independent verifier verification",
    ],
    [
      "plan",
      '"PM planning workflow — analyze requirements, select tech stack, decompose into prioritized tasks with dependencies, and define API contracts"',
    ],
  ])(
    "recognizes the shipped %s router while its workflow is gone",
    (name, description) => {
      const router = routerBody(name).replace(`Workflow: ${name}`, description);
      expect(generatedWrapperWorkflow(router, "Today", () => true)).toBe(
        `.agents/workflows/${name}.md`,
      );
      // A workflow that is there can be the user's.
      expect(
        generatedWrapperWorkflow(router, "Today", () => false),
      ).toBeUndefined();
    },
  );

  it.each([
    [
      "an edited description",
      routerBody("ralph").replace("Workflow: ralph", "Our release procedure"),
    ],
    [
      "a changed permission",
      routerBody("ralph").replace(
        "disable-model-invocation: true",
        "disable-model-invocation: false",
      ),
    ],
    [
      "an additional permission",
      markedBody("ralph").replace(
        "name: ralph",
        "allowed-tools: Read\nname: ralph",
      ),
    ],
    ["an added line", `${routerBody("ralph")}\nAlso run the linter.\n`],
    [
      "a changed instruction",
      routerBody("ralph").replace("step by step", "carefully"),
    ],
    ["no frontmatter", "# /ralph\n\nRead and follow `x` step by step.\n"],
    [
      "a heading for another workflow",
      routerBody("ralph").replace("# /ralph", "# /mine"),
    ],
    [
      "a name for another workflow",
      routerBody("ralph").replace("name: ralph", "name: mine"),
    ],
    ["a user skill", "---\nname: ralph\n---\n\n# Ralph\n\nMy own notes.\n"],
  ])("does not claim a file with %s", (_label, content) => {
    expect(generatedWrapperWorkflow(content)).toBeUndefined();
  });
});
