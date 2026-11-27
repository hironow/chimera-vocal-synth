/**
 * A CHIMERA voice inside another web frontend — no React, no app code. This borrows exactly two
 * layers of this repository and nothing from src/ui/:
 *
 *   1. the engine's main-thread facade (src/wasm/): the G2P, the dictionaries, the phrase
 *      planner — kana and kanji are read engine-side (japanese_speech / lyrics_in);
 *   2. the audio layer (src/audio/AudioEngine.ts + src/worklet/): the AudioContext, the worklet
 *      (which instantiates its own copy of the same wasm module) and gesture scheduling.
 *
 * The boot order is the app's main.tsx rule, and it is not optional: the facade calls the engine
 * as it is imported (its catalogue is built at module level), so nothing may import it before
 * initChimera() resolves. That is why the facade imports below sit inside the boot's then().
 */
import { initChimera } from "../../src/wasm/chimera.ts";
import type { BodyMix } from "../../src/wasm/types.ts";

const el = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const status = (t: string) => { el("status").textContent = t; };
/** the adult male (the same BodyMix the app's sliders produce) */
const MALE: BodyMix = { female: 0, child: 0 };

type Facade = typeof import("../../src/wasm/engine.ts");
type Audio = typeof import("../../src/audio/AudioEngine.ts");
let eng: Facade | null = null;
let g2p: InstanceType<Facade["EnglishG2P"]> | null = null;
let jp: InstanceType<Facade["JapaneseMorph"]> | null = null;
let engine: Audio["engine"] | null = null;
/** the voice presets (shared with the app, from src/wasm/voice-presets.ts) and the one in the picker */
type Preset = import("../../src/wasm/voice-presets.ts").VoicePreset;
let presets: readonly Preset[] = [];
let f0Of: ((p: Preset) => number) | null = null;
let voice: Preset | null = null; // null = the page's default: the adult male at 110 Hz

/** the voice chips: a row of one-tap voices, grouped by the presets' own `group` field, with the
 * page's default voice first so a visitor can always come back. A select hides twelve voices
 * behind a click; the chips make the whole range visible and each switch one tap. */
function buildVoices(): void {
  if (!engine || !eng) return;
  const wrap = el<HTMLDivElement>("voices");
  wrap.textContent = "";
  const chip = (label: string, title: string, on: () => void): HTMLButtonElement => {
    const b = document.createElement("button");
    b.textContent = label;
    b.title = title;
    b.setAttribute("aria-pressed", "false");
    b.onclick = () => {
      for (const c of wrap.querySelectorAll("button")) c.classList.remove("on"), c.setAttribute("aria-pressed", "false");
      b.classList.add("on");
      b.setAttribute("aria-pressed", "true");
      on();
    };
    wrap.append(b);
    return b;
  };
  chip("Adult male", "the page's default voice: the adult male at 110 Hz", () => {
    voice = null;
    engine!.setBody(MALE);
    engine!.setSource(eng!.DEFAULT_SOURCE);
    engine!.setArtic(eng!.NEUTRAL);
    status("Adult male — the page's default voice");
  }).classList.add("on");
  let group = "";
  for (const p of presets) {
    if (p.group !== group) {
      group = p.group;
      const label = document.createElement("span");
      label.className = "vg";
      label.textContent = group;
      wrap.append(label);
    }
    chip(p.name, p.note, () => {
      // the app's order, which wasm/voice-presets.ts documents: the body first (it rebuilds the
      // airway and re-derives f0), then the source, then the articulators
      engine!.setBody(p.body);
      engine!.setSource(p.source);
      if (p.artic) engine!.setArtic(p.artic);
      voice = p;
      status(`${p.name} — ${p.note}`);
    });
  }
}

const speak = async (): Promise<void> => {
  if (!eng || !g2p || !jp || !engine) return;
  const text = el<HTMLTextAreaElement>("text").value.trim();
  if (!text) return;
  // the context must start inside the tap (iOS Safari refuses a later resume: silence, no error)
  await engine.start();
  status("dictionaries…");
  try {
    await g2p.load();
  } catch {
    // unavailable: the letter-to-sound rules still speak
  }
  if (eng.hasHan(text)) {
    try {
      await jp.load();
    } catch {
      // unavailable: the kanji is what the notice reports
    }
  }
  // text → phrases: kana and kanji read as Japanese engine-side, the rest as English
  const phrases = g2p.toPhrases(text);
  const unread = eng.japaneseUnread(text);
  // phrases → gestures, then onto the worklet (t0 0: schedule() places it on the voice clock);
  // the picked preset's body and f0 lead the plan, the live voice carries the rest of its settings
  const plan = eng.planPhrases(phrases, { body: voice?.body ?? MALE, t0: 0, rate: 1, f0: voice && f0Of ? f0Of(voice) : 110 });
  const id = engine.schedule({
    gestures: plan.gestures.map((g) => ({ ...g, targets: { ...g.targets } })),
    segments: plan.segments,
    end: plan.end,
  });
  const ipa = phrases
    .map((p) => p.segments.map((s) => (s.stress === 1 ? "ˈ" : s.stress === 2 ? "ˌ" : "") + s.ipa + (s.wordEnd ? " " : "")).join("").trim())
    .join(" | ");
  el("out").textContent = (unread.length ? `Not read: ${unread.join(" ")} (kanji: use 漢字《かんじ》)\n` : "") + `/${ipa}/`;
  status(`playing #${id} (${plan.end.toFixed(2)} s, ${plan.gestures.length} gestures)`);
};

el("speak").onclick = () => void speak();
el("stop").onclick = () => engine?.stopSpeech();

/** The sound-effect window (仮SE), separate from the speech box on purpose: here the kana is a
 * score, not a word — no dictionaries, no prosody, no lexicon (reference/designs/sfx.md in
 * the handover; docs/designs/sfx.md in the repo). The plan
 * rides the same schedule path as speech, on the body the voice picker holds. */
const playSfx = async (): Promise<void> => {
  if (!eng || !engine) return;
  const text = el<HTMLTextAreaElement>("sfxText").value.trim();
  if (!text) return;
  await engine.start();
  const plan = eng.sfxPlan(text, voice?.body ?? MALE);
  const elStatus = document.getElementById("sfxStatus") as HTMLElement;
  if (!plan.gestures.length) {
    elStatus.textContent = "かなが無い: 効果音はかなで書く (ドーン, ザーザー)";
    return;
  }
  engine.schedule({
    gestures: plan.gestures.map((g) => ({ ...g, targets: { ...g.targets } })),
    segments: plan.segments,
    end: plan.end,
  });
  elStatus.textContent = `${plan.gestures.length} gestures, ${plan.end.toFixed(2)} s`;
};

el("sfx").onclick = () => void playSfx();

// a handle for smoke tests and for any script that wants to know or drive the voice without the
// TS sources (the app's mount.tsx does the same with __chimeraEngine): the preset list, the one
// in use, and the same apply path the chips run
(window as unknown as { __voice: object }).__voice = {
  get engine() { return engine; },
  speak,
  playSfx,
  get presets() { return presets; },
  get voice() { return voice; },
  applyVoice(p: Preset) {
    if (!engine) return;
    engine.setBody(p.body);
    engine.setSource(p.source);
    if (p.artic) engine.setArtic(p.artic);
    voice = p;
  },
};

void initChimera()
  .then(async () => {
    eng = await import("../../src/wasm/engine.ts");
    const vp = await import("../../src/wasm/voice-presets.ts");
    const audio = await import("../../src/audio/AudioEngine.ts");
    g2p = new eng.EnglishG2P();
    jp = new eng.JapaneseMorph();
    engine = audio.engine;
    presets = vp.VOICE_PRESETS;
    f0Of = vp.presetF0;
    buildVoices();
    el<HTMLButtonElement>("speak").disabled = false;
    status("engine ready — press Speak");
  })
  .catch((e: unknown) => status(`load failed: ${e instanceof Error ? e.message : String(e)}`));
