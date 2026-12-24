# GSAP

Only when the project already uses GSAP or the user chose it. The advice of these skills to default to GSAP does not replace the project's Motion or CSS.

Load only the skills the task needs, one command each, as [external-skill.md](../references/_shared/runtime/external-skill.md) describes:

```sh
bunx skills@1.12.2 use greensock/gsap-skills@aed9cfd3277740755f6bfc1155c7aa645403b760 --skill gsap-core
```

| Need | `--skill` |
|---|---|
| Tween, easing, `matchMedia` | `gsap-core` |
| React / Next.js lifecycle | `gsap-react` |
| ScrollTrigger pin, scrub, refresh | `gsap-scrolltrigger` |
| Timeline sequencing | `gsap-timeline` |
| A named extra plugin | `gsap-plugins` |
| Utility functions | `gsap-utils` |
| A GSAP performance problem | `gsap-performance` |
| Vue, Svelte or another framework | `gsap-frameworks` |

A React ScrollTrigger task takes core, react and scrolltrigger; a smaller task takes fewer.

## Teardown and reduced motion

- Run DOM work on the client, after the targets exist. In React use `useGSAP` or a context, make delayed callbacks context-safe and revert on unmount; elsewhere revert an owned context when the framework unmounts.
- Remove your own listeners and timers too. Kill only this route's animations and triggers.
- Give reduced motion a meaningful static result, with `gsap.matchMedia()` or the project's way.
- Check the end state, interruption and reversal, touch and keyboard, hydration, remount and responsive layout; for ScrollTrigger also the scroller, the pin geometry and a refresh after layout changes.

## License

The skills: MIT. The `gsap` library: Webflow's [no-charge license](https://gsap.com/community/standard-license/), free for commercial use too, but not for no-code animation builders that compete with Webflow.
