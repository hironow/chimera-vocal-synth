//! Kana speech (Speak) through the language-neutral entry: readings, mora timing, phrases and
//! words (docs/designs/japanese-kana.md). The readings are the singing front end's
//! (`phonetics::japanese`), so the tests here assert what that front end's docs promise, laid out
//! on the mora timeline. Kana used to be dropped by the English word splitter, so nothing sounded.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::japanese_kanji::JapaneseDict;
use chimera::phonetics::japanese_speech::{GESTURE_CAP_MORAE, MORA, contains_kana, phrases, phrases_in, unread_kanji};
use chimera::phonetics::syllables::Lang;
use chimera::phonetics::planner::{PhraseInput, PlanOptions, plan_phrases};
use chimera::phonetics::{Intonation, Segment};
use std::io::Read;

const EPS: f64 = 1e-9;

fn g() -> EnglishG2P {
    EnglishG2P::new()
}
fn say(t: &str) -> Vec<chimera::phonetics::english::Phrase> {
    phrases(t, &g(), &JapaneseDict::new())
}
fn segs(t: &str) -> Vec<Segment> {
    say(t).into_iter().flat_map(|p| p.segments).collect()
}
fn reads(t: &str, want: &str) {
    let got: Vec<String> = segs(t).into_iter().map(|s| s.ipa).collect();
    assert_eq!(got.join(" "), want, "{t:?}");
}
fn dur(s: &Segment) -> f64 {
    s.dur.unwrap_or_else(|| panic!("{} has no duration", s.ipa))
}
fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < EPS, "{what}: {a} vs {b}");
}
fn inputs(ps: &[chimera::phonetics::english::Phrase]) -> Vec<PhraseInput> {
    ps.iter().map(|p| PhraseInput { segments: p.segments.clone(), intonation: Some(p.intonation), pause: Some(p.pause) }).collect()
}
fn word_ends(p: &chimera::phonetics::english::Phrase) -> usize {
    p.segments.iter().filter(|s| s.word_end == Some(true)).count()
}

// ---------------------------------------------------------------- kana is read

#[test]
fn kana_text_is_spoken_not_dropped() {
    assert!(!say("かな").is_empty(), "kana text gave no phrases");
    reads("かな", "k a n a");
}

#[test]
fn only_readable_kana_switch_to_japanese() {
    for t in ["あ", "ア", "ゔ", "ヴ", "ヷ", "Hello こんにちは", "ｶ"] {
        assert!(contains_kana(t), "{t:?}");
    }
    for t in ["日本", "ー", "・", "。", "café", "Hello", ""] {
        assert!(!contains_kana(t), "{t:?}");
    }
}

// ---------------------------------------------------------------- readings

#[test]
fn readings_follow_the_singing_front_ends_table() {
    // こんにちは ends in the particle reading wa (the greeting rule); に is ɲ, ち is tɕ
    reads("こんにちは。", "k o n ɲ i tɕ i w a");
    // う after an o is that o again (とう); えい is sung e, i (せんせい is se n se i)
    reads("ありがとう", "a ɾ i g a t o o");
    reads("きょう", "k j o o");
    // the yōon: しゃ ɕa carries its own palatal; ひゃ is h j a (louder than ç)
    reads("しゃ", "ɕ a");
    reads("ちゃ", "tɕ a");
    reads("ひゃ", "h j a");
    // the small-vowel loanword sounds, half-width katakana folded
    reads("ティ", "t i");
    reads("ファ", "ɸ a");
    reads("ウィ", "w i");
    reads("イェ", "j e");
    reads("シェ", "ɕ e");
    reads("ヴァ", "v a");
    reads("を", "o");
    // は and へ read as written (type わ and え for the particles)
    reads("かえへ", "k a e h e");
    reads("ごはん", "g o h a ŋ");
    reads("はー", "h a");
    // ん takes the place of the sound after it: m before p, ŋ before g, n before d
    reads("さんぽ", "s a m p o");
    reads("ほんだ", "h o n d a");
    reads("りんご", "ɾ i ŋ g o");
    reads("ほん。", "h o ŋ");
    // a small kana that follows no kana of its own reads like the full-size one
    reads("あゃ", "a j a");
    // a repeating vowel kana continues the vowel before it (あぁ is a lengthened あ)
    reads("きゃぁ", "k j a a");
    reads("ゎ", "w a");
    // combining voicing marks, half-width katakana
    reads("か\u{3099}", "g a");
    reads("は\u{309A}", "p a");
    reads("ｶ", "k a");
    // the counter ヶ reads as written (ke)
    reads("ヶ", "k e");
    // っ doubles the consonant after it, as spoken
    reads("きって", "k i t e");
    // the ざ行 is an affricate at the start of a word, a fricative between vowels
    reads("ざず", "dz a z ɯ");
    reads("あざ", "a z a");
    reads("かんざし", "k a n dz a ɕ i");
}

#[test]
fn ascii_words_inside_kana_text_are_read_as_english() {
    let en = g();
    let chimera = en.to_phrases("CHIMERA")[0].segments.clone();
    let got = segs("ＣＨＩＭＥＲＡです");
    assert_eq!(got[..chimera.len()], chimera[..]);
    assert_eq!(got[chimera.len()..].iter().map(|s| s.ipa.as_str()).collect::<Vec<_>>(), ["d", "e", "s", "ɯ"]);
    let im = en.to_phrases("I'm")[0].segments.clone();
    let got = segs("I’m です");
    assert_eq!(got[..im.len()], im[..]);
}

// ---------------------------------------------------------------- mora timing

#[test]
fn every_kana_segment_has_a_duration() {
    for t in ["こんにちは。わたしの こえが きこえますか？", "きってラーメン。", "あっ。", "ファ ウィ きゃぁ", "ひゃく"] {
        for s in segs(t) {
            dur(&s);
        }
    }
}

#[test]
fn each_mora_lasts_one_mora_and_the_phrase_end_is_lengthened() {
    let s = segs("かさたなま");
    // k a | s a | t a | n a | m a: every unit but the last sums to one mora
    for u in 0..4 {
        close(dur(&s[2 * u]) + dur(&s[2 * u + 1]), MORA, &format!("unit {u}"));
    }
    // m (75 ms) is held to half a mora; its vowel keeps the rest, 1.4x at the phrase end
    close(dur(&s[8]), 0.5 * MORA, "m");
    close(dur(&s[9]), 0.5 * MORA * 1.4, "final a");
    close(s.iter().map(dur).sum(), 5.0 * MORA + 0.4 * 0.5 * MORA, "phrase");
    // っ, ー and ん each take one mora; ン ends the phrase, so nothing is lengthened
    close(segs("きってラーメン。").iter().map(dur).sum(), 7.0 * MORA, "きってラーメン");
}

#[test]
fn long_consonants_leave_the_vowel_half_a_mora() {
    let s = segs("しつか");
    assert!(dur(&s[1]) >= MORA / 2.0 - EPS && dur(&s[3]) >= MORA / 2.0 - EPS, "{s:?}");
}

#[test]
fn small_tsu_long_vowels_and_glides() {
    // っ doubles the next consonant out of its own mora
    let s = segs("きって");
    close(dur(&s[2]), 0.065 + MORA, "t of きって");
    // っ with nothing to hold is a glottal stop
    let s = segs("あっ。");
    assert_eq!(s.last().unwrap().ipa, "ʔ");
    close(dur(s.last().unwrap()), MORA, "ʔ of あっ");
    // ー lengthens the vowel before it, through punctuation's 1.4x
    let s = segs("ラーメン");
    close(dur(&s[1]), 0.105 + MORA, "a of ラーメン");
    let s = segs("ラー。");
    close(dur(&s[1]), 0.105 * 1.4 + MORA, "a of ラー。");
    // a yōon's glide
    let s = segs("きょか");
    close(dur(&s[0]), 0.065, "k of きょ");
    close(dur(&s[1]), 0.02, "j of きょ");
    close(dur(&s[2]), 0.045, "o of きょ");
    let s = segs("きょ");
    close(dur(&s[2]), 0.045 * 1.4, "o of a final きょ");
    // ぎゃ's g is not palatalised; its glide is short
    let s = segs("ぎゃ");
    close(dur(&s[1]), 0.03, "j of ぎゃ");
}

// ---------------------------------------------------------------- phrases and words

#[test]
fn punctuation_ends_phrases_like_english() {
    let p = say("あ。");
    assert_eq!((p[0].intonation, p[0].pause), (Intonation::Statement, 0.35));
    let p = say("あ？");
    assert_eq!((p[0].intonation, p[0].pause), (Intonation::Question, 0.35));
    let p = say("あ、い");
    assert_eq!((p[0].intonation, p[0].pause), (Intonation::Statement, 0.18));
    let p = say("あ？！い");
    assert_eq!((p[0].intonation, p[0].pause), (Intonation::Question, 0.35));
    assert_eq!(say("日本。こんにちは").len(), 1, "a phrase of kanji only is not a phrase");
    let p = say("あ？Hello、い");
    assert_eq!(p.iter().map(|p| (p.intonation, p.pause)).collect::<Vec<_>>(), [(Intonation::Question, 0.35), (Intonation::Statement, 0.18), (Intonation::Statement, 0.3)]);
    assert_eq!(p.iter().flat_map(|p| p.words.clone()).collect::<Vec<_>>(), ["あ", "hello", "い"]);
    let p = say("あ\nい");
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].words, ["あ", "い"]);
    let p = say("あ - い");
    assert_eq!(p.len(), 1);
    reads("あ - い", "a i");
    // a spaced hold lengthens the vowel before it, as in lyrics
    let p = say("あ ー");
    assert_eq!(p[0].words, ["あ"]);
    close(dur(&p[0].segments[0]), MORA * 1.4 + MORA, "spaced hold");
}

#[test]
fn one_word_per_word_end() {
    for t in ["こんにちは。わたしの こえが きこえますか？", "Hello こんにちは", "あー", "Baby I love you だよ", "っ あっ ー ん", "日本。こんにちは", "きってラーメン。"] {
        for p in say(t) {
            assert_eq!(p.words.len(), word_ends(&p), "{t:?}: {:?}", p.words);
        }
    }
    assert_eq!(say("Hello こんにちは")[0].words, ["hello", "こんにちは"]);
}

#[test]
fn a_hold_extends_kana_but_not_english() {
    let p = say("あー");
    assert_eq!(p[0].words, ["あー"]);
    close(dur(&p[0].segments[0]), MORA * 1.4 + MORA, "a held");
    let en = g().to_phrases("Hello")[0].segments.clone();
    let p = say("Hello ー です");
    assert_eq!(p[0].segments[..en.len()], en[..], "the English segments are untouched");
    assert_eq!(p[0].segments[en.len()..].iter().map(|s| s.ipa.as_str()).collect::<Vec<_>>(), ["d", "e", "s", "ɯ"]);
    assert_eq!(p[0].words, ["hello", "です"]);
}

// ---------------------------------------------------------------- the gesture cap

/// The CUJ 1 sentence: 18 morae.
const SENTENCE: &str = "こんにちは。わたしの こえが きこえますか？";

fn gestures_for(repeats: usize) -> usize {
    let text = vec![SENTENCE; repeats].join("");
    plan_phrases(&inputs(&say(&text)), &PlanOptions { body: "male".into(), t0: 0.0, f0: Some(110.0), ..Default::default() }).gestures.len()
}

#[test]
fn the_documented_mora_count_fits_one_schedule() {
    let k = GESTURE_CAP_MORAE / 18;
    assert!(k > 0);
    assert!(gestures_for(k) <= 4000, "{} morae plan to {} gestures", 18 * k, gestures_for(k));
    assert!(gestures_for(k + 1) > 4000, "{} morae still fit: raise GESTURE_CAP_MORAE", 18 * (k + 1));
}

// ---------------------------------------------------------------- never panics

fn dict() -> EnglishG2P {
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let gz = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut text = String::new();
    flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut text).unwrap();
    let mut d = EnglishG2P::new();
    d.load_dict(&text);
    d
}

/// Characters the kana reader must survive in any order.
fn alphabet() -> Vec<char> {
    let mut a: Vec<char> = ('\u{3041}'..='\u{3096}').chain('\u{30A1}'..='\u{30FA}').chain('\u{FF66}'..='\u{FF9D}').collect();
    a.extend("ー〜~-'\u{3099}\u{309A}゛゜ゝゞヽヾ・「」…".chars());
    a.extend("aZ09 。、.!?,;:\n\r日本語😀\u{200D}\u{A0}\u{3000}ＡＢ！？".chars());
    a
}

/// Deterministic random strings (xorshift64).
fn strings(n: usize) -> Vec<String> {
    let a = alphabet();
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    (0..n)
        .map(|_| {
            let len = 1 + (next() % 40) as usize;
            (0..len).map(|_| a[(next() as usize) % a.len()]).collect()
        })
        .collect()
}

#[test]
fn speech_never_panics_and_keeps_one_word_per_word_end() {
    let (plain, d) = (g(), dict());
    for s in strings(5000) {
        for en in [&plain, &d] {
            for p in phrases(&s, en, &JapaneseDict::new()) {
                assert_eq!(p.words.len(), p.segments.iter().filter(|s| s.word_end == Some(true)).count(), "{s:?}: {:?}", p.words);
            }
        }
    }
}

// ---------------------------------------------------------------- kanji through the dictionary

fn jp(words: &str) -> JapaneseDict {
    let mut d = JapaneseDict::new();
    d.load(words);
    d
}
fn say_jp(t: &str, d: &JapaneseDict) -> Vec<chimera::phonetics::english::Phrase> {
    phrases(t, &g(), d)
}
fn reads_jp(t: &str, d: &JapaneseDict, want: &str) {
    let got: Vec<String> = say_jp(t, d).into_iter().flat_map(|p| p.segments).map(|s| s.ipa).collect();
    assert_eq!(got.join(" "), want, "{t:?}");
}

#[test]
fn kanji_reads_through_the_dictionary() {
    let d = jp("桜\tさくら\n日本\tにほん\nお腹\tおなか\n");
    reads_jp("桜", &d, "s a k ɯ ɾ a");
    // kanji alone is Japanese speech now, not the English reader dropping it
    reads_jp("日本", &d, "ɲ i h o ŋ");
    // a mixed word reads whole, one word (it used to be お plus a dropped 腹)
    reads_jp("お腹", &d, "o n a k a");
    assert_eq!(word_ends(&say_jp("お腹", &d)[0]), 1);
}

#[test]
fn kanji_reads_whichever_latin_language_is_chosen() {
    let d = jp("桜\tさくら\n");
    let got: Vec<String> =
        phrases_in("桜", &g(), Lang::Tr, &d).into_iter().flat_map(|p| p.segments).map(|s| s.ipa).collect();
    assert_eq!(got.join(" "), "s a k ɯ ɾ a");
}

#[test]
fn furigana_beats_the_dictionary() {
    let d = jp("運命\tうんめい\n");
    reads_jp("運命《さだめ》", &d, "s a d a m e");
}

#[test]
fn an_unread_kanji_sounds_nothing_and_is_reported() {
    let d = jp("桜\tさくら\n");
    // the kana around an unread kanji still sounds
    reads_jp("さ私く", &d, "s a k ɯ");
    assert_eq!(unread_kanji("さ私く", &d), ["私"]);
    // what no key reaches is the notice, runs in order
    assert_eq!(unread_kanji("桜と玲と瑠", &d), ["玲", "瑠"]);
    // a furigana pair needs no dictionary, so it is never reported
    assert_eq!(unread_kanji("運命《さだめ》", &JapaneseDict::new()), Vec::<String>::new());
}

#[test]
fn the_dictionary_changes_nothing_for_plain_kana() {
    let d = jp("桜\tさくら\n");
    let (a, b) = (say("こんにちは。"), say_jp("こんにちは。", &d));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        let xa: Vec<_> = x.segments.iter().map(|s| (s.ipa.as_str(), s.dur)).collect();
        let ya: Vec<_> = y.segments.iter().map(|s| (s.ipa.as_str(), s.dur)).collect();
        assert_eq!(xa, ya);
    }
}

#[test]
fn kanji_does_not_disturb_the_english_around_it() {
    let d = jp("桜\tさくら\n");
    let mut want: Vec<String> = segs("hello").into_iter().map(|s| s.ipa).collect();
    want.extend(["s", "a", "k", "ɯ", "ɾ", "a"].map(String::from));
    let got: Vec<String> =
        say_jp("hello 桜", &d).into_iter().flat_map(|p| p.segments).map(|s| s.ipa).collect();
    assert_eq!(got, want);
}

#[test]
fn an_empty_dictionary_leaves_kana_working() {
    // the dictionary loads late in the browser: kana reads the same before it lands, and the
    // kanji is simply what the notice reports
    reads("かな", "k a n a");
    assert!(say("日本").is_empty());
    assert_eq!(unread_kanji("日本", &JapaneseDict::new()), ["日本"]);
}

#[test]
fn morae_start_at_even_steps_and_the_rate_divides_them() {
    let ps = say("かさたなま。");
    let plan = plan_phrases(&inputs(&ps), &PlanOptions { body: "male".into(), t0: 0.0, rate: Some(2.0), f0: Some(110.0), ..Default::default() });
    let starts: Vec<f64> = plan.segments.iter().filter(|s| s.kind != "vowel").map(|s| s.t0).collect();
    assert_eq!(starts.len(), 5);
    for w in starts.windows(2) {
        close(w[1] - w[0], MORA / 2.0, "mora step at rate 2");
    }
}
