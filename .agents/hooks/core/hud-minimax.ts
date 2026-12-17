#!/usr/bin/env bun
/**
 * oh-my-agent — MiniMax Code (mcode) status-line adapter.
 *
 * mcode's `custom-command` status item runs `tui.customStatusLine.command`
 * and pipes one line of protocol-1 JSON on stdin (snake_case: session_id,
 * workspace_dir, model, session_title, tui_version, event). The real OMA HUD
 * (`hud.ts`) speaks the Claude/agy statusLine payload instead, so this adapter
 * maps one shape onto the other and prints the HUD's single line on stdout.
 *
 * Only the first stdout line is rendered in the default `display: inline`
 * mode, and the HUD already emits exactly one line. Empty output hides the
 * item, so a payload-less run still prints the `[OMA]` label.
 *
 * Fields mcode does not send (context usage, cost, rate limits, git state,
 * subagents, background tasks) are simply absent — the HUD renders only what
 * the vendor provides and never invents usage numbers.
 */

import { buildClaudeStatusline } from "./hud.ts";

/** mcode status command stdin payload (protocol 1). */
export interface MiniMaxStatusInput {
  protocol?: number;
  event?: string;
  session_id?: string;
  workspace_dir?: string;
  model?: string;
  session_title?: string;
  tui_version?: string;
}

/** The payload shape `buildClaudeStatusline` consumes. */
type HudStatuslineInput = Parameters<typeof buildClaudeStatusline>[0];

/**
 * Map an mcode protocol-1 status payload onto the HUD's statusline input.
 * Pure and exported so tests can assert the mapping without spawning bun.
 */
export function toHudInput(status: MiniMaxStatusInput): HudStatuslineInput {
  const input: HudStatuslineInput = {};
  if (typeof status.session_id === "string" && status.session_id.trim()) {
    input.session_id = status.session_id;
  }
  if (typeof status.model === "string" && status.model.trim()) {
    input.model = { display_name: status.model };
  }
  if (typeof status.workspace_dir === "string" && status.workspace_dir.trim()) {
    input.cwd = status.workspace_dir;
    input.workspace = {
      current_dir: status.workspace_dir,
      project_dir: status.workspace_dir,
    };
  }
  return input;
}

const STDIN_TIMEOUT_MS = 800;

async function readStdin(timeoutMs = STDIN_TIMEOUT_MS): Promise<string> {
  const read = (async () => {
    const chunks: Buffer[] = [];
    for await (const chunk of process.stdin) chunks.push(chunk as Buffer);
    return Buffer.concat(chunks).toString("utf-8");
  })();
  let timer: ReturnType<typeof setTimeout> | undefined;
  const timeout = new Promise<string>((resolve) => {
    timer = setTimeout(() => resolve(""), timeoutMs);
  });
  try {
    return await Promise.race([read, timeout]);
  } finally {
    clearTimeout(timer);
  }
}

export function renderMiniMaxStatusLine(raw: string): string {
  let status: MiniMaxStatusInput = {};
  if (raw.trim()) {
    try {
      status = JSON.parse(raw) as MiniMaxStatusInput;
    } catch {
      status = {};
    }
  }
  const line = buildClaudeStatusline(toHudInput(status)).split("\n")[0] ?? "";
  return line.trim();
}

async function main(): Promise<void> {
  let out: string;
  try {
    out = renderMiniMaxStatusLine(await readStdin());
  } catch {
    out = renderMiniMaxStatusLine("");
  }
  if (out) process.stdout.write(`${out}\n`, () => process.exit(0));
  else process.exit(0);
}

if (import.meta.main) {
  void main();
}
