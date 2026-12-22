# Shared by score.sh, judge-multi.sh and rescore-from-raw.sh (source it).
# shellcheck shell=bash

SPEC_IDS="spec-product-concept spec-personas spec-journeys spec-feature-list spec-ia spec-ui-direction spec-tech-arch spec-db-schema spec-ai-prompts spec-safety spec-impl-plan spec-starter-code spec-priority-screens"
VISUAL_IDS="visual-anti-patterns visual-child-friendly visual-consistency visual-accessibility"
JOURNEY_IDS="journey-onboard journey-builder journey-ai journey-save journey-gallery"

# Robust JSON extractor — handles plain JSON, ```json fences, and prose
# preceding/following a balanced {...} object. Reads from stdin, writes
# the first valid JSON object to stdout. Returns 1 if none found.
extract_json() {
  node -e '
    (() => {
      const s = require("fs").readFileSync(0, "utf-8");
      try { JSON.parse(s); process.stdout.write(s.trim()); return; } catch(e){}
      const m = s.match(/```(?:json)?\s*\n?([\s\S]*?)\n?```/);
      if (m) { try { JSON.parse(m[1]); process.stdout.write(m[1].trim()); return; } catch(e){} }
      let depth = 0, start = -1, inStr = false, esc = false;
      for (let i = 0; i < s.length; i++) {
        const c = s[i];
        if (esc) { esc = false; continue; }
        if (c === "\\") { esc = true; continue; }
        if (c === "\"") { inStr = !inStr; continue; }
        if (inStr) continue;
        if (c === "{") { if (start < 0) start = i; depth++; }
        else if (c === "}") { depth--; if (depth === 0 && start >= 0) {
          const cand = s.slice(start, i+1);
          try { JSON.parse(cand); process.stdout.write(cand); return; } catch(e) { start = -1; }
        }}
      }
      process.exit(1);
    })();
  ' 2>/dev/null
}

# build_judge_prompts <harness-id> <project-dir> <run-json> <output-dir>
# Sets SPEC_PROMPT and VISUAL_PROMPT. The final message is cut to 8KB to fit.
build_judge_prompts() {
  SPEC_PROMPT="$(cat "$SCRIPT_DIR/judge-spec-prompt.md")"
  SPEC_PROMPT="${SPEC_PROMPT//<harness_id>/$1}"
  SPEC_PROMPT="${SPEC_PROMPT//<project_dir>/$2}"
  SPEC_PROMPT="${SPEC_PROMPT/<final_message>/$(jq -r '.result // ""' "$3" | head -c 8000)}"
  VISUAL_PROMPT="$(cat "$SCRIPT_DIR/judge-visual-prompt.md")"
  VISUAL_PROMPT="${VISUAL_PROMPT//<harness_id>/$1}"
  VISUAL_PROMPT="${VISUAL_PROMPT//<screenshots_glob>/$4/screenshots/*.png}"
}

# run_judge <timeout-seconds> <dir> <prompt> — claude's result JSON on stdout
run_judge() {
  ( cd "$2" && timeout "$1" claude -p "$3" \
      --dangerously-skip-permissions \
      --model claude-opus-4-6 \
      --effort high \
      --output-format json \
      --max-budget-usd 2 \
      --no-session-persistence \
      --setting-sources project,local \
      --add-dir "$2" ) 2>>"$LOG"
}

# add_item <axis-json> <id> <pass> <score> <max> <evidence> — updated axis on stdout
add_item() {
  jq --arg id "$2" --argjson p "$3" --argjson s "$4" --argjson m "$5" --arg e "$6" \
    '. + {($id): {pass:$p, score:$s, max:$m, evidence:$e}}' <<<"$1"
}

# Each add_*_items <axis-json> <judge-json> prints the axis with the judge's items.
add_journey_items() {
  local axis="$1" id max score evidence pass
  for id in $JOURNEY_IDS; do
    max=$(jq -r --arg id "$id" '.axes.functional.items[] | select(.id==$id) | .max' "$SCRIPT_DIR/rubric.json")
    score=$(jq -r --arg id "$id" '.[$id].score // 0' <<<"$2")
    evidence=$(jq -r --arg id "$id" '.[$id].evidence // ""' <<<"$2")
    pass=$(awk -v s="$score" -v m="$max" 'BEGIN{print (s>=m/2)?1:0}')
    axis="$(add_item "$axis" "$id" "$pass" "$score" "$max" "$evidence")"
  done
  echo "$axis"
}

add_spec_items() {
  local axis="$1" id pass evidence
  for id in $SPEC_IDS; do
    pass=$(jq -r --arg id "$id" '.items[$id].pass // 0' <<<"$2" 2>/dev/null)
    evidence=$(jq -r --arg id "$id" '.items[$id].evidence // ""' <<<"$2" 2>/dev/null)
    [[ "$pass" == "1" ]] || pass=0
    axis="$(add_item "$axis" "$id" "$pass" "$pass" 1 "$evidence")"
  done
  echo "$axis"
}

add_visual_items() {
  local axis="$1" id score notes pass
  for id in $VISUAL_IDS; do
    score=$(jq -r --arg id "$id" '.items[$id].score // 0' <<<"$2")
    notes=$(jq -r --arg id "$id" '.items[$id].notes // ""' <<<"$2")
    pass=$(awk -v s="$score" 'BEGIN{print (s>=3)?1:0}')
    axis="$(add_item "$axis" "$id" "$pass" "$score" 5 "$notes")"
  done
  echo "$axis"
}

# write_scores <output-dir> <harness> <pm> <functional> <spec> <visual> <engineering> <efficiency> [judge-runs]
# Writes multiaxis-score.json and multiaxis-summary.json; prints the summary.
write_scores() {
  local score
  score="$(jq -n --arg harness "$2" --arg pm "$3" --argjson runs "${9:-null}" \
    --argjson functional "$4" --argjson spec "$5" --argjson visual "$6" \
    --argjson engineering "$7" --argjson efficiency "$8" '
    def tenth: . * 10 | round / 10;
    def axis: { items: ., total: ([.[].score | tonumber] | add // 0), max: ([.[].max | tonumber] | add // 0) };
    { functional: ($functional|axis), spec: ($spec|axis), visual: ($visual|axis),
      engineering: ($engineering|axis), efficiency: ($efficiency|axis) } as $axes
    | { harness: $harness, package_manager: $pm }
      + (if $runs then { judge_runs_spec_visual: $runs } else {} end)
      + { axes: $axes, total: ([$axes[].total] | add | tenth), max: ([$axes[].max] | add | tenth) }')"
  echo "$score" > "$1/multiaxis-score.json"
  jq 'del(.axes) + { by_axis: (.axes | map_values(.total)) }' <<<"$score" | tee "$1/multiaxis-summary.json"
}
