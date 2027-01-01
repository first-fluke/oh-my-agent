import type {
  AudioRef,
  Brief,
  Captions,
  CapturePlan,
  Instructions,
  MusicBed,
  MusicMode,
  NarrationLine,
  RawFootage,
  RenderSpec,
  Scene,
  Script,
  Timing,
  VideoArtifact,
  VisualAsset,
} from "./types.js";

export interface Availability {
  ok: boolean;
  reason?: string;
  remediation?: string;
}

export interface CostEstimate {
  usd: number;
  basis: string;
}

export interface ProviderMeta {
  id: string;
  available(): Promise<Availability>;
  estimateCost(input: unknown): CostEstimate | Promise<CostEstimate>;
}

export interface ScriptOpts {
  maxScenes: number;
}

/**
 * `dryRun` plans the run (script + render-spec) without doing real external
 * work: providers take their deterministic fallback branch and skip vendor
 * readiness probes (which otherwise spawn `oma image doctor` / hit Voicebox per
 * scene). Treated exactly like mock mode for the real-vs-fallback decision.
 */
export interface VoiceOpts {
  runDir: string;
  voice: string;
  /** Language of the narration text. */
  locale: string;
  dryRun?: boolean;
}

export interface Narration {
  /** `path` is "" when no audio was made. */
  audio: AudioRef;
  timing: Timing;
  /** Why there is no audio, or why its caption times are only estimated. */
  reason?: string;
}

export interface VisualOpts {
  runDir: string;
  seed: number;
  aspect: "9:16" | "16:9" | "1:1";
  timeoutMs: number;
  dryRun?: boolean;
  /** Make what an earlier run already made (--force). */
  force?: boolean;
}

/** What `estimateCost` of a visual provider gets. */
export interface VisualRequest {
  scene: Scene;
  opts: VisualOpts;
}

export interface CaptionOpts {
  runDir: string;
  style: "tiktok" | "lower-third" | "none";
  /** Language of the caption text. */
  locale: string;
}

export interface ScriptProvider extends ProviderMeta {
  generate(brief: Brief, opts: ScriptOpts): Promise<Script>;
}

export interface VoiceProvider extends ProviderMeta {
  synthesize(lines: NarrationLine[], opts: VoiceOpts): Promise<Narration>;
}

export interface VisualProvider extends ProviderMeta {
  kind: "still" | "clip" | "mixed";
  produce(scene: Scene, opts: VisualOpts): Promise<VisualAsset>;
  /** Lines for the user about what was produced in this run. */
  notes?(runDir: string, dryRun?: boolean): string[];
}

export interface CaptionProvider extends ProviderMeta {
  align(
    text: string[],
    timing: Timing,
    audio: AudioRef,
    opts: CaptionOpts,
  ): Promise<Captions>;
}

export interface MusicOpts {
  runDir: string;
  /** Requested bed character; `none` short-circuits to the fallback branch. */
  mode: MusicMode;
  /** Bed length — the full timeline duration, so the music covers the video. */
  durationSec: number;
  seed: number;
  timeoutMs: number;
  dryRun?: boolean;
}

export interface MusicProvider extends ProviderMeta {
  compose(opts: MusicOpts): Promise<MusicBed>;
}

export interface CaptureProvider extends ProviderMeta {
  guide(plan: CapturePlan): Promise<Instructions>;
  ingest(path: string): Promise<RawFootage>;
  /**
   * Optional live capture (backward-compatible). A provider that implements this
   * performs a real headed capture of `plan.url` and returns the produced
   * footage. Providers without it (e.g. `GuidedCaptureProvider`) remain the
   * key-optional fallback — the orchestrator only calls `record` when present.
   */
  record?(plan: CapturePlan): Promise<RawFootage>;
}

export interface Compositor extends ProviderMeta {
  render(spec: RenderSpec): Promise<VideoArtifact>;
}

export type Capability =
  | "script"
  | "voice"
  | "visual"
  | "caption"
  | "capture"
  | "music"
  | "compositor";

export type CapabilityProvider =
  | ScriptProvider
  | VoiceProvider
  | VisualProvider
  | CaptionProvider
  | CaptureProvider
  | MusicProvider
  | Compositor;
