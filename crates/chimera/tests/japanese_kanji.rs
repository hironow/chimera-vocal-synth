//! Kanji lyrics through the dictionary front end: whole-word readings, the player's Han setting,
//! and what stays Mandarin's. The dictionary is the small one the tests load; the shipped one is
//! built by tools/build-japanese.ts from JMdict's common words.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::japanese_kanji::JapaneseDict;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::syllables::{HanLang, Lang, lyrics_in};

const LEX: &str = "你\tni3\n好\thao3\n私\tsi1\n";

fn g() -> EnglishG2P {
    EnglishG2P::new()
}
fn dict() -> JapaneseDict {
    let mut d = JapaneseDict::new();
    d.load("運命\tうんめい\n思う\tおもう\n思い\tおもい\n思\tおも\nお腹\tおなか\n桜\tさくら\n世界\tせかい\n");
    d
}
fn sung(text: &str, han: HanLang) -> Vec<String> {
    lyrics_in(text, &g(), &MandarinLexicon::new(), &dict(), Lang::En, han)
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
    // 思う: the dictionary key spans the kanji and its okurigana
    assert_eq!(sung("思う", HanLang::Ja), ["お", "も", "う"]);
    assert_eq!(sung("思う", HanLang::Zh), ["お", "も", "う"]);
    // 思います: 思い covers the kanji, ます is read as the kana it is
    assert_eq!(sung("います", HanLang::Zh), ["い", "ま", "す"]);
    assert_eq!(sung("お腹", HanLang::Zh), ["お", "な", "か"]);
    // pure kana unchanged
    assert_eq!(sung("さくら", HanLang::Zh), ["さ", "く", "ら"]);
}

#[test]
fn a_han_led_word_the_dictionary_cannot_read_stays_mandarins_under_the_default() {
    // 你好: 你 is in Mandarin's little lexicon here, and さくら is still Japanese
    let mut lex = MandarinLexicon::new();
    lex.load("你\tni3\n好\thao3\n");
    let texts: Vec<String> = lyrics_in("你好さくら", &g(), &lex, &dict(), Lang::En, HanLang::Zh)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["你", "好", "さ", "く", "ら"]);
    // under the Japanese setting the same line is Japanese's: the kanji the dictionary lacks are
    // skipped, the kana around them sing
    let texts: Vec<String> = lyrics_in("你好さくら", &g(), &lex, &dict(), Lang::En, HanLang::Ja)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["さ", "く", "ら"]);
}

#[test]
fn an_unreadable_kanji_inside_a_kana_word_is_skipped() {
    // さ私く: the kana leads, 私 has no reading in the dictionary, the kana around it sings
    assert_eq!(sung("さ私く", HanLang::Zh), ["さ", "く"]);
    // with 私 in the Mandarin lexicon the kanji still doesn't sing: the word is Japanese's
    assert_eq!(sung("さ私く", HanLang::Ja), ["さ", "く"]);
}

#[test]
fn furigana_and_the_dictionary_agree_on_who_reads_what() {
    // the pair resolves first: さだめ is kana, no dictionary needed
    assert_eq!(sung("運命《さだめ》", HanLang::Zh), ["さ", "だ", "め"]);
    // the dictionary's own reading of 運命 is うんめい — the pair is how you say otherwise
    assert_eq!(sung("運命", HanLang::Ja), ["う", "ん", "め", "い"]);
}

#[test]
fn a_longer_key_wins_and_the_rest_of_the_word_follows() {
    // 思い出 is its own key, longer than 思い; 思い出す's す is read as kana
    let mut d = JapaneseDict::new();
    d.load("思い\tおもい\n思い出\tおもいで\n");
    let texts: Vec<String> = lyrics_in("思い出す", &g(), &MandarinLexicon::new(), &d, Lang::En, HanLang::Ja)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert_eq!(texts, ["お", "も", "い", "で", "す"]);
}
