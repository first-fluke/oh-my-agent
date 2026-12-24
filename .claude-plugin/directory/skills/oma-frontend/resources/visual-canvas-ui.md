# CanvasUI: WebGL and WebGPU Components

A registry of source-copy components, not a skill or an AI canvas editor. Its documentation site and newsletter backend are not requirements, and the components need no account or API key.

## Get one component

- Take it for the project's framework (React, Solid, Preact, Vue, Svelte, vanilla) from `https://canvasui.dev/r/{name}.json` with the project's shadcn-compatible tools: `@canvas-ui/<component>-<framework>`, with `-webgpu` added only when WebGPU is required. For another framework write a scoped vanilla adapter; do not invent a suffix.
- Read the item's source, target path and dependencies before applying it. The item carries its engine; a demo fragment is not the implementation. Leave the project's UI primitives unchanged and wrap the effect at a client boundary.
- WebGPU variants add `vgpu`; object variants can add `three` and fetch model and decoder files. Some WebGL effects need float render targets.
- HTML-in-canvas is experimental: check the API and GPU start-up in the target, not a browser version.

## Teardown and fallback

- Create the engine on mount and call its `destroy()` on unmount; remove your observers and listeners. A remount never leaves two instances.
- When capture, WebGL or WebGPU fails, and under reduced motion, the DOM stays visible and usable, primary action included.
- Check representative sizes, keyboard and touch, resize and zoom, reduced motion and GPU failure. Measure frames and memory on the target when performance matters.

## License

MIT + Commons Clause: use it inside a product and keep the notices; never sell, sublicense or redistribute the components themselves, ported ones included. Read the item's current license ([the one checked](https://github.com/DavidHDev/canvas-ui/blob/a04a99b235299ee79a123a16ccb2e6cf9da74b6b/LICENSE.md)).
