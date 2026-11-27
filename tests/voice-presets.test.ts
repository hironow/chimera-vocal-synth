// The voice presets are plain data (no engine), so these run without the wasm build.
import { describe, expect, test } from "bun:test";
import { VOICE_PRESETS, applyPreset, presetF0 } from "../src/wasm/voice-presets.ts";
import type { VoiceSource } from "../src/wasm/types.ts";

const SOURCE_KEYS = new Set(Object.keys({ f0: 0, glide: 0, pressure: 0, breathiness: 0, tension: 0, fry: 0, roughness: 0, vibratoDepth: 0, vibratoRate: 0, drift: 0, voiced: true, brightness: 0 } as VoiceSource));
// the articulators whose rest the phoneme planners leave alone — a preset may carry only these.
// velum is here although nasal phonemes target it: between nasals nothing does, so a preset's
// open velum rest is exactly what a nasal voice is
const FREE_ARTIC = new Set(["epilarynx", "ventricular", "lateral", "dorsum", "velum"]);

describe("voice presets", () => {
  test("the built-ins are named, documented and physically in range", () => {
    expect(VOICE_PRESETS.length).toBeGreaterThanOrEqual(12);
    expect(new Set(VOICE_PRESETS.map((p) => p.name)).size).toBe(VOICE_PRESETS.length);
    for (const p of VOICE_PRESETS) {
      expect(p.name.length).toBeGreaterThan(0);
      expect(p.note.length).toBeGreaterThan(0);
      expect(p.group.length).toBeGreaterThan(0);
      for (const w of [p.body.female, p.body.child]) expect(Number.isFinite(w) && w >= 0 && w <= 1).toBe(true);
      for (const [k, v] of Object.entries(p.source)) {
        expect(SOURCE_KEYS.has(k)).toBe(true);
        if (typeof v === "boolean") expect(k).toBe("voiced");
        else expect(Number.isFinite(v)).toBe(true);
      }
      expect(presetF0(p)).toBeGreaterThanOrEqual(40);
      expect(presetF0(p)).toBeLessThanOrEqual(1100);
      for (const k of ["breathiness", "tension", "fry", "roughness", "brightness"] as const) {
        const v = p.source[k];
        if (v !== undefined) expect(v >= 0 && v <= 1).toBe(true);
      }
      if (p.source.pressure !== undefined) expect(p.source.pressure > 0 && p.source.pressure <= 25).toBe(true);
      for (const [k, v] of Object.entries(p.artic ?? {})) {
        expect(FREE_ARTIC.has(k)).toBe(true);
        expect(v as number).toBeGreaterThanOrEqual(0);
        expect(v as number).toBeLessThanOrEqual(1);
      }
    }
  });

  test("the voices differ where a listener should hear them: pitch, colour and age", () => {
    const byName = new Map(VOICE_PRESETS.map((p) => [p.name, p]));
    // the male trio: age separates f0 (young > middle-aged; aged men rise again), roughness and breath
    const young = byName.get("Young man")!, middle = byName.get("Middle-aged man")!, old = byName.get("Elderly man")!;
    expect(presetF0(young)).toBeGreaterThan(presetF0(middle));
    expect(presetF0(old)).toBeGreaterThan(presetF0(middle));
    expect(old.source.roughness!).toBeGreaterThan(middle.source.roughness!);
    expect(old.source.breathiness!).toBeGreaterThan(middle.source.breathiness!);
    expect(old.body).not.toEqual(middle.body);
    // the women carry the female anatomy and sit below the child
    const woman = byName.get("Young woman")!, child = byName.get("Child")!;
    expect(woman.body.female).toBe(1);
    expect(presetF0(woman)).toBeGreaterThan(presetF0(byName.get("Mature woman")!));
    expect(presetF0(child)).toBeGreaterThan(presetF0(woman));
    expect(child.body.child).toBe(1);
  });

  test("the voice types differ from the people by what they do, not who they are", () => {
    const byName = new Map(VOICE_PRESETS.map((p) => [p.name, p]));
    // the whisper does not voice at all, whatever its nominal f0
    expect(byName.get("Whisper")!.source.voiced).toBe(false);
    // the falsetto sits above every modal voice and wears lighter folds than the young man's
    const fal = byName.get("Falsetto")!, young = byName.get("Young man")!;
    expect(presetF0(fal)).toBeGreaterThan(presetF0(young));
    expect(fal.source.tension!).toBeLessThan(young.source.tension!);
    // the deep bass sits below every modal male
    expect(presetF0(byName.get("Deep bass")!)).toBeLessThan(presetF0(byName.get("Middle-aged man")!));
    // the husky is rougher and tighter than the mature woman's settled voice
    const husk = byName.get("Husky woman")!, mature = byName.get("Mature woman")!;
    expect(husk.source.roughness!).toBeGreaterThan(mature.source.roughness!);
    expect(husk.source.tension!).toBeGreaterThan(mature.source.tension!);
    // the nasal voice rides the velum open; the changing voice lets the pitch wander
    expect(byName.get("Nasal")!.artic!.velum!).toBeGreaterThan(0.2);
    const teen = byName.get("Adolescent boy")!;
    expect(teen.source.drift!).toBeGreaterThan(20);
    expect(teen.body).not.toEqual(byName.get("Young man")!.body);
  });

  test("applyPreset lands the body first, then the source, then the articulators", () => {
    const calls: string[] = [];
    const p = VOICE_PRESETS[0];
    applyPreset(p, {
      setBody: (b) => { calls.push("body"); expect(b).toEqual(p.body); },
      setSource: (s) => { calls.push("source"); expect(s).toEqual(p.source); },
      setArtic: (a) => { calls.push("artic"); expect(a).toEqual(p.artic!); },
    });
    expect(calls).toEqual(["body", "source", "artic"]);
    // a preset without artic never touches the articulators
    calls.length = 0;
    const { artic: _dropped, ...bare } = VOICE_PRESETS[0];
    applyPreset(bare, {
      setBody: () => calls.push("body"),
      setSource: () => calls.push("source"),
      setArtic: () => calls.push("artic"),
    });
    expect(calls).toEqual(["body", "source"]);
  });
});
