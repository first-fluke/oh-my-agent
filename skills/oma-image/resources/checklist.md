# Checklist: before you hand the images over

A command or a file in the run folder proves each point.

- [ ] The manifest at the printed path (`manifestPath`) exists, and the report names every run in it that is not `ok`, with its error.
- [ ] Every path in `files` of a run with `ok` exists and opens as an image.
- [ ] Each run with `ok` has as many `files` as images were asked for.
- [ ] If the prompt holds a secret, the manifest has `prompt_sha256` instead of `prompt` (`--no-prompt-in-manifest`).
- [ ] With `--reference`, `reference_images` in the manifest lists each attached image.
- [ ] After `edit`, you opened the original and the result: the change is made, and nothing else in the picture changed.
