//! The morphological reader ([`japanese_morph`]) against a fixture IPADIC dictionary: known words
//! read (with the pronunciation's ワ for the particle は), a token IPADIC has no reading for stays
//! unread and is reported, and the no-dictionary state degrades to kana-as-written.
#[path = "fixtures/morph.rs"]
mod morph;

use chimera::phonetics::japanese_morph::{JapaneseMorph, MorphParts};

#[test]
fn known_words_read_through_ipadics_pronunciation() {
    let m = morph::morph();
    // the reading is IPADIC's 発音 column in hiragana: 桜 is サクラ → さくら
    assert_eq!(m.read("桜").0, "さくら");
    assert_eq!(m.read("日本語").0, "にほんご");
    assert_eq!(m.read("お腹").0, "おなか");
}

#[test]
fn particles_read_as_they_are_said() {
    // the fixture pins down which column the reader uses: a word whose 読み is ハ and whose 発音 is
    // ワ (IPADIC's particle は) reads ワ. The real dictionary reads は へ へ the same way, and
    // こんにちは (感動詞, 発音 コンニチワ) — the e2e's kanji block checks that one.
    let m = morph::morph_with("は,0,0,0,助詞,係助詞,*,*,*,*,は,ハ,ワ\n");
    assert_eq!(m.read("は").0, "わ");
}

#[test]
fn an_unknown_token_is_the_unread_report() {
    let m = morph::morph();
    // 你好: IPADIC has no reading for it (the real dictionary's answer too)
    let (r, unread) = m.read("你好");
    assert_eq!(r, "");
    assert_eq!(unread, ["你好"]);
    // the kana around an unread kanji still reads
    let (r, unread) = m.read("さ私く");
    assert_eq!(r, "さく");
    assert_eq!(unread, ["私"]);
    // unread runs in order, split by what reads between them
    let (_, unread) = m.read("桜と玲と瑠");
    assert_eq!(unread, ["玲", "瑠"]);
}

#[test]
fn the_reader_reads_kana_it_has_no_word_for() {
    let m = morph::morph();
    // と is not in the fixture: an unknown token whose surface is kana reads as written
    assert_eq!(m.read("と").0, "と");
}

#[test]
fn the_no_dictionary_state_degrades_to_kana_as_written() {
    let m = JapaneseMorph::empty();
    assert!(!m.is_loaded());
    assert_eq!(m.read("かな").0, "かな");
    let (r, unread) = m.read("日本");
    assert_eq!(r, "");
    assert_eq!(unread, ["日本"]);
}

#[test]
fn a_component_that_is_not_the_dictionaries_is_named() {
    let mut parts = MorphParts::default();
    assert!(parts.set("dict.trie", vec![0]).is_ok());
    assert_eq!(
        parts.set("japanese.txt", vec![0]),
        Err("not a lindera-ipadic component: japanese.txt".to_string())
    );
}
