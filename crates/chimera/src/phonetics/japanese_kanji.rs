//! Kanji lyrics: the morphological reader on top of the kana front end. The reading comes from
//! [lindera](https://github.com/lindera/lindera) over IPADIC ([`JapaneseMorph`], the dictionary
//! assembled from `public/data/lindera-ipadic/`), so a word the old word→reading dictionary
//! missed (咲く), an inflected form (聞こえます), and the particles (は へ as ワ エ) read; a
//! word IPADIC has no reading for stays unread: type kana, or a furigana pair (運命《さだめ》),
//! which needs no dictionary at all.
//!
//! What is claimed ([`JapaneseKanji::claims`]): a word with kana in it (思います, お腹) is
//! Japanese whatever the player chose — the kana says so; pure kanji follows the player's Han
//! setting ([`HanLang`]): Japanese when chosen, Mandarin's front end otherwise (the default, so
//! Chinese lyrics read as before).

use super::japanese::{is_kana, is_mark, word_syllables};
use super::japanese_morph::JapaneseMorph;
use super::mandarin::is_han;
use super::syllables::{FrontEnd, HanLang};
use super::Syllable;

/// The Japanese front end with kanji: kana words as [`super::japanese`] reads them, kanji through
/// the morphological reader, and the two together.
pub struct JapaneseKanji<'a> {
    pub morph: &'a JapaneseMorph,
    pub han: HanLang,
}

impl JapaneseKanji<'_> {
    /// Whether the reader reads every kanji in the word (kana is free): a Han-led word with kana
    /// in it is Japanese only then, else its Han prefix belongs to the next front end's script
    /// (你好さくら is Mandarin's 你好 and Japanese's さくら; 思います is one Japanese word).
    fn covers(&self, word: &str) -> bool {
        self.morph.read(word).1.is_empty()
    }
}

impl FrontEnd for JapaneseKanji<'_> {
    fn starts(&self, c: char) -> bool {
        // the half-width long-vowel mark ｰ continues a word but never starts one (the kana front
        // end's rule: a stray one must not claim a word with no notes)
        (is_kana(c) && c != '\u{FF70}') || is_han(c)
    }
    fn continues(&self, c: char) -> bool {
        is_han(c) || is_kana(c) || is_mark(c)
    }
    fn claims(&self, word: &str) -> bool {
        match word.chars().next() {
            // kana leads the word: it is Japanese, and an unread kanji in it is skipped (さ私く
            // is sa-ku, with 私 left for the furigana or the dictionary)
            Some(c) if is_kana(c) => true,
            // kanji leads: the player's Han setting decides, and under the default (Mandarin) a
            // kana-tailed word is Japanese only when the reader reads all of its kanji
            Some(c) if is_han(c) => self.han == HanLang::Ja || (word.chars().any(is_kana) && self.covers(word)),
            _ => false,
        }
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        if !word.chars().any(is_han) {
            return word_syllables(word);
        }
        let r = self.morph.read(word).0;
        if r.is_empty() {
            return Vec::new(); // nothing in the word is readable: no notes
        }
        word_syllables(&r)
    }
}
