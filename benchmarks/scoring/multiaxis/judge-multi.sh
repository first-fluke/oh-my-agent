#!/usr/bin/env bash
# judge-multi.sh — re-run spec + visual judges N times and average,
# patch multiaxis-score.json with the averaged values.
#
# Journey judge is NOT re-run (requires live dev server). Functional/
# engineering/efficiency axes are kept as-is (deterministic).
#
# Usage:
#   ./judge-multi.sh <multiaxis-dir> <project-dir> <run-json> <harness-id> <N>
#
#   <multiaxis-dir>  Existing multiaxis output dir (must contain
#                    multiaxis-score.json; existing spec-raw.json and
#                    visual-judge-raw.json are reused as run-1).
#   <project-dir>    Project source root (passed to spec judge as --add-dir).
#   <run-json>       claude -p result JSON (used to extract final_message).
#   <harness-id>     Short id for substitution in prompts.
#   <N>              Total judge runs (existing counts as #1; runs 2..N are new).

set -uo pipefail

[[ $# -eq 5 ]] || { echo "Usage: $0 <multiaxis-dir> <project-dir> <run-json> <harness> <N>" >&2; exit 1; }

OUTPUT_DIR="$(cd "$1" && pwd)"
PROJECT_DIR="$(cd "$2" && pwd)"
RUN_JSON="$3"
HARNESS_ID="$4"
N="$5"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
source "$SCRIPT_DIR/lib.sh"

[[ -f "$OUTPUT_DIR/multiaxis-score.json" ]] || { echo "ERROR: $OUTPUT_DIR/multiaxis-score.json not found" >&2; exit 1; }
[[ -f "$RUN_JSON" ]] || { echo "ERROR: $RUN_JSON not found" >&2; exit 1; }
[[ "$N" =~ ^[0-9]+$ ]] && (( N >= 1 )) || { echo "ERROR: N must be positive int" >&2; exit 1; }

RAW="$OUTPUT_DIR/raw"
LOG="$OUTPUT_DIR/judge-multi.log"
mkdir -p "$RAW"
: > "$LOG"

log() { echo "[$(date +%H:%M:%S)] $*" | tee -a "$LOG" >&2; }

# Seed run-1 from existing single-run outputs
[[ -f "$OUTPUT_DIR/spec-raw.json"        && ! -f "$RAW/spec-1.json"   ]] && cp "$OUTPUT_DIR/spec-raw.json"        "$RAW/spec-1.json"
[[ -f "$OUTPUT_DIR/visual-judge-raw.json" && ! -f "$RAW/visual-1.json" ]] && cp "$OUTPUT_DIR/visual-judge-raw.json" "$RAW/visual-1.json"

build_judge_prompts "$HARNESS_ID" "$PROJECT_DIR" "$RUN_JSON" "$OUTPUT_DIR"

# Make sure screenshots are visible to the visual judge
if [[ ! -d "$OUTPUT_DIR/screenshots" ]] || ! ls "$OUTPUT_DIR/screenshots"/*.png >/dev/null 2>&1; then
  ALT="$(dirname "$(dirname "$OUTPUT_DIR")")/screenshots/$HARNESS_ID"
  if [[ -d "$ALT" ]] && ls "$ALT"/*.png >/dev/null 2>&1; then
    mkdir -p "$OUTPUT_DIR/screenshots"
    cp "$ALT"/*.png "$OUTPUT_DIR/screenshots/" || true
    log "copied screenshots from $ALT"
  fi
fi

for i in $(seq 1 "$N"); do
  if [[ ! -s "$RAW/spec-$i.json" ]]; then
    log "spec round $i/$N..."
    run_judge 240 "$PROJECT_DIR" "$SPEC_PROMPT" > "$RAW/spec-$i.json"
  else
    log "spec round $i/$N — reusing existing"
  fi
  if [[ ! -s "$RAW/visual-$i.json" ]]; then
    log "visual round $i/$N..."
    run_judge 240 "$OUTPUT_DIR" "$VISUAL_PROMPT" > "$RAW/visual-$i.json"
  else
    log "visual round $i/$N — reusing existing"
  fi
done

# Parse each round
for i in $(seq 1 "$N"); do
  jq -r '.result // ""' "$RAW/spec-$i.json"   2>/dev/null | extract_json > "$RAW/spec-$i.parsed.json"   2>/dev/null || echo '{}' > "$RAW/spec-$i.parsed.json"
  jq -r '.result // ""' "$RAW/visual-$i.json" 2>/dev/null | extract_json > "$RAW/visual-$i.parsed.json" 2>/dev/null || echo '{}' > "$RAW/visual-$i.parsed.json"
  [[ -s "$RAW/spec-$i.parsed.json"   ]] || echo '{}' > "$RAW/spec-$i.parsed.json"
  [[ -s "$RAW/visual-$i.parsed.json" ]] || echo '{}' > "$RAW/visual-$i.parsed.json"
done

# Aggregate spec: per item, mean of pass (0/1) across N runs → fractional score in [0,1]
EXISTING="$OUTPUT_DIR/multiaxis-score.json"
spec_avg=$(jq '.axes.spec.items' "$EXISTING")
for id in $SPEC_IDS; do
  total=0
  votes_str=""
  for i in $(seq 1 "$N"); do
    v=$(jq -r --arg id "$id" '.items[$id].pass // 0' "$RAW/spec-$i.parsed.json" 2>/dev/null)
    [[ "$v" =~ ^[01]$ ]] || v=0
    total=$((total + v))
    votes_str+="$v"
  done
  mean=$(awk -v t="$total" -v n="$N" 'BEGIN{printf "%.2f", t/n}')
  pass_flag=$(awk -v m="$mean" 'BEGIN{print (m>=0.5)?1:0}')
  evidence="pass_votes=$votes_str ($total/$N rounds)"
  spec_avg=$(add_item "$spec_avg" "$id" "$pass_flag" "$mean" 1 "$evidence")
done

# Aggregate visual: per item, mean of score (0..5) across N runs
visual_avg=$(jq '.axes.visual.items' "$EXISTING")
for id in $VISUAL_IDS; do
  scores_str=""
  total_f="0"
  for i in $(seq 1 "$N"); do
    v=$(jq -r --arg id "$id" '.items[$id].score // 0' "$RAW/visual-$i.parsed.json" 2>/dev/null)
    [[ "$v" =~ ^[0-9]+(\.[0-9]+)?$ ]] || v=0
    scores_str+="$v "
    total_f=$(awk -v a="$total_f" -v b="$v" 'BEGIN{printf "%.4f", a+b}')
  done
  mean=$(awk -v t="$total_f" -v n="$N" 'BEGIN{printf "%.1f", t/n}')
  pass_flag=$(awk -v m="$mean" 'BEGIN{print (m>=3)?1:0}')
  evidence="scores=[ ${scores_str}] mean=$mean (over $N rounds)"
  visual_avg=$(add_item "$visual_avg" "$id" "$pass_flag" "$mean" 5 "$evidence")
done

items() { jq ".axes.$1.items" "$EXISTING"; }
write_scores "$OUTPUT_DIR" "$HARNESS_ID" "$(jq -r '.package_manager' "$EXISTING")" \
  "$(items functional)" "$spec_avg" "$visual_avg" "$(items engineering)" "$(items efficiency)" "$N"
log "DONE — judge_runs=$N total=$(jq -r '"\(.total)/\(.max)"' "$EXISTING")"
