// ─── Constants ────────────────────────────────────────────────────────────────

export const FRAME_W_PX = 1920;
export const FRAME_H_PX = 1080;
/** Sub-pixel tolerance for overflow / overlap detection. */
export const TOLERANCE_PX = 0.5;
/**
 * Point conversion: 1pt = 1/72 inch; at 96dpi → 1px = 0.75pt.
 * Authoring is px at 1920×1080; the validator reports 1440×810pt.
 * (PPTX export is separate: its slides are 13.333in×7.5in = 960×540pt, so
 * 1px = 0.5pt there — see export/text-boxes.ts.)
 */
export const PX_TO_PT = 0.75;

/**
 * Validator hard gate: fail only below 18px. The skill asks for body
 * text of 28px or more (fixed-stage.md §3) — the gap is intentional so
 * captions/labels between 18–27px pass the gate.
 */
export const MIN_FONT_SIZE_PX = 18;
