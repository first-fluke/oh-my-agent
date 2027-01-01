import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { MptSpec } from "./mpt-spec.js";

const driverPath = fileURLToPath(
  new URL(
    "../../../../../skills/oma-video/resources/mpt/driver.py",
    import.meta.url,
  ),
);

// Windows often has only the Microsoft Store `python3` alias stub, which
// prints "Python" and exits without running anything.
const noWindowsPython =
  process.platform === "win32" &&
  spawnSync("python3", ["--version"], { encoding: "utf8" }).status !== 0;

// The driver module, and a stand-in for the parts of MoneyPrinterTurbo, of the
// Edge voices and of ffmpeg that it calls.
const FAKE_MPT = `
import json, os, pathlib, shutil, sys, tempfile, types
from datetime import timedelta
from types import SimpleNamespace

driver = types.ModuleType("mpt_driver_test")
exec(compile(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"), sys.argv[1], "exec"), driver.__dict__)

temp = tempfile.TemporaryDirectory(prefix="oma-mpt-regression-")
root = pathlib.Path(temp.name)

def folder(name):
    path = root / name
    path.mkdir(parents=True, exist_ok=True)
    return str(path)

def left_behind():
    return sorted(path.name for path in root.rglob("*") if path.is_file())

class Fields:
    def __init__(self, **fields):
        self.__dict__.update(fields)

class Aspect(str):
    def to_resolution(self):
        return {"9:16": (1080, 1920), "16:9": (1920, 1080), "1:1": (1080, 1080)}[self]

def module(name, **members):
    sys.modules[name] = types.ModuleType(name)
    sys.modules[name].__dict__.update(members)
    return sys.modules[name]

# A font file lists the letters it has besides the Latin ones.
def font(path, letters):
    pathlib.Path(path).write_text(letters, encoding="utf-8")
    return path

font(folder("fonts") + "/STHeitiMedium.ttc", "漢字")
shutil.which = lambda name: None
driver.SYSTEM_FONTS = (font(os.path.join(tempfile.mkdtemp(dir=folder("system")), "ko.ttc"), "바다"),)

def tts(text, voice_name, voice_rate, voice_file):
    pathlib.Path(voice_file).write_text("spoken by " + voice_name)
    words = [SimpleNamespace(content=word, start=timedelta(seconds=at), end=timedelta(seconds=at + 1))
             for at, word in enumerate(text.split())]
    return SimpleNamespace(cues=words)

config = module("app.config", config=SimpleNamespace(app={})).config
module("app.models.schema", MaterialInfo=Fields, VideoParams=Fields, VideoAspect=Aspect)
module("app.utils", utils=SimpleNamespace(
    storage_dir=lambda name, create=False: folder("storage/" + name),
    task_dir=lambda run: folder("tasks/" + run),
    font_dir=lambda: folder("fonts"),
))
module("app.services.video", subtitle_font_supports_text=lambda path, text: all(
    char.isascii() or not char.isalnum() or char in pathlib.Path(path).read_text(encoding="utf-8") for char in text))
services = module("app.services", task=SimpleNamespace(), voice=SimpleNamespace(
    tts=tts, get_audio_duration=lambda file: 7.5))
async def list_voices():
    return [{"ShortName": name, "Locale": name[:5], "Gender": gender} for name, gender in (
        ("en-AU-William", "Male"), ("ko-KR-InJoonNeural", "Male"), ("ko-KR-SunHiNeural", "Female"))]
module("edge_tts", list_voices=list_voices)

clips = {}
def ffmpeg(command, **options):
    source = command[command.index("-i") + 1]
    text = pathlib.Path(source).read_text() if os.path.isfile(source) else "plain card"
    clips[command[-1]] = [text, float(command[command.index("-t") + 1])]
    pathlib.Path(command[-1]).write_text(text)
    return SimpleNamespace(returncode=0, stderr="")
driver.subprocess = SimpleNamespace(run=ffmpeg)
`;

function python(body: string, args: string[], env = {}): string {
  const result = spawnSync(
    "python3",
    ["-c", FAKE_MPT + body, driverPath, ...args],
    { encoding: "utf8", env: { ...process.env, ...env } },
  );
  if (result.status !== 0) throw new Error(result.stderr);
  return result.stdout;
}

describe.skipIf(noWindowsPython)("MPT driver", () => {
  let dir: string;
  let spec: MptSpec;

  beforeEach(() => {
    dir = mkdtempSync(path.join(os.tmpdir(), "oma-mpt-driver-"));
    spec = {
      subject: "Sea",
      aspect: "9:16",
      locale: "en-US",
      scenes: [
        {
          text: "The sea, at dawn.",
          search: "sunrise",
          file: file("one.png", "picture"),
        },
        { text: "Waves", search: "waves", file: null },
        { text: "and birds.", search: "gulls", file: file("two.mp4", "clip") },
      ],
      video_source: "local",
      subtitle: true,
    };
  });

  afterEach(() => {
    rmSync(dir, { recursive: true, force: true });
  });

  function file(name: string, content: string): string {
    const at = path.join(dir, name);
    writeFileSync(at, content);
    return at;
  }

  /** Runs the driver; `answer` is what MPT returns besides the finished video. */
  function drive(change: Partial<MptSpec> = {}, answer = {}, env = {}) {
    return JSON.parse(
      python(
        `
spec, answer = json.loads(sys.argv[2]), json.loads(sys.argv[3])
seen = {}
def start(task_id, params, stop_at, voice_preview):
    fields = vars(params)
    seen.update({name: value for name, value in fields.items() if name != "video_materials"})
    seen["clips"] = [clips[material.url] for material in fields.get("video_materials", [])]
    for name in ("bgm_file", "font_name"):
        path = os.path.join(folder("fonts"), fields.get(name) or "none")
        seen[name] = pathlib.Path(path).read_text(encoding="utf-8") if os.path.isfile(path) else None
    seen["narration"] = pathlib.Path(voice_preview["audio_file"]).read_text()
    seen["seconds"] = voice_preview["duration"]
    seen["words"] = [[cue.content, cue.start.total_seconds()] for cue in voice_preview["sub_maker"].cues]
    # MPT speaks the script itself when one of these differs.
    seen["same"] = voice_preview["script"] == params.video_script and all(
        voice_preview[name] == fields[name] for name in ("voice_name", "voice_rate", "voice_volume"))
    final = pathlib.Path(folder("tasks/" + task_id)) / "final.mp4"
    final.write_text("video")
    return {"videos": [str(final)], "subtitle_path": "subtitle.srt", **answer}
services.task.start = start
before = left_behind()
result = driver.run(spec)
assert left_behind() == before, left_behind()
print(json.dumps({"result": result, "seen": seen, "keys": config.app}))
`,
        [
          JSON.stringify({
            mpt_dir: dir,
            out_path: path.join(dir, "out.mp4"),
            ...spec,
            ...change,
          }),
          JSON.stringify(answer),
        ],
        env,
      ),
    );
  }

  it("shows each picture while its text is heard in the recorded narration", () => {
    const { result, seen } = drive({
      narration: {
        file: file("narration.wav", "recorded"),
        seconds: 4.2,
        words: [
          { t: "The", startSec: 0.1, endSec: 0.3 },
          { t: "sea,", startSec: 0.3, endSec: 0.8 },
          { t: "at", startSec: 0.9, endSec: 1 },
          { t: "dawn.", startSec: 1, endSec: 1.4 },
          { t: "Waves", startSec: 1.96, endSec: 2.5 },
          { t: "and", startSec: 3, endSec: 3.2 },
          { t: "birds.", startSec: 3.2, endSec: 4 },
        ],
      },
      music: { file: file("bgm.wav", "bed"), volume: 0.126 },
    });
    expect(result).toEqual({
      ok: true,
      output: path.join(dir, "out.mp4"),
      warnings: [],
    });
    expect(seen).toMatchObject({
      video_script: "The sea, at dawn.\nWaves\nand birds.",
      video_source: "local",
      clips: [
        ["picture", 2],
        ["plain card", 1],
        // Longer than the narration, where MPT cuts.
        ["clip", 3],
      ],
      video_clip_duration: 3,
      narration: "recorded",
      seconds: 4.2,
      same: true,
      bgm_type: "custom",
      bgm_file: "bed",
      bgm_volume: 0.126,
    });
    expect(seen.words[4]).toEqual(["Waves", 1.96]);
  });

  it.each([
    ["ko-KR", "ko-KR-SunHiNeural"],
    ["en-US", "en-US-AvaNeural"],
    ["be-BY", "en-US-AvaMultilingualNeural"],
  ])("speaks %s with %s when nothing was recorded", (locale, voice) => {
    const { seen } = drive({ locale });
    expect(seen).toMatchObject({
      narration: `spoken by ${voice}`,
      seconds: 7.5,
      same: true,
      clips: [
        ["picture", 4],
        ["plain card", 1],
        ["clip", 4],
      ],
    });
  });

  it("draws Korean captions with a font of the system", () => {
    const { seen, result } = drive({
      scenes: [{ text: "바다", search: "sea", file: null }],
    });
    expect(seen).toMatchObject({ subtitle_enabled: true, font_name: "바다" });
    expect(result.warnings).toEqual([]);
  });

  it("says why a video has no captions", () => {
    const thai = drive({
      scenes: [{ text: "ทะเล", search: "sea", file: null }],
    });
    expect(thai.seen.subtitle_enabled).toBe(false);
    expect(thai.result.warnings).toEqual([expect.stringMatching(/no font/)]);

    const unmatched = drive({}, { subtitle_path: "" });
    expect(unmatched.result.warnings).toEqual([
      expect.stringMatching(/words of the narration/),
    ]);
  });

  it("finds clips on Pexels with the scenes' own search words", () => {
    const { seen, keys } = drive(
      { video_source: "pexels" },
      {},
      { PEXELS_API_KEY: "pexels-key" },
    );
    expect(seen).toMatchObject({
      video_source: "pexels",
      // Without search words, MPT asks an LLM, which needs a key of its own.
      video_terms: ["sunrise", "waves", "gulls"],
      match_materials_to_script: true,
      clips: [],
    });
    expect(keys).toEqual({ pexels_api_keys: ["pexels-key"] });
  });

  it("passes on what went wrong in MPT", () => {
    const { result } = drive(
      {},
      { videos: [], failed_stage: "video", error: "disk full" },
    );
    expect(result).toEqual({ ok: false, error: "MPT video: disk full" });
  });

  it("isolates overlapping runs and cleans only their storage", () => {
    const stdout = python(
      `
a = root / "a.mp4"
b = root / "b.mp4"
a.write_text("run A")
b.write_text("run B")
unrelated = pathlib.Path(folder("storage/local_videos")) / "existing.mp4"
unrelated.write_text("unrelated material")
def spec(source, output):
    return {"mpt_dir": str(root), "out_path": str(output), "subject": "", "aspect": "9:16", "locale": "en-US",
            "scenes": [{"text": "supplied script", "search": "", "file": str(source)}],
            "video_source": "local", "subtitle": True}

staged_paths = []
active = False
def start(task_id, params, stop_at, voice_preview):
    global active
    material = pathlib.Path(params.video_materials[0].url)
    staged_paths.append(material)
    initial = material.read_text()
    if not active:
        active = True
        nested = driver.run(spec(b, root / "out-b.mp4"))
        assert nested["ok"], nested
        assert material.read_text() == initial == "run A"
    final = pathlib.Path(folder("tasks/" + task_id)) / "final.mp4"
    final.write_text(initial)
    return {"videos": [str(final)], "subtitle_path": "subtitle.srt"}

services.task.start = start
result = driver.run(spec(a, root / "out-a.mp4"))
assert result["ok"], result
assert (root / "out-a.mp4").read_text() == "run A"
assert (root / "out-b.mp4").read_text() == "run B"
assert len(set(staged_paths)) == 2
assert all(not path.parent.exists() for path in staged_paths)
assert not list((root / "tasks").iterdir())
assert unrelated.read_text() == "unrelated material"

for failure in ("empty", "missing", "exception"):
    def fail(task_id, params, stop_at, voice_preview):
        task_path = pathlib.Path(folder("tasks/" + task_id))
        (task_path / "partial").write_text("partial")
        if failure == "exception":
            raise RuntimeError("simulated task failure")
        if failure == "missing":
            return {"videos": [str(task_path / "missing.mp4")]}
        return {"videos": []}
    services.task.start = fail
    try:
        failed = driver.run(spec(a, root / "failed.mp4"))
        assert not failed["ok"], failed
        assert failure != "exception"
    except RuntimeError:
        assert failure == "exception"
    assert list((root / "storage/local_videos").iterdir()) == [unrelated]
    assert not list((root / "tasks").iterdir())

print("overlapping-run isolation and failure cleanup passed")
`,
      [],
    );
    expect(stdout).toContain(
      "overlapping-run isolation and failure cleanup passed",
    );
  });
});
