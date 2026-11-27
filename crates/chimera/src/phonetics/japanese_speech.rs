//! Kana speech: the mora-timed reading of kana text for Speak, on the same readings the singing
//! front end ([`super::japanese`]) uses, so Speak and Sing say the same sounds. The singing side
//! turns one mora into one note (`super::japanese::word_syllables`); this side lays the same morae
//! out on a 0.13 s timeline with explicit durations.
//!
//! Speech keeps its own form of what a note carries: a っ doubles the consonant after it (a
//! geminate, as spoken) or is a glottal stop where nothing can be held; a hold (ー 〜) lengthens
//! the vowel before it rather than taking a melisma note; and a long vowel (とう, おう) is the
//! vowel again, not one held note. Kanji reads through the singing front end's dictionary
//! ([`JapaneseDict`], the same whole-word readings), whichever Latin language is chosen — there is
//! no Mandarin speech to defer to — and what it can't read is what the page reports as not read
//! ([`unread_kanji`]).

use super::english::{EnglishG2P, Phrase, js_is_space, phrase_break};
use super::inventory::phoneme;
use super::japanese::{Mora, can_geminate, consonant, is_kana, is_mark, nasal_before, resolve_furigana, word_morae};
use super::japanese_morph::JapaneseMorph;
use super::mandarin::is_han;
use super::{Segment, syllables::Lang};
use super::turkish;
use crate::anatomy::human::BodyMix;

/// One mora at rate 1 (s).
pub const MORA: f64 = 0.13;
/// Morae of kana speech that fit in one browser schedule (4,000 gestures): measured so that one
/// more mora does not fit (`tests/japanese_speech.rs`). The CLI's score holds 16,384.
pub const GESTURE_CAP_MORAE: usize = 846;
/// The share of a mora an onset consonant may take; the vowel keeps the rest.
const ONSET_SHARE: f64 = 0.5;
/// The glide of a two-consonant onset (きょ's j, クヮ's w) (s).
const GLIDE: f64 = 0.02;
/// A phrase's last kana vowel grows by this share of its own length.
const FINAL_LENGTHENING: f64 = 0.4;
/// The glide of ぎゃ ぎゅ ぎょ (s), as the singing front end sings it.
const YOON_GLIDE_AFTER_G: f64 = 0.03;

/// Input that contains a readable kana is read as Japanese.
pub fn contains_kana(text: &str) -> bool {
    text.chars().any(is_kana)
}

/// Text → phrases of segments, read as English unless there is kana or kanji in it.
pub fn phrases(text: &str, en: &EnglishG2P, jp: &JapaneseMorph) -> Vec<Phrase> {
    phrases_in(text, en, Lang::default(), jp)
}

/// Text → phrases of segments, Latin script read as `lang` (the explicit argument for a second
/// Latin-script language). Kana and kanji read as Japanese whichever `lang` is: kana is
/// unambiguous, and there is no Mandarin speech for kanji to defer to — the dictionary reads it,
/// and [`unread_kanji`] says what it couldn't.
pub fn phrases_in(text: &str, en: &EnglishG2P, lang: Lang, jp: &JapaneseMorph) -> Vec<Phrase> {
    // furigana pairs (漢字《かんじ》) become their readings before the script check, so 運命《さだめ》
    // reads as Japanese
    let text = &resolve_furigana(text);
    if contains_kana(text) || text.chars().any(is_han) {
        return kana_phrases(text, en, jp);
    }
    match lang {
        Lang::En => en.to_phrases(text),
        Lang::Tr => turkish::to_phrases(text),
    }
}

/// The kanji runs in `text` the dictionary has no reading for, in order — furigana pairs resolved
/// first (a paired kanji is read by its kana), the same walk the reader does. What the page
/// reports as not read.
pub fn unread_kanji(text: &str, jp: &JapaneseMorph) -> Vec<String> {
    let s = normalize(&resolve_furigana(text));
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        match word_run(&s, i) {
            Some(end) => {
                out.extend(jp.read(&s[i..end].iter().collect::<String>()).1);
                i = end;
            }
            None => i += 1,
        }
    }
    out
}

// ---------------------------------------------------------------- characters

/// Full-width ASCII to ASCII, ’ to ', combining voiced marks into their kana (a mark that can't
/// combine is dropped).
fn normalize(text: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        let c = match c {
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            '\u{2019}' => '\'',
            c => c,
        };
        if c == '\u{3099}' || c == '\u{309A}' {
            if let Some(last) = out.last_mut()
                && let Some(v) = voiced(*last, c == '\u{309A}')
            {
                *last = v;
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// A kana with a combining (semi-)voiced mark: か + ゛ → が, は + ゜ → ぱ, う + ゛ → ゔ.
fn voiced(c: char, semi: bool) -> Option<char> {
    let h = match c {
        '\u{30A1}'..='\u{30F6}' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    };
    let v = if semi {
        if !"はひふへほ".contains(h) {
            return None;
        }
        h as u32 + 2
    } else if h == 'う' {
        'ゔ' as u32
    } else if "かきくけこさしすせそたちつてとはひふへほ".contains(h) {
        h as u32 + 1
    } else {
        return None;
    };
    char::from_u32(v)
}

// ---------------------------------------------------------------- tokens

fn is_newline(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}
fn is_space(c: char) -> bool {
    js_is_space(c) && !is_newline(c)
}
fn is_punct(c: char) -> bool {
    matches!(c, '。' | '、' | '.' | '!' | '?' | ',' | ';' | ':')
}
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '\'' || c == '-'
}

/// The end of the ASCII word starting at `i`, if it has a letter or a digit.
fn ascii_word(s: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    while j < s.len() && is_word_char(s[j]) {
        j += 1;
    }
    s[i..j].iter().any(|c| c.is_ascii_alphanumeric()).then_some(j)
}

/// A run of text: Japanese words (kana, kanji, and the two together), ASCII words, punctuation,
/// newlines, and breaks (spaces, brackets, and anything else unread). A word starts where the
/// lyrics router's Japanese front end starts (`is_kana` but not the half-width long-vowel mark ｰ,
/// or a kanji) and continues on kana, a mark, or kanji — the same words it would claim.
enum Tok {
    Kana(String),
    Ascii(String),
    Punct(String),
    Newline,
    /// a spaced hold mark: lengthens what came before, sounds nothing itself
    Hold,
    Break,
}

/// A Japanese word: the maximal run that starts on a kana letter (not ｰ) or a kanji and continues
/// on kana, a mark, or kanji — what [`JapaneseDict::reading`] then reads.
fn word_run(s: &[char], i: usize) -> Option<usize> {
    if !((is_kana(s[i]) && s[i] != '\u{FF70}') || is_han(s[i])) {
        return None;
    }
    let mut j = i + 1;
    while j < s.len() && (is_han(s[j]) || is_kana(s[j]) || is_mark(s[j])) {
        j += 1;
    }
    Some(j)
}

fn scan(s: &[char]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if is_word_char(s[i]) {
            match ascii_word(s, i) {
                Some(mut end) => {
                    // further words across spaces belong to the same run
                    loop {
                        let mut k = end;
                        while k < s.len() && is_space(s[k]) {
                            k += 1;
                        }
                        match ascii_word(s, k) {
                            Some(e) if k > end => end = e,
                            _ => break,
                        }
                    }
                    out.push(Tok::Ascii(s[i..end].iter().collect()));
                    i = end;
                }
                None => i += 1,
            }
            continue;
        }
        if let Some(end) = word_run(s, i) {
            out.push(Tok::Kana(s[i..end].iter().collect()));
            i = end;
            continue;
        }
        // a spaced hold (ー 〜 ～ ~) lengthens the vowel before it, as the lyrics router's
        // melisma marks do; a lone hyphen does not (only singing holds on it)
        if matches!(s[i], 'ー' | '\u{301C}' | '\u{FF5E}' | '~' | '\u{FF70}') {
            out.push(Tok::Hold);
            i += 1;
            continue;
        }
        if is_punct(s[i]) {
            let mut run = String::new();
            while i < s.len() && is_punct(s[i]) {
                run.push(match s[i] {
                    '。' => '.',
                    '、' => ',',
                    x => x,
                });
                i += 1;
            }
            out.push(Tok::Punct(run));
            continue;
        }
        out.push(if is_newline(s[i]) { Tok::Newline } else { Tok::Break });
        i += 1;
    }
    out
}

// ---------------------------------------------------------------- speech

fn segment(ipa: &str, dur: f64) -> Segment {
    Segment { ipa: ipa.to_string(), dur: Some(dur), stress: Some(0), ..Default::default() }
}

/// The inventory's default length of a consonant (the same for every body).
fn consonant_dur(c: &str) -> f64 {
    phoneme(c, BodyMix::MALE).map_or(0.07, |d| d.dur)
}

/// A phrase being built.
#[derive(Default)]
struct Spoken {
    segments: Vec<Segment>,
    words: Vec<String>,
    /// the segment a hold lengthens: the last kana vowel or ん, while nothing else followed
    holdable: Option<usize>,
    /// the last kana mora's vowel, its length before holds, and which vowel it was (what a
    /// repeating vowel kana continues), while that mora was the last thing to sound
    last_vowel: Option<(usize, f64, &'static str)>,
    /// the consonant after a っ takes an extra mora
    double_next: bool,
    /// the last sounding mora was ん (the ざ行 is an affricate after it)
    after_nasal: bool,
}

impl Spoken {
    fn push(&mut self, ipa: &str, dur: f64) -> usize {
        self.segments.push(segment(ipa, dur));
        self.segments.len() - 1
    }

    /// One kana word's morae, laid out on the timeline.
    fn chunk(&mut self, word: &str) {
        let start = self.segments.len();
        let ms = word_morae(word);
        for (k, m) in ms.iter().enumerate() {
            let next = ms.get(k + 1);
            match m {
                Mora::Syl { onset, vowel, plain, .. } => {
                    let continues = plain.is_some_and(|p| {
                        self.last_vowel.is_some_and(|(_, _, l)| l == *vowel || (p == 2 && l == "o"))
                    });
                    if continues {
                        // a long vowel: the vowel again (おう is o, o; a sung note would hold one)
                        let (_, _, l) = self.last_vowel.expect("continues needs a last vowel");
                        let i = self.push(l, MORA);
                        self.holdable = Some(i);
                        self.last_vowel = Some((i, MORA, l));
                    } else {
                        // the ざ行 is an affricate at the start of a word and after ん, a fricative
                        // between vowels
                        let dz = (k == 0 || self.after_nasal) && onset.first() == Some(&"z");
                        let mut used = 0.0;
                        for (i, c) in onset.iter().enumerate() {
                            let c: &str = if dz && *c == "z" { "dz" } else { c };
                            let d = if i == 0 { consonant_dur(c).min(ONSET_SHARE * MORA) } else { GLIDE };
                            used += d;
                            let mut seg = consonant(c);
                            // a yōon's consonant is palatalised: the tongue body is at the j while
                            // it is made; ぎゃ's g is not (its closure it opens), a short glide
                            if i == 1 && c == "j" {
                                if onset[0] == "g" {
                                    seg.dur = Some(YOON_GLIDE_AFTER_G);
                                } else {
                                    seg.palatalized = Some(true);
                                }
                            }
                            seg.dur = Some(if i == 0 && self.double_next { d + MORA } else { seg.dur.unwrap_or(d) });
                            seg.stress = Some(0);
                            self.segments.push(seg);
                            self.double_next = false;
                        }
                        let v = MORA - used;
                        let idx = self.push(vowel, v);
                        self.holdable = Some(idx);
                        self.last_vowel = Some((idx, v, vowel));
                    }
                    self.after_nasal = false;
                }
                Mora::Nasal(_) => {
                    let ipa = nasal_before(next);
                    self.holdable = Some(self.push(ipa, MORA));
                    self.last_vowel = None;
                    self.after_nasal = true;
                }
                Mora::Sokuon(_) => {
                    self.after_nasal = false;
                    if can_geminate(next) {
                        self.double_next = true;
                    } else if self.segments.len() > start {
                        // nothing to hold: a glottal stop, one mora long
                        self.push("ʔ", MORA);
                        self.holdable = None;
                        self.last_vowel = None;
                    }
                }
                Mora::Long(_) => {
                    self.after_nasal = false;
                    if let Some(i) = self.holdable
                        && let Some(d) = self.segments[i].dur.as_mut()
                    {
                        *d += MORA;
                    }
                }
                Mora::Break => {
                    self.holdable = None;
                    self.last_vowel = None;
                    self.after_nasal = false;
                }
            }
        }
        if self.segments.len() > start {
            self.segments.last_mut().expect("non-empty").word_end = Some(true);
            self.words.push(word.to_string());
        }
        self.after_nasal = false;
    }

    /// A spaced hold: one more mora on the vowel (or ん) before it.
    fn hold(&mut self) {
        if let Some(i) = self.holdable
            && let Some(d) = self.segments[i].dur.as_mut()
        {
            *d += MORA;
        }
    }

    fn english(&mut self, run: &str, en: &EnglishG2P) {
        for p in en.to_phrases(run) {
            self.segments.extend(p.segments);
            self.words.extend(p.words);
        }
        self.holdable = None;
        self.last_vowel = None;
        self.after_nasal = false;
    }

    /// End the phrase at a run of punctuation ("" at the end of the text).
    fn close(&mut self, delim: &str, out: &mut Vec<Phrase>) {
        let mut done = std::mem::take(self);
        if done.segments.is_empty() {
            return;
        }
        if let Some((i, base, _)) = done.last_vowel
            && let Some(d) = done.segments[i].dur.as_mut()
        {
            *d += FINAL_LENGTHENING * base;
        }
        let (intonation, pause) = phrase_break(delim);
        out.push(Phrase { segments: done.segments, intonation, pause, words: done.words });
    }
}

/// Japanese text (kana, kanji through the dictionary) → phrases of segments, each with an explicit
/// duration. ASCII words go to the English reader; punctuation and line breaks end phrases
/// (`phrase_break`). An unread kanji sounds nothing ([`unread_kanji`] reports it).
fn kana_phrases(text: &str, en: &EnglishG2P, jp: &JapaneseMorph) -> Vec<Phrase> {
    let mut out = Vec::new();
    let mut phrase = Spoken::default();
    for t in scan(&normalize(text)) {
        match t {
            Tok::Kana(word) => {
                // kana reads as the singing table has it; only kanji needs the reader
                if word.chars().any(is_han) {
                    phrase.chunk(&jp.read(&word).0)
                } else {
                    phrase.chunk(&word)
                }
            }
            Tok::Ascii(run) => phrase.english(&run, en),
            Tok::Punct(p) => phrase.close(&p, &mut out),
            Tok::Hold => phrase.hold(),
            Tok::Newline | Tok::Break => {}
        }
    }
    phrase.close("", &mut out);
    out
}
