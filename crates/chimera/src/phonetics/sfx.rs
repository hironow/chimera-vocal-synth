//! Kana sound effects (仮SE): kana text played as the sound it spells, not as speech. The input is
//! what manga draw as 描き文字 — ドーン, ザーザー, ゴゴゴ — where the kana is a score, not a word.
//! There is no lexicon (every manga coins its own), so each mora's phonetic features decide the
//! sound, laid on a free timeline with effect parameters instead of the speech planner's phrasing
//! and prosody. The bar is a temp effect: it has to say what kind of sound happens, not convince
//! anyone it is real.
//!
//! The mapping (deliberately shallow, and the whole of it):
//!  - a plosive onset is a burst whose release snaps, as a beatboxer's does; a voiced one (濁点)
//!    murmurs behind the closure and its body sits low — the boom inside ど ご
//!  - a fricative onset is a sustained breath noise over the mora; a voiced one hums under it
//!  - a nasal hums; a flap (ら row) taps; a glide slides into its vowel
//!  - the vowel sets the size: duration, pitch and loudness (a is big and low, i small and high)
//!  - ー extends the sound before it; っ stops it short (a hard cut, or a glottal stop with
//!    nothing behind it, or a geminate closure before the next burst)
//!  - a mora that immediately repeats itself gets room between the hits — the roll in ゴゴゴ
//!
//! Everything passes through the same physical voice as speech and beatbox — one throat, one
//! sound at a time. What it cannot do is what no throat can: metal, glass, synthesized tones no
//! tract makes.

use super::beatbox::{a, blow, g, oral, snap, tg};
use super::japanese::{Mora, is_kana, is_mark, moras, normalise};
use super::planner::{artic_targets, vowel_artic};
use super::Plan;
use crate::anatomy::human::ArticKey::Velum;
use crate::anatomy::human::{ArticKey, BodyMix};
use crate::control::score::{ControlKey, Gesture};

/// A vowel's size: (duration, pitch, loudness). Temp effects need plausible, not tuned.
fn vowel_size(v: &str) -> (f64, f64, f64) {
    match v {
        "a" => (0.24, 86.0, 1.25),
        "o" => (0.20, 92.0, 1.15),
        "u" => (0.18, 96.0, 1.0),
        "e" => (0.16, 108.0, 1.0),
        _ => (0.14, 122.0, 0.9),
    }
}

fn is_plosive(c: &str) -> bool {
    matches!(c, "p" | "t" | "k" | "b" | "d" | "g")
}

fn is_fricative(c: &str) -> bool {
    matches!(c, "s" | "ɕ" | "h" | "ç" | "z" | "ʑ" | "ɸ")
}

fn is_voiced(c: &str) -> bool {
    matches!(c, "b" | "d" | "g" | "z" | "ʑ" | "dz" | "dʑ")
}

/// Kana text → the sound it spells, as a free-timed plan of gestures (times from the plan's own
/// zero, which the scheduler places on the voice clock). Everything that is not kana is dropped;
/// a text with no kana in it plans to silence.
pub fn plan(text: &str, body: BodyMix) -> Plan {
    let kana: String = text.chars().filter(|c| is_kana(*c) || is_mark(*c)).collect();
    // 400 morae of effect: past that a plan stops being a sound effect, and the browser's
    // 4,000-gesture schedule would cut it off mid-hit anyway
    let ms = &moras(&normalise(&kana))[..400.min(moras(&normalise(&kana)).len())];
    let mut plan = Plan::default();
    // room for the first mora's closure to swing before its hit at ~0.08
    let mut t = 0.08;
    let mut i = 0;
    let mut geminate = false;
    while i < ms.len() {
        match &ms[i] {
            Mora::Syl { .. } => {
                let (end, used) = syl(body, &ms[i], t, geminate, &ms[i + 1..], &mut plan);
                geminate = false;
                t = end;
                i += used;
            }
            Mora::Nasal(_) => {
                hum(body, t, t + 0.2, 90.0, "ん", &mut plan.gestures);
                t += 0.22;
                i += 1;
            }
            Mora::Sokuon(_) => {
                // a っ with nothing to bite on: a glottal stop and a stop
                plan.gestures.push(g(t, t + 0.05, 0.008, 0.03, 6.0, tg(&[(ControlKey::CLOSURE, 1.0)]), "っ", None));
                t += 0.09;
                i += 1;
            }
            Mora::Long(_) | Mora::Break => {
                t += 0.05;
                i += 1;
            }
        }
    }
    plan.end = t;
    plan
}

/// One syllable mora at the cursor. Returns (cursor after it, morae consumed) — the trailing ー
/// and っ belong to this mora's shape, and a っ before a holdable onset is its geminate closure.
fn syl(body: BodyMix, mora: &Mora, t: f64, geminate: bool, rest: &[Mora], plan: &mut Plan) -> (f64, usize) {
    let Mora::Syl { onset, vowel, src, .. } = mora else { unreachable!("syl takes a Syl mora") };
    let src = src.clone();
    let (vd, f0, level) = vowel_size(vowel);
    // the shape ー and っ give this mora: each ー extends by nine tenths of a mora, a っ cuts
    let mut longs = 0;
    let mut j = 0;
    while matches!(rest.get(j), Some(Mora::Long(_))) {
        longs += 1;
        j += 1;
    }
    let cut = matches!(rest.get(j), Some(Mora::Sokuon(_)));
    let used = 1 + longs + usize::from(cut);
    let mut dur = vd + longs as f64 * vd * 0.9;
    if cut {
        dur *= 0.6;
    }
    let first = onset.first().copied();
    let mut t = t;
    // the roll: a mora that immediately repeats itself leaves room between the hits
    let gap = match rest.get(j).or(if cut { None } else { rest.first() }) {
        Some(Mora::Syl { onset: o2, vowel: v2, .. }) if *v2 == *vowel && o2.first().copied() == first => 0.09,
        _ => 0.03,
    };
    let out = &mut plan.gestures;
    let mut body_at = t;
    if let Some(c) = first {
        if is_plosive(c) || c == "ts" || c == "tɕ" {
            // the burst: the closure holds, the release snaps. A geminate っ holds it longer
            let hold = if geminate { 0.1 } else { 0.0 };
            let start = t - 0.07 - hold;
            let s = oral(body, c, start, t, 2.0, &src, &[(ArticKey::Jaw, 0.35)], out);
            snap(&mut out[s..], 4.0, if cut { 0.005 } else { 0.012 });
            if is_voiced(c) {
                out.push(g(start, t, 0.02, 0.01, 6.0, tg(&[(ControlKey::F0, f0 - 12.0)]), &src, None));
            }
            t += 0.02;
            body_at = t;
        } else if is_fricative(c) {
            let fric = if c == "ç" { "h" } else { c };
            oral(body, fric, t, t + dur, 1.4, &src, &[], out);
            if is_voiced(c) {
                blow(t, t + dur, level, 0.15, &src, 0.05, out);
                out.push(g(t, t + dur, 0.02, 0.05, 6.0, tg(&[(ControlKey::F0, f0)]), &src, None));
            } else {
                blow(t, t + dur, 1.3 * level, 0.5, &src, 0.05, out);
            }
            t += dur + 0.02;
            body_at = t;
        } else if matches!(c, "m" | "n" | "ɲ" | "ŋ") {
            hum(body, t, t + dur, f0, &src, out);
            t += dur;
            body_at = f64::INFINITY; // the hum was the body; no vowel over it
        } else if c == "ɾ" {
            oral(body, c, t - 0.02, t + 0.05, 2.5, &src, &[], out);
            t += 0.06;
            body_at = t;
        }
        // glides (j w) need nothing of their own: the vowel's artic slides in
    }
    // the vowel's voiced body — the boom of ど, the wail of ワーン, the a inside さ. A hummed
    // mora already was its body. What separates an event from a spoken word is the contour: the
    // loudness attacks and decays, and the pitch moves — impacts fall, small bright vowels with
    // ー sweep up (ピューン), anything else eases down slightly
    if body_at.is_finite() {
        let targets = vowel_artic(vowel, body).map(|art| artic_targets(&art)).unwrap_or_default();
        out.push(g(body_at, body_at + dur, 0.02, if cut { 0.012 } else { 0.09 }, 3.0, targets, &src, None));
        let rising = longs > 0 && matches!(*vowel, "i" | "e");
        let (peak, settle) = if first.is_some_and(is_plosive) {
            // 濁点 digs deeper than its voiceless twin: the boom keeps falling
            if first.is_some_and(is_voiced) { (f0 * 1.3, f0 * 0.6) } else { (f0 * 1.4, f0 * 0.8) }
        } else if rising {
            (f0 * 1.55, f0 * 0.85) // the sweep climbs
        } else {
            (f0 * 1.08, f0 * 0.9)
        };
        let top = if rising { body_at + 0.05 } else { body_at + 0.06 };
        out.push(g(body_at, top, 0.015, 0.02, 8.0, tg(&[(ControlKey::F0, peak)]), &src, None));
        out.push(g(top, body_at + dur, 0.04, 0.06, 8.0, tg(&[(ControlKey::F0, settle)]), &src, None));
        // the loudness: an attack, then a decay — not the even level of speech
        out.push(g(body_at - 0.01, body_at + 0.07, 0.015, 0.02, 1.0, tg(&[(ControlKey::BREATH, 1.15 * level)]), &src, None));
        out.push(g(body_at + 0.07, body_at + dur, 0.02, if cut { 0.012 } else { 0.12 }, 1.0, tg(&[(ControlKey::BREATH, 0.72 * level)]), &src, None));
        t = body_at + dur;
    }
    if cut {
        // っ: the glottis seals and everything stops
        out.push(g(t, t + 0.04, 0.008, 0.03, 6.0, tg(&[(ControlKey::CLOSURE, 1.0)]), "っ", None));
        t += 0.06;
    }
    (t + gap, used)
}

/// A hum through the nose: ん and the nasal onsets (beatbox's m, re-timed to a free timeline).
fn hum(body: BodyMix, t0: f64, t1: f64, f0: f64, label: &str, out: &mut Vec<Gesture>) {
    oral(body, "m", t0 - 0.02, t1, 1.4, label, &[], out);
    out.push(g(t0 - 0.01, t1, 0.02, 0.04, 5.0, tg(&[(a(Velum), 0.9)]), label, None));
    out.push(g(t0 - 0.04, t0 - 0.01, 0.02, 0.02, 5.0, tg(&[(ControlKey::ABDUCTION, 0.3)]), label, None));
    out.push(g(t0 - 0.01, t1, 0.02, 0.04, 1.0, tg(&[(ControlKey::BREATH, 0.95)]), label, None));
    out.push(g(t0, t1, 0.015, 0.02, 8.0, tg(&[(ControlKey::F0, f0)]), label, None));
}
