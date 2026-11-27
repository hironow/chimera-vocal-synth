/**
 * Render every voice preset speaking one sentence, for listening and for the measured check that
 * the presets differ where they should (f0, jitter, brightness). Writes WAVs to
 * private/output/presets/ and prints a table.
 *
 *   bun tools/render-presets.ts          (needs bun run wasm once)
 *
 * This drives the engine's audio-thread ABI directly (one instance per preset, as the worklet
 * does), with the plan built the way the app builds it: planPhrases with the preset's body and f0.
 */
import { fileURLToPath } from "node:url";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { initChimera } from "../src/wasm/chimera.ts";
import { writeGestures, CONTROL_KEYS } from "../src/wasm/wire.ts";
import type { Gesture } from "../src/wasm/types.ts";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const OUT = `${ROOT}private/output/presets`;
const SENTENCE = "こんにちは。わたしの声をきいてください。";
const FS = 48000;
const TAIL = 0.4; // s past the plan's end (release ramps and the room's decay)

await initChimera(readFileSync(`${ROOT}src/wasm/chimera.wasm`));
const eng = await import("../src/wasm/engine.ts");
const vp = await import("../src/wasm/voice-presets.ts");
const jp = new eng.JapaneseMorph();
await jp.load(`file://${ROOT}public/data/lindera-ipadic`);

type Fn = (...a: number[]) => number;
type Exports = { memory: WebAssembly.Memory } & Record<string, Fn>;

function renderPreset(p: (typeof vp.VOICE_PRESETS)[number]): Float32Array {
  const plan = eng.planPhrases(new eng.EnglishG2P().toPhrases(SENTENCE), { body: p.body, t0: 0, rate: 1, f0: vp.presetF0(p) });
  const x = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(`${ROOT}src/wasm/chimera.wasm`)), {}).exports as unknown as Exports;
  const fn: (n: string) => Fn = (n) => x[n];
  const h = fn("engine_new")(FS);
  fn("engine_set_body")(h, p.body.female, p.body.child);
  const values = new Float64Array(x.memory.buffer, fn("engine_values")(h), 32).fill(NaN);
  const source = { ...eng.DEFAULT_SOURCE, ...p.source } as Record<string, number | boolean>;
  const SOURCE_KEYS = ["f0", "glide", "pressure", "breathiness", "tension", "fry", "roughness", "vibratoDepth", "vibratoRate", "drift", "voiced", "brightness"];
  for (const [k, v] of Object.entries(source)) values[SOURCE_KEYS.indexOf(k)] = typeof v === "boolean" ? (v ? 1 : 0) : v;
  fn("engine_set_source")(h);
  if (p.artic) {
    const a = new Float64Array(x.memory.buffer, fn("engine_values")(h), 32).fill(NaN);
    for (const [k, v] of Object.entries(p.artic)) a[CONTROL_KEYS.indexOf(k as never)] = v as number;
    fn("engine_set_artic")(h, 2);
  }
  const n = writeGestures(x.memory.buffer, fn("engine_records")(h), plan.gestures as Gesture[], 4000);
  fn("engine_schedule")(h, n, 0, 0);
  const total = Math.ceil((plan.end + TAIL) * FS);
  const out = new Float32Array(total);
  for (let i = 0; i < total; i += 128) {
    const m = Math.min(128, total - i);
    out.set(new Float32Array(x.memory.buffer, fn("engine_render")(h, m), m), i);
  }
  fn("engine_free")(h);
  return out;
}

function writeWav(path: string, s: Float32Array): void {
  const pcm = new Int16Array(s.length);
  for (let i = 0; i < s.length; i++) pcm[i] = Math.max(-32768, Math.min(32767, Math.round(s[i] * 32767)));
  const b = Buffer.alloc(44 + pcm.length * 2);
  b.write("RIFF", 0), b.writeUInt32LE(36 + pcm.length * 2, 4), b.write("WAVEfmt ", 8), b.writeUInt32LE(16, 16), b.writeUInt16LE(1, 20), b.writeUInt16LE(1, 22), b.writeUInt32LE(FS, 24), b.writeUInt32LE(FS * 2, 28), b.writeUInt16LE(2, 32), b.writeUInt16LE(16, 34), b.write("data", 36), b.writeUInt32LE(pcm.length * 2, 40);
  Buffer.from(pcm.buffer).copy(b, 44);
  writeFileSync(path, b);
}

/** the normalized autocorrelation at one lag of one window (1 = a perfect period). */
function normR(s: Float32Array, w: number, lag: number, W: number): number {
  let r = 0, e1 = 0, e2 = 0;
  for (let i = 0; i < W - lag; i += 2) {
    r += s[w + i] * s[w + i + lag];
    e1 += s[w + i] * s[w + i];
    e2 += s[w + i + lag] * s[w + i + lag];
  }
  return r / Math.sqrt(e1 * e2);
}

/** f0 (octave-safe normalized autocorrelation, 80–400 Hz), periodicity, spectral tilt (dB). */
function analyze(s: Float32Array): { f0: number; periodicity: number; tilt: number } {
  const W = Math.round(0.03 * FS), lagMin = Math.round(FS / 400), lagMax = Math.round(FS / 80);
  const f0s: number[] = [], r0s: number[] = [];
  for (let w = 0; w + W <= s.length; w += W) {
    let e = 0;
    for (let i = 0; i < W; i++) e += s[w + i] * s[w + i];
    if (Math.sqrt(e / W) < 0.005) continue;
    let best = 0, bestLag = 0;
    for (let lag = lagMin; lag <= lagMax; lag++) {
      const n = normR(s, w, lag, W);
      if (n > best) (best = n), (bestLag = lag);
    }
    if (best > 0.3) {
      // the octave guard: a periodic signal correlates at every multiple of its period, and the
      // longest one can edge out the true one — walk down the exact sub-multiples while they
      // stay within 10% of the best (a non-period lag falls far short)
      let lag = bestLag, rBest = best;
      for (;;) {
        const half = Math.round(lag / 2);
        if (half < lagMin) break;
        const r = normR(s, w, half, W);
        if (r < rBest * 0.9) break;
        (lag = half), (rBest = Math.max(rBest, r));
      }
      f0s.push(FS / lag), r0s.push(rBest);
    }
  }
  if (!f0s.length) return { f0: 0, periodicity: 0, tilt: 0 };
  f0s.sort((a, b) => a - b);
  r0s.sort((a, b) => a - b);
  // tilt over the loudest 2048-sample window: energy 2–5 kHz against 0.2–1 kHz
  let peak = 0, at = 0;
  for (let w = 0; w + 2048 <= s.length; w += 1024) {
    let e = 0;
    for (let i = 0; i < 2048; i++) e += s[w + i] * s[w + i];
    if (e > peak) (peak = e), (at = w);
  }
  const band = (lo: number, hi: number) => {
    let e = 0;
    for (let k = Math.max(1, Math.ceil((lo * 2048) / FS)); k < Math.floor((hi * 2048) / FS); k++) {
      let re = 0, im = 0;
      const f = (k * FS) / 2048;
      for (let i = 0; i < 2048; i += 4) {
        const win = 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / 2048);
        re += s[at + i] * win * Math.cos((2 * Math.PI * f * i) / FS);
        im -= s[at + i] * win * Math.sin((2 * Math.PI * f * i) / FS);
      }
      e += re * re + im * im;
    }
    return e;
  };
  const low = band(200, 1000), high = band(2000, 5000);
  return { f0: f0s[Math.floor(f0s.length / 2)], periodicity: r0s[Math.floor(r0s.length / 2)], tilt: low > 0 && high > 0 ? 10 * Math.log10(high / low) : 0 };
}

/** 1.2 s of the gated voice on the preset's settings alone (a steady vowel, no plan): its fingerprint. */
function steadyVoice(p: (typeof vp.VOICE_PRESETS)[number]): Float32Array {
  const x = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(`${ROOT}src/wasm/chimera.wasm`)), {}).exports as unknown as Exports;
  const fn: (n: string) => Fn = (n) => x[n];
  const h = fn("engine_new")(FS);
  fn("engine_set_body")(h, p.body.female, p.body.child);
  const values = new Float64Array(x.memory.buffer, fn("engine_values")(h), 32).fill(NaN);
  const source = { ...eng.DEFAULT_SOURCE, ...p.source } as Record<string, number | boolean>;
  const SOURCE_KEYS = ["f0", "glide", "pressure", "breathiness", "tension", "fry", "roughness", "vibratoDepth", "vibratoRate", "drift", "voiced", "brightness"];
  for (const [k, v] of Object.entries(source)) values[SOURCE_KEYS.indexOf(k)] = typeof v === "boolean" ? (v ? 1 : 0) : v;
  fn("engine_set_source")(h);
  if (p.artic) {
    const a = new Float64Array(x.memory.buffer, fn("engine_values")(h), 32).fill(NaN);
    for (const [k, v] of Object.entries(p.artic)) a[CONTROL_KEYS.indexOf(k as never)] = v as number;
    fn("engine_set_artic")(h, 2);
  }
  fn("engine_set_gate")(h, 1);
  const total = Math.round(1.2 * FS);
  const out = new Float32Array(total);
  for (let i = 0; i < total; i += 128) {
    const m = Math.min(128, total - i);
    out.set(new Float32Array(x.memory.buffer, fn("engine_render")(h, m), m), i);
  }
  fn("engine_free")(h);
  return out.slice(Math.round(0.3 * FS)); // past the onset: the held voice
}

const slug = (n: string) => n.toLowerCase().replaceAll(" ", "-");
mkdirSync(OUT, { recursive: true });
console.log(`sentence: ${SENTENCE}  →  ${OUT.replace(ROOT, "")}/`);
console.log("preset              f0 (Hz)  periodicity  tilt 2-5k/0.2-1k    rms   [steady vowel; wavs are the sentence]");
for (const p of vp.VOICE_PRESETS) {
  const s = renderPreset(p);
  writeWav(`${OUT}/${slug(p.name)}.wav`, s);
  const steady = steadyVoice(p);
  const { f0, periodicity, tilt } = analyze(steady);
  let rms = 0;
  for (let i = 0; i < steady.length; i++) rms += steady[i] * steady[i];
  rms = Math.sqrt(rms / steady.length);
  console.log(`${p.name.padEnd(18)} ${f0.toFixed(0).padStart(6)}    ${periodicity.toFixed(3).padStart(8)}    ${tilt.toFixed(1).padStart(8)} dB  ${rms.toFixed(3).padStart(6)}`);
}
console.log("listen to the WAVs; the presets should read as distinct people, not as knobs.");
