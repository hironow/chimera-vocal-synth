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
  /** the family the preset belongs to, for pickers that group ("People", "Voices") */
  group: string;
  body: BodyMix;
  /** overrides over the engine's default source */
  source: Partial<VoiceSource>;
  /** the articulators whose rest the phoneme planners leave alone (see the set notes) */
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
    group: "People",
    note: "adult male at his brightest and tightest: strong closure, a ringing twang, steady",
    body: { female: 0, child: 0 },
    source: { f0: 125, brightness: 0.5, breathiness: 0.06, tension: 0.6, roughness: 0.03, fry: 0, pressure: 7.6 },
    artic: { epilarynx: 0.25 },
  },
  {
    name: "Middle-aged man",
    group: "People",
    note: "adult male, settled: the darkest colour of the set, loose, with creak under it",
    body: { female: 0, child: 0 },
    source: { f0: 96, brightness: 0.12, breathiness: 0.18, tension: 0.45, roughness: 0.16, fry: 0.12, pressure: 7.0 },
    artic: { epilarynx: 0.05 },
  },
  {
    name: "Elderly man",
    group: "People",
    note: "aged folds (a real lean toward the female anatomy: thin folds, wide open quotient); breathy, rough, creaky, and pitched above the middle-aged voice as aged men's are",
    body: { female: 0.4, child: 0 },
    source: { f0: 150, brightness: 0.15, breathiness: 0.45, tension: 0.35, roughness: 0.48, fry: 0.3, pressure: 7.0, vibratoDepth: 0 },
    artic: { epilarynx: 0 },
  },
  {
    name: "Young woman",
    group: "People",
    note: "adult female, bright with a clear ring (twang), steady",
    body: { female: 1, child: 0 },
    source: { f0: 222, brightness: 0.45, breathiness: 0.12, tension: 0.55, roughness: 0.03, fry: 0, pressure: 7.4 },
    artic: { epilarynx: 0.32 },
  },
  {
    name: "Mature woman",
    group: "People",
    note: "an older woman: the folds thicken (a lean back toward the male anatomy), so the voice sits lower and darker than the young one, with breath in it",
    body: { female: 0.85, child: 0 },
    source: { f0: 172, brightness: 0.18, breathiness: 0.28, tension: 0.45, roughness: 0.14, fry: 0.08, pressure: 7.0 },
    artic: { epilarynx: 0.08 },
  },
  {
    name: "Child",
    group: "People",
    note: "child anatomy; the shortest folds and the smallest airway, light, bright and quick",
    body: { female: 0, child: 1 },
    source: { f0: 285, brightness: 0.45, breathiness: 0.08, tension: 0.4, roughness: 0.02, fry: 0, pressure: 7.2 },
    artic: { epilarynx: 0.15 },
  },
  // the voice types: not ages or sexes but qualities - what the breath, the registers, the
  // texture and the nose do to a voice. The whisper owns `voiced`; the nasal voice holds the
  // velum's rest open (only nasal phonemes target the velum, so the rest persists elsewhere);
  // the changing voice wears the adolescent anatomy and lets the pitch wander (drift).
  {
    name: "Whisper",
    group: "Voices",
    note: "no fold vibration at all: breath shaped by the airway (the folds never voice)",
    body: { female: 0, child: 0 },
    source: { f0: 140, voiced: false, pressure: 9, tension: 0.3, roughness: 0, fry: 0 },
  },
  {
    name: "Falsetto",
    group: "Voices",
    note: "the light register above the modal voice: thin folds, little tension, airy",
    body: { female: 0.25, child: 0 },
    source: { f0: 320, brightness: 0.35, breathiness: 0.3, tension: 0.2, roughness: 0.06, fry: 0, pressure: 7.2 },
    artic: { epilarynx: 0.1 },
  },
  {
    name: "Deep bass",
    group: "Voices",
    note: "the bottom of the range, pressed and dark: a narrator's low register (kept clear of creak, which the fry axis owns)",
    body: { female: 0, child: 0 },
    source: { f0: 84, brightness: 0.08, breathiness: 0.12, tension: 0.6, roughness: 0.12, fry: 0.08, pressure: 7.4 },
    artic: { epilarynx: 0.12 },
  },
  {
    name: "Husky woman",
    group: "Voices",
    note: "a woman's rough, tight voice: pressed folds with real jitter, brighter than creak",
    body: { female: 0.75, child: 0 },
    source: { f0: 185, brightness: 0.3, breathiness: 0.22, tension: 0.7, roughness: 0.42, fry: 0.12, pressure: 7.2 },
    artic: { epilarynx: 0.15 },
  },
  {
    name: "Nasal",
    group: "Voices",
    note: "the nose rides open the whole time (the velum's rest, which only nasal phonemes move): the caught-a-cold voice",
    body: { female: 0, child: 0 },
    source: { f0: 108, brightness: 0.2, breathiness: 0.25, tension: 0.4, roughness: 0.1, fry: 0 },
    artic: { velum: 0.3 },
  },
  {
    name: "Adolescent boy",
    group: "Voices",
    note: "the voice changing: folds caught between a child's and a man's, and the pitch wanders (wide drift) and breaks",
    body: { female: 0.2, child: 0.4 },
    source: { f0: 155, brightness: 0.35, breathiness: 0.15, tension: 0.45, roughness: 0.28, fry: 0.05, drift: 45 },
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
