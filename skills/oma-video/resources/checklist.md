# Checklist: before you hand the video over

A command or a file in the run directory proves each point.

- [ ] `manifest.json` has `exitCode` 0, and the MP4 that `outputs.video` names exists.
- [ ] The report names every fallback in the `warnings` of `manifest.json`: a voice, slide, picture, clip or music bed that is missing.
- [ ] `locale` in `script.json` is the language that the user asked for.
- [ ] If a voice was asked for, `audio` in `timing.json` is not empty.
- [ ] For HyperFrames, `grep -nE '(src|href)=.?https?:|url\(.?https?:' <runDir>/hyperframes/index.html` prints nothing.
- [ ] For `--visual stock`, a frame of each `visuals/*-pexels.mp4` shows what its scene is about. If not, change the `visual.prompt` of that scene and generate again.
- [ ] For a demo, frames sampled across the MP4 show no personal detail, and the report lists the masked regions (see `hyperframes-authoring/demo.md`). Without `--polish` the MP4 is the raw capture.
- [ ] If sound effects were placed: the upstream kit check is clean, each `<audio>` start comes from `kit.lock.json`, and the report quotes earshot `timeline` sync and loudness readings (see `sound-design.md`).
