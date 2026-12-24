# Pre-Delivery Checklist — oma-slide

Run these after Phase 5 (Review), before delivery. A command or a file proves each point.

## HTML route

- [ ] `oma slide validate --workspace "$DECK_DIR" --output json` passes, or the user approved the surfaced diff after 3 auto-fix iterations; the only `remote_asset_ref` warnings left are font CDN links
- [ ] `grep -L 'class="deck-stage' "$DECK_DIR"/slide-*.html` prints no file: without that frame, `validate` measures the whole page
- [ ] `grep -nE '[0-9](vw|vh)\b' "$DECK_DIR"/slide-*.html` prints nothing: slides are laid out in px
- [ ] `meta.json` has `title`, `style`, `density`, and `speakerNotes`, and its `order[]` names the `slide-NN.html` files in `$DECK_DIR`
- [ ] `viewport-base.css` styles `.deck-nav button:focus-visible`
- [ ] Each slide with Korean, Japanese, or Chinese text links the font that `fixed-stage.md` §7 names
<!-- oma-docs:ignore-start -->
- [ ] `oma slide bundle --workspace "$DECK_DIR"` produced `out/deck.html`, and it opens in a browser
<!-- oma-docs:ignore-end -->

## Native PPTX route (`resources/native-pptx.md`)

Replaces the points above when Phase 0 selected `native-pptx`.

- [ ] The bundle is complete and `python3 "$SKILL_DIR/scripts/attribution_guard.py"` exited 0
- [ ] The upstream final quality gate passed for the selected route
- [ ] The PPTX is under `<project>/exports/`, the project under `.agents/results/slides/<session-id>/`
