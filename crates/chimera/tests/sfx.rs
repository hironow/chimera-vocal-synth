//! Kana sound effects: the kana-as-score mapping (docs/designs/sfx.md). A temp effect only has to
//! say what kind of sound happens, so these assert the mapping's shape — which textures fire, the
//! size the vowels give them, what ー and っ do to the timeline — not tuned values.
use chimera::anatomy::human::BodyMix;
use chimera::control::score::ControlKey;
use chimera::phonetics::sfx::plan;

const BODY: BodyMix = BodyMix { female: 0.0, child: 0.0 };

fn f0s(t: &str) -> Vec<f64> {
    plan(t, BODY)
        .gestures
        .iter()
        .filter_map(|g| g.targets.get(ControlKey::F0))
        .collect()
}

fn labels(t: &str) -> Vec<String> {
    plan(t, BODY).gestures.iter().filter_map(|g| g.label.as_ref().map(|l| l.as_str().to_string())).collect()
}

#[test]
fn a_voiced_burst_booms_below_its_voiceless_twin() {
    // 濁点 is the boom: the murmur behind the closure sits lower than the vowel's own pitch
    let go = f0s("ゴ");
    let ko = f0s("コ");
    assert!(!go.is_empty() && !ko.is_empty());
    assert!(go.iter().cloned().fold(f64::MAX, f64::min) < ko.iter().cloned().fold(f64::MAX, f64::min), "ゴ {go:?} vs コ {ko:?}");
}

#[test]
fn the_vowel_sets_the_size() {
    // a is the big low vowel, i the small high one
    let (da, di) = (f0s("ダ").into_iter().fold(f64::MAX, f64::min), f0s("ディ").into_iter().fold(f64::MAX, f64::min));
    assert!(da < di, "a's pitch {da} should sit below i's {di}");
    assert!(plan("ダ", BODY).end > plan("ディ", BODY).end, "a lasts longer than i");
}

#[test]
fn a_long_mark_extends_and_a_sokuon_cuts() {
    let za = plan("ザ", BODY).end;
    let zaa = plan("ザー", BODY).end;
    let zaq = plan("ザッ", BODY).end;
    assert!(zaa > za + 0.1, "ー extends: {zaa} vs {za}");
    assert!(zaq < za, "っ cuts: {zaq} vs {za}");
    // the cut ends with the glottis sealing
    assert!(
        plan("ザッ", BODY).gestures.iter().any(|g| g.targets.get(ControlKey::CLOSURE) == Some(1.0)),
        "ザッ should end in a glottal stop"
    );
}

#[test]
fn repetition_leaves_room_between_hits() {
    let plan = plan("ゴゴゴ", BODY);
    // one onset time per burst: a burst's own gestures cluster at its hit
    let mut hits: Vec<f64> = plan
        .gestures
        .iter()
        .filter(|g| g.label.as_ref().map(|l| l.as_str()) == Some("ゴ") && g.t0 >= 0.0 && g.t1 - g.t0 < 0.08)
        .map(|g| g.t0)
        .collect();
    hits.sort_by(|a, b| a.partial_cmp(b).unwrap());
    hits.dedup_by(|a, b| *a - *b < 0.05);
    assert!(hits.len() >= 3, "three bursts, got {hits:?}");
    for w in hits.windows(2) {
        assert!(w[1] - w[0] > 0.05, "the roll leaves room between hits: {hits:?}");
    }
}

#[test]
fn a_sokuon_geminate_holds_the_next_burst() {
    // ガッカ: the っ after が seals the glottis, and か's oral closure bites while it still holds —
    // the punch of a geminate. The labels are the kana as typed (katakana in, katakana out)
    let plan = plan("ガッカ", BODY);
    let seal = plan.gestures.iter().find(|g| g.label.as_ref().map(|l| l.as_str()) == Some("っ") && g.targets.get(ControlKey::CLOSURE) == Some(1.0));
    let ka_start = plan
        .gestures
        .iter()
        .filter(|g| g.label.as_ref().map(|l| l.as_str()) == Some("カ"))
        .map(|g| g.t0)
        .fold(f64::MAX, f64::min);
    let seal = seal.expect("the っ seals the glottis");
    assert!(ka_start < seal.t1, "カ's closure bites while the っ still holds (ka at {ka_start}, seal ends at {})", seal.t1);
}

#[test]
fn a_nasal_hums_through_the_nose() {
    let plan = plan("ン", BODY);
    assert!(plan.gestures.iter().any(|g| g.targets.get(ControlKey::F0) == Some(90.0)), "ん hums at the fallback pitch");
    assert!(plan.end > 0.15);
}

#[test]
fn non_kana_is_dropped_and_empty_input_is_silent() {
    let quiet = plan("!!!", BODY);
    assert!(quiet.gestures.is_empty());
    assert!(quiet.end < 0.2);
    // kanji and latin go too: the input is kana by definition
    let mixed = plan("ドーン!!bang", BODY);
    assert!(!mixed.gestures.is_empty());
    assert!(!labels("ドーン!!bang").iter().any(|l| l.contains("bang"))); // labels are &str already
}

#[test]
fn the_timeline_stays_inside_the_plan() {
    for t in ["ドーン", "ザーザー", "ピューン", "ワーン", "ゴゴゴ", "カチカチ"] {
        let plan = plan(t, BODY);
        assert!(!plan.gestures.is_empty(), "{t} plans nothing");
        for g in &plan.gestures {
            assert!(g.t1 >= g.t0, "{t}: a gesture runs backwards");
        }
        assert!(plan.end >= plan.gestures.iter().map(|g| g.t1).fold(0.0, f64::max) - 1e-6, "{t}: the plan ends before its last gesture");
    }
}
