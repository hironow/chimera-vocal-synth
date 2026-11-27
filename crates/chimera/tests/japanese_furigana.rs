//! Furigana annotations (漢字《かんじ》): the reading replaces the kanji run it follows, in speech
//! and in lyrics, and nothing else — Mandarin's 《title》 brackets and broken pairs stay as typed.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::japanese::{resolve_furigana, word_syllables};
use chimera::phonetics::japanese_speech;
use chimera::phonetics::japanese_morph::JapaneseMorph;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::syllables::{HanLang, Lang, lyrics_in};


fn g() -> EnglishG2P {
    EnglishG2P::new()
}
fn reads(t: &str, want: &str) {
    let got: Vec<String> = japanese_speech::phrases(t, &g(), &JapaneseMorph::empty())
        .into_iter()
        .flat_map(|p| p.segments)
        .map(|s| s.ipa)
        .collect();
    assert_eq!(got.join(" "), want, "{t:?}");
}

#[test]
fn a_reading_replaces_the_kanji_run_it_follows() {
    assert_eq!(resolve_furigana("運命《さだめ》"), "さだめ");
    assert_eq!(resolve_furigana("走《はし》る"), "はしる");
    assert_eq!(resolve_furigana("運命《さだめ》だ"), "さだめだ");
    // several pairs in one line; a kanji without a pair stays (生 goes to no front end)
    assert_eq!(resolve_furigana("明日《あす》を生きる"), "あすを生きる");
    assert_eq!(resolve_furigana("明日《あす》世界《せかい》"), "あすせかい");
    // half-width katakana and ー in a reading
    assert_eq!(resolve_furigana("犬《イヌ》"), "イヌ");
}

#[test]
fn broken_or_foreign_pairs_stay_as_typed() {
    // an empty reading is a typo, not a pair: everything stays as typed
    assert_eq!(resolve_furigana("漢字《》"), "漢字《》");
    // a non-kana reading is not a furigana pair
    assert_eq!(resolve_furigana("ABC《abc》"), "ABC《abc》");
    assert_eq!(resolve_furigana("漢字《kanji》"), "漢字《kanji》");
    // Mandarin lyrics use 《》 as title marks: a Han reading stays
    assert_eq!(resolve_furigana("夜曲《夜曲》"), "夜曲《夜曲》");
    // no kanji before the bracket: the pair is decoration
    assert_eq!(resolve_furigana("かな《かんじ》"), "かな《かんじ》");
    // an unclosed bracket stays as typed
    assert_eq!(resolve_furigana("漢字《かんじ"), "漢字《かんじ");
}

#[test]
fn speech_reads_the_annotation() {
    reads("運命《さだめ》", "s a d a m e");
    reads("走《はし》る", "h a ɕ i ɾ ɯ");
    reads("明日《あす》を", "a s ɯ o");
    // every segment has an explicit duration (the mora timeline)
    for p in japanese_speech::phrases("運命《さだめ》だ、世界《せかい》", &g(), &JapaneseMorph::empty()) {
        for s in &p.segments {
            assert!(s.dur.is_some() && s.dur.unwrap() > 0.0, "{s:?}");
        }
    }
}

#[test]
fn lyrics_read_the_annotation_under_either_latin_language() {
    for lang in [Lang::En, Lang::Tr] {
        let syls = lyrics_in("運命《さだめ》の", &g(), &MandarinLexicon::new(), &JapaneseMorph::empty(), lang, HanLang::default());
        let texts: Vec<String> = syls.iter().map(|s| s.text.clone()).collect();
        assert_eq!(texts, ["さ", "だ", "め", "の"], "{lang:?}");
        let nuclei: Vec<&str> = syls.iter().map(|s| s.nucleus.ipa.as_str()).collect();
        assert_eq!(nuclei, ["a", "a", "e", "o"], "{lang:?}");
    }
}

#[test]
fn the_front_end_itself_takes_the_reading_as_typed_kana() {
    // the pair resolves before the front end sees the text, so its word is the kana
    let s = word_syllables("さだめ");
    assert_eq!(s.len(), 3);
    // the readings carry no speech durations: the speech layer lays them on the timeline
    assert!(s.iter().all(|syl| syl.onset.iter().all(|o| o.dur.is_none()) && syl.nucleus.dur.is_none()));
    assert_eq!(s.last().unwrap().text, "め");
}
