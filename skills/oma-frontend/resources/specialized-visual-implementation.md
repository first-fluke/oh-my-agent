# Specialized Visual Implementation

Load only when a requested implementation needs one of these extensions, then read the one file for it.

| Need | Read | Not for |
|---|---|---|
| A named canvas/GPU effect over live HTML, or a shader/3D-object component | [visual-canvas-ui.md](visual-canvas-ui.md) | Layout, form controls, design-system planning, a native screen |
| A cinematic journey where scrolling seeks through connected camera clips | [visual-scroll-world.md](visual-scroll-world.md) | Parallax, an entrance animation, a dashboard, free 3D navigation |
| GSAP that the project already uses, or that the user chose for a concrete task | [visual-gsap.md](visual-gsap.md) | Replacing Motion or CSS because a GSAP guide recommends itself |

`oma-design` may set the visual intent with Taste or Impeccable; `oma-frontend` builds it into the application. Do not load another design rulebook for a GPU effect or a scroll mechanism. Keep the project's animation choice and the new-project Motion default.

## For all three

- Keep the extension local to the target route or component. A visual effect does not authorize a framework migration, unrelated dependencies, a page redesign or a second media-production chain.
- Before implementing, settle: the target and its stack, the visual intent and tokens, the content and interaction that must survive, devices and input methods, who owns the lifecycle, approved media with the limits for generation, cost, downloads, retries and time, the performance budget, and the authorized build and browser checks. Do not ask again what the user has decided, even when a loaded skill would.
- Implement from the provider's source or skill, not from these notes. Install no provider plugin, hook or agent, copy no provider code or manuals into OMA, and run provider scripts with the application as working directory.
- CSS or Motion that already does the job stays. [Interaction quality](../references/_shared/ui-interaction-quality.md) informs the decision and is no reason to add a library.
- Report the chosen extension, the changes, the effects on assets and dependencies, who cleans up, and what was verified, keeping loading, source reading, generation, runtime and browser or device results apart. A skipped or unavailable check is a limitation, not a pass.
