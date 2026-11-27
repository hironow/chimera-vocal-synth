/**
 * Voice presets: named voices a page can offer as a picker, built on the engine's own public
 * settings — the body blend (BodyMix), the glottis (VoiceSource) and the two articulators the
 * phoneme planners leave free (epilarynx, the twang tube; ventricular, the false folds).
 *
 * This module is part of the embedding surface (src/wasm/): the app and any page that borrows the
 * facade both import it, so a preset reads identically everywhere. It must import without the
 * engine loaded (no import of engine.ts — the facade calls the engine as it is imported).
 */
import type { BodyMix, HumanArtic, VoiceSource } from "./types.ts";

export interface VoicePreset {
  /** display name (labels stay English, as the app's own do) */
  name: string;
  /** one line on what the voice is and where its settings come from (a picker's title) */
  note: string;
  body: BodyMix;
  /** overrides over the engine's default source */
  source: Partial<VoiceSource>;
  /** only the articulators the phoneme planners never target; the phonemes own the rest */
  artic?: Partial<HumanArtic>;
}

/**
 * The built-in voices: one body each of the human range, differentiated by what age and sex do to
 * the physiology — fold length and mass (f0), open quotient (breathiness), closure abruptness
 * (brightness), jitter (roughness), lung effort (pressure) and the twang tube (epilarynx).
 */
export const VOICE_PRESETS: readonly VoicePreset[] = [
  {
    name: "Young man",
    note: "adult male; bright, steady, a little pressed (folds at their full length and mass)",
    body: { female: 0, child: 0 },
    source: { f0: 120, brightness: 0.4, breathiness: 0.08, tension: 0.55, roughness: 0.04, fry: 0, pressure: 7.4 },
    artic: { epilarynx: 0.15 },
  },
  {
    name: "Middle-aged man",
    note: "adult male; the engine's own colour, darker and a little looser than the young voice",
    body: { female: 0, child: 0 },
    source: { f0: 105, brightness: 0.22, breathiness: 0.16, tension: 0.5, roughness: 0.14, fry: 0.08, pressure: 7.2 },
    artic: { epilarynx: 0.1 },
  },
  {
    name: "Elderly man",
    note: "aged folds (a lean toward the female anatomy: thinner folds, more open quotient); breathy, rough, creaky, and higher-pitched than the middle-aged voice as aged men's are",
    body: { female: 0.3, child: 0 },
    source: { f0: 138, brightness: 0.18, breathiness: 0.38, tension: 0.42, roughness: 0.42, fry: 0.22, pressure: 7.0, vibratoDepth: 0 },
    artic: { epilarynx: 0.05 },
  },
  {
    name: "Young woman",
    note: "adult female; bright with a slight ring (twang), steady",
    body: { female: 1, child: 0 },
    source: { f0: 212, brightness: 0.36, breathiness: 0.14, tension: 0.5, roughness: 0.04, fry: 0, pressure: 7.2 },
    artic: { epilarynx: 0.22 },
  },
  {
    name: "Mature woman",
    note: "adult female; lower and softer than the young voice, a little breathier",
    body: { female: 1, child: 0 },
    source: { f0: 188, brightness: 0.26, breathiness: 0.22, tension: 0.5, roughness: 0.12, fry: 0.04, pressure: 7.0 },
    artic: { epilarynx: 0.12 },
  },
  {
    name: "Child",
    note: "child anatomy; the shortest folds and the smallest airway, light and bright",
    body: { female: 0, child: 1 },
    source: { f0: 262, brightness: 0.4, breathiness: 0.1, tension: 0.45, roughness: 0.03, fry: 0, pressure: 7.0 },
    artic: { epilarynx: 0.1 },
  },
];

/** f0 a plan should start from (the preset's own, or the engine default's 110). */
export function presetF0(p: Pick<VoicePreset, "source">): number {
  return p.source.f0 ?? 110; // DEFAULT_SOURCE.f0, kept literal: this module imports without the engine
}

/**
 * Put a preset on a voice. The order is not stylistic: setBody rebuilds the airway and re-derives
 * the body's default f0, which the preset's own f0 then replaces — so the source must land after
 * the body. The articulators go last.
 */
export function applyPreset(
  p: VoicePreset,
  api: {
    setBody(b: BodyMix): void;
    setSource(s: Partial<VoiceSource>): void;
    setArtic(a: Partial<HumanArtic>): void;
  },
): void {
  api.setBody(p.body);
  api.setSource(p.source);
  if (p.artic) api.setArtic(p.artic);
}
