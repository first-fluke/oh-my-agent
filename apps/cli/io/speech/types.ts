import { z } from "zod";

/**
 * Local speech backend of oma-voice (`voice.backend` in oma-config). `auto`
 * takes the first healthy one, Voicebox before VoiceStudio.
 */
export const VoiceBackendSchema = z.enum(["auto", "voicebox", "voicestudio"]);
export type VoiceBackend = z.infer<typeof VoiceBackendSchema>;

/** A recognised word, or a whole segment when the backend times no words. */
export interface SpokenPiece {
  text: string;
  start: number;
  end: number;
}
