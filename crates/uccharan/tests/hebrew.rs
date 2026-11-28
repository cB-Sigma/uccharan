//! Hebrew: pointed and unpointed text, the two modes, numbers and the
//! normaliser, and the optional diacritisation model pack.

use uccharan::normalize_api::{normalize, NormOptions, SpanKind};
use uccharan::{Lang, Mode, Normalize, Options, Phonemizer};

fn p() -> Phonemizer {
    Phonemizer::new()
}

fn compat(t: &str) -> String {
    let mut o = Options::new(Lang::He);
    o.normalize = Normalize::EspeakLike;
    p().phonemize(t, &o)
}

fn improved(t: &str) -> String {
    let mut o = Options::new(Lang::He);
    o.mode = Mode::Improved;
    p().phonemize(t, &o)
}

#[test]
fn tags() {
    for t in ["he", "heb", "iw", "he-il", "HE_IL", "hebrew"] {
        assert_eq!(Lang::parse(t), Some(Lang::He), "{t}");
    }
    // The frequent-word list is the word table he.ucd (found in the source
    // tree by the tests, like the other tables).
    let p = p();
    p.ensure(Lang::He).unwrap();
    assert!(p.has(Lang::He));
    assert!(p.missing_packs(Lang::He).is_empty());
}

#[test]
fn pointed_text_in_improved_mode() {
    // Dagesh (b/v, k/χ, p/f), shin and sin, holam and shuruk with ו.
    assert_eq!(improved("שָׁלוֹם"), "ʃalˈom");
    assert_eq!(improved("כָּתַב"), "katˈav");
    assert_eq!(improved("שְׂמֹאל"), "smˈol");
    assert_eq!(improved("סְפָרִים"), "sfaʁˈim");
    // Segolates, furtive patah, past-tense endings, -ajim.
    assert_eq!(improved("סֵפֶר"), "sˈefeʁ");
    assert_eq!(improved("רוּחַ"), "ʁˈuaχ");
    assert_eq!(improved("כָּתַבְתִּי"), "katˈavti");
    assert_eq!(improved("יוֹמַיִים"), "jomˈajim");
    // Vocal shva: initial after a sonorant, second of two, same consonant.
    assert_eq!(improved("יְלָדִים"), "jeladˈim");
    assert_eq!(improved("יִשְׁמְרוּ"), "jiʃmeʁˈu");
    assert_eq!(improved("הַלְלוּ"), "halelˈu");
    // Loan sounds with geresh, ָיו.
    assert_eq!(improved("ג׳ִירָפָה"), "dʒiʁafˈa");
    assert_eq!(improved("עָלָיו"), "alˈav");
}

#[test]
fn compatible_mode_reads_as_the_piper_voice_learned() {
    // Stress by syllable count, no furtive reordering, every qamatz a.
    assert_eq!(compat("שָׁלוֹם"), "ʃˈalom");
    assert_eq!(compat("אֲנִי"), "anˈi");
    assert_eq!(compat("יְלָדִים"), "jeladˈim");
    assert_eq!(compat("רוּחַ"), "ʁuχˈa");
    assert_eq!(compat("אַתְּ"), "atˈe");
    assert_eq!(compat("עוֹלָם"), "ʔˈolam");
    assert_eq!(compat("שְׁמוֹנֶה"), "ʃemonˈe");
}

#[test]
fn unpointed_text_from_the_list_and_rules() {
    assert_eq!(improved("שלום"), "ʃalˈom");
    assert_eq!(improved("לא"), "lˈo");
    assert_eq!(improved("למה"), "lˈama");
    assert_eq!(improved("הספר"), "hasˈefeʁ");
    // Prefixes before a listed word.
    assert_eq!(improved("וספר"), "vesˈefeʁ");
    assert_eq!(improved("שבית"), "ʃebˈajit");
    // Acronyms.
    assert_eq!(improved("צה\"ל"), "tsahˈal");
    // A word that is not listed still gets vowels.
    assert!(!improved("פלונטר").is_empty());
}

#[test]
fn numbers_and_normalisation() {
    let n = |t: &str| normalize(&p(), t, Lang::He, &NormOptions::default()).text;
    assert_eq!(n("5"), "חמש");
    assert_eq!(n("5 ספרים"), "חמישה ספרים");
    assert_eq!(n("2 ספרים"), "שני ספרים");
    assert_eq!(n("3 שנים"), "שלוש שנים");
    assert_eq!(n("21"), "עשרים ואחת");
    assert_eq!(n("1,234"), "אלף מאתיים שלושים וארבע");
    assert_eq!(n("2024"), "אלפיים עשרים וארבע");
    assert_eq!(n("3.5"), "שלוש נקודה חמש");
    assert_eq!(n("50%"), "חמישים אחוז");
    assert_eq!(n("₪12.50"), "שנים עשר שקלים וחמישים אגורות");
    assert_eq!(n("100 ש\"ח"), "מאה שקלים");
    assert_eq!(n("10:30"), "עשר ושלושים");
    assert_eq!(n("15/3/2024"), "חמישה עשר במרץ אלפיים עשרים וארבע");
    assert_eq!(n("ב-200"), "במאתיים");
    assert_eq!(n("המאה ה-21"), "המאה העשרים ואחת");
    assert_eq!(n("הקומה ה-3"), "הקומה השלישית");
    assert_eq!(n("ד\"ר כהן"), "דוקטור כהן");
    let full = normalize(&p(), "שילמתי 50 ₪", Lang::He, &NormOptions::default());
    let money = full
        .spans
        .iter()
        .find(|s| s.kind == SpanKind::Money)
        .unwrap();
    assert_eq!(&"שילמתי 50 ₪"[money.src.clone()], "50 ₪");
    // The phonemiser reads digits as normalise-only mode writes them.
    assert_eq!(improved("5"), improved("חמש"));
}

#[cfg(feature = "models")]
mod model {
    use super::*;

    fn pack() -> Option<Vec<u8>> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/packs/diac-he.ucd");
        std::fs::read(path).ok()
    }

    #[test]
    fn diacritiser_restores_points_and_keeps_written_ones() {
        let Some(bytes) = pack() else {
            eprintln!("data/packs/diac-he.ucd not present: skipped");
            return;
        };
        let p = Phonemizer::new();
        assert!(!p.has_diacritiser(Lang::He));
        assert_eq!(p.load_pack(bytes).unwrap(), "diac-he");
        assert!(p.has_diacritiser(Lang::He));
        // The same points as Nakdimon's onnxruntime model (dagesh, dot,
        // vowel in that order).
        let d = p.diacritise("אני אוהב את הספר הזה.", Lang::He).unwrap();
        assert_eq!(
            d,
            "א\u{5b2}נ\u{5b4}י או\u{5b9}ה\u{5b5}ב א\u{5b6}ת ה\u{5b7}ס\u{5bc}\u{5b5}פ\u{5b6}ר \
             ה\u{5b7}ז\u{5bc}\u{5b6}ה."
        );
        // A pointed word is kept as written; other text is copied.
        let d = p.diacritise("סֵפֶר ספר and 12", Lang::He).unwrap();
        assert!(d.starts_with("סֵפֶר "), "{d}");
        assert!(d.ends_with(" and 12"), "{d}");
        let mut o = Options::new(Lang::He);
        o.normalize = Normalize::EspeakLike;
        assert_eq!(p.phonemize("שלום עולם", &o), "ʃˈalom ʔˈolam");
    }
}

#[cfg(not(feature = "models"))]
#[test]
fn model_packs_need_the_feature() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/packs/diac-he.ucd");
    if let Ok(bytes) = std::fs::read(path) {
        let e = Phonemizer::new().load_pack(bytes).unwrap_err();
        assert!(e.contains("models"), "{e}");
    }
    assert!(!Phonemizer::new().has_diacritiser(Lang::He));
}
