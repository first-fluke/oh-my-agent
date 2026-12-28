---
name: oma-image
description: Generate raster images, reference-guided variations, or one
  described change to a picture through the OMA image CLI. Use for image assets
  or vendor comparisons; masks, crops, and resizing use an editor.
---

# Images

`oma image` makes a picture, or changes one thing in a picture, at a vendor the user is signed in to: Codex, Antigravity (`agy`) or Pollinations. `resources/invocation.md` has every flag, the handling of reference images and the output layout.

## Steps
1. Settle the brief as under Creative brief.
2. A picture that comes with the request is the one to change (`edit`), a model for a new one (`--reference`), or work for an image editor (see Hand over). Check that its path can be read. A reference goes along without being asked for, when the vendor takes references.
3. `oma image doctor` says for each vendor whether it is ready, what it can do, and what a picture costs.
4. Run one of these. An edit names the one change; the CLI tells the vendor to keep the rest:
   ```bash
   oma image generate "<prompt>" --output json
   oma image generate --reference "<absolute-path>" "<prompt>" --output json
   oma image edit "<absolute-path>" "<what to change>" --output json
   ```
   Add `--vendor`, `--size`, `--quality`, or `-n` (at most 5) only when the request calls for one; otherwise the user's `image:` settings apply.
5. Check that the pictures and the manifest exist at the printed paths (`files`, `manifestPath`), and go through `resources/checklist.md`. After an edit, look at both pictures before you hand the new one over.
6. Report the paths, the real size of the picture where the size was only a hint, the `differences` of an edit, and each vendor that failed in a comparison.

### Creative brief
Take the subject and the constraints of the request, keep its exact words and what a reference is for, and choose setting, style, lighting and aspect ratio yourself where they are open. Ask only when a missing choice changes the result materially. A request to generate needs no approval of the longer prompt. Read `resources/prompt-tips.md` for an unfamiliar image category.

## Vendors
- One vendor per request: `auto` takes the first ready vendor in the order codex, antigravity, pollinations, and goes on to the next one only when it fails. `--vendor all` runs every enabled vendor for a comparison and needs all of them ready. `edit` takes codex, then antigravity, and has no `all`.
- When you choose the vendor yourself, without an explicit `--vendor`, record it with subject `image.route-selection` as `references/_shared/runtime/route-selection.md` says: vendor and model, and the auth, reference or cost fact that decided it.
- A vendor can pass the check and still fail: a signed-out `agy`, or Codex on the ChatGPT Free plan, which has no image generation.
- The `antigravity` vendor starts `agy` in a temporary folder that holds nothing but copies of the pictures you pass, and approves nothing: `agy` can only do what the user's own `agy` settings allow. When it asks for more, such as a command, the run fails and names the request.

### What an edit does
Codex and Antigravity redraw the whole picture from the copy you send; the original file is never written over.

- Kept in trials: layout, objects, and lettering, while a color, a word, or a number was changed.
- Not kept exactly: colors and fine grain shift a little.
- Size and format are the vendor's: Codex returns a PNG of about 1.6 megapixels, Antigravity a JPEG of about 1 megapixel, so a large photo comes back smaller. Shapes of 3:2, 2:3, and 8:3 stayed; the CLI says when the shape changed.
- Tried with single changes to drawn posters and one still life, not with faces or several changes at once.

## Cost, paths and exit codes
- A run estimated at `$0.20` or more (configurable) needs a yes. `--dry-run` shows the estimate; `--yes` or `OMA_IMAGE_YES=1` skips the question. Without a TTY (agents, CI) the CLI cannot ask: it exits 1 and names `--yes`. Run it again with `-y` when a budget is already authorized; otherwise confirm the extra spend first.
- The wanted result decides whether to generate at all, not a keyword in the request.
- Pictures go to `.agents/results/images/` or to `--output-dir`; a folder outside `$PWD` needs `--allow-external-output`.
- Every run writes a manifest with prompt, vendor and model, and replaces none: `manifest.json`, or `manifest-2.json` and so on in a folder that has one.
- SIGINT or SIGTERM ends a run together with its provider calls.
- Exit codes are those of `oma search fetch`: 0, 1, 2=safety, 3=not-found, 4=invalid-input, 5=auth-required, 6=timeout. A safety refusal ends the run; `auto` takes no other vendor then.

## When it fails
- Auth is missing: report what `oma image doctor` asks for.
- Exit 4 for references or an edit: this vendor cannot do it, say which one can. Exit 4 for the Pollinations balance: name the cheaper models of the message.
- The CLI does not know a flag used here: ask the user to run `oma update`.
- A timeout or a block: report the exit code and the provider status.

## Hand over
- Masks, compositing, cropping, resizing, format conversion, or a change that must leave every other pixel as it is: stop before you generate, name the operation, and point to an image editor or library.
- Video and audio are not made here. Vector art or SVG from structured data belongs to a templating skill.

Settings: the `image:` section of `.agents/oma-config.yaml`, which `oma update` keeps. Write only the keys you change; the CLI has the defaults. Env vars: `OMA_IMAGE_DEFAULT_VENDOR`, `OMA_IMAGE_DEFAULT_OUT`, `OMA_IMAGE_YES`, `POLLINATIONS_API_KEY`. Flags win over env vars, and env vars over the file. What else to load, and when: `references/_shared/core/context-loading.md`.