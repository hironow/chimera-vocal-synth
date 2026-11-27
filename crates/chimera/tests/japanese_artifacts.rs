//! Japanese kana speech through the voice: no pops, clicks or control-rate buzz on the sounds
//! English never produced (ɸ ç ts ʔ, a doubled stop, a palatal glide). The measures and thresholds
//! are those of `consonant_artifacts.rs`, copied here so that file stays as it is.

use chimera::anatomy::human::{BODY_FEMALE, BODY_MALE, HumanBody};
use chimera::phonetics::Plan;
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::japanese_speech;
use chimera::phonetics::planner::{PhraseInput, PlanOptions, plan_phrases};
use chimera::voice::human_voice::{HumanVoice, SourcePatch};

const FS: f64 = 48000.0;
/// Output samples per control update (`HumanVoice` updates its controls every 64 output samples).
const BLOCK: usize = 64;
const VOICES: [(HumanBody, &str, f64); 2] = [(BODY_MALE, "male", 112.0), (BODY_FEMALE, "female", 205.0)];

fn idx(t: f64) -> usize {
    (t * FS).round() as usize
}

/// Share of the energy in `x[a..b]` that repeats exactly every control block (as in
/// `consonant_artifacts.rs`): noise gives about 1/K, a pure buzz gives 1.
fn block_periodic_share(x: &[f32], a: usize, b: usize) -> f64 {
    let a = a.div_ceil(BLOCK) * BLOCK;
    let k = (b.min(x.len()) - a) / BLOCK;
    let mut avg = [0.0f64; BLOCK];
    let mut total = 0.0;
    for f in 0..k {
        let fr = &x[a + f * BLOCK..a + (f + 1) * BLOCK];
        let m = fr.iter().map(|v| *v as f64).sum::<f64>() / BLOCK as f64;
        for (i, v) in fr.iter().enumerate() {
            let d = *v as f64 - m;
            avg[i] += d / k as f64;
            total += d * d;
        }
    }
    let mean = avg.iter().sum::<f64>() / BLOCK as f64;
    k as f64 * avg.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / total
}

fn peak(x: &[f32], a: usize, b: usize) -> f64 {
    x[a.min(x.len())..b.min(x.len())].iter().fold(0.0f64, |m, v| m.max(v.abs() as f64))
}

/// dB of the 2 ms peaks in [t0, t1), relative to `re`.
fn peaks_2ms(x: &[f32], t0: f64, t1: f64, re: f64) -> Vec<f64> {
    let mut v = vec![];
    let mut t = t0;
    while t + 0.002 <= t1 + 1e-9 {
        v.push(20.0 * (peak(x, idx(t), idx(t + 0.002)) / re + 1e-12).log10());
        t += 0.002;
    }
    v
}

/// The sharpest spike from 20 ms before `t0` to 10 ms into it: how far a 2 ms peak stands above
/// the louder of the 2 ms peaks 4 ms either side (dB). A smooth fade scores about 0; a 2-4 ms
/// click scores its height over the sound around it.
fn click_prominence(x: &[f32], t0: f64) -> f64 {
    let p = peaks_2ms(x, t0 - 0.024, t0 + 0.014, 1.0);
    (2..p.len() - 2).map(|i| p[i] - p[i - 2].max(p[i + 2])).fold(f64::MIN, f64::max)
}

fn plan(text: &str, body: &str, f0: f64) -> Plan {
    let inputs: Vec<PhraseInput> = japanese_speech::phrases(text, &EnglishG2P::new(), &chimera::phonetics::japanese_morph::JapaneseMorph::empty())
        .into_iter()
        .map(|p| PhraseInput { segments: p.segments, intonation: Some(p.intonation), pause: Some(p.pause) })
        .collect();
    plan_phrases(&inputs, &PlanOptions { body: body.into(), t0: 0.05, f0: Some(f0), ..Default::default() })
}

/// Render a plan; also the highest pressure anywhere in the oral tract over the lungs'.
fn render(plan: &Plan, body: HumanBody, f0: f64) -> (Vec<f32>, f64) {
    let mut v = HumanVoice::new(FS, body, 2);
    v.set_source(&SourcePatch::f0(f0));
    v.schedule(&plan.gestures);
    let (o0, on) = (v.airway.oral.first_node(), v.airway.oral.n);
    let mut out = vec![0.0f32; (FS * (plan.end + 0.3)).round() as usize];
    let mut most = 0.0f64;
    for c in out.chunks_mut(BLOCK) {
        v.render(c);
        most = (o0..o0 + on).fold(most, |m, k| m.max(v.airway.net.p[k]));
    }
    (out, most / (v.source.pressure * 980.665))
}

#[test]
fn kana_speech_has_no_pops_clicks_or_buzz() {
    const SPOKEN: &str = "きって ひかり まっちゃ ふじさん つくえ きょう ぎゅう しゃしん あっ";
    for (body, name, f0) in VOICES {
        let plan = plan(SPOKEN, name, f0);
        // the sounds this test is about are really there
        for want in ["ç", "ɸ", "ʔ", "ts", "j", "ɕ", "tɕ", "dʑ"] {
            assert!(plan.segments.iter().any(|s| s.ipa == want), "{name}: no {want} in {:?}", plan.segments.iter().map(|s| &s.ipa).collect::<Vec<_>>());
        }
        assert!(plan.segments.iter().any(|s| s.ipa == "t" && (s.t1 - s.t0 - 0.195).abs() < 1e-6), "{name}: no doubled t");
        let (out, pressure) = render(&plan, body, f0);
        assert!(out.iter().all(|x| x.is_finite()), "{name}: non-finite output");
        // a sealed pocket squeezed between closures (the "sharp tree" pop)
        println!("{name}: oral pressure peaks at {pressure:.2}x the lungs'");
        assert!(pressure < 2.0, "{name}: oral pressure reached {pressure:.1}x the lungs'");
        // ç of ひ and ɸ of ふ, each after a vowel: no click at the onset. A click is a 2-4 ms
        // spike standing above the sound on both sides (consonant_artifacts.rs: 15-20 dB over the
        // fricative). That file's measure, the loudest 2 ms peak from 20 ms before the fricative
        // over the fricative's median, is printed too, but it can't tell a click from the vowel
        // before it: a kana mora is short, so the vowel stays loud until 10-15 ms before the
        // fricative (ɸ, male: a smooth fall from -24 dB, no spike; 6.9 dB "excess").
        for s in plan.segments.iter().filter(|s| s.ipa == "ç" || s.ipa == "ɸ") {
            let onset = peaks_2ms(&out, s.t0 - 0.02, s.t0 + 0.01, 1.0).into_iter().fold(f64::MIN, f64::max);
            let mut body_db = peaks_2ms(&out, s.t0, s.t0 + 0.03, 1.0);
            body_db.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let excess = onset - body_db[body_db.len() / 2];
            let spike = click_prominence(&out, s.t0);
            println!("{name}: /{}/ at {:.2} s: loudest onset peak {excess:+.1} dB over the fricative; sharpest spike {spike:+.1} dB over its neighbours", s.ipa, s.t0);
            assert!(spike <= 6.0, "{name}: /{}/ at {:.2} s clicks: a spike {spike:+.1} dB over its neighbours", s.ipa, s.t0);
            // the measure does see a click: one 3 ms burst, 15 dB over the fricative, 16 ms before it
            let mut clicked = out.clone();
            let level = 10f64.powf((body_db[body_db.len() / 2] + 15.0) / 20.0) as f32;
            for (k, x) in clicked[idx(s.t0 - 0.016)..idx(s.t0 - 0.013)].iter_mut().enumerate() {
                *x = if k % 2 == 0 { level } else { -level };
            }
            let seen = click_prominence(&clicked, s.t0);
            assert!(seen > 6.0, "{name}: a synthetic click at /{}/ shows only {seen:+.1} dB", s.ipa);
        }
        // the tail after the last vowel (ending in ʔ) doesn't buzz at the control rate
        let last_vowel = plan.segments.iter().rev().find(|s| s.kind == "vowel").unwrap();
        let share = block_periodic_share(&out, idx(last_vowel.t1), idx(plan.end + 0.25));
        println!("{name}: {:.1} % of the tail is block-periodic", 100.0 * share);
        assert!(share < 0.05, "{name}: {:.0} % of the tail repeats every control block", 100.0 * share);
    }
}
