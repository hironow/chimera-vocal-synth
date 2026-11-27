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
    note: "adult male at his brightest and tightest: strong closure, a ringing twang, steady",
    body: { female: 0, child: 0 },
    source: { f0: 125, brightness: 0.5, breathiness: 0.06, tension: 0.6, roughness: 0.03, fry: 0, pressure: 7.6 },
    artic: { epilarynx: 0.25 },
  },
  {
    name: "Middle-aged man",
    note: "adult male, settled: the darkest colour of the set, loose, with creak under it",
    body: { female: 0, child: 0 },
    source: { f0: 96, brightness: 0.12, breathiness: 0.18, tension: 0.45, roughness: 0.16, fry: 0.12, pressure: 7.0 },
    artic: { epilarynx: 0.05 },
  },
  {
    name: "Elderly man",
    note: "aged folds (a real lean toward the female anatomy: thin folds, wide open quotient); breathy, rough, creaky, and pitched above the middle-aged voice as aged men's are",
    body: { female: 0.4, child: 0 },
    source: { f0: 150, brightness: 0.15, breathiness: 0.45, tension: 0.35, roughness: 0.48, fry: 0.3, pressure: 7.0, vibratoDepth: 0 },
    artic: { epilarynx: 0 },
  },
  {
    name: "Young woman",
    note: "adult female, bright with a clear ring (twang), steady",
    body: { female: 1, child: 0 },
    source: { f0: 222, brightness: 0.45, breathiness: 0.12, tension: 0.55, roughness: 0.03, fry: 0, pressure: 7.4 },
    artic: { epilarynx: 0.32 },
  },
  {
    name: "Mature woman",
    note: "an older woman: the folds thicken (a lean back toward the male anatomy), so the voice sits lower and darker than the young one, with breath in it",
    body: { female: 0.85, child: 0 },
    source: { f0: 172, brightness: 0.18, breathiness: 0.28, tension: 0.45, roughness: 0.14, fry: 0.08, pressure: 7.0 },
    artic: { epilarynx: 0.08 },
  },
  {
    name: "Child",
    note: "child anatomy; the shortest folds and the smallest airway, light, bright and quick",
    body: { female: 0, child: 1 },
    source: { f0: 285, brightness: 0.45, breathiness: 0.08, tension: 0.4, roughness: 0.02, fry: 0, pressure: 7.2 },
    artic: { epilarynx: 0.15 },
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
