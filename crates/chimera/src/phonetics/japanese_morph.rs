//! Morphological kanji readings: [lindera](https://github.com/lindera/lindera) over the IPADIC
//! dictionary, the reader that replaced the word→reading dictionary (`tools/build-japanese.ts`'s
//! JMdict subset) when the dictionary's misses added up — an unknown word (咲く), inflected forms
//! (聞こえます), and the particles (は へ read as ハ ヘ by a word list; IPADIC's 発音 column has
//! the ワ エ they are actually said with). Kana-only words keep the singing front end's table;
//! only text with kanji in it reaches here.
//!
//! The dictionary is assembled from bytes — the browser fetches the nine components of
//! `public/data/lindera-ipadic/` and the CLI reads the same files, so one constructor covers
//! both (there is no filesystem on `wasm32-unknown-unknown`, the pattern lindera-wasm's
//! `loadDictionaryFromBytes` establishes). A token whose reading is `*` is a word IPADIC has no
//! reading for (Chinese text, invented words): it stays unread and is what the page reports as
//! not read. What morphology cannot do is choose between a word's two legitimate readings
//! (空く is すく when hungry, あく when a slot frees): a furigana pair (運命《さだめ》) remains
//! the way to name the reading, and it wins before this sees the text.

use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::core::character_definition::CharacterDefinition;
use lindera::dictionary::core::connection_cost_matrix::ConnectionCostMatrix;
use lindera::dictionary::core::metadata::Metadata;
use lindera::dictionary::core::prefix_dictionary::PrefixDictionary;
use lindera::dictionary::core::unknown_dictionary::UnknownDictionary;
use lindera::dictionary::Dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

/// The nine files a built IPADIC dictionary consists of, in bytes, in `lindera-ipadic`'s own
/// names (`metadata.json`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`,
/// `dict.words`, `matrix.mtx`, `char_def.bin`, `unk.bin`).
#[derive(Default)]
pub struct MorphParts {
    pub metadata: Vec<u8>,
    pub dict_trie: Vec<u8>,
    pub dict_vals_idx: Vec<u8>,
    pub dict_vals: Vec<u8>,
    pub dict_words_idx: Vec<u8>,
    pub dict_words: Vec<u8>,
    pub matrix_mtx: Vec<u8>,
    pub char_def: Vec<u8>,
    pub unk: Vec<u8>,
}

impl MorphParts {
    /// The component by its file's name (`metadata.json`, `dict.trie`, …), for the loader that
    /// walks a directory (or a fetch's name list) without spelling the struct out.
    pub fn set(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), String> {
        match name {
            "metadata.json" => self.metadata = bytes,
            "dict.trie" => self.dict_trie = bytes,
            "dict.valsidx" => self.dict_vals_idx = bytes,
            "dict.vals" => self.dict_vals = bytes,
            "dict.wordsidx" => self.dict_words_idx = bytes,
            "dict.words" => self.dict_words = bytes,
            "matrix.mtx" => self.matrix_mtx = bytes,
            "char_def.bin" => self.char_def = bytes,
            "unk.bin" => self.unk = bytes,
            other => return Err(format!("not a lindera-ipadic component: {other}")),
        }
        Ok(())
    }
}

/// The lindera tokenizer, or nothing while the dictionary has not been loaded: kana reads as
/// written and every kanji is unread — the same degraded start the word→reading dictionary had.
pub struct JapaneseMorph {
    tokenizer: Option<Tokenizer>,
}

impl Default for JapaneseMorph {
    fn default() -> JapaneseMorph {
        JapaneseMorph { tokenizer: None }
    }
}

impl JapaneseMorph {
    /// No dictionary: the degraded state the engine starts in (and the CLI's `--help` examples
    /// run in). Kana reads as written; every kanji is unread.
    pub fn empty() -> JapaneseMorph {
        JapaneseMorph::default()
    }

    /// Assemble the tokenizer from the dictionary's bytes. Heavy once (the components are ~45 MB
    /// of data), planning-time only.
    pub fn from_parts(parts: MorphParts) -> Result<JapaneseMorph, String> {
        let meta = Metadata::load(&parts.metadata).map_err(|e| e.to_string())?;
        meta.validate_format_version().map_err(|e| e.to_string())?;
        let prefix_dictionary = PrefixDictionary::load(
            parts.dict_trie,
            parts.dict_vals_idx,
            parts.dict_vals,
            parts.dict_words_idx,
            parts.dict_words,
        )
        .map_err(|e| e.to_string())?;
        let connection_cost_matrix =
            ConnectionCostMatrix::load(parts.matrix_mtx).map_err(|e| e.to_string())?;
        let character_definition =
            CharacterDefinition::load(&parts.char_def).map_err(|e| e.to_string())?;
        let unknown_dictionary =
            UnknownDictionary::load(&parts.unk).map_err(|e| e.to_string())?;
        let dict = Dictionary {
            prefix_dictionary: prefix_dictionary.into(),
            connection_cost_matrix: connection_cost_matrix.into(),
            character_definition: character_definition.into(),
            unknown_dictionary: unknown_dictionary.into(),
            metadata: meta.into(),
        };
        let tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dict, None));
        Ok(JapaneseMorph { tokenizer: Some(tokenizer) })
    }

    pub fn is_loaded(&self) -> bool {
        self.tokenizer.is_some()
    }

    /// A Japanese word (kana and kanji together) → its kana reading, and the runs of it that stay
    /// unread (tokens IPADIC has no reading for, in order). Kana in an unread token passes
    /// through: さ私く keeps the kana around 私. The reading is katakana where IPADIC says so —
    /// the mora machinery reads katakana like hiragana — with the pronunciation's ー held and
    /// ッ geminating, as the singing table does for written kana.
    pub fn read(&self, word: &str) -> (String, Vec<String>) {
        let Some(tokenizer) = &self.tokenizer else {
            return empty_read(word);
        };
        let tokens = tokenizer.tokenize(word).unwrap_or_default();
        let mut out = String::new();
        let mut unread: Vec<String> = Vec::new();
        let mut run = String::new();
        for t in tokens {
            let mut c = t.clone();
            let reading = c.get_detail(8).unwrap_or("*").to_string();
            if reading.is_empty() || reading == "*" {
                // IPADIC has no reading: kana reads as written, the rest (kanji above all) is
                // what the notice names
                if t.surface.chars().all(is_japanese) {
                    if !run.is_empty() {
                        unread.push(std::mem::take(&mut run));
                    }
                    out.push_str(&t.surface);
                } else {
                    run.push_str(&t.surface);
                }
                continue;
            }
            if !run.is_empty() {
                unread.push(std::mem::take(&mut run));
            }
            out.push_str(&reading);
        }
        if !run.is_empty() {
            unread.push(run);
        }
        (to_hiragana(&out), unread)
    }
}

/// IPADIC's readings are katakana; the singing front end shows and sings hiragana (the word→
/// reading dictionary did the same). The long-vowel mark stays: the mora machinery holds it.
fn to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| if ('ァ'..='ヶ').contains(&c) { char::from_u32(c as u32 - 0x60).unwrap_or(c) } else { c })
        .collect()
}

/// No dictionary: kana as written, kanji unread in runs (the word→reading dictionary's
/// empty-map behavior).
fn empty_read(word: &str) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut unread: Vec<String> = Vec::new();
    let mut run = String::new();
    for ch in word.chars() {
        if is_japanese(ch) {
            out.push(ch);
            if !run.is_empty() {
                unread.push(std::mem::take(&mut run));
            }
        } else {
            run.push(ch);
        }
    }
    if !run.is_empty() {
        unread.push(run);
    }
    (out, unread)
}

/// A kana letter or a mark (the characters that read as written without a dictionary).
fn is_japanese(c: char) -> bool {
    super::japanese::is_kana(c) || super::japanese::is_mark(c)
}
