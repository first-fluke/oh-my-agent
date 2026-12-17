import { describe, expect, it } from "vitest";
import {
  renderMiniMaxStatusLine,
  toHudInput,
} from "../../.agents/hooks/core/hud-minimax.ts";

describe("hud-minimax adapter", () => {
  it("maps an mcode protocol-1 payload onto the HUD input", () => {
    expect(
      toHudInput({
        protocol: 1,
        event: "turn-end",
        session_id: "mvs_1",
        workspace_dir: "/tmp/project",
        model: "MiniMax-M3",
        session_title: "fix build",
      }),
    ).toEqual({
      session_id: "mvs_1",
      model: { display_name: "MiniMax-M3" },
      cwd: "/tmp/project",
      workspace: {
        current_dir: "/tmp/project",
        project_dir: "/tmp/project",
      },
    });
  });

  it("omits fields mcode does not send", () => {
    expect(toHudInput({})).toEqual({});
    expect(toHudInput({ model: "  " })).toEqual({});
  });

  it("renders one [OMA] line with the model", () => {
    const line = renderMiniMaxStatusLine(
      JSON.stringify({ model: "MiniMax-M3", workspace_dir: "/tmp/project" }),
    );
    expect(line).toContain("[OMA]");
    expect(line).toContain("MiniMax-M3");
    expect(line.includes("\n")).toBe(false);
  });

  it("still renders a line for an empty or invalid payload", () => {
    expect(renderMiniMaxStatusLine("")).toContain("[OMA]");
    expect(renderMiniMaxStatusLine("{not json")).toContain("[OMA]");
  });
});
