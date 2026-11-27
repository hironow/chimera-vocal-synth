//! Kanji lyrics through the morphological front end: the reader's own words, the player's Han
//! setting, and what stays Mandarin's. The dictionary is the small fixture one; the shipped one
//! is IPADIC (public/data/lindera-ipadic/), which reads more than the fixture does (私, rare
//! names) — the e2e tests that.
#[path = "fixtures/morph.rs"]
mod morph;

use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::syllables::{HanLang, Lang, lyrics_in};


fn g() -> EnglishG2P {
    EnglishG2P::new()
}
fn sung(text: &str, han: HanLang) -> Vec<String> {
    lyrics_in(text, &g(), &MandarinLexicon::new(), &morph::morph(), Lang::En, han)
        .into_iter()
        .map(|s| s.text)
        .collect()
}

#[test]
fn a_dictionary_word_reads_as_itself_under_the_japanese_setting() {
    assert_eq!(sung("運命", HanLang::Ja), ["う", "ん", "め", "い"]);
    // under the default (Mandarin) the same pure-kanji word is Mandarin's, and an empty lexicon
    // reads nothing
    assert_eq!(sung("運命", HanLang::Zh), Vec::<String>::new());
}

#[test]
fn a_word_with_kana_is_japanese_whatever_the_setting() {
    // 思う: the reader's word spans the kanji and its okurigana
    assert_eq!(sung("思う", HanLang::Ja), ["お", "も", "う"]);
    assert_eq!(sung("思う", HanLang::Zh), ["お", "も", "う"]);
    // 思います: 思い covers the kanji, ます is read as the kana it is
    assert_eq!(sung("います", HanLang::Zh), ["い", "ま", "す"]);
    assert_eq!(sung("お腹", HanLang::Zh), ["お", "な", "か"]);
    // pure kana unchanged
    assert_eq!(sung("さくら", HanLang::Zh), ["さ", "く", "ら"]);
}

#[test]
fn a_han_led_word_the_reader_cannot_read_stays_mandarins_under_the_default() {
    // 你好: 你 is in Mandarin's little lexicon here, and さくら is still Japanese
    let mut lex = MandarinLexicon::new();
    lex.load("你\tni3\n好\thao3\n");
    let texts: Vec<String> = lyrics_in("你好さくら", &g(), &lex, &morph::morph(), Lang::En, HanLang::Zh)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["你", "好", "さ", "く", "ら"]);
    // under the Japanese setting the same line is Japanese's: the kanji the reader lacks are
    // skipped, the kana around them sing
    let texts: Vec<String> = lyrics_in("你好さくら", &g(), &lex, &morph::morph(), Lang::En, HanLang::Ja)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["さ", "く", "ら"]);
}

#[test]
fn an_unreadable_kanji_inside_a_kana_word_is_skipped() {
    // さ私く: the kana leads, 私 has no reading in the fixture, the kana around it sings
    assert_eq!(sung("さ私く", HanLang::Zh), ["さ", "く"]);
    // with 私 in the Mandarin lexicon the kanji still doesn't sing: the word is Japanese's
    assert_eq!(sung("さ私く", HanLang::Ja), ["さ", "く"]);
}

#[test]
fn furigana_and_the_reader_agree_on_who_reads_what() {
    // the pair resolves first: さだめ is kana, no reader needed
    assert_eq!(sung("運命《さだめ》", HanLang::Zh), ["さ", "だ", "め"]);
    // the reader's own reading of 運命 is うんめい — the pair is how you say otherwise
    assert_eq!(sung("運命", HanLang::Ja), ["う", "ん", "め", "い"]);
}

#[test]
fn the_readers_longer_word_wins_and_the_rest_of_the_word_follows() {
    // 思い出 is its own word, longer (and more common, so cheaper) than 思い; 思い出す's す is
    // read as kana. The real dictionary's costs do the same picking (聞こえ ます, not 聞こえる ます).
    let m = morph::morph_with("思い出,0,0,-300,名詞,一般,*,*,*,*,思い出,オモイデ,オモイデ\n");
    let texts: Vec<String> = lyrics_in("思い出す", &g(), &MandarinLexicon::new(), &m, Lang::En, HanLang::Ja)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["お", "も", "い", "で", "す"]);
}
