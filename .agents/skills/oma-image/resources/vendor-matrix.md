# Vendor Matrix

Reference-image support per vendor (`--reference` / `-r`) is in `invocation.md`.

## Codex

| Field | Value |
|-------|-------|
| Binary | `codex` (npm: `@openai/codex`) |
| Auth | OAuth via `codex login`. Images count toward the usage limits of the ChatGPT plan |
| Health check | `codex login status` output contains "Logged in". The ChatGPT Free plan passes it, but has no image generation |
| Model | Chosen by Codex, not by OMA; the manifest records `codex-internal` |
| Transport | `codex exec --json "<instruction>"` (internal bridge invokes `image_gen` tool; the first JSONL event carries the thread id) |
| Image location | `$CODEX_HOME/generated_images/<thread_id>/*.png` (`CODEX_HOME` defaults to `~/.codex`) → copied to `outDir`. Without a thread id, images new since the run started are taken from the whole folder. |
| Sizes | Any `WxH` passing `size-guard.ts` (each edge ∈ [16, 3840], multiples of 16, aspect 1:3..3:1) or `auto`. Codex's image tool has no option for it: the size is only a hint in the prompt, so the image can come out in another one. |
| Qualities | `low`, `medium`, `high`, `auto`; also only a hint |

Codex requires `--skip-git-repo-check` for invocation inside a git worktree; this is inherited from the upstream `codex-image` skill and is a known dependency of the Codex CLI image path.

## Antigravity

The Antigravity CLI (`agy`) is an agentic CLI that runs against the user's Gemini Code Assist subscription (no separate API key, no per-image charge). Since 1.2.16, it routes native image requests through the built-in `image-generator` subagent; older sessions expose `generate_image` directly. OMA supports both routes and waits for generated image bytes to be saved or copied to the requested target paths. Image model selection remains internal: the prompt has no model hint, the manifest records `"model": "agy-internal"`, and the output filename is `antigravity-<runShortid>.<ext>` with no model segment.

| Field | Value |
|-------|-------|
| Binary | `agy` (Antigravity CLI) |
| Auth | Sign-in via Gemini Code Assist account during `agy install` |
| Health check | `agy --version` exits 0 — **install check only**. Sign-in state is not verified; a signed-out agy passes health and fails at generate time. |
| Model selection | Opaque — chosen by agy's internal agent loop. Not exposed via flags, not recorded as a vendor-side promise. |
| Transport | `agy acp` (Agent Client Protocol) through `oma agent:acp agy --dangerously-skip-permissions --add-dir <outDir> -p "<instruction>"`; the ACP session opens in `<outDir>` (spawn `cwd`) so agy does not inherit a stale workspace context. `--timeout` is enforced by oma: the driver cancels the session and stops agy. |
| Output bytes | Saved directly by agy to absolute paths embedded in the prompt; detected via PNG/JPEG/WebP/GIF magic bytes and renamed accordingly |
| Sizes | Any `WxH` allowed by `size-guard.ts` (each edge ∈ [16, 3840], multiples of 16, aspect 1:3..3:1) or `auto`. The dimension is passed as an advisory hint in the prompt — agy may pick its own internal aspect. |

### Output format gotcha

agy commonly returns JPEG bytes regardless of the requested filename extension. The provider writes to a `.img` placeholder, sniffs the actual format from the first 12 bytes, then renames to `.png` / `.jpg` / `.webp` / `.gif`. The result's `mime` field reflects the sniffed format, not the user's requested extension.

## Pollinations

| Field | Value |
|-------|-------|
| Binary | (none — direct HTTP) |
| Auth | `POLLINATIONS_API_KEY` env var (free key at https://enter.pollinations.ai) |
| Health check | `POLLINATIONS_API_KEY` is set |
| Models | Each image is paid from the pollen balance (1 pollen = $1). Cheapest: `flux` (default, 0.002 pollen per image) and `zimage` (0.004). The others cost about 0.005 to 0.04: `klein`, `kontext`, and, for bought pollen only, `gptimage`, `gptimage-large`, `qwen-image`, `wan-image`, `gpt-image-2`. Select via `--model`. |
| Transport | `POST https://gen.pollinations.ai/v1/images/generations` (OpenAI-compatible), `response_format: b64_json` |
| Sizes | Any `WxH` (non-`WxH` or `auto` falls back to `1024x1024`) |
| Output | PNG or JPEG, sniffed from magic bytes |

When the balance does not pay for the model, the run fails as `invalid-input` (exit 4); the message gives the reason and the cheapest models.

## Strategy Attempt Record

Manifest field `strategy_attempts` is always an array of objects:

```
{ "strategy": "codex-exec-oauth" | "agy-acp" | "pollinations-api",
  "status": "ok" | "skipped" | "failed",
  "reason"?: string,
  "duration_ms"?: number }
```

The last successful strategy also appears on the run as `strategy`.

## Error Classification

| Error kind | Retry policy | Exit code when solo |
|------------|-------------|---------------------|
| `not-installed` | fail (the vendor health check catches this first) | 5 |
| `auth-required` | fail; printed hint tells user how to authenticate | 5 |
| `invalid-input` | fail; surfaces validation problems from the provider | 4 |
| `safety-refused` | short-circuit (no fallback) | 2 |
| `rate-limit` | record attempt as failed | 1 (if no vendor succeeded) |
| `timeout` | record attempt as failed | 6 |
| `network` | `retryable=true` → record; `false` → record | 1 |
| `other` | record | 1 |
