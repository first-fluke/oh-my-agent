#!/usr/bin/env bash
# rescore-from-raw.sh — re-aggregate multiaxis-score.json from already-saved
# raw judge outputs (spec-raw.json, visual-judge-raw.json, journey-raw-claude.json).
# Useful when the judge ran successfully but parsing failed.
#
# Usage:
#   ./rescore-from-raw.sh <multiaxis-output-dir> <project-dir> <run-result-json> <harness-id>

set -uo pipefail

[[ $# -eq 4 ]] || { echo "Usage: $0 <multiaxis-dir> <project-dir> <run-json> <harness>" >&2; exit 1; }

OUTPUT_DIR="$1"
HARNESS_ID="$4"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
source "$SCRIPT_DIR/lib.sh"

# Re-extract judges
[[ -f "$OUTPUT_DIR/spec-raw.json" ]] && \
  jq -r '.result // ""' "$OUTPUT_DIR/spec-raw.json" | extract_json > "$OUTPUT_DIR/spec-judge.json"
[[ -f "$OUTPUT_DIR/visual-judge-raw.json" ]] && \
  jq -r '.result // ""' "$OUTPUT_DIR/visual-judge-raw.json" | extract_json > "$OUTPUT_DIR/visual-judge.json"
[[ -f "$OUTPUT_DIR/journey-raw-claude.json" ]] && \
  jq -r '.result // ""' "$OUTPUT_DIR/journey-raw-claude.json" | extract_json > "$OUTPUT_DIR/journey-raw.json"

# Read existing multiaxis-score.json (if any) to preserve auto-axis values,
# then patch in the freshly-extracted judge results.
EXISTING="$OUTPUT_DIR/multiaxis-score.json"
[[ -f "$EXISTING" ]] || { echo "ERROR: $EXISTING not found, can't rescore" >&2; exit 1; }

functional_json="$(jq '.axes.functional.items' "$EXISTING")"
spec_json="$(jq '.axes.spec.items' "$EXISTING")"
visual_json="$(jq '.axes.visual.items' "$EXISTING")"
eng_json="$(jq '.axes.engineering.items' "$EXISTING")"
eff_json="$(jq '.axes.efficiency.items' "$EXISTING")"

# --- patch the judged items ---
if jq -e '."journey-onboard"' "$OUTPUT_DIR/journey-raw.json" >/dev/null 2>&1; then
  functional_json="$(add_journey_items "$functional_json" "$(cat "$OUTPUT_DIR/journey-raw.json")")"
fi
# spec-real-api-bonus is already in spec_json from the previous run
if jq -e '.items["spec-product-concept"]' "$OUTPUT_DIR/spec-judge.json" >/dev/null 2>&1; then
  spec_json="$(add_spec_items "$spec_json" "$(cat "$OUTPUT_DIR/spec-judge.json")")"
fi
if jq -e '.items["visual-anti-patterns"].score' "$OUTPUT_DIR/visual-judge.json" >/dev/null 2>&1; then
  visual_json="$(add_visual_items "$visual_json" "$(cat "$OUTPUT_DIR/visual-judge.json")")"
fi

write_scores "$OUTPUT_DIR" "$HARNESS_ID" "$(jq -r '.package_manager' "$EXISTING")" \
  "$functional_json" "$spec_json" "$visual_json" "$eng_json" "$eff_json"
