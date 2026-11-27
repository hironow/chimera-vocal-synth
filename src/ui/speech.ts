/**
 * Main-thread speech planning: text/IPA → phrases → gestural plan → worklet. In the plugin Rust plans
 * and plays, and this follows what it says (docs/plugin.md, "Speak").
 */
import { create } from "zustand";
import { inPlugin } from "../audio/pluginBridge.ts";
import type { BodyMix } from "../wasm/types.ts";
import { EnglishG2P, JapaneseMorph, japaneseUnread, MandarinLexicon, hasHan, turkishPhrases, type Lang, type Phrase } from "../wasm/engine.ts";
import { tokenizeIpa } from "../wasm/engine.ts";
import { planPhrases, sfxPlan, type Plan, type Segment } from "../wasm/engine.ts";
import { engine } from "../audio/AudioEngine.ts";
import type { Gesture } from "../wasm/types.ts";
import { ipaPhraseTexts } from "./skipped.ts";
import { wordSpans, type WordSpan } from "./words.ts";

export const g2p = new EnglishG2P();
/** the Mandarin front end's lexicon, loaded when lyrics first have Han characters */
export const zh = new MandarinLexicon();
/** the Japanese front end's kanji dictionary, loaded when the words first have Han characters
 *  (speech reads them through it; there is no Mandarin speech to defer to) */
export const jp = new JapaneseMorph();

interface SpeechState {
  text: string;
  /** the text is IPA */
  ipa: boolean;
  /** the text is a kana sound effect (仮SE): the kana is a score, not a word */
  sfx: boolean;
  rate: number;
  /** in the plugin: the lines a note says, and the next one */
  lines: string[];
  cursor: number;
  edit: (e: { text?: string; ipa?: boolean; sfx?: boolean; rate?: number }) => void;
  setCursor: (i: number) => void;
}

export const useSpeech = create<SpeechState>((set) => ({
  text: "Hello. Can you hear me?",
  ipa: false,
  sfx: false,
  rate: 1,
  lines: [],
  cursor: 0,
  edit: (e) => {
    set(e);
    if (inPlugin) engine.pluginSpeech(e);
  },
  setCursor: (i) => {
    set({ cursor: i });
    engine.pluginSpeechCursor(i);
  },
}));

export interface SpokenPlan {
  plan: Plan;
  /** worklet-clock offset of the plan's time 0 (set when the worklet confirms) */
  offset: number | null;
  id: number;
  transcription: string;
  /** each word's span in the plan */
  words: WordSpan[];
}

let current: SpokenPlan | null = null;
/** the plan a stop cut short: its words are no longer being said */
let cutId = -1;
/** kanji in the text last spoken, which the reader skipped (kept here, so a remounted panel shows it) */
let unread: string[] = [];
const listeners = new Set<(p: SpokenPlan | null) => void>();
const notify = () => {
  for (const l of listeners) l(current);
};
engine.onPlanned((m) => {
  if (current && m.id === current.id) {
    current = { ...current, offset: m.t0 };
    for (const l of listeners) l(current);
  }
});

export function onPlan(l: (p: SpokenPlan | null) => void): () => void {
  listeners.add(l);
  return () => listeners.delete(l);
}

export function currentPlan(): SpokenPlan | null {
  return current;
}

/** Kanji the last Speak skipped (none for IPA, or after a consonant pad). */
export function unreadKanji(): string[] {
  return unread;
}

/** A pad on the consonant chart replaces the transcription: what wasn't read no longer applies. */
export function clearUnreadKanji(): void {
  unread = [];
  notify();
}

export function ipaToPhrases(text: string): Phrase[] {
  return ipaPhraseTexts(text).map((p) => ({ segments: tokenizeIpa(p), intonation: "statement" as const, pause: 0.3, words: [] }));
}

export function transcribe(phrases: { segments: Segment[]; intonation?: string }[]): string {
  return phrases.map((p) => p.segments.map((s) => (s.stress === 1 ? "ˈ" : s.stress === 2 ? "ˌ" : "") + s.ipa + (s.wordEnd ? " " : "")).join("").trim() + (p.intonation === "question" ? "?" : "")).join(" | ");
}

/** Play kana as a sound effect: the kana is a score, not a word (docs/designs/sfx.md). Kana-less
 *  text plans to silence — the box's placeholder says what to type. */
function speakSfx(text: string, o: { body: BodyMix }): SpokenPlan | null {
  const plan = sfxPlan(text, o.body);
  if (!plan.gestures.length) {
    current = null;
    notify();
    return null;
  }
  clearUnreadKanji();
  const id = engine.schedule({ gestures: plan.gestures.map((g: Gesture) => ({ ...g, targets: { ...g.targets } })), segments: plan.segments, end: plan.end });
  // the transcription echoes the kana: a sound effect has no IPA reading to show
  const kana = [...text].filter((c) => /[\u3041-\u30FF]/.test(c)).join("");
  current = { plan, offset: null, id, transcription: kana || text.trim(), words: [] };
  for (const l of listeners) l(current);
  return current;
}

export function speakPhrases(phrases: { segments: Segment[]; intonation?: "statement" | "question" | "flat"; pause?: number; words?: string[] }[], o: { body: BodyMix; rate: number; f0: number }): SpokenPlan {
  const plan = planPhrases(phrases, { body: o.body, t0: 0, rate: o.rate, f0: o.f0 });
  const id = engine.schedule({ gestures: plan.gestures.map((g: Gesture) => ({ ...g, targets: { ...g.targets } })), segments: plan.segments, end: plan.end });
  current = { plan, offset: null, id, transcription: transcribe(phrases), words: wordSpans(phrases, plan) };
  for (const l of listeners) l(current);
  return current;
}

/** Say text: IPA, or words read as `lang` (English unless said; kana reads as Japanese whichever
 *  lang is chosen — the engine checks the script first). */
export async function speakText(text: string, o: { ipa?: boolean; sfx?: boolean; lang?: Lang; body: BodyMix; rate: number; f0: number }): Promise<SpokenPlan | null> {
  if (!text.trim()) return null;
  // a kana sound effect: the kana is a score, not a word — no dictionaries, no prosody
  if (o.sfx) return speakSfx(text, o);
  // the dictionary loads when the words need it; what it can't read is the notice below
  if (!o.ipa && hasHan(text)) {
    try {
      await jp.load();
    } catch {
      // unavailable: the kanji is simply what the notice reports
    }
  }
  unread = o.ipa ? [] : japaneseUnread(text);
  let phrases: Phrase[];
  if (o.ipa) phrases = ipaToPhrases(text);
  else if (o.lang === "tr") phrases = turkishPhrases(text);
  else {
    try {
      await g2p.load();
    } catch {
      // dictionary unavailable: the letter-to-sound rules still work
    }
    phrases = g2p.toPhrases(text);
  }
  if (!phrases.length) {
    // nothing readable (kanji alone): the last transcription is not this text's
    current = null;
    notify();
    return null;
  }
  return speakPhrases(phrases, o);
}

export function stopSpeaking(): void {
  engine.stopSpeech();
  if (current) cutId = current.id;
}

/** Whether an utterance is sounding: scheduled (or waiting for the worklet) and not over or stopped. */
export function speakingNow(): boolean {
  const p = current;
  if (!p || p.id === cutId) return false;
  const t = engine.voiceClock();
  if (p.offset === null || t === null) return true;
  return t - p.offset < p.plan.end;
}

/** The word being spoken now (null between words and once the speech is over or stopped). */
export function spokenWordNow(): { key: string; text: string } | null {
  const p = current;
  const t = engine.voiceClock();
  if (!p || p.offset === null || t === null || p.id === cutId) return null;
  const pt = t - p.offset;
  const i = p.words.findIndex((w) => pt >= w.t0 && pt < w.t1 + 0.05);
  return i < 0 ? null : { key: `${p.id}:${i}`, text: p.words[i].text };
}

// ---- in the plugin: what Rust is saying

/** `spokenLine` values: bridge's NOT_SPEAKING and SAYING_PAD. */
const NOT_SPEAKING = -1, SAYING_PAD = -2;
let spokenSerial = -1;

/** Rust's spoken serial changed: fetch that plan, unless it has been replaced since it started. */
export async function followSpoken(serial: number, line: number, generation: number, t0: number): Promise<void> {
  if (serial === spokenSerial) return;
  spokenSerial = serial;
  // what was sounding has stopped, whether or not the reply below is usable
  if (current) cutId = current.id;
  if (line === NOT_SPEAKING) return;
  const r = await fetch(line === SAYING_PAD ? "/speech/pad" : `/speech/${line}`, { cache: "no-store" });
  if (!r.ok) return;
  const got = (await r.json()) as { generation: number; phrases: Phrase[]; plan: Plan };
  // a plan from another generation isn't what's sounding, and another line may have started by now
  if (got.generation !== generation || serial !== spokenSerial) return;
  current = { plan: got.plan, offset: t0, id: serial, transcription: transcribe(got.phrases), words: wordSpans(got.phrases, got.plan) };
  for (const l of listeners) l(current);
}
