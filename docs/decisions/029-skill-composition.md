<a id="16개-상위-스킬-구성-트리"></a>

# Composition of the 16 top-level skills

Status: This document records the source skill definitions. It distinguishes selected integrations from verified installation and execution.

As of 2026-10-27

<a id="읽는-방법"></a>

## How to read the trees

Each tree lists the subordinate skills, CLI tools, MCP connections and local specifications a top-level skill actually uses. APIs and host features have separate branches. Branch order carries no execution semantics. Use `conditional` and `optional` connections only for the relevant tasks.

- `skills` distinguishes reading and following instructions (`load-and-follow`) from transferring work (`handoff`). Neither implies launching a separate agent. Related links and redirects for out-of-scope requests are omitted.
- `CLI` lists commands, runtimes and external engines invoked.
- `MCP` lists servers and capabilities used directly. Connections through another skill are marked indirect.
- `OMA-owned specs` covers input and output contracts, routing criteria, profiles and validation rules maintained by OMA, including Markdown conventions.
- `API / host` covers external APIs and host tools used outside MCP.
- `capabilities` uses the transport configured by the project, which may or may not be MCP.

`none declared` means the current skill definition declares no connection. It says nothing about installation, authentication, reachability or execution quality. Distinguish ownership of external standards from OMA’s local compatibility rules.

The source lives in `.agents/skills/`. The evidence links below resolve relative to this document and point to corresponding files in the generated portable distribution under `skills/`. Keep the source and distribution in sync.

## oma-market

Sources: [SKILL.md](../../skills/oma-market/SKILL.md), [intent classification](../../skills/oma-market/resources/intent-rules.md), [output rules](../../skills/oma-market/resources/output-laws.md).

```text
oma-market
├── skills
│   └── last30days upstream SKILL.md: load-and-follow contract
├── CLI
│   ├── oma market resolve / run / update / detect-trap
│   └── resolved upstream Python entrypoint
├── MCP
│   └── none declared
└── OMA-owned specs
    ├── intent-rules.md: pain / trend / competitor / discovery
    ├── frameworks/: selected analysis framework
    └── output-laws.md / checklist.md: brief and evidence checks
```

Follow the upstream skill for research procedures and the default output contract. The CLI runs the Python engine without dispatching another agent. OMA manages intent selection, analytical frameworks and result validation. With user consent, `oma market update` installs a version reviewed by OMA.

## oma-search

Sources: [SKILL.md](../../skills/oma-search/SKILL.md), [execution paths](../../skills/oma-search/resources/execution-protocol.md), [source provenance](../../skills/oma-search/resources/source-provenance.md), [provider configuration](../capability-providers.md).

```text
oma-search
├── skills
│   └── none delegated in the current scope
├── CLI
│   ├── bun x ctx7 library / docs: Context7 documentation lookup
│   ├── oma search providers / web: registered provider selection
│   ├── oma search code / gh / glab: remote code
│   └── oma search fetch: known-URL retrieval
├── MCP
│   └── none declared
├── API / host
│   ├── native runtime web search and page retrieval
│   └── Brave Search / Exa Search: selected API provider
├── capabilities
│   └── configured code intelligence: direct local-code handoff
└── OMA-owned specs
    ├── intent-rules.md: route selection
    ├── execution-protocol.md: selected-channel invocation
    └── source-provenance.md: provenance and inspected evidence
```

Choose `docs`, `web`, `code` or `fetch` based on the request and inputs. Search the web with the configured native, Brave or Exa provider. Retrieve known URLs separately. Hand local code directly to the configured code navigation tool. Record sources, original material inspected and evidence in ordinary results. Numeric domain scores are optional diagnostics. Registration or a key alone cannot confirm a successful API call.

## oma-scholar

Sources: [SKILL.md](../../skills/oma-scholar/SKILL.md), [sidecar specification](../../skills/oma-scholar/resources/sidecar-spec.md), [API endpoints](../../skills/oma-scholar/resources/api-endpoints.md).

```text
oma-scholar
├── skills
│   └── none delegated in the current scope
├── CLI
│   └── oma scholar search / resolve / get / lint
├── MCP
│   └── none declared
├── API / host
│   └── Knows / OpenAlex / Semantic Scholar
└── OMA-owned specs
    ├── sidecar-spec.md: local production-compatibility profile
    ├── api-endpoints.md / fallback-providers.md
    └── execution-protocol.md / checklist.md
```

Knows owns the upstream `.knows.yaml` specification. OMA maintains compatibility and integration rules for local generation and linting. Passing local lint does not establish full upstream schema compliance.

## oma-pdf

Sources: [SKILL.md](../../skills/oma-pdf/SKILL.md), [conversion procedure](../../skills/oma-pdf/resources/execution-protocol.md).

```text
oma-pdf
├── skills
│   └── none delegated in the current scope
├── CLI
│   ├── uvx opendataloader-pdf (Java 11+)
│   └── opendataloader-pdf-hybrid: optional OCR / hybrid path
├── MCP
│   └── none declared
└── OMA-owned specs
    ├── execution-protocol.md: text / tagged / OCR routing
    ├── config/pdf-config.yaml: shipped defaults
    └── extraction structure and output checks in SKILL.md
```

The current scope is PDF extraction. OMA selects plain, structure-aware or OCR conversion and checks the result. Hybrid runs use the console script from `opendataloader-pdf[hybrid]`.

## oma-hwp

Sources: [SKILL.md](../../skills/oma-hwp/SKILL.md), [conversion procedure](../../skills/oma-hwp/resources/execution-protocol.md).

```text
oma-hwp
├── skills
│   └── none delegated in the current scope
├── CLI
│   └── bunx kordoc@latest: extraction with GFM tables and built-in OCR; or configured pinned version
├── MCP
│   └── none declared
└── OMA-owned specs
    ├── execution-protocol.md: format and output selection
    └── troubleshooting.md / config/hwp-config.yaml
```

The external kordoc engine performs conversion without OMA postprocessing. Other kordoc formats, creation and editing features remain outside this top-level skill’s scope.

## oma-design

Sources: [SKILL.md](../../skills/oma-design/SKILL.md), [external skill selection](../../skills/oma-design/resources/external-design-skills.md), [execution contract](../../skills/oma-design/resources/execution-protocol.md), [DESIGN.md specification](../../skills/oma-design/resources/design-md-spec.md), [candidate review](../design-skill-candidates.md).

```text
oma-design
├── skills
│   ├── dammyjay93/interface-design@interface-design: conditional admin / SaaS / internal tool direction and recommended post-implementation design-review
│   ├── Leonxlnx/taste-skill@design-taste-frontend: conditional other web art direction
│   ├── pbakaus/impeccable@impeccable: conditional selected critique / audit / polish / extract / document
│   ├── oma-frontend / oma-mobile: platform-specific implementation handoff
│   └── oma-image: conditional original visual assets
├── CLI
│   ├── bunx skills use <selected repository>@<skill>: catalog fallback, without --agent
│   ├── selected upstream launcher: only when the operation requires its runtime
│   └── getdesign: optional, requested reference data
├── MCP
│   └── Stitch: optional, requested design-source operation
├── OMA-owned specs
│   ├── external-design-skills.md: task selection and complete support-directory loading
│   ├── product-interface-review.md: advisory frontend handoff, review scope and evidence status
│   ├── data-grid.md: alignment, filter toolbar, and row rules passed with grid briefs
│   ├── DESIGN.md / .design-context.md / semantic token contracts
│   ├── brand, content, URLs, analytics, CJK and accessibility constraints
│   ├── shared ui-interaction-quality.md: adopted motion / interaction acceptance rules
│   └── affected-result verification and platform handoff
└── Upstream-owned specs
    ├── selected SKILL.md and operation references
    └── visual methods, scripts, launchers and their runtime requirements
```

Select one provider for the task and follow its instructions and support files. Prefer Interface Design for admin screens, dashboards, SaaS products and internal tools, both for direction and for reviewing hierarchy, density, consistency and finish after implementation. Frontend recommends design-review after implementation. Require it for completion only if the user requests an approval gate. Use Taste for other new web directions and approved redesigns. Use the relevant Impeccable operation for other existing UI critiques, accessibility and technical audits, polish and extraction. Documenting existing decisions or mapping them to token contracts can proceed without an external provider.

Supply canonical `DESIGN.md` decisions as the `.interface-design/system.md` context that Interface Design expects. Read any existing upstream document as project input, record conflicts and apply approved changes to `DESIGN.md`. No additional permanent document or plugin command installation is required. For design-review, read `.claude/commands/design-review.md` and the necessary support files from the same upstream revision. Loading instructions alone does not register a slash command.

Leave general typography, color, spacing, motion and lists of visual prohibitions upstream. OMA preserves project branding, facts, language, scope, output contracts and verification evidence. Hand implementation to the platform skill that preserves the existing stack. Loading instructions excludes external installers, hooks, engine downloads and separate agents. Current user instructions and execution policy take precedence over provider build requirements and repeated confirmations.

CanvasUI, Scroll World and GSAP connect through the frontend paths below. The shared interaction quality rules incorporate selected principles from Emil’s task guides. Hallmark, Magic UI and OpenDesign remain on the [review list](../design-skill-candidates.md). Checking the complete support bundle is separate from generating UI and running browser and accessibility checks.

## oma-frontend

Sources: [SKILL.md](../../skills/oma-frontend/SKILL.md), [conditional implementation extensions](../../skills/oma-frontend/resources/specialized-visual-implementation.md), [shared interaction quality](../../skills/_shared/ui-interaction-quality.md).

```text
oma-frontend
├── fixed project stack
│   └── existing React / Next.js / Angular, tokens, primitives, state and i18n
├── conditional implementation extensions
│   ├── CanvasUI: selected component / framework / renderer from its registry
│   ├── oso95/scroll-world@scroll-world: requested video-scroll scene and complete support bundle
│   └── greensock/gsap-skills: selected GSAP API / framework skill subset
├── skills
│   ├── oma-image / oma-video: conditional scroll-scene assets
│   └── oma-design: project visual contract and recommended product-interface review after substantial admin / dashboard / internal-tool changes
└── OMA-owned specs
    ├── specialized-visual-implementation.md: eligibility, acquisition and runtime checks
    ├── shared ui-interaction-quality.md: adopted Emil-derived functional principles
    └── existing frontend stack, lifecycle, accessibility and verification rules
```

These three paths extend implementation of an approved design. Read the registry or skill bundle only when its feature is selected. These extensions operate independently of the single visual direction provider and preserve the existing stack and default animation choices. Read shared interaction rules only for relevant work. Leave Emil’s full bundle and library recommendations out of default instructions.

## oma-image

Sources: [SKILL.md](../../skills/oma-image/SKILL.md), [invocation contract](../../skills/oma-image/resources/invocation.md). `oma image doctor` reports provider capabilities and cost per image.

```text
oma-image
├── skills
│   └── none delegated in the current scope
├── CLI
│   ├── oma image generate / edit / doctor / vendor list
│   └── codex exec / agy: conditional provider subprocesses
├── MCP
│   └── none declared
├── API / host
│   └── Pollinations HTTP; native image tools through provider subprocesses
└── OMA-owned specs
    ├── invocation.md
    ├── prompt-tips.md / checklist.md
    └── image config and output manifest contract
```

The OMA image CLI handles provider connections. Gemini runs through Antigravity (`agy`, Gemini Code Assist), with no direct Gemini API or CLI path. The current definition neither installs nor invokes a separate external image skill.

## oma-voice

Sources: [SKILL.md](../../skills/oma-voice/SKILL.md), [audio processing](../../skills/oma-voice/resources/audio-processing.md), [VoiceStudio backend](../../skills/oma-voice/resources/voicestudio.md), [upstream VoiceStudio](https://github.com/debpalash/VoiceStudio).

```text
oma-voice
├── skills
│   └── debpalash/VoiceStudio@voicestudio: conditional VoiceStudio backend
├── CLI
│   ├── oma voice say / transcribe: speech files and transcripts, Voicebox or VoiceStudio
│   ├── bunx skills use debpalash/VoiceStudio@voicestudio: catalog fallback
│   └── ffmpeg / ffprobe: existing-audio processing
├── MCP
│   ├── Voicebox: spoken notification / profile discovery, design and cloning
│   └── VoiceStudio: optional already-connected, discovered tool surface
├── API / host
│   └── Voicebox REST: model status before a notification
└── OMA-owned specs
    ├── audio-processing.md / voice-matrix.md / prompt-tips.md
    ├── voicestudio.md: what differs on VoiceStudio, routing, consent
    ├── config/voice-config.yaml
    └── audio and transcript manifest contracts
```

Select `voice.backend` (`auto`, `voicebox` or `voicestudio`). `auto` tries Voicebox first and uses VoiceStudio if Voicebox is off. Explicit choices never fall back. The upstream `voicestudio` skill owns VoiceStudio endpoints, authentication, cloning and dubbing procedures. OMA manages mode, duration limits, output paths, the manifest and consent for cloning and model downloads. `oma voice` and the oma-video narration provider share backend clients and configuration.

Existing audio can be processed without Voicebox. Keep TTS and STT separate from file processing. Resolve MCP tool names through actual discovery.

## oma-video

Sources: [SKILL.md](../../skills/oma-video/SKILL.md), [existing video processing](../../skills/oma-video/resources/existing-media.md), [sound effects and listening](../../skills/oma-video/resources/sound-design.md), [script specification](../../skills/oma-video/resources/script-schema.md), [upstream ffmpeg-skill](https://github.com/kajisho5/ffmpeg-skill), [upstream earshot](https://github.com/Leonxlnx/earshot).

```text
oma-video
├── skills
│   ├── kajisho5/ffmpeg-skill: conditional supplied / rendered-video processing
│   ├── Leonxlnx/earshot@earshot: conditional bank SFX / kit and audio listening
│   ├── Leonxlnx/earshot@real-sound: conditional licensed-recording soundtrack
│   ├── oma-image: conditional stills / diagrams
│   ├── oma-slide: conditional explainer frames
│   ├── oma-voice: conditional transcription / TTS / duration fitting
│   └── oma-translation: conditional spoken-text translation
├── CLI
│   ├── bunx skills use kajisho5/ffmpeg-skill@ffmpeg-skill: catalog fallback
│   ├── bunx skills use Leonxlnx/earshot@earshot / @real-sound: catalog fallback
│   ├── earshot runtime (resolved checkout / PATH / EARSHOT_PYTHON): sfx, kit, timeline, sheet, critique
│   ├── python3 <support_dir>/scripts/<selected>.py: upstream operations
│   ├── oma video generate / compose / render / doctor / provider list
│   ├── selected HyperFrames / MPT compositor toolchain
│   └── ffmpeg / ffprobe: upstream runtime and OMA render validation
├── MCP
│   ├── ffmpeg-skill: optional already-connected, discovered tool surface
│   ├── earshot: optional already-connected, discovered tool surface
│   └── Voicebox / VoiceStudio: indirect through oma-voice (voice.backend)
├── API / host
│   └── selected asset providers; host vision for actual extracted images
├── OMA-owned specs
│   ├── script-schema.md: creation script input
│   ├── script.json / timing.json / render-spec.json / manifest.json contracts
│   ├── existing-media.md: routing, source timeline, vision and speech intent
│   ├── sound-design.md: earshot routing, cue times, composition placement, listening evidence
│   ├── motion-principles.md: scene cast, motion, text, narration sync, diagram rules
│   ├── vendor-matrix.md: creation providers
│   └── hyperframes-authoring/: creation composition rules
└── Upstream-owned specs
    ├── SKILL.md: mechanical editing and probe / check / look workflow
    ├── earshot SKILL.md / real-sound SKILL.md: sound bank, kit schema, levels, listening loops
    ├── scripts/ and complete _common/ package: flags and execution contract
    └── templates/ and project.json: upstream edit format
```

For supplied or rendered video, prefer `ffmpeg-skill` from the runtime catalog. If missing or incomplete, run `bunx skills use` without `--agent` and use all returned instructions and support directories. Keep Python scripts, all of `_common/`, `templates/`, `references/` and `package.json` together outside OMA. Use connected MCP tools only as discovered.

OMA manages evidence for source PTS, VFR and A/V offsets, sampling definitions, visual interpretation, edits informed by speech and amplitude, and a shared timeline for captions and dubbing. Record limitations when upstream lacks exact frame or PTS evidence. Never infer exact PTS from contact sheet times or nominal FPS. Keep voice-only work in `oma-voice`.

Route supported effects, sound design and video listening tasks to earshot. Use the `earshot` skill’s built-in `sfx`/`kit` bank for generated video, `real-sound` for actual recordings and `timeline`/`sheet`/`critique` for sync and loudness review. Prefer the runtime catalog, then `bunx skills use`. Install the earshot Python runtime only with user consent. OMA sets cue times in the render spec and composition, places HyperFrames `<audio>` using measured sync points from `kit.lock.json` and reports measurements. The CLI manifest omits effect takes, so retain `cues.json`, `kit.json` and `kit.lock.json` for provenance.

Generate new video with the existing OMA CLI and asset bus. OMA `render-spec.json` and upstream `project.json` have separate contracts. Keep external scripts, flags, templates and verification cookbooks upstream. Within any user-specified output format, report actual probe/check/look evidence and gaps.

Check the generation dependencies in the [generation procedure](../../skills/oma-video/resources/execution-protocol.md) against deferred entries in the [provider matrix](../../skills/oma-video/resources/vendor-matrix.md) and actual installation and operation. Do not list Pexels, Pixelle, Cap, Strudel or `oma-captions` as installed or complete subordinate skills. HyperFrames and MPT are configurable compositor paths with no installation guarantee.

## oma-slide

Sources: [SKILL.md](../../skills/oma-slide/SKILL.md), [stage specification](../../skills/oma-slide/resources/fixed-stage.md), [Canva integration](../../skills/oma-slide/resources/canva-integration.md), [native PPTX route](../../skills/oma-slide/resources/native-pptx.md), [upstream ppt-master](https://github.com/hugohe3/ppt-master).

```text
oma-slide
├── skills
│   ├── hugohe3/ppt-master: conditional native-pptx route (load-and-follow)
│   ├── oma-image: conditional generated-image assets; upstream Path B on the native-pptx route
│   └── oma-hwp / oma-pdf: optional native-pptx source pre-conversion
├── CLI
│   ├── oma slide: create / validate / preview / bundle / export / style
│   ├── bunx skills use hugohe3/ppt-master@ppt-master: catalog fallback
│   ├── python3 <support_dir>/scripts/<selected>.py: upstream operations
│   └── uv venv / uv pip install -r <support_dir>/requirements.txt: consented only
├── MCP
│   ├── Canva: optional import / export
│   └── chrome-devtools: optional aesthetic screenshot review
├── API / host
│   ├── remote style templates: conditional design.md retrieval
│   └── font CDN resources: conditional validation / export access
├── OMA-owned specs
│   ├── fixed-stage.md: 1920 x 1080 and validator contract
│   ├── generation-protocol.md: route selection / design-doctrine.md
│   ├── style-presets.md / selection-index.json / animation-patterns.md
│   ├── native-pptx.md: upstream loading, substitutions, delivery
│   └── canva-integration.md / checklist.md
└── Upstream-owned specs (native-pptx)
    ├── SKILL.md / workflows/routing.md: routes, BLOCKING gates, Confirm UI
    ├── workflows/ and references/: route procedures and authoring rules
    ├── scripts/: SVG → DrawingML export, quality checks, attribution guard
    └── templates/: brand / style / layout / deck / chart / icon catalogs
```

External presets are vendored resources. They imply no runtime installation or invocation of the original skill. Canva and visual review tools are optional.

Route editable PPTX, existing PPTX edits, document conversion to decks, template creation and narrated decks to `native-pptx`. Prefer `ppt-master` in the runtime catalog. If missing or incomplete, run `bunx skills use` without `--agent` and use the complete instructions and support directories returned. Keep `scripts/`, `workflows/`, `references/`, `templates/`, `LICENSE` and `SPONSORS*` together without modifying or vendoring them in OMA. Run only after the upstream attribution guard passes.

OMA manages only routing, substitutions for the interpreter, `init --dir`, image paths and source preprocessing, and the handoff summary. Record AI images as upstream Path B (host-native) and generate them with `oma-image`. Install Python packages only with user consent. Upstream owns all other procedures and gates.

## oma-explanation

Sources: [SKILL.md](../../skills/oma-explanation/SKILL.md), [draft specification](../../skills/oma-explanation/resources/draft-format.md), [HTML contract](../../skills/oma-explanation/resources/html-contract.md), [Understand-Anything route](../../skills/oma-explanation/resources/understand-anything.md), [upstream Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

```text
oma-explanation
├── skills
│   ├── KnowifyLab/Understand-Anything (understand*): conditional knowledge-graph route (load-and-follow)
│   └── tt-a1i/archify@archify: optional opt-in interactive diagram sidecar (load-and-follow)
├── CLI
│   ├── oma explain render / lint / components / patch / validate
│   ├── bunx skills use https://github.com/KnowifyLab/Understand-Anything/tree/main/understand-anything-plugin/skills/<skill>: catalog fallback
│   ├── bunx skills use tt-a1i/archify@archify: catalog fallback for opt-in archify sidecar
│   └── git / gh: conditional change and PR input
├── MCP
│   └── @understand-anything/mcp: optional already-connected read-only graph query / dashboard surface
├── capabilities
│   └── configured code intelligence: conditional, transport-dependent
├── OMA-owned specs
│   ├── draft-format.md: Markdown input language
│   ├── document-structure.md: explanation content
│   ├── html-contract.md: validation and secret gates
│   ├── html-by-hand.md: standalone output rules for hand-written HTML
│   ├── understand-anything.md: route selection, PLUGIN_ROOT/MCP resolution, consent gates, delivery
│   └── shared diagram-engine.md: optional archify sidecar skill protocol
└── Upstream-owned specs (understand-anything / archify)
    ├── understand-anything-plugin/skills/understand*: multi-agent analysis, chat, diff overlay, explain, onboard, domain, wiki, dashboard
    ├── understand-anything-plugin/agents/: analysis and review subagent definitions
    ├── packages/core / packages/dashboard / packages/viewer: static analysis, graph schema, and loopback dashboard
    └── archify SKILL.md / schemas/ / bin/archify.mjs: opt-in interactive diagram sidecar
```

Default to a single offline HTML guide (`oma explain render`). Drafting and rendering have separate roles. Use archify only by request. Route whole-codebase knowledge graphs, interactive dashboards, onboarding guides and tours, business domain flows, Karpathy-style LLM wiki graphs and requests for queries, deep explanations or diff impact overlays using an existing `.ua/knowledge-graph.json` to `understand-anything`. Record the `explain.route-selection` decision.

Check the runtime catalog and existing plugin locations (`CLAUDE_PLUGIN_ROOT`, `~/.understand-anything-plugin`, `~/.understand-anything/repo/understand-anything-plugin`, etc.) first. If absent, read instructions via `bunx skills use` without `--agent`. Graph generation, dashboard, domain, wiki and Figma tasks require the full `PLUGIN_ROOT` (`agents/`, `packages/core`, `packages/dashboard`). Substitute `bun`/`bunx` for package installation, builds and viewer launch. Obtain consent before cloning or installing plugins, building with `bun` or downloading a release viewer. Keep the dashboard on `127.0.0.1` loopback with the `?token=` URL. Offer the default HTML guide if installation or building is declined or unavailable.

## oma-recap

Sources: [SKILL.md](../../skills/oma-recap/SKILL.md), [output format](../../skills/oma-recap/resources/output-formats.md).

```text
oma-recap
├── skills
│   └── none delegated in the current scope
├── CLI
│   ├── oma recap --json: normalized conversation history
│   └── jq: conditional Claude-history fallback
├── MCP
│   └── none declared
└── OMA-owned specs
    ├── date / timezone / window resolution in SKILL.md
    ├── without-cli.md: Claude-history fallback
    ├── output-formats.md: daily and multi-day summaries
    └── requested / in-progress / completed evidence rules
```

The CLI collects history. The agent running the top-level skill writes the summary. No separate external summarization skill has been adopted.

## oma-docs

Sources: [SKILL.md](../../skills/oma-docs/SKILL.md), [command specification](../../skills/oma-docs/resources/commands.md).

```text
oma-docs
├── skills
│   └── oma-translation: conditional authorized localization correction
├── CLI
│   ├── oma docs verify / sync / i18n / lint
│   ├── git: diff-based candidate selection
│   └── lychee: optional URL verification
├── MCP
│   └── none declared
└── OMA-owned specs
    ├── commands.md: modes, reports and generated outputs
    ├── reference / drift / patch evidence rules in SKILL.md
    └── shared execution policy for edit scope
```

The scope covers repository documentation reference checks, synchronization and translation drift. Distinguish CLI results from agent interpretations and patches.

## oma-translation

Sources: [SKILL.md](../../skills/oma-translation/SKILL.md), [style skill integration](../../skills/oma-translation/resources/style-skills.md), [translation rubric](../../skills/oma-translation/resources/translation-rubric.md).

```text
oma-translation
├── skills
│   ├── blader/humanizer: conditional English prose-style pass
│   └── epoko77-ai/im-not-ai / humanize-korean: conditional Korean prose-style pass
├── CLI
│   ├── bunx skills use: retrieve the selected English skill instructions
│   ├── git clone: the complete Korean upstream repository
│   └── upstream Korean Python scripts: runtime-specific routing and gates
├── MCP
│   └── no translation-specific server selected
├── API / host
│   └── host file tools
├── capabilities
│   └── configured code intelligence: conditional, transport-dependent
└── OMA-owned specs
    ├── lang/ko.md / ja.md / zh.md / en.md: target profiles
    ├── style-skills.md: selection, acquisition and translation boundary
    ├── translation-rubric.md: translation quality
    ├── anti-ai-patterns.md: remaining target-language routes
    ├── protected tokens, glossary and structure rules
    └── shared anti-ai-prose.md for remaining targets; translation_voice configuration
```

Use [blader/humanizer](https://github.com/blader/humanizer) for English style editing and [epoko77-ai/im-not-ai](https://github.com/epoko77-ai/im-not-ai) for Korean. Select an external skill by the target language’s primary subtag only for long prose or by request. Short prose uses shared OMA diagnostics and the target language profile alone. Keep the lightweight path for short standalone UI strings. OMA checks meaning, terminology, placeholders, structure and edit scope. Other languages use existing profiles and shared diagnostics.

Load English instructions via `bunx skills use`. Every Korean runtime package reads scripts or references outside its directory, so clone the full repository once and read runtime-specific entries there. Selection and loading records alone cannot establish that editing took place or gates passed.

## oma-academic-writing

Sources: [SKILL.md](../../skills/oma-academic-writing/SKILL.md), [academic writing checks](../../skills/oma-academic-writing/resources/anti-ai-checklist.md), [hedging guidelines](../../skills/oma-academic-writing/resources/hedging-guide.md).

```text
oma-academic-writing
├── skills
│   ├── oma-scholar: conditional source-discovery handoff
│   └── oma-translation: language profiles for non-English prose; handoff to translate an existing English draft
├── CLI
│   └── no academic-writing-specific CLI selected
├── MCP
│   └── no academic-writing-specific server selected
├── API / host
│   └── host draft, rubric and evidence-file tools
└── OMA-owned specs
    ├── anti-ai-checklist.md / sentence-structure-reference.md
    ├── academic-verb-guide.md / hedging-guide.md / abstract-guide.md
    └── rubric, Claim-Evidence Map and draft / revise / review contracts
```

This is a candidate for conditional switching. Currently the agent reads and follows the local specifications.

<a id="갱신-규칙"></a>

## Update rules

When a top-level integration changes, update its branch and evidence links together. Track each implementation identifier, selection criteria, version and installation policy, and OMA-maintained contracts. Mark undecided values as unselected.

List potential replacements separately under each top-level skill with verification evidence and selection status. Move them into the current tree once the actual definition changes. This document tracks configuration and must never serve as a runtime manifest.
