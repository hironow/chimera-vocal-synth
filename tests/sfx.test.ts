// Kana sound effects through the wasm engine: the kana is a score, not a word (docs/designs/sfx.md).
// The mapping's shape is asserted in cargo (crates/chimera/tests/sfx.rs); here it is the wire —
// the facade reaches the engine, plans gestures, and kana-less text plans to silence.
import { describe, expect, test } from "bun:test";
import { initEngine } from "./harness.ts";

await initEngine();
const { sfxPlan, DEFAULT_SOURCE } = await import("../src/wasm/engine.ts");
const body = { female: 0, child: 0 };

describe("kana sound effects (sfxPlan)", () => {
  test("ドーン plans a boom: bursts and a long low body", () => {
    const plan = sfxPlan("ドーン", body);
    expect(plan.gestures.length).toBeGreaterThan(4);
    expect(plan.end).toBeGreaterThan(0.4);
  });

  test("ザーザー repeats the noise, ゴゴゴ repeats the hits, and kana-less text is silent", () => {
    const zaza = sfxPlan("ザーザー", body);
    expect(zaza.end).toBeGreaterThan(0.8);
    const gogos = sfxPlan("ゴゴゴ", body).gestures.length;
    const go = sfxPlan("ゴ", body).gestures.length;
    expect(gogos).toBeGreaterThan(go * 2);
    const quiet = sfxPlan("!!!", body);
    expect(quiet.gestures.length).toBe(0);
  });

  test("the plan schedules through the worklet ABI: records fit and the shape is the speech plan's", () => {
    const plan = sfxPlan("ガシャーン", body);
    expect(plan.gestures.length).toBeLessThan(4000);
    for (const g of plan.gestures) expect(g.t1).toBeGreaterThanOrEqual(g.t0);
    // the same Plan shape the speak path schedules
    expect(Object.keys(plan)).toEqual(expect.arrayContaining(["gestures", "segments", "end"]));
    expect(DEFAULT_SOURCE.f0).toBeGreaterThan(0);
  });
});
