// The voice presets are plain data (no engine), so these run without the wasm build.
import { describe, expect, test } from "bun:test";
import { VOICE_PRESETS, applyPreset, presetF0 } from "../src/wasm/voice-presets.ts";
import type { VoiceSource } from "../src/wasm/types.ts";

const SOURCE_KEYS = new Set(Object.keys({ f0: 0, glide: 0, pressure: 0, breathiness: 0, tension: 0, fry: 0, roughness: 0, vibratoDepth: 0, vibratoRate: 0, drift: 0, voiced: true, brightness: 0 } as VoiceSource));
// the articulators the phoneme planners leave free — a preset may carry only these
const FREE_ARTIC = new Set(["epilarynx", "ventricular", "lateral", "dorsum"]);

describe("voice presets", () => {
  test("the built-ins are named, documented and physically in range", () => {
    expect(VOICE_PRESETS.length).toBeGreaterThanOrEqual(6);
    expect(new Set(VOICE_PRESETS.map((p) => p.name)).size).toBe(VOICE_PRESETS.length);
    for (const p of VOICE_PRESETS) {
      expect(p.name.length).toBeGreaterThan(0);
      expect(p.note.length).toBeGreaterThan(0);
      for (const w of [p.body.female, p.body.child]) expect(Number.isFinite(w) && w >= 0 && w <= 1).toBe(true);
      for (const [k, v] of Object.entries(p.source)) {
        expect(SOURCE_KEYS.has(k)).toBe(true);
        expect(Number.isFinite(v as number)).toBe(true);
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
