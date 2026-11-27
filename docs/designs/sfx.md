# Kana sound effects (仮SE)

Status: Approved (v1) · initial 2026-11-28

## What and why

Speak's **SFX** toggle: type what a manga draws as 描き文字 — ドーン, ザーザー, ゴゴゴ — and the
voice plays it as a **sound effect**, not as a spoken word. The use is 仮SE: a temporary effect
that says what kind of sound happens, replaced by production foley later. The bar is
communicative, not convincing, and the mapping stays shallow on purpose. `chimera render sfx`
writes the same sound as a WAV for a timeline.

## Input

Kana (hiragana/katakana) and marks. Everything else is dropped; kana-less input plans to silence
(the box's placeholder says what to type). **No lexicon**: manga coin their own 描き文字 per work,
so there is nothing to look up — each mora's phonetic features are the score.

## The mapping (all of it)

The kana is parsed into morae by the singing front end's parser (`japanese::moras`, raw — no
speech fixups such as the こんにちは particle rule), then played on a free timeline:

| feature | sound |
|---|---|
| plosive onset | a burst; the release snaps (beatbox timing) |
| voiced plosive (濁点) | the folds murmur behind the closure; the body sits low — the boom of ど ご |
| fricative onset | sustained breath noise over the mora (`blow`); a voiced one hums under it |
| nasal onset / ん | a hum through the nose |
| flap (ら row) | a soft tap; a glide slides into its vowel |
| vowel | the size: duration, pitch, loudness (a big and low → i small and high) |
| ー | extends the sound before it (nine tenths of a mora each) |
| っ | stops it short — a hard cut and a glottal seal; before a burst it is the held geminate closure |
| a mora repeating itself | room between the hits (0.09 s) — the roll of ゴゴゴ |
| every body | an attack-decay loudness envelope and a pitch contour: impacts fall (濁点 digs deeper than its voiceless twin), small bright vowels with ー sweep up (ピューン) — the difference between an event and a spoken word |

Rendering uses beatbox's scoring idioms (`oral`, `snap`, `blow`, glottal `CLOSURE`) — not the
speech planner: no words, phrasing or intonation. Monophonic like beatbox. The plan goes down the
same schedule path as speech (browser) and renders offline in the CLI.

## What it is not

- **Not production foley.** No layering, and no non-vocal sources: metal and glass are outside
  the engine by the One-instrument vision. The ceiling is what one throat can make.
- **Not a lexicon player.** ゴゴゴ is not a lookup; it is three voiced bursts with room between
  them. A famous sound that should override its phonology (a branded ゴゴゴ) is a future,
  optional table.
- **No parameters yet.** Strength, length and repetition counts come from the phonology's
  defaults; user-facing knobs wait for the first real use.
- **The plugin has no SFX surface** (its speak is Rust-side); the toggle is browser-only.

## Verification

`crates/chimera/tests/sfx.rs` asserts the mapping's shape (the boom under 濁点, vowel sizes, ー
extends, っ cuts and seals, the roll's room, kana-less silence); `tests/sfx.test.ts` the wire; the
e2e toggles SFX and plays ドーン. Golden planning fixtures are **deferred until the mapping
survives its first listening pass** — it is expected to move, and the shape tests hold it until
then.

## Decisions (owner, 2026-11-28)

- No lexicon: manga coin their own 描き文字 per work.
- Temp-SE bar: 完成されていなくて大丈夫 — phonology's defaults, no parameters.
- Browser toggle in Speak; `render sfx` for the WAV hand-off.
