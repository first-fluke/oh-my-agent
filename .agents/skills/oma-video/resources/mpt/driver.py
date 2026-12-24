#!/usr/bin/env python3
# pyright: reportMissingImports=false
# The `app.*` imports below are MoneyPrinterTurbo's modules. MPT is never
# vendored into this repo; this driver only ever runs under the MPT checkout's
# own venv (`<MPT>/.venv/bin/python`), where `app` is importable. The repo's
# Python analyzer cannot see them, so this third-party-runtime directive is
# expected — it is not a suppression of any first-party issue.
"""Headless MoneyPrinterTurbo (MPT) driver — boundary-safe subprocess entrypoint.

oma-video never imports MPT. The TypeScript compositor (`internal/mpt-spec.ts`
+ `providers/compositor.ts`) spawns *this* script with the MPT venv's python and
a single JSON argument describing the run. The driver loads MPT in-process here
(inside MPT's own venv, never inside oma's runtime), hands it the narration, the
music and one clip per scene, runs `app.services.task.start(...)`, then copies
the produced mp4 to the caller's output path.

Key-free by construction (design 013 §5, oma-backend core rule 11): MPT asks an
LLM only for a missing script or missing search words, and it gets both. Without
a recorded narration it speaks with a free Edge voice. Only
video_source="pexels" needs a key, from PEXELS_API_KEY.

Contract — stdin/argv is one JSON object, stdout's LAST line is one JSON result:
  IN  {
        "mpt_dir":   "<abs path to MPT repo>",
        "out_path":  "<abs output mp4 path>",
        "subject":   "<title>",
        "aspect":    "9:16" | "16:9" | "1:1",
        "locale":    "ko-KR",                    # language-region of the texts
        "scenes":    [{"text":   "<spoken text>",
                       "search": "<what the picture shows>",
                       "file":   "<abs picture or clip path>" | null}, ...],
        "narration": {"file": "<abs wav path>", "seconds": 9.5,   # optional
                      "words": [{"t": "Hi", "startSec": 0.0, "endSec": 0.4}, ...]},
        "music":     {"file": "<abs wav path>", "volume": 0.13},  # optional
        "video_source": "local" | "pexels",      # pexels finds clips by "search"
        "subtitle":  true | false
      }
  OUT {"ok": true,  "output": "<abs mp4>", "warnings": ["<message>", ...]}
   |  {"ok": false, "error": "<message>"}

Exit code is 0 on success, 1 on failure; the JSON result line is authoritative.
"""

from __future__ import annotations

import asyncio
import json
import math
import os
import shutil
import subprocess
import sys
import traceback
import uuid
from datetime import timedelta
from types import SimpleNamespace

PICTURES = (".png", ".jpg", ".jpeg", ".webp", ".bmp")
# MPT brings no font with Korean letters.
SYSTEM_FONTS = (
    "/System/Library/Fonts/AppleSDGothicNeo.ttc",
    r"C:\Windows\Fonts\malgun.ttf",
)


def _emit(result: dict) -> None:
    """Print the single authoritative JSON result line and flush."""
    sys.stdout.write(json.dumps(result) + "\n")
    sys.stdout.flush()


def _voice_for(locale: str) -> str:
    """A free Edge voice for the language, from the service's list of today."""
    if locale == "en-US":
        return "en-US-AvaNeural"
    import edge_tts

    language = locale.split("-")[0]
    voices = [
        voice for voice in asyncio.run(edge_tts.list_voices())
        if voice["Locale"].split("-")[0] == language
    ]
    voices.sort(key=lambda voice: (voice["Locale"] != locale, voice["Gender"] != "Female"))
    # This one speaks the languages that have no voice of their own.
    return voices[0]["ShortName"] if voices else "en-US-AvaMultilingualNeural"


def _narration(spec: dict, script: str, voice_name: str, task_dir: str) -> tuple:
    """(audio file, its seconds, the times of its words): recorded, or spoken by MPT."""
    recorded = spec.get("narration")
    if recorded:
        audio = os.path.join(task_dir, "narration.wav")
        shutil.copyfile(recorded["file"], audio)
        cues = [
            SimpleNamespace(
                content=word["t"],
                start=timedelta(seconds=word["startSec"]),
                end=timedelta(seconds=word["endSec"]),
            )
            for word in recorded["words"]
        ]
        return audio, recorded["seconds"], SimpleNamespace(cues=cues)

    from app.services import voice

    audio = os.path.join(task_dir, "narration.mp3")
    spoken = voice.tts(text=script, voice_name=voice_name, voice_rate=1.0, voice_file=audio)
    if spoken is None:
        raise RuntimeError(f"the voice {voice_name} did not speak the script")
    return audio, voice.get_audio_duration(audio), spoken


def _scene_seconds(texts: list[str], cues: list, total: float) -> list[float]:
    """How long each text is heard: from its first word to that of the next text.

    Words are matched by the letters before them, because the voice splits a text
    into words in its own way. Tenths of a second are whole frames at 30 fps, so
    the times stay exact when MPT cuts the clips again.
    """

    def letters(text: str) -> int:
        return sum(char.isalnum() for char in text)

    heard, count = [], 0
    for cue in cues:
        heard.append((count, cue.start.total_seconds()))
        count += letters(cue.content)
    starts, count = [], 0
    for text in texts:
        starts.append(next((at for before, at in heard if before >= count), total))
        count += letters(text)
    # The first clip starts with the video. The last one is longer than needed:
    # MPT cuts at the end of the narration, and repeats clips when they are short.
    edges = [0.0, *(round(start, 1) for start in starts[1:]), math.ceil(total) + 1]
    return [round(end - start, 1) for start, end in zip(edges, edges[1:])]


def _scene_clip(source: str | None, seconds: float, size: tuple, out_path: str) -> None:
    """Show a picture, a clip, or a plain card for `seconds`, filling the frame."""
    width, height = size
    if source is None:
        shown = ["-f", "lavfi", "-i", f"color=c=0x0f1117:s={width}x{height}"]
    elif source.lower().endswith(PICTURES):
        shown = ["-loop", "1", "-i", source]
    else:
        shown = ["-stream_loop", "-1", "-i", source]
    command = [
        os.environ.get("IMAGEIO_FFMPEG_EXE") or shutil.which("ffmpeg") or "ffmpeg",
        "-y", "-nostdin", "-loglevel", "error",
        *shown,
        "-t", str(seconds), "-an",
        "-vf", (
            f"scale={width}:{height}:force_original_aspect_ratio=increase,"
            f"crop={width}:{height},setsar=1,fps=30,format=yuv420p"
        ),
        # MPT encodes the clip twice more, so this copy keeps its quality.
        "-c:v", "libx264", "-preset", "veryfast", "-crf", "16",
        out_path,
    ]
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode != 0:
        raise RuntimeError(f"ffmpeg cannot read {source}: {done.stderr.strip()[-400:]}")


def _subtitle_font(text: str, locale: str, run_id: str) -> str | None:
    """The name of a font that has the letters of `text`, in MPT's font folder.

    MPT takes no font from elsewhere, so a font of the system is copied into that
    folder under the id of the run, which removes it at the end.
    """
    from app.services.video import subtitle_font_supports_text
    from app.utils import utils

    folder = utils.font_dir()
    own = [
        name for name in sorted(os.listdir(folder))
        if name.lower().endswith((".ttf", ".ttc", ".otf")) and not name.startswith("oma-")
    ]
    own.sort(key=lambda name: name != "STHeitiMedium.ttc")  # MPT's default
    for name in own:
        if subtitle_font_supports_text(os.path.join(folder, name), text):
            return name

    system = list(SYSTEM_FONTS)
    if shutil.which("fc-match"):
        query = ["fc-match", "--format=%{file}", f":lang={locale.split('-')[0]}"]
        system.append(subprocess.run(query, capture_output=True, text=True).stdout)
    for font in system:
        if os.path.isfile(font) and subtitle_font_supports_text(font, text):
            name = run_id + os.path.splitext(font)[1]
            shutil.copyfile(font, os.path.join(folder, name))
            return name
    return None


def run(spec: dict) -> dict:
    mpt_dir = spec.get("mpt_dir")
    if not mpt_dir or not os.path.isdir(mpt_dir):
        return {"ok": False, "error": f"mpt_dir not found: {mpt_dir!r}"}
    out_path = spec.get("out_path")
    if not out_path:
        return {"ok": False, "error": "out_path is required"}
    scenes = spec.get("scenes") or []
    texts = [scene["text"] for scene in scenes]
    script = "\n".join(texts).strip()
    if not script:
        return {"ok": False, "error": "no scene has a text to speak"}
    video_source = spec["video_source"]

    # Make MPT importable. This driver runs under MPT's OWN venv python, so its
    # third-party deps resolve; we only need MPT's package root on sys.path.
    if mpt_dir not in sys.path:
        sys.path.insert(0, mpt_dir)

    from app.config import config  # noqa: E402
    from app.models.schema import MaterialInfo, VideoAspect, VideoParams  # noqa: E402
    from app.services import task  # noqa: E402
    from app.utils import utils  # noqa: E402

    if video_source == "pexels":
        # Env-only and never logged. MPT reads its keys from its config, so the
        # key is set there in memory.
        key = os.environ.get("PEXELS_API_KEY")
        if not key:
            return {"ok": False, "error": "video_source=pexels but no PEXELS_API_KEY"}
        config.app["pexels_api_keys"] = [key]

    run_id = "oma-" + uuid.uuid4().hex[:12]
    # MPT reads each kind of file only from its own folder.
    clips_dir = os.path.join(utils.storage_dir("local_videos", create=True), run_id)
    music_file = os.path.join(utils.storage_dir("bgm", create=True), f"{run_id}.wav")
    font = None
    warnings = []
    try:
        task_dir = utils.task_dir(run_id)
        params = VideoParams(
            video_subject=spec["subject"],
            # A given script and given search words keep MPT from asking its LLM.
            video_script=script,
            video_terms=[scene["search"] for scene in scenes],
            video_aspect=spec["aspect"],
            match_materials_to_script=True,
            video_clip_duration=5,
            video_count=1,
            video_source=video_source,
            voice_name="recorded" if spec.get("narration") else _voice_for(spec["locale"]),
            voice_rate=1.0,
            voice_volume=1.0,
            bgm_type="",
            subtitle_enabled=spec["subtitle"],
            n_threads=2,
            paragraph_number=1,
        )
        audio, seconds, spoken = _narration(spec, script, params.voice_name, task_dir)

        if video_source == "local":
            os.makedirs(clips_dir)
            lengths = _scene_seconds(texts, spoken.cues, seconds)
            params.video_clip_duration = math.ceil(max(lengths))
            params.video_materials = []
            for index, (scene, length) in enumerate(zip(scenes, lengths)):
                if length <= 0:
                    continue
                clip = os.path.join(clips_dir, f"scene-{index:02d}.mp4")
                size = VideoAspect(spec["aspect"]).to_resolution()
                _scene_clip(scene["file"], length, size, clip)
                params.video_materials.append(MaterialInfo(provider="local", url=clip))

        if spec.get("music"):
            shutil.copyfile(spec["music"]["file"], music_file)
            params.bgm_type = "custom"
            params.bgm_file = music_file
            params.bgm_volume = spec["music"]["volume"]

        if params.subtitle_enabled:
            font = _subtitle_font(script, spec["locale"], run_id)
            if font:
                params.font_name = font
            else:
                params.subtitle_enabled = False
                warnings.append("no captions: no font on this computer has the letters of the script")

        result = task.start(
            task_id=run_id,
            params=params,
            stop_at="video",
            # How MPT takes a finished narration together with the times of its
            # words. All values have to equal those in `params`.
            voice_preview={
                "script": script,
                "voice_name": params.voice_name,
                "voice_rate": params.voice_rate,
                "voice_volume": params.voice_volume,
                "audio_file": audio,
                "duration": seconds,
                "sub_maker": spoken,
            },
        ) or {}
        if not result.get("videos"):
            stage = result.get("failed_stage", "task")
            error = result.get("error", "no video was made (see stderr for the MPT log)")
            return {"ok": False, "error": f"MPT {stage}: {error}"}
        if params.subtitle_enabled and not result.get("subtitle_path"):
            warnings.append("no captions: the words of the narration do not follow the script")

        final = result["videos"][0]
        if not os.path.isfile(final):
            return {"ok": False, "error": f"MPT reported video but file missing: {final}"}

        os.makedirs(os.path.dirname(os.path.abspath(out_path)), exist_ok=True)
        shutil.copyfile(final, out_path)
        return {"ok": True, "output": os.path.abspath(out_path), "warnings": warnings}
    finally:
        # Each run owns its files in the MPT checkout, including failed runs.
        shutil.rmtree(clips_dir, ignore_errors=True)
        shutil.rmtree(utils.task_dir(run_id), ignore_errors=True)
        owned = [music_file]
        if font and font.startswith(run_id):
            owned.append(os.path.join(utils.font_dir(), font))
        for file in owned:
            if os.path.exists(file):
                os.remove(file)


def main() -> int:
    # Spec JSON comes from argv[1] (a path or inline JSON) or stdin.
    raw = None
    if len(sys.argv) > 1:
        arg = sys.argv[1]
        if os.path.isfile(arg):
            with open(arg, "r", encoding="utf-8") as fh:
                raw = fh.read()
        else:
            raw = arg
    if raw is None:
        raw = sys.stdin.read()

    try:
        spec = json.loads(raw)
    except Exception as exc:  # noqa: BLE001
        _emit({"ok": False, "error": f"invalid spec JSON: {exc}"})
        return 1

    try:
        result = run(spec)
    except Exception as exc:  # noqa: BLE001
        traceback.print_exc(file=sys.stderr)
        _emit({"ok": False, "error": f"{type(exc).__name__}: {exc}"})
        return 1

    _emit(result)
    return 0 if result.get("ok") else 1


if __name__ == "__main__":
    sys.exit(main())
