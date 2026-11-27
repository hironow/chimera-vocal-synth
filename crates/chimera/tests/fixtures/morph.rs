//! A tiny IPADIC-format dictionary, built from CSVs and read through the same from-parts path the
//! browser and the CLI take, so the tests exercise the reader without the ~10 MB real one. The
//! fixture's words are the ones the tests read; a kanji word absent from it (你好, 私, 玲) stays
//! unread. The real dictionary reads more (IPADIC knows 私 and even rare names — the e2e tests
//! that one), so the e2e's expectations are its own.

use chimera::phonetics::japanese_morph::{JapaneseMorph, MorphParts};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The words the tests read, as IPADIC CSV rows (surface,left,right,cost,品詞…,読み,発音).
const WORDS: &str = "\
桜,0,0,-100,名詞,一般,*,*,*,*,桜,サクラ,サクラ
日本,0,0,-100,名詞,固有名詞,地域,一般,*,*,日本,ニホン,ニホン
日本語,0,0,-100,名詞,一般,*,*,*,*,日本語,ニホンゴ,ニホンゴ
お腹,0,0,-100,名詞,一般,*,*,*,*,お腹,オナカ,オナカ
運命,0,0,-100,名詞,一般,*,*,*,*,運命,ウンメイ,ウンメイ
思う,0,0,-100,名詞,一般,*,*,*,*,思う,オモウ,オモウ
思い,0,0,-100,名詞,一般,*,*,*,*,思い,オモイ,オモイ
ます,0,0,-100,助動詞,*,*,*,*,*,ます,マス,マス
咲く,0,0,-100,動詞,自立,*,*,五段・カ行イ音便,基本形,咲く,サク,サク
聞こえる,0,0,-100,動詞,自立,*,*,一段,基本形,聞こえる,キコエル,キコエル
";

const CHAR_DEF: &str = "\
DEFAULT 0 1 0
HIRAGANA 1 1 0
KATAKANA 1 1 0
KANJI 1 1 0

0x3041..0x3096 HIRAGANA
0x30A1..0x30FA KATAKANA
0x3400..0x4DBF KANJI
0x4E00..0x9FFF KANJI
";

const UNK: &str = "\
DEFAULT,1,1,0,名詞,一般,*,*,*,*,*,*,*
HIRAGANA,1,1,0,名詞,一般,*,*,*,*,*,*,*
KATAKANA,1,1,0,名詞,一般,*,*,*,*,*,*,*
KANJI,1,1,0,名詞,一般,*,*,*,*,*,*,*
";

const MATRIX: &str = "2 2
0 0 0
0 1 500
1 0 500
1 1 0
";

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// The fixture reader: the same words every run, built in a scratch directory.
pub fn morph() -> JapaneseMorph {
    morph_with("")
}

/// The fixture reader with extra IPADIC CSV rows (a word a test needs that the fixture lacks).
pub fn morph_with(extra_words: &str) -> JapaneseMorph {
    JapaneseMorph::from_parts(parts(extra_words)).expect("the fixture dictionary builds")
}

fn parts(extra_words: &str) -> MorphParts {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst) + std::process::id() as u64;
    let input = scratch("input", id);
    let output = scratch("output", id);
    fs::create_dir_all(&input).expect("scratch input dir");
    fs::create_dir_all(&output).expect("scratch output dir");
    fs::write(input.join("word.csv"), format!("{WORDS}{extra_words}")).expect("word.csv");
    fs::write(input.join("char.def"), CHAR_DEF).expect("char.def");
    fs::write(input.join("unk.def"), UNK).expect("unk.def");
    fs::write(input.join("matrix.def"), MATRIX).expect("matrix.def");
    fs::write(input.join("metadata.json"), METADATA).expect("metadata.json");

    use lindera::dictionary::DictionaryBuilder;
    use lindera::dictionary::core::metadata::Metadata;
    let meta = Metadata::load(&fs::read(input.join("metadata.json")).expect("metadata")).expect("fixture metadata parses");
    DictionaryBuilder::new(meta)
        .build_dictionary(&input, &output)
        .expect("the fixture dictionary builds");

    let mut parts = MorphParts::default();
    for name in [
        "metadata.json",
        "dict.trie",
        "dict.valsidx",
        "dict.vals",
        "dict.wordsidx",
        "dict.words",
        "matrix.mtx",
        "char_def.bin",
        "unk.bin",
    ] {
        let bytes = fs::read(output.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        parts.set(name, bytes).expect("a known component");
    }
    let _ = fs::remove_dir_all(input.parent().expect("scratch parent"));
    parts
}

fn scratch(kind: &str, id: u64) -> PathBuf {
    Path::new(&std::env::temp_dir()).join(format!("chimera-morph-fixture-{id}-{kind}"))
}

/// The real IPADIC metadata (lindera-ipadic 7.0.0's own file): its schema names the thirteen
/// columns and the reader validates the format version against it.
const METADATA: &str = r#"{"format_version":3,"lindera_version":"7.0.0","name":"fixture","encoding":"UTF-8","default_word_cost":-10000,"default_left_context_id":0,"default_right_context_id":0,"default_field_value":"*","flexible_csv":true,"skip_invalid_cost_or_id":false,"dictionary_schema":{"fields":["surface","left_context_id","right_context_id","cost","part_of_speech","part_of_speech_subcategory_1","part_of_speech_subcategory_2","part_of_speech_subcategory_3","conjugation_type","conjugation_form","base_form","reading","pronunciation"]},"user_dictionary_schema":{"fields":["surface","part_of_speech","reading"]}}"#;
