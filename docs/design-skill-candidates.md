<a id="디자인-스킬과-구현-공급자-검토"></a>

# Review of design skills and implementation providers

Reviewed on 2026-10-27. We classified providers by inspecting pinned commits in public repositories, including the skills and executable code. Star rankings and providers’ quality claims played no part in selection.

<a id="연결한-세-스킬"></a>

## Three integrated skills

`oma-design` selects one provider for the task. Check the exact name and source in the runtime catalog. If absent, load the instructions and complete support directory with the Skills CLI `use` command. This requires neither a permanent installer nor a separate agent.

| Provider | When to select it | What OMA preserves |
|---|---|---|
| [Interface Design](https://github.com/Dammyjay93/interface-design/blob/2f9be3206855bcb2d1d0af262c8bae25cba6658d/.claude/skills/interface-design/SKILL.md) | Visual direction and design systems for admin screens, dashboards, SaaS products and internal tools | Keep the existing stack, CJK support and WCAG targets. Supply canonical DESIGN.md as upstream system.md context without requiring another document or repeated approvals. |
| [Taste](https://github.com/Leonxlnx/taste-skill) | Other new web directions, full-page composition and approved redesigns | Route by review/component/app-screen. Keep the existing brand, stack and language, build approval and actual verification evidence. |
| [Impeccable](https://github.com/pbakaus/impeccable) | Existing UI critique/audit/polish and system extract/document | Load only task references. Keep audits read-only and preserve project DESIGN.md. Apply separate execution conditions to engines, hooks and external calls. |

Prefer Interface Design over the general Taste route for product UI direction. Use Taste for marketing, landing pages, campaigns and brand-specific websites. For existing UI evaluation, audits and finishing, choose the corresponding Impeccable operation regardless of screen type.

Leave general color, typography, spacing and motion methods to the selected skill. OMA retains project brand, content, CJK and accessibility constraints, `DESIGN.md`, semantic token contracts, implementation handoff and verification evidence. Documenting existing design decisions requires no external skill.

<a id="조건부-확장과-흡수-남은-후보"></a>

## Conditional extensions, adopted principles and remaining candidates

| Candidate | Role confirmed in source | Decision and possible integration | Direct evidence |
|---|---|---|---|
| OpenDesign | Design workspace with Electron and web apps, daemon, CLI/MCP and its own agent runner | Treat as a separate environment. Consider optional MCP access for importing material from an existing OpenDesign workspace. | [MCP implementation](https://github.com/nexu-io/open-design/blob/325494e5a1e5858f7aa63bd71d7f326bdf911e7f/apps/daemon/src/mcp.ts), [installation behavior](https://github.com/nexu-io/open-design/blob/325494e5a1e5858f7aa63bd71d7f326bdf911e7f/scripts/postinstall.mjs) |
| Hallmark | One design skill, theme/scaffold and source and render checks | Alternative design provider. Compare overlap with selected providers before considering a selection path. | [Skill](https://github.com/Nutlope/hallmark/blob/7ec868225c6caa040558c321ee0fefa0e73f83a8/skills/hallmark/SKILL.md), [theme implementation](https://github.com/Nutlope/hallmark/blob/7ec868225c6caa040558c321ee0fefa0e73f83a8/skills/hallmark/scripts/theme.mjs) |
| CanvasUI | Source-copy registry with WebGL/WebGPU effects and framework wrappers | **Conditional extension.** When GPU effects are selected, `oma-frontend` chooses the component/framework/renderer. | [Registry](https://github.com/DavidHDev/canvas-ui/blob/a04a99b235299ee79a123a16ccb2e6cf9da74b6b/src/lib/registry.ts), [Liquid engine](https://github.com/DavidHDev/canvas-ui/blob/a04a99b235299ee79a123a16ccb2e6cf9da74b6b/src/lib/Liquid/LiquidVanilla.ts) |
| Magic UI | React/Tailwind component registry and selective installation skill | Implementation candidate for `oma-frontend` when a specific component is needed. | [Skill](https://github.com/magicuidesign/magicui/blob/efe76fc5755eca1142dd4f74c1d6f0ace2887e3c/skills/magic-ui/SKILL.md), [actual registry](https://github.com/magicuidesign/magicui/blob/efe76fc5755eca1142dd4f74c1d6f0ace2887e3c/apps/www/registry/registry-ui.ts) |
| Scroll World | JS engine that synchronizes prerendered MP4 playback with scrolling, plus video production recipes | **Conditional extension.** Split cinematic page requests into frontend and image/video work. | [Engine](https://github.com/oso95/scroll-world/blob/71cc36d3bb150248ae36a2c552f9cbf88802a79c/skills/scroll-world/references/scrub-engine.js), [production pipeline](https://github.com/oso95/scroll-world/blob/71cc36d3bb150248ae36a2c552f9cbf88802a79c/skills/scroll-world/references/pipeline.md) |
| GSAP skills | Eight specialist skills and examples covering the GSAP API, timelines, ScrollTrigger, React lifecycle and more | **Conditional extension.** When GSAP is selected, load only the relevant API/framework guidance. | [React guide](https://github.com/greensock/gsap-skills/blob/aed9cfd3277740755f6bfc1155c7aa645403b760/skills/gsap-react/SKILL.md), [example source](https://github.com/greensock/gsap-skills/blob/aed9cfd3277740755f6bfc1155c7aa645403b760/examples/react/App.jsx) |
| Emil Kowalski skills | 15 task-specific documentation skills for motion implementation, review, performance and UI finishing | **Selective adoption.** Incorporate independently written motion and interaction principles into shared OMA rules. | [animate](https://github.com/emilkowalski/skills/blob/2d228630ba1446365f614a108cb8252f1feda202/skills/animate/SKILL.md), [task review](https://github.com/emilkowalski/skills/blob/2d228630ba1446365f614a108cb8252f1feda202/skills/review-animations/SKILL.md) |

The three implementation paths appear in [conditional implementation extensions](../skills/oma-frontend/resources/specialized-visual-implementation.md). Principles selected from Emil appear in [shared interaction quality](../skills/_shared/ui-interaction-quality.md), which design and frontend consult as needed. Hallmark, Magic UI and OpenDesign remain candidates.

<a id="구현-코드를-보고-남긴-조건"></a>

## Conditions identified in implementation code

- **Interface Design.** Read the instructions and support directory selected with `bunx skills use dammyjay93/interface-design@interface-design`. Supply existing `DESIGN.md` decisions at the `.interface-design/system.md` step and read any existing upstream document as project input. Apply approved changes to canonical `DESIGN.md`. Loading instructions alone neither registers plugin slash commands nor implements or browser-tests UI.
- **OpenDesign.** MCP can read project files and DESIGN.md. `start_run` launches its own agent. Default installation builds the workspace and rebuilds native dependencies. Many catalog stubs direct users to separate upstream installations. Load selected design skills directly from upstream.
- **Hallmark.** Its own rules limit use on existing UI to explicit Hallmark requests. Together image generation, the installer and Claude hook are optional. Images require their own provenance and license information separate from the MIT code license.
- **CanvasUI.** The registry’s 420 variants come from 35 effects, six usage modes and two renderers. Verify browser/GPU support and content fallbacks. The [license](https://github.com/DavidHDev/canvas-ui/blob/a04a99b235299ee79a123a16ccb2e6cf9da74b6b/LICENSE.md) states MIT + Commons Clause, so do not assume OMA can copy and redistribute component bundles.
- **Magic UI.** Dependencies such as motion/next-themes/cobe vary by component. Some canonical and root registry entries differ. The official MCP is documented as a separate package. Its implementation, permissions and connectivity were outside this review.
- **Scroll World.** The current engine shows no unmount cleanup or Blob URL revocation path. Adapt its lifecycle before integrating it into an existing SPA. Video generation service authentication and costs are separate execution conditions.
- **GSAP.** Keep existing Motion/CSS defaults. The supplied Nuxt example has duplicate type declarations, so successful execution of every example is uncertain.
- **Emil.** The project provides guidance and recipes without a CLI or animation library. Limit `animate-expo` to React Native/Expo and `write-swift` to Swift. Keep existing frontend/mobile stacks intact when consulting recommendations.

<a id="검토-범위와-증거의-한계"></a>

## Review scope and evidence limits

| Repository | Full tree obtained | Reading and static scan coverage |
|---|---:|---|
| OpenDesign | 13,664 files | Statically scanned 13,076 text files. Reviewed 24 core files in full and parts of 12 others for meaning. |
| Hallmark | 820 files | Collected, hash-verified and statically scanned 460 text files. Reviewed core execution paths for meaning. |
| CanvasUI | 568 files | Collected, hash-verified and statically scanned 504 text files. Reviewed the registry, wrappers and representative engines for meaning. |
| Magic UI | 956 files | Reviewed 27 selected files, related registry entries and public payloads. |
| Scroll World | 11 files | Reviewed all source material, implementation and recipes. |
| GSAP skills | 44 files | Reviewed all source material, eight skills and example code. |
| Emil skills | 29 files | Reviewed all source material, 15 skills, supporting recipes and standards. |

For Interface Design we reviewed SKILL.md and supporting paths at the pinned commit. Upstream spacing, density and sizing suggestions remain external guidance. OMA does not copy them as fixed defaults.

Scanning all text in large repositories does not establish line-by-line semantic or security review. We recorded binary assets in the tree without rendering or testing on GPUs or devices. This inventory assesses structure and applicability. We ran no comparative experiments on output quality, token usage or cost, and invoked no external skill runners, installers, MCP or image/video generation services.
