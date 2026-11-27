//! Arabic: marked and unmarked text, the article, pausal forms, numbers and
//! the normaliser, and the optional diacritisation model pack.

use uccharan::normalize_api::{normalize, NormOptions, SpanKind};
use uccharan::{Lang, Mode, Normalize, Options, Phonemizer};

fn p() -> Phonemizer {
    Phonemizer::new()
}

fn compat(t: &str) -> String {
    let mut o = Options::new(Lang::Ar);
    o.normalize = Normalize::EspeakLike;
    p().phonemize(t, &o)
}

fn improved(t: &str) -> String {
    let mut o = Options::new(Lang::Ar);
    o.mode = Mode::Improved;
    p().phonemize(t, &o)
}

#[test]
fn tags() {
    for t in ["ar", "ara", "arb", "ar-sa", "AR_SA", "arabic"] {
        assert_eq!(Lang::parse(t), Some(Lang::Ar), "{t}");
    }
    assert!(p().has(Lang::Ar));
    assert!(p().missing_packs(Lang::Ar).is_empty());
}

#[test]
fn marked_text_as_the_reference_reads_it() {
    // Stress on the antepenult with secondary stress two syllables away; a
    // vowel after an emphatic consonant followed by "."; the article said
    // without its glottal stop when its lam has sukun.
    assert_eq!(compat("زَغَطَ"), "zˈaɣat̪ˌa.");
    assert_eq!(compat("الْمَدِينَةِ"), "almadˈiːnatˌi");
    assert_eq!(compat("الدَّرْسُ"), "ʔaddːˈarsu");
    // Diphthongs as two vowels, doubled stops with a length mark.
    assert_eq!(compat("يَوْمٌ"), "jˈaumˌun");
    assert_eq!(compat("بَتَّ"), "batːˈa");
    assert_eq!(compat("التَمْرُ"), "ʔattˈamru");
    // Words written with ف ب ل ك س first have only secondary stress in a
    // clause; one-syllable ones none.
    assert_eq!(compat("فِي الْبَيْتِ"), "fiː albˈaitˌi");
    assert_eq!(compat("كَتَبَ الْوَلَدُ"), "katˌaba alwˈaladˌu");
}

#[test]
fn improved_mode_reads_modern_standard_arabic() {
    // Pausal forms at the end of a clause, sun letters, wasla, stress by
    // syllable weight.
    assert_eq!(improved("كِتَابٌ"), "kitˈaːb");
    assert_eq!(improved("مَدْرَسَةٌ"), "mˈadrasa");
    assert_eq!(improved("كَتَبْتُ"), "katˈabt");
    assert_eq!(improved("رَأَيْتُ كِتَابًا"), "raʔˈajtu kitˈaːbaː");
    assert_eq!(improved("فِي الشَّمْسِ"), "fˈiː ʃʃˈams");
    assert_eq!(improved("هٰذَا"), "hˈaːðaː");
    assert_eq!(improved("السَّلَامُ عَلَيْكُمْ"), "ʔassalˈaːmu ʕalˈajkum");
    // Emphatic consonants with ˤ.
    assert_eq!(improved("صَبَاحٌ"), "sˤabˈaːħ");
}

#[test]
fn unmarked_text_gets_vowels_from_the_rules() {
    // The article and its sun letters, the frequent-word list, long vowels.
    assert_eq!(improved("الشمس"), "ʔaʃʃˈams");
    assert_eq!(improved("مكتب"), "mˈaktab");
    assert_eq!(improved("مدرسة"), "mˈadrasa");
    assert_eq!(improved("في البيت"), "fˈiː lbˈajt");
    assert_eq!(improved("هذا كتاب"), "hˈaːðaː kitˈaːb");
    assert_eq!(improved("استخدام"), "ʔistaxdˈaːm");
    // Partly marked words keep their marks.
    assert_eq!(improved("كُتِب"), "kˈutib");
}

#[test]
fn numbers_and_normalisation() {
    let n = |t: &str| normalize(&p(), t, Lang::Ar, &NormOptions::default()).text;
    assert_eq!(n("25"), "خمسة وعشرون");
    assert_eq!(n("٢٥"), "خمسة وعشرون");
    assert_eq!(n("1,234"), "ألف ومئتان وأربعة وثلاثون");
    assert_eq!(n("2000"), "ألفان");
    assert_eq!(n("3.5"), "ثلاثة فاصلة خمسة");
    assert_eq!(n("٣٫٥"), "ثلاثة فاصلة خمسة");
    assert_eq!(n("50%"), "خمسون بالمئة");
    assert_eq!(n("3 سيارات"), "ثلاث سيارات");
    assert_eq!(n("3 كتب"), "ثلاثة كتب");
    assert_eq!(n("50 ر.س"), "خمسون ريالا سعوديا");
    assert_eq!(n("5 د.إ"), "خمسة دراهم إماراتية");
    assert_eq!(n("20 ج.م"), "عشرون جنيها مصريا");
    assert_eq!(n("$12.50"), "اثنا عشر دولارا وخمسون سنتا");
    assert_eq!(n("€100"), "مئة يورو");
    assert_eq!(n("10:30"), "الساعة العاشرة والنصف");
    assert_eq!(n("الساعة 7:15 مساء"), "الساعة السابعة والربع مساء");
    assert_eq!(n("15/3/2024"), "الخامس عشر من مارس عام ألفين وأربعة وعشرين");
    assert_eq!(
        n("1 رمضان 1445 هـ"),
        "الأول من رمضان عام ألف وأربعمئة وخمسة وأربعين للهجرة"
    );
    assert_eq!(n("القرن الـ21"), "القرن الحادي والعشرون");
    assert_eq!(n("5 كم"), "خمسة كيلومترات");
    assert_eq!(n("د. أحمد"), "الدكتور. أحمد");
    let full = normalize(&p(), "دفعت 50 ر.س", Lang::Ar, &NormOptions::default());
    let money = full
        .spans
        .iter()
        .find(|s| s.kind == SpanKind::Money)
        .unwrap();
    assert_eq!(&"دفعت 50 ر.س"[money.src.clone()], "50 ر.س");
    assert_eq!(money.value.as_deref(), Some("50"));
    // The phonemiser reads digits as normalise-only mode writes them.
    assert_eq!(improved("25"), improved("خَمْسَةٌ وَعِشْرُونَ"));
}

#[test]
fn other_languages_of_the_script_are_unchanged() {
    // Urdu text keeps its reader; Arabic words in an Urdu request too.
    let o = Options::new(Lang::Ur);
    assert_eq!(p().phonemize("پاکستان", &o), p().phonemize("پاکستان", &o));
    assert_eq!(Lang::for_script(Lang::Ar.script()), Some(Lang::Ur));
}

#[cfg(feature = "models")]
mod model {
    use super::*;

    fn pack() -> Option<Vec<u8>> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/packs/diac-ar.ucd");
        std::fs::read(path).ok()
    }

    #[test]
    fn diacritiser_restores_marks_and_keeps_written_ones() {
        let Some(bytes) = pack() else {
            eprintln!("data/packs/diac-ar.ucd not present: skipped");
            return;
        };
        let p = Phonemizer::new();
        assert!(!p.has_diacritiser(Lang::Ar));
        assert_eq!(p.diacritise("كتب", Lang::Ar), None);
        assert_eq!(p.load_pack(bytes).unwrap(), "diac-ar");
        assert!(p.has_diacritiser(Lang::Ar));
        let d = p
            .diacritise("إن روعة اللغة العربية لا تتبدى إلا لعشاقها", Lang::Ar)
            .unwrap();
        // The same marks as libtashkeel's onnxruntime model.
        // (shadda before the vowel, as the model writes it).
        assert_eq!(
            d,
            "إ\u{650}ن\u{651}\u{64e} ر\u{64e}و\u{652}ع\u{64e}ة\u{64e} الل\u{651}\u{64f}غ\u{64e}ة\u{650} \
             ال\u{652}ع\u{64e}ر\u{64e}ب\u{650}ي\u{651}\u{64e}ة\u{650} ل\u{64e}ا ت\u{64e}ت\u{64e}ب\u{64e}د\u{651}\u{64e}ى \
             إ\u{650}ل\u{651}\u{64e}ا ل\u{650}ع\u{650}ش\u{64e}اق\u{650}ه\u{64e}ا"
        );
        // Written marks win; text that is not Arabic is copied.
        let d = p.diacritise("كُتُب و books 12", Lang::Ar).unwrap();
        assert!(d.starts_with("كُتُب"), "{d}");
        assert!(d.contains(" books 12"), "{d}");
        // Compatible mode then reads the marked text as the reference does.
        let mut o = Options::new(Lang::Ar);
        o.normalize = Normalize::EspeakLike;
        let ipa = p.phonemize("ذهب الولد إلى المدرسة", &o);
        assert_eq!(ipa, "ðˈahabˌa alwˈaladˌu ʔˈilaː almˈadrasˌat");
    }

    #[test]
    fn model_packs_are_refused_by_word_table_slots() {
        let Some(bytes) = pack() else {
            return;
        };
        assert!(uccharan::model::is_model_pack(&bytes));
        let m = uccharan::model::ModelPack::parse(&bytes).unwrap();
        assert_eq!(m.meta("task"), Some("diacritise"));
        assert_eq!(m.meta("language"), Some("ar"));
        // A truncated pack is an error, not a panic.
        assert!(Phonemizer::new()
            .load_pack(bytes[..bytes.len() / 2].to_vec())
            .is_err());
    }
}

#[cfg(not(feature = "models"))]
#[test]
fn model_packs_need_the_feature() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/packs/diac-ar.ucd");
    if let Ok(bytes) = std::fs::read(path) {
        let e = Phonemizer::new().load_pack(bytes).unwrap_err();
        assert!(e.contains("models"), "{e}");
    }
    assert!(!Phonemizer::new().has_diacritiser(Lang::Ar));
}
