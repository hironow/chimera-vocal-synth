//! Kanji lyrics: the reading dictionary on top of the kana front end. The dictionary
//! ([`JapaneseDict`], built by `tools/build-japanese.ts` from JMdict's common words) matches whole
//! words — 思う おもう, お腹 おなか, 運命 うんめい — so a reading is the word's own, never a
//! per-character guess (Japanese kanji are too polyphonic for that). A word the dictionary can't
//! read through stays unread: type kana, or a furigana pair (運命《さだめ》), which needs no
//! dictionary at all.
//!
//! What is claimed ([`JapaneseKanji::claims`]): a word with kana in it (思います, お腹) is
//! Japanese whatever the player chose — the kana says so; pure kanji follows the player's Han
//! setting ([`HanLang`]): Japanese when chosen, Mandarin's front end otherwise (the default, so
//! Chinese lyrics read as before).

use super::japanese::{is_kana, is_mark, word_syllables};
use super::mandarin::is_han;
use super::syllables::{FrontEnd, HanLang};
use super::Syllable;
use std::collections::HashMap;

/// The kanji→reading dictionary: "漢字<TAB>かんじ" lines (later lines win), built by
/// `tools/build-japanese.ts` from JMdict's common words.
#[derive(Default)]
pub struct JapaneseDict {
    words: HashMap<String, String>,
    longest: usize,
}

impl JapaneseDict {
    pub fn new() -> JapaneseDict {
        JapaneseDict::default()
    }

    pub fn load(&mut self, text: &str) {
        for line in text.lines() {
            let Some((w, r)) = line.split_once('\t') else { continue };
            if w.is_empty() || r.is_empty() {
                continue;
            }
            self.longest = self.longest.max(w.chars().count());
            self.words.insert(w.to_string(), r.to_string());
        }
    }

    pub fn is_loaded(&self) -> bool {
        !self.words.is_empty()
    }

    /// Greedy longest match at each position: a key contributes its reading, kana and marks pass
    /// through where no key reaches, and an unreadable kanji is dropped. Shared by the lyrics
    /// front end ([`JapaneseKanji`]) and the speech reader ([`super::japanese_speech`]), so both
    /// read a word the same way.
    fn walk(&self, word: &str) -> (String, Vec<String>) {
        let cs: Vec<char> = word.chars().collect();
        let mut out = String::new();
        let mut unread: Vec<String> = Vec::new();
        let mut run = String::new();
        let mut i = 0;
        while i < cs.len() {
            let mut matched = None;
            for len in (1..=self.longest.min(cs.len() - i)).rev() {
                let key: String = cs[i..i + len].iter().collect();
                if let Some(r) = self.words.get(&key) {
                    matched = Some(r.clone());
                    i += len;
                    break;
                }
            }
            match matched {
                Some(r) => {
                    if !run.is_empty() {
                        unread.push(std::mem::take(&mut run));
                    }
                    out.push_str(&r);
                }
                None => {
                    if is_kana(cs[i]) || is_mark(cs[i]) {
                        if !run.is_empty() {
                            unread.push(std::mem::take(&mut run));
                        }
                        out.push(cs[i]);
                    } else {
                        run.push(cs[i]);
                    }
                    i += 1;
                }
            }
        }
        if !run.is_empty() {
            unread.push(run);
        }
        (out, unread)
    }

    /// The word's kana reading (an unread kanji is dropped; see [`Self::walk`]).
    pub fn reading(&self, word: &str) -> String {
        self.walk(word).0
    }

    /// The kanji runs in `word` that [`reading`](Self::reading) has no reading for, in order —
    /// what the page reports as not read.
    pub fn unread(&self, word: &str) -> Vec<String> {
        self.walk(word).1
    }
}

/// The Japanese front end with kanji: kana words as [`super::japanese`] reads them, kanji through
/// the dictionary, and the two together (a dictionary key may hold both: 思う).
pub struct JapaneseKanji<'a> {
    pub dict: &'a JapaneseDict,
    pub han: HanLang,
}

impl JapaneseKanji<'_> {
    /// The word's kana reading: greedy longest match at each position, kana passing through where
    /// no key reaches, and an unreadable kanji skipped as Mandarin skips an unknown character —
    /// the kana around it still sings (さ私く is sa-ku, with 私 for the furigana or the dictionary).
    fn reading(&self, word: &str) -> String {
        self.dict.reading(word)
    }
    /// Whether the dictionary reads every kanji in the word (kana is free): a Han-led word with
    /// kana in it is Japanese only then, else its Han prefix belongs to the next front end's script
    /// (你好さくら is Mandarin's 你好 and Japanese's さくら; 思います is one Japanese word — 思い
    /// covers its 思).
    fn covers(&self, word: &str) -> bool {
        let cs: Vec<char> = word.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let mut len_match = 0;
            for len in (1..=self.dict.longest.min(cs.len() - i)).rev() {
                let key: String = cs[i..i + len].iter().collect();
                if self.dict.words.contains_key(&key) {
                    len_match = len;
                    break;
                }
            }
            if len_match > 0 {
                i += len_match;
            } else if is_kana(cs[i]) || is_mark(cs[i]) {
                i += 1;
            } else {
                return false;
            }
        }
        true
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
            // kana leads the word: it is Japanese, and an unreadable kanji in it is skipped (さ私く
            // is sa-ku, with 私 left for the furigana or the dictionary)
            Some(c) if is_kana(c) => true,
            // kanji leads: the player's Han setting decides, and under the default (Mandarin) a
            // kana-tailed word is Japanese only when the dictionary reads all of its kanji
            Some(c) if is_han(c) => self.han == HanLang::Ja || (word.chars().any(is_kana) && self.covers(word)),
            _ => false,
        }
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        if !word.chars().any(is_han) {
            return word_syllables(word);
        }
        let r = self.reading(word);
        if r.is_empty() {
            return Vec::new(); // nothing in the word is readable: no notes
        }
        word_syllables(&r)
    }
}
