# ScrollWorld: Scrolling Through Pre-rendered Video

For connected camera flights only. It seeks through video: it is no free WebGL world and needs no GSAP.

Load the whole skill, as [external-skill.md](../references/_shared/runtime/external-skill.md) describes:

```sh
bunx skills@1.12.2 use oso95/scroll-world@71cc36d3bb150248ae36a2c552f9cbf88802a79c --skill scroll-world
```

License: MIT.

## Media

- Approved stills and clips that exist need no generation. New ones go to `oma-image` / `oma-video` within the authorized provider and cost, with the list of scene stills, clips, connector endpoints and posters, their sizes and codecs; record where each came from.
- The skill's default biller, automatic installer and quoted prices are not OMA's. Check capabilities and cost before a batch, and try one first when cost or seam quality is unknown. Portrait clips are a scope of their own: do not generate them unasked.
- Confirm each seam against the rendered frames on both sides. CORS, decoded-video memory, seek cost and file sizes belong to the performance budget.

## Teardown

The checked `mountScrollWorld` starts a `requestAnimationFrame` loop, adds global listeners, creates Blob URLs and returns no disposer. Do not mount it unchanged in a route that can unmount or mount twice: removing the container stops none of this. Make the mount hand out what it owns, and add a disposer that:

- cancels the frame loop and timers and removes the listeners
- aborts pending requests, releases the videos and revokes the Blob URLs
- removes only its own DOM and styles, and prevents a second mount

Scope its injected CSS and fixed layers (it styles `html` and `body`). Navigation, scrolling, focus and other animations keep working.

## Reduced motion and checks

Under reduced motion it shows posters and loads no clip. It reads the preference once at mount: handle a live change if the application supports one. Check that path, a blocked video fetch, the poster before the first frame, fast scrolling, back navigation and unmount/remount. Phone code paths are no pass on a real device: say which browser, device or emulation gave the evidence.
