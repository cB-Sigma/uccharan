//! Normalise-only mode and word lists: invariants and behaviour.

use std::sync::Arc;
use uccharan::normalize_api::{
    normalize, options_from_json, render_with_wordlists, spoken_number, EnScale, LatinPolicy,
    NormOptions, Normalized, SpanKind, UrlPolicy,
};
use uccharan::profile::Profile;
use uccharan::respell::{self, Style};
use uccharan::wordlist::{select, Entry, MatchRule, Regex, WordList};
use uccharan::{Lang, Mode, Options, Phonemizer};

fn p() -> &'static Phonemizer {
    static P: std::sync::OnceLock<Phonemizer> = std::sync::OnceLock::new();
    P.get_or_init(Phonemizer::new)
}

fn norm(t: &str, l: Lang) -> Normalized {
    normalize(p(), t, l, &NormOptions::default())
}

/// The invariants every result must satisfy.
fn check(input: &str, n: &Normalized) {
    // Spans tile the input in order.
    let mut pos = 0;
    for s in &n.spans {
        assert_eq!(s.src.start, pos, "gap or overlap before {s:?} in {input:?}");
        assert!(s.src.end >= s.src.start);
        pos = s.src.end;
    }
    assert_eq!(pos, input.len(), "spans do not reach the end of {input:?}");
    // Outputs, in order, make up the text.
    let joined: String = n.spans.iter().map(|s| &n.text[s.out.clone()]).collect();
    assert_eq!(
        joined, n.text,
        "outputs do not make up the text for {input:?}"
    );
    // Punctuation and unchanged words are copied.
    for s in &n.spans {
        if matches!(s.kind, SpanKind::Text | SpanKind::Latin) {
            assert_eq!(&input[s.src.clone()], &n.text[s.out.clone()]);
        }
    }
    // Sentences lie inside the text, in order, without overlap.
    let mut end = 0;
    for r in &n.sentences {
        assert!(r.start >= end && r.end <= n.text.len() && r.start < r.end);
        end = r.end;
    }
}

const SAMPLES: &[(&str, Lang)] = &[
    (
        "Pay ₹500 by 10:30. Dr. Smith & co. visit www.example.com",
        Lang::EnUs,
    ),
    ("It cost ₹1,50,00,000. Call 555-123-4567!", Lang::EnUs),
    (
        "The FBI's 21st report (1990s): -5, 3.5% and 5km?",
        Lang::EnUs,
    ),
    (
        "Mail john@example.com or see https://github.com/rust/x.",
        Lang::EnUs,
    ),
    ("Born 12/25/2023 at 9:05am — the 3rd of 4.", Lang::EnUs),
    ("“Quoted” 1/2 cup… and 60 km/h", Lang::EnGb),
    ("मेरे पास 3 किताबें हैं। हम 10:30 बजे मिलेंगे।", Lang::Hi),
    (
        "₹5 करोड़ का सौदा। 1.5 लाख लोग। कॉल +91 98765 43210 करें।",
        Lang::Hi,
    ),
    (
        "ram@gmail.com पर लिखें। अंग्रेज़ी में 25 people आए। UPI से।",
        Lang::Hi,
    ),
    ("डॉ. शर्मा 15/08/2025 को 5वां आया, ५० प्रतिशत।", Lang::Hi),
    ("माझ्याकडे 3 पुस्तके आहेत. 50% आणि ₹200", Lang::Mr),
    ("আমার 25টি বই, ১২ জন।", Lang::Bn),
    ("எனக்கு 45 வயது", Lang::Ta),
    (
        "Ich habe 23 Euro, 1 500 € und 3,5 %. Dr. Müller zahlt $5.",
        Lang::De,
    ),
    ("Il a 71 ans et 12 500,50 € — 1 280 hiboux.", Lang::FrBe),
    ("Tengo 1 500 libros y 12,50 €.", Lang::Es),
    ("Jeg har 95 kroner. Łódź!", Lang::Da),
    ("Πληρώνω 12,50 € στις 10:30, π.χ. 3.000 φορές.", Lang::El),
    ("Ngày 2/9/1945 lúc 10:30, giá 25.000 ₫ và 3,5%.", Lang::Vi),
    ("", Lang::EnUs),
    ("   ", Lang::Hi),
    ("...!?", Lang::EnUs),
    ("a\n\nb", Lang::EnUs),
];

#[test]
fn spans_tile_input_and_rebuild_output() {
    for (t, l) in SAMPLES {
        check(t, &norm(t, *l));
    }
}

#[test]
fn normalising_twice_changes_nothing() {
    for (t, l) in SAMPLES {
        let once = norm(t, *l).text;
        let twice = norm(&once, *l).text;
        assert_eq!(once, twice, "not idempotent for {t:?}");
    }
}

#[test]
fn fuzzed_input_keeps_invariants() {
    let pieces = [
        "a",
        "Hello",
        "₹",
        "$",
        "5",
        "12",
        "1,00,000",
        "3.14",
        ":",
        "/",
        "-",
        ".",
        ",",
        "!",
        " ",
        "  ",
        "\n",
        "राम",
        "१२",
        "%",
        "@",
        "x.com",
        "(",
        ")",
        "\"",
        "Dr.",
        "10:30",
        "क़",
        "UPI",
        "e.g.",
        "+91",
        "—",
        "…",
        "২৫",
        "ஐந்து",
        "\u{200d}",
        "km",
        "1st",
    ];
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..400 {
        let mut s = String::new();
        for _ in 0..(seed % 9 + 1) {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            s.push_str(pieces[(seed >> 33) as usize % pieces.len()]);
            if seed & 1 == 0 {
                s.push(' ');
            }
        }
        for l in [Lang::EnUs, Lang::Hi, Lang::Ta, Lang::De, Lang::FrCh] {
            let n = norm(&s, l);
            check(&s, &n);
            let again = norm(&n.text, l);
            check(&n.text, &again);
        }
    }
}

#[test]
fn numbers_read_back_to_their_value() {
    let mut checked = 0;
    let en = [
        "7",
        "21",
        "101",
        "999",
        "1000",
        "12000",
        "45000",
        "123456",
        "1,234,567",
        "2,500,000",
        "1,00,000",
        "5,00,000",
        "1,50,00,000",
        "987654321",
    ];
    for (texts, lang) in [(&en[..], Lang::EnUs), (&en[..], Lang::Hi)] {
        for t in texts {
            let input = format!("count {t} items");
            let n = norm(&input, lang);
            for s in n.spans.iter().filter(|s| s.kind == SpanKind::Number) {
                let want: u64 = s.value.as_deref().unwrap().parse().unwrap();
                let got = spoken_number(&n.text[s.out.clone()], s.lang);
                assert_eq!(
                    got,
                    Some(want),
                    "{lang:?} {t}: {:?}",
                    &n.text[s.out.clone()]
                );
                checked += 1;
            }
        }
    }
    // Every number up to 10^7 read in Hindi and English, sampled.
    for v in (0..10_000_000u64)
        .step_by(9_973)
        .chain([0, 1, 100, 1000, 100_000, 10_000_000])
    {
        for lang in [Lang::EnUs, Lang::Hi] {
            let n = norm(&v.to_string(), lang);
            if let Some(s) = n.spans.iter().find(|s| s.kind == SpanKind::Number) {
                assert_eq!(
                    spoken_number(&n.text[s.out.clone()], lang),
                    Some(v),
                    "{lang:?} {v}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 1500);
}

#[test]
fn span_kinds() {
    let kinds = |t: &str, l: Lang| -> Vec<(String, SpanKind)> {
        let n = norm(t, l);
        n.spans
            .iter()
            .filter(|s| s.kind != SpanKind::Punct)
            .map(|s| (t[s.src.clone()].to_string(), s.kind))
            .collect()
    };
    let k = kinds(
        "Pay ₹500 on 2024-01-05 at 3:30, call 555-123-4567, 21st, 3.5, 50%, Dr. FBI john@x.com www.a.org & 5km 10-20 3/4 1984",
        Lang::EnUs,
    );
    let find = |w: &str| k.iter().find(|x| x.0 == w).map(|x| x.1);
    assert_eq!(find("₹500"), Some(SpanKind::Money));
    assert_eq!(find("2024-01-05"), Some(SpanKind::Date));
    assert_eq!(find("3:30"), Some(SpanKind::Time));
    assert_eq!(find("555-123-4567"), Some(SpanKind::Phone));
    assert_eq!(find("21st"), Some(SpanKind::Ordinal));
    assert_eq!(find("3.5"), Some(SpanKind::Decimal));
    assert_eq!(find("50%"), Some(SpanKind::Percent));
    assert_eq!(find("Dr."), Some(SpanKind::Abbreviation));
    assert_eq!(find("FBI"), Some(SpanKind::Acronym));
    assert_eq!(find("john@x.com"), Some(SpanKind::Email));
    assert_eq!(find("www.a.org"), Some(SpanKind::Url));
    assert_eq!(find("&"), Some(SpanKind::Symbol));
    assert_eq!(find("5km"), Some(SpanKind::Measure));
    assert_eq!(find("10-20"), Some(SpanKind::Range));
    assert_eq!(find("3/4"), Some(SpanKind::Fraction));
    assert_eq!(find("1984"), Some(SpanKind::Year));
    assert_eq!(find("Pay"), Some(SpanKind::Text));
    let k = kinds("9am, 3:00 PM, 5h, 10 kg, 1 1/2, 24/7 #1", Lang::EnUs);
    let find = |w: &str| k.iter().find(|x| x.0 == w).map(|x| x.1);
    assert_eq!(find("9am"), Some(SpanKind::Time));
    assert_eq!(find("3:00"), Some(SpanKind::Time));
    assert_eq!(find("5h"), Some(SpanKind::Measure));
    assert_eq!(find("kg"), Some(SpanKind::Measure));
    assert_eq!(find("1/2"), Some(SpanKind::Fraction));
    assert_eq!(find("24/7"), Some(SpanKind::Number));
    let k = kinds("मेरा office है", Lang::Hi);
    assert_eq!(k[1], ("office".into(), SpanKind::Latin));
}

#[test]
fn options() {
    let o = |j: &str| options_from_json(j).unwrap();
    let t = |s: &str, l: Lang, j: &str| normalize(p(), s, l, &o(j)).text;
    assert_eq!(t("5,00,000 people", Lang::EnUs, ""), "five lakh people");
    assert_eq!(
        t("500,000 people", Lang::EnUs, ""),
        "five hundred thousand people"
    );
    assert_eq!(
        t("500000 people", Lang::EnUs, r#"{"en_scale":"indian"}"#),
        "five lakh people"
    );
    assert_eq!(
        t(
            "5,00,000 people",
            Lang::EnUs,
            r#"{"en_scale":"international"}"#
        ),
        "five hundred thousand people"
    );
    assert_eq!(t("कुल 12 students", Lang::Hi, ""), "कुल twelve students");
    assert_eq!(
        t("कुल 12 students", Lang::Hi, r#"{"digits":"request"}"#),
        "कुल बारह students"
    );
    assert_eq!(t("कुल 12", Lang::Hi, r#"{"digits":"en-us"}"#), "कुल twelve");
    assert_eq!(
        t("UPI से", Lang::Hi, r#"{"latin":"transliterate"}"#),
        "यू पी आई से"
    );
    assert_eq!(t("UPI से", Lang::Hi, r#"{"latin":"spell"}"#), "यू पी आई से");
    assert_eq!(
        t("see www.a.com now", Lang::EnUs, r#"{"urls":"keep"}"#),
        "see www.a.com now"
    );
    assert_eq!(
        t("see www.a.com now", Lang::EnUs, r#"{"urls":"drop"}"#),
        "see now"
    );
    assert!(options_from_json(r#"{"latin":"nope"}"#).is_err());
    let d = NormOptions {
        mode: Mode::Improved,
        en_scale: EnScale::Indian,
        latin: LatinPolicy::Keep,
        urls: UrlPolicy::Read,
        ..NormOptions::default()
    };
    assert_eq!(normalize(p(), "iPhone", Lang::EnUs, &d).text, "iPhone");
}

#[test]
fn offsets_in_json() {
    let input = "₹5 😀 x";
    let n = norm(input, Lang::EnUs);
    let j = n.to_json(input);
    let v = uccharan::minijson::parse(&j).unwrap();
    let uccharan::minijson::Value::Arr(spans) = v.get("spans").unwrap() else {
        panic!()
    };
    let last = spans.last().unwrap();
    let src = last.get("src").unwrap();
    let num = |k: &str| match src.get(k) {
        Some(uccharan::minijson::Value::Arr(a)) => match a[0] {
            uccharan::minijson::Value::Num(x) => x as usize,
            _ => panic!(),
        },
        _ => panic!(),
    };
    // "x" starts at byte 10, code point 5, UTF-16 unit 6.
    assert_eq!((num("byte"), num("char"), num("utf16")), (10, 5, 6));
}

#[test]
fn sentences() {
    let n = norm("One. Two? Dr. Who is 3.5 tall! Four", Lang::EnUs);
    let s: Vec<&str> = n.sentences.iter().map(|r| &n.text[r.clone()]).collect();
    assert_eq!(
        s,
        [
            "One.",
            "Two?",
            "Doctor Who is three point five tall!",
            "Four"
        ]
    );
    let n = norm("राम आया। श्याम 5 बजे गया॥", Lang::Hi);
    assert_eq!(n.sentences.len(), 2);
}

// ---------------------------------------------------------------------------
// Word lists

const TSV: &str = "# uccharan wordlist 1\n# lang: hi\n# alphabet: ipa\nword\tlang\tipa\tsay\tmatch\tnote\nKokoro\ten\tkəkˈɔːɹoʊ\t\t\tproduct name\nSBI\thi\t\tएस बी आई\tcase\t\nIshaan\thi\tiːʃaːn\tईशान\t\t\nUPI\t*\t\tयू पी आई\tcase\tall Indic voices\n2G\ten\t\ttwo G\texact\t\nNew York\ten\tnuː jˈɔːk\t\t\t\nMH\\d+\t*\t\tmaharashtra\tregex\t\n";

#[test]
fn tsv_and_pls_round_trip() {
    let w = WordList::parse_tsv(TSV).unwrap();
    assert_eq!(w.len(), 7);
    assert_eq!(w.entries[1].rule, MatchRule::Case);
    assert_eq!(w.entries[2].lang, Some(Lang::Hi));
    assert_eq!(w.entries[3].lang, None);
    // TSV -> TSV is lossless.
    let again = WordList::parse_tsv(&w.to_tsv()).unwrap();
    assert_eq!(again.to_tsv(), w.to_tsv());
    // TSV -> PLS (one file per language) -> TSV keeps every supported field.
    let mut back: Vec<Entry> = Vec::new();
    for l in w.languages() {
        let pls = w.to_pls(l);
        assert!(pls.contains("<lexicon"));
        for e in WordList::parse_pls(&pls).unwrap().entries {
            if !back.iter().any(|b| b.word == e.word && b.lang == e.lang) {
                back.push(e);
            }
        }
    }
    for e in w.entries.iter().filter(|e| e.rule != MatchRule::Regex) {
        let b = back
            .iter()
            .find(|b| b.word == e.word && b.lang == e.lang)
            .unwrap_or_else(|| panic!("{} lost", e.word));
        assert_eq!(
            (&b.ipa, &b.say, b.rule, &b.note),
            (&e.ipa, &e.say, e.rule, &e.note)
        );
    }
    // JSON entries parse back too.
    let j = WordList::parse_any(&w.to_json()).unwrap();
    assert_eq!(j.len(), w.len());
}

#[test]
fn pls_import() {
    let pls = r#"<?xml version="1.0" encoding="UTF-8"?>
<lexicon version="1.0" xmlns="http://www.w3.org/2005/01/pronunciation-lexicon"
      alphabet="ipa" xml:lang="en-US">
  <lexeme><grapheme>W3C</grapheme><alias>World Wide Web Consortium</alias></lexeme>
  <lexeme>
    <grapheme>tomato</grapheme><grapheme>Tomato</grapheme>
    <phoneme>təmeɪtoʊ</phoneme><phoneme prefer="true">təmɑːtoʊ</phoneme>
  </lexeme>
  <!-- comment -->
  <lexeme><grapheme>A&amp;B</grapheme><alias>A and B</alias></lexeme>
</lexicon>"#;
    let w = WordList::parse_pls(pls).unwrap();
    assert_eq!(w.len(), 4);
    assert_eq!(
        w.entries[0].say.as_deref(),
        Some("World Wide Web Consortium")
    );
    assert_eq!(w.entries[1].ipa.as_deref(), Some("təmɑːtoʊ"));
    assert_eq!(w.entries[3].word, "A&B");
    assert_eq!(w.entries[1].lang, Some(Lang::EnUs));
    assert!(WordList::parse_pls("<lexicon alphabet=\"x-sampa\"></lexicon>").is_err());
}

#[test]
fn parse_errors_carry_line_numbers() {
    let e = WordList::parse_tsv("word\tlang\nfoo\txx-yy\n").unwrap_err();
    assert_eq!(e.line, 2);
    let e = WordList::parse_tsv("ok\nbad(\t\t\t\tregex\n").unwrap_err();
    assert_eq!(e.line, 2);
}

#[test]
fn matching_rules() {
    let w = WordList::parse_tsv(TSV).unwrap();
    let hits = |t: &str, l: Lang| -> Vec<String> {
        select(&[&w], t, l)
            .iter()
            .map(|h| t[h.start..h.end].to_string())
            .collect()
    };
    // case-insensitive whole words; case-sensitive "case"; substring "exact".
    assert_eq!(
        hits("kokoro KOKORO kokoros", Lang::EnUs),
        ["kokoro", "KOKORO"]
    );
    assert_eq!(hits("sbi SBI", Lang::Hi), ["SBI"]);
    assert_eq!(hits("4G/2G2", Lang::EnUs), ["2G"]);
    // Phrases match across any whitespace, longest first.
    assert_eq!(hits("in New   York now", Lang::EnUs), ["New   York"]);
    // Regex rows.
    assert_eq!(hits("MH12 AB", Lang::Hi), ["MH12"]);
    // Danda and Latin inside Devanagari are word boundaries.
    assert_eq!(hits("मैंSBI।", Lang::Hi), ["SBI"]);
    // An English entry applies to Latin words in Hindi text.
    assert_eq!(hits("मेरा Kokoro", Lang::Hi), ["Kokoro"]);
    // Nukta: precomposed and decomposed letters match each other.
    let n = WordList::parse_tsv("ज़रा\thi\t\tजरा\n").unwrap();
    assert_eq!(select(&[&n], "\u{095b}रा", Lang::Hi).len(), 1);
}

#[test]
fn priority_between_lists() {
    let inline = WordList::from_entries(vec![Entry::new(
        "York",
        None,
        Some("jɔːk"),
        None,
        MatchRule::Word,
    )
    .unwrap()]);
    let list = WordList::parse_tsv(TSV).unwrap();
    // The first list wins over a later list's longer phrase.
    let h = select(&[&inline, &list], "New York", Lang::EnUs);
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].list, h[0].start), (0, 4));
    // Within one list the longest match wins.
    let h = select(&[&list], "New York", Lang::EnUs);
    assert_eq!((h[0].start, h[0].end), (0, 8));
    // An entry for the request language beats one for any language.
    let both = WordList::parse_tsv("UPI\t*\t\tany\nUPI\thi\t\thindi\n").unwrap();
    let h = select(&[&both], "UPI", Lang::Hi);
    assert_eq!(both.entries[h[0].entry].say.as_deref(), Some("hindi"));
    // An entry wins over number reading.
    let o = NormOptions {
        wordlists: vec![Arc::new(list.clone())],
        ..NormOptions::default()
    };
    let n = normalize(p(), "on 2G now", Lang::EnUs, &o);
    assert_eq!(n.text, "on two G now");
    assert!(n.spans.iter().any(|s| s.kind == SpanKind::WordList));
}

#[test]
fn regex_engine() {
    let r = Regex::new(r"(?i)\bmh\s?\d{1,2}\b").unwrap();
    assert!(r.is_match("car MH 12 here"));
    assert!(r.is_match("mh4"));
    assert!(!r.is_match("xmh4"));
    let r = Regex::new("a(b|cd)*e").unwrap();
    assert_eq!(r.find_iter("xxacdbcde ae"), [(2, 9), (10, 12)]);
    let r = Regex::new("[^0-9]+").unwrap();
    assert_eq!(r.find_iter("ab12c"), [(0, 2), (4, 5)]);
    // Pathological patterns give up instead of hanging.
    let r = Regex::new("(a*)*b").unwrap();
    let _ = r.find_iter(&"a".repeat(64));
    assert!(Regex::new("(ab").is_err());
}

#[test]
fn phoneme_voices_get_the_ipa() {
    let list = Arc::new(WordList::parse_tsv(TSV).unwrap());
    let opt = Options::new(Lang::EnUs);
    let out = render_with_wordlists(
        p(),
        "Kokoro in New York.",
        &opt,
        Profile::EspeakIpa,
        true,
        std::slice::from_ref(&list),
    );
    assert!(out.starts_with("kəkˈɔːɹoʊ"), "{out}");
    assert!(out.contains("nuːjˈɔːk"), "{out}");
    // In the Kokoro phone set.
    let k = render_with_wordlists(
        p(),
        "Kokoro",
        &opt,
        Profile::Kokoro,
        true,
        std::slice::from_ref(&list),
    );
    assert!(k.starts_with("kəkˈɔɹO"), "{k}");
    // An entry with only a spoken form is phonemised from it.
    let hi = Options::new(Lang::Hi);
    let out = render_with_wordlists(p(), "SBI", &hi, Profile::EspeakIpa, true, &[list]);
    assert_eq!(out, p().phonemize("एस बी आई", &hi));
}

#[test]
fn text_voices_get_the_spoken_form() {
    let list = Arc::new(WordList::parse_tsv(TSV).unwrap());
    let mut o = NormOptions {
        wordlists: vec![list],
        ..NormOptions::default()
    };
    assert_eq!(
        normalize(p(), "SBI में Ishaan", Lang::Hi, &o).text,
        "एस बी आई में ईशान"
    );
    // An English entry with IPA only: respelled.
    o.latin = LatinPolicy::Transliterate;
    let t = normalize(p(), "Kokoro", Lang::Hi, &o).text;
    assert_eq!(t, "ककॉरो");
}

/// Respellings read back (by uccharan) within 10 % phoneme error of the
/// entry's IPA for sounds the target script can write.
#[test]
fn respelling_round_trip() {
    let cases: &[(&str, Lang, Lang)] = &[
        ("kəkˈɔːɹoʊ", Lang::EnUs, Lang::Hi),
        ("ɪʃˈɑːn", Lang::Hi, Lang::Hi),
        ("pɾijəŋkaː", Lang::Hi, Lang::Hi),
        ("mˈaːɾkeːʈ", Lang::Hi, Lang::Hi),
        ("ɖeːʋɪd", Lang::Hi, Lang::Hi),
        ("kəmpjˈuːtəɹ", Lang::EnUs, Lang::Hi),
        ("ɑːfɪs", Lang::EnUs, Lang::Mr),
        ("kəkˈɔːɹoʊ", Lang::EnUs, Lang::Gu),
        ("kəkˈɔːɹoʊ", Lang::EnUs, Lang::Te),
        ("kəkˈɔːɹoʊ", Lang::EnUs, Lang::Kn),
        ("kəkˈɔːɹoʊ", Lang::EnUs, Lang::EnUs),
        ("ɪʃˈɑːn", Lang::Hi, Lang::EnUs),
    ];
    for (ipa, src, to) in cases {
        let r = respell::respell(p(), ipa, Some(*src), *to, Style::Native)
            .unwrap_or_else(|| panic!("no respelling for {to:?}"));
        assert!(
            r.distance <= 0.1,
            "{ipa} -> {to:?}: {:?} reads {:?} ({})",
            r.text,
            r.readback,
            r.distance
        );
    }
    // Bengali has no schwa: the inherent vowel is the nearest it can write.
    let r = respell::respell(p(), "kəkˈɔːɹoʊ", Some(Lang::EnUs), Lang::Bn, Style::Native).unwrap();
    assert!(r.distance <= 0.34, "{r:?}");
    let r = respell::respell(
        p(),
        "kəkˈɔːɹoʊ",
        Some(Lang::EnUs),
        Lang::EnUs,
        Style::LatinHyphen,
    )
    .unwrap();
    assert!(
        r.text.contains('-') && r.text.chars().any(char::is_uppercase),
        "{}",
        r.text
    );
    assert!(respell::respell(p(), "", None, Lang::Hi, Style::Native).is_none());
}

/// The request language of a Latin-script text reads its numbers, with
/// the number words of its language file in their written form.
#[test]
fn latin_languages_read_their_own_numbers() {
    let cases: &[(Lang, &str, &str)] = &[
        (
            Lang::De,
            "Ich habe 23 Euro.",
            "Ich habe dreiundzwanzig Euro.",
        ),
        (
            Lang::Es,
            "Tengo 1 500 libros.",
            "Tengo uno quinientos libros.",
        ),
        (Lang::Fr, "Il a 71 ans.", "Il a soixante et onze ans."),
        (Lang::FrBe, "Il a 71 ans.", "Il a septante et un ans."),
        (Lang::FrCh, "Il a 71 ans.", "Il a septante et un ans."),
        (
            Lang::Da,
            "Jeg har 95 kroner.",
            "Jeg har femoghalvfems kroner.",
        ),
        (
            Lang::Nl,
            "Ik heb 23 boeken.",
            "Ik heb drieëntwintig boeken.",
        ),
        (Lang::It, "Ho 21 anni.", "Ho ventuno anni."),
        (Lang::El, "Έχω 23 βιβλία.", "Έχω είκοσι τρία βιβλία."),
        (
            Lang::Vi,
            "Tôi có 21 cuốn sách.",
            "Tôi có hai mươi mốt cuốn sách.",
        ),
        (Lang::PtBr, "Tenho 23 anos.", "Tenho vinte e três anos."),
        (Lang::Pt, "Custa 101 euros.", "Custa cento e um euros."),
        (Lang::Pl, "Mam 25 lat.", "Mam dwadzieścia pięć lat."),
        (Lang::Tr, "Ben 23 yaşındayım.", "Ben yirmi üç yaşındayım."),
        (Lang::Cs, "Je mi 32 let.", "Je mi třicet dva let."),
        (Lang::Sv, "Jag har 47 böcker.", "Jag har fyrtiosju böcker."),
        (Lang::Ca, "Tinc 22 anys.", "Tinc vint-i-dos anys."),
        (Lang::Ro, "Am 22 de ani.", "Am douăzeci și doi de ani."),
        (Lang::Hu, "Most 23 éves.", "Most huszonhárom éves."),
        (
            Lang::Fi,
            "Hinta on 250 000 euroa.",
            "Hinta on kaksisataa viisikymmentä tuhatta euroa.",
        ),
        (
            Lang::Nb,
            "Jeg har 1 200 kroner.",
            "Jeg har ett tusen to hundre kroner.",
        ),
    ];
    for (l, t, want) in cases {
        let n = norm(t, *l);
        check(t, &n);
        assert_eq!(n.text, *want, "{l:?}");
        let s = n.spans.iter().find(|s| s.kind == SpanKind::Number).unwrap();
        assert_eq!(s.lang, *l);
    }
    // `digits: request` and a fixed language give the same reading.
    let o = options_from_json(r#"{"digits":"request"}"#).unwrap();
    assert_eq!(
        normalize(p(), "Ich habe 23 Euro.", Lang::De, &o).text,
        "Ich habe dreiundzwanzig Euro."
    );
    // Abbreviations of the language stay as written (not English "Doctor").
    assert_eq!(norm("Dr. Müller", Lang::De).text, "Dr. Müller");
    // Hyphens and apostrophes inside words are kept.
    let t = "L'homme arrive aujourd'hui, c'est-à-dire à 3 h.";
    assert_eq!(
        norm(t, Lang::Fr).text,
        "L'homme arrive aujourd'hui, c'est-à-dire à trois heures."
    );
}

/// Indonesian: money written with Rp before the amount, ordinals with ke-,
/// clock times with a full stop, dates and the language's abbreviations.
#[test]
fn indonesian_forms() {
    for (t, want) in [
        ("Saya punya 25 buku.", "Saya punya dua puluh lima buku."),
        ("Harganya Rp 15.000,-.", "Harganya lima belas ribu rupiah."),
        ("Rp2.500", "dua ribu lima ratus rupiah"),
        ("abad ke-21", "abad kedua puluh satu"),
        ("ke-1", "pertama"),
        ("pukul 10.30", "pukul sepuluh tiga puluh"),
        ("17/08/2024", "tujuh belas Agustus dua ribu dua puluh empat"),
        ("3,5 kg", "tiga koma lima kilogram"),
        ("Jl. Sudirman No. 5", "Jalan Sudirman Nomor lima"),
        ("buku, pena, dll.", "buku, pena, dan lain-lain."),
        ("1.000.000", "sejuta"),
    ] {
        let n = norm(t, Lang::Id);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
    let n = norm("Rp 15.000", Lang::Id);
    assert_eq!(n.spans[0].kind, SpanKind::Money);
}

/// Malay: the decimal point and the comma between groups, ringgit and sen,
/// lapan, kosong, Malaysian month names.
#[test]
fn malay_forms() {
    for (t, want) in [
        (
            "Saya ada 2,400 buku.",
            "Saya ada dua ribu empat ratus buku.",
        ),
        ("3.5", "tiga perpuluhan lima"),
        ("RM 50", "lima puluh ringgit"),
        ("RM12.50", "dua belas ringgit lima puluh sen"),
        ("8", "lapan"),
        ("0", "kosong"),
        (
            "31/08/1957",
            "tiga puluh satu Ogos seribu sembilan ratus lima puluh tujuh",
        ),
        ("pukul 10.30", "pukul sepuluh tiga puluh"),
        ("ke-21", "kedua puluh satu"),
        ("En. Ali", "Encik Ali"),
        ("25%", "dua puluh lima peratus"),
    ] {
        let n = norm(t, Lang::Ms);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Icelandic: masculine counting forms with og before the last element,
/// ordinals with a full stop, the neuter year, króna and evra feminine.
#[test]
fn icelandic_forms() {
    for (t, want) in [
        ("Það komu 25 manns.", "Það komu tuttugu og fimm manns."),
        ("101", "eitt hundrað og einn"),
        ("3. maí", "þriðji maí"),
        ("15.03.2024", "fimmtándi mars tvö þúsund tuttugu og fjögur"),
        ("1 kr.", "ein króna."),
        ("21 €", "tuttugu og ein evra"),
        ("kl. 10.30", "klukkan tíu þrjátíu"),
    ] {
        let n = norm(t, Lang::Is);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Estonian: CLDR cardinals, ordinals with a full stop in the case of the
/// word after them, the day-month-year date, euro after the amount.
#[test]
fn estonian_forms() {
    for (t, want) in [
        ("Tuli 25 inimest.", "Tuli kakskümmend viis inimest."),
        ("2024. aastal", "kahe tuhande kahekümne neljandal aastal"),
        ("3. mai", "kolmas mai"),
        (
            "15.03.2024",
            "viieteistkümnes märts kaks tuhat kakskümmend neli",
        ),
        ("5 €", "viis eurot"),
        ("1 €", "üks euro"),
        ("kell 10.30", "kell kümme kolmkümmend"),
    ] {
        let n = norm(t, Lang::Et);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Lithuanian: CLDR cardinals with the plural of the scale words, the year
/// and day before m. and d. as ordinals, money in the amount's form.
#[test]
fn lithuanian_forms() {
    for (t, want) in [
        ("Atvyko 25 žmonės.", "Atvyko dvidešimt penki žmonės."),
        (
            "2024 m. kovo 15 d.",
            "du tūkstančiai dvidešimt ketvirtų metų kovo penkioliktą dieną.",
        ),
        ("21000", "dvidešimt vienas tūkstantis"),
        ("15000", "penkiolika tūkstančių"),
        ("3,5", "trys kablelis penki"),
        ("21 €", "dvidešimt vienas euras"),
        ("5 €", "penki eurai"),
        ("10 €", "dešimt eurų"),
        ("3-iasis", "trečias"),
    ] {
        let n = norm(t, Lang::Lt);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Latvian: CLDR cardinals, ordinals in the case of the word after them,
/// the year-first date, euro after the amount, the decimal comma.
#[test]
fn latvian_forms() {
    for (t, want) in [
        ("Ieradās 25 cilvēki.", "Ieradās divdesmit pieci cilvēki."),
        ("1998. gadā", "tūkstoš deviņsimt deviņdesmit astotajā gadā"),
        ("2024. gada", "divtūkstoš divdesmit ceturtā gada"),
        ("3. vietā", "trešajā vietā"),
        (
            "15.03.2024",
            "divtūkstoš divdesmit ceturtā gada piecpadsmitais marts",
        ),
        ("3,5", "trīs komats pieci"),
        ("15%", "piecpadsmit procenti"),
        ("5 €", "pieci eiro"),
        ("10:30", "desmit trīsdesmit"),
        ("u.c.", "un citi."),
    ] {
        let n = norm(t, Lang::Lv);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Swahili: the scale word before its count, na before the units, Swahili
/// time, shillings and per cent before the amount, units before the number.
#[test]
fn swahili_forms() {
    for (t, want) in [
        ("Watu 25 walikuja.", "Watu ishirini na tano walikuja."),
        ("1,000,000", "milioni moja"),
        ("3.5", "tatu nukta tano"),
        ("9:30", "saa tatu na nusu"),
        ("saa 14:00", "saa nane"),
        ("7:15", "saa moja na robo"),
        ("KSh 1,500", "shilingi elfu moja mia tano"),
        ("50%", "asilimia hamsini"),
        (
            "17/08/2024",
            "tarehe kumi na saba Agosti elfu mbili ishirini na nne",
        ),
        ("umbali wa 5 km", "umbali wa kilomita tano"),
    ] {
        let n = norm(t, Lang::Sw);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Tagalog: Tagalog numbers with the linker, Spanish-derived numbers for
/// money and clock times, ordinals with ika-, month/day/year dates.
#[test]
fn tagalog_forms() {
    for (t, want) in [
        ("May 3 aso.", "May tatlong aso."),
        ("6 na tao", "anim na tao"),
        ("1,525", "isang libo limang daan at dalawampu't lima"),
        ("400", "apat na raan"),
        ("₱50", "singkuwenta pesos"),
        ("₱1,250", "isang libo dalawang daan at limampung piso"),
        ("₱12.50", "dose pesos at singkuwenta sentimos"),
        ("PHP 300", "tres siyentos pesos"),
        ("3:30", "alas tres y medya"),
        ("7:45 PM", "alas siyete kuwarenta'y singko ng gabi"),
        ("14:00", "alas dos ng hapon"),
        ("1:00", "ala una"),
        ("ika-3 araw", "ikatlong araw"),
        ("50%", "limampung porsiyento"),
        ("3.5", "tatlo punto lima"),
        (
            "12/25/2024",
            "ikadalawampu't lima ng Disyembre dalawang libo at dalawampu't apat",
        ),
        ("noong 2020 ay", "noong dalawang libo at dalawampu ay"),
        ("Gng. Santos", "Ginang Santos"),
        ("atbp.", "at iba pa."),
    ] {
        let n = norm(t, Lang::Tl);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Georgian: vigesimal numbers, ordinals with მე- and -ე, the decimal comma,
/// lari and tetri, clock times, dates and abbreviations.
#[test]
fn georgian_forms() {
    for (t, want) in [
        ("21", "ოცდაერთი"),
        ("99", "ოთხმოცდაცხრამეტი"),
        ("1999", "ათას ცხრაას ოთხმოცდაცხრამეტი"),
        ("მე-5 კლასი", "მეხუთე კლასი"),
        ("21-ე", "ოცდამეერთე"),
        ("1-ლი", "პირველი"),
        ("50%", "ორმოცდაათი პროცენტი"),
        ("15 ₾", "თხუთმეტი ლარი"),
        ("10:30", "ათი საათი და ოცდაათი წუთი"),
        ("12.05.2024", "ორი ათას ოცდაოთხი წლის თორმეტი მაისი"),
        ("და ა.შ.", "და ასე შემდეგ."),
    ] {
        let n = norm(t, Lang::Ka);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
    let o = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    for (t, want) in [
        ("3,5", "სამი მთელი ხუთი მეათედი"),
        ("5,50 ₾", "ხუთი ლარი და ორმოცდაათი თეთრი"),
        ("1 500 000", "ერთი მილიონ ხუთასი ათასი"),
        ("XXI საუკუნე", "ოცდამეერთე საუკუნე"),
    ] {
        let n = normalize(p(), t, Lang::Ka, &o);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Kazakh: CLDR numbers, ordinals and case endings after digits in their
/// harmonic form, the decimal comma, tenge and tiyn, times, dates.
#[test]
fn kazakh_forms() {
    for (t, want) in [
        ("21", "жиырма бір"),
        ("1999", "бір мың тоғыз жүз тоқсан тоғыз"),
        ("5-ші", "бесінші"),
        ("6-шы", "алтыншы"),
        ("5-ке", "беске"),
        ("10-нан", "оннан"),
        ("2024-тен", "екі мың жиырма төрттен"),
        ("50%", "елу пайыз"),
        ("500 ₸", "бес жүз теңге"),
        ("10:30", "сағат он отыз"),
        ("15.03.2024", "екі мың жиырма төрт жылғы он бес наурыз"),
    ] {
        let n = norm(t, Lang::Kk);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
    let o = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    for (t, want) in [
        ("3,5", "үш бүтін оннан бес"),
        ("5,50 ₸", "бес теңге елу тиын"),
        ("XXI ғасыр", "жиырма бірінші ғасыр"),
    ] {
        let n = normalize(p(), t, Lang::Kk, &o);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Welsh: decimal numbers with the mutations they cause, the traditional
/// ordinals, the pound with punt mutated after un and dwy.
#[test]
fn welsh_forms() {
    for (t, want) in [
        ("20", "dau ddeg"),
        ("300", "tri chant"),
        ("2000", "dwy fil"),
        ("2024", "dwy fil dau ddeg pedwar"),
        ("1af", "cyntaf"),
        ("21ain", "unfed ar hugain"),
        ("10:00", "deg o'r gloch"),
        ("01/03/2024", "un Mawrth dwy fil dau ddeg pedwar"),
    ] {
        let n = norm(t, Lang::Cy);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
    let o = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    for (t, want) in [
        ("£2", "dwy bunt"),
        ("£5", "pum punt"),
        ("£2.50", "dwy bunt pum deg ceiniog"),
        ("50%", "pum deg y cant"),
    ] {
        let n = normalize(p(), t, Lang::Cy, &o);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Luxembourgish: numbers as one word with the n-rule inside them, the
/// decimal comma, ordinals with a full stop, clock times.
#[test]
fn luxembourgish_forms() {
    for (t, want) in [
        ("21", "eenanzwanzeg"),
        ("45", "fënnefavéierzeg"),
        ("52", "zweeafofzeg"),
        ("88", "aachtanachtzeg"),
        ("101", "honnerteent"),
        ("2024", "zweedausendvéieranzwanzeg"),
        ("50%", "fofzeg Prozent"),
        ("10:30", "zéng Auer drësseg"),
    ] {
        let n = norm(t, Lang::Lb);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
    let o = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    for (t, want) in [("3,5", "dräi Komma fënnef"), ("5 €", "fënnef Euro")] {
        let n = normalize(p(), t, Lang::Lb, &o);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// Numbers written in groups of three digits, decimals, percentages and
/// currency signs, as the phonemiser reads them in each mode.
#[test]
fn latin_number_forms() {
    let improved = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    let both = |t: &str, l: Lang| (norm(t, l).text, normalize(p(), t, l, &improved).text);
    // Compatible mode joins groups where the reference voice does (German,
    // French: across a plain space); improved mode also in Spanish.
    assert_eq!(both("1 500", Lang::Es).0, "uno quinientos");
    assert_eq!(both("1 500", Lang::Es).1, "mil quinientos");
    assert_eq!(both("1 500", Lang::De).0, "eintausend fünfhundert");
    assert_eq!(both("1 280", Lang::Fr).1, "mille deux cent quatre-vingts");
    let n = norm("Il y a 12 500 personnes.", Lang::Fr);
    let s = n.spans.iter().find(|s| s.kind == SpanKind::Number).unwrap();
    assert_eq!(s.value.as_deref(), Some("12500"));
    assert_eq!(&"Il y a 12 500 personnes."[s.src.clone()], "12 500");
    // Decimal comma, percent, currency.
    assert_eq!(norm("3,5 %", Lang::De).text, "drei Komma fünf Prozent");
    assert_eq!(norm("12,50 €", Lang::Es).text, "doce euros cincuenta");
    assert_eq!(
        both("€5", Lang::De),
        ("Euro fünf".into(), "fünf Euro".into())
    );
    let kinds = |t: &str, l: Lang| -> Vec<SpanKind> {
        norm(t, l)
            .spans
            .iter()
            .filter(|s| s.kind != SpanKind::Punct)
            .map(|s| s.kind)
            .collect()
    };
    assert_eq!(
        kinds("3,5 50% 1.000 €5", Lang::De),
        [
            SpanKind::Decimal,
            SpanKind::Percent,
            SpanKind::Number,
            SpanKind::Money
        ]
    );
    // Written number words of each language.
    let w = |t: &str, l: Lang| norm(t, l).text;
    assert_eq!(w("2023", Lang::De), "zweitausend dreiundzwanzig");
    assert_eq!(w("345", Lang::De), "dreihundertfünfundvierzig");
    assert_eq!(w("1000000", Lang::De), "eine Million");
    assert_eq!(w("5000000", Lang::Fr), "cinq millions");
    assert_eq!(w("222", Lang::Fr), "deux cent vingt-deux");
    assert_eq!(w("99", Lang::FrCh), "nonante-neuf");
    assert_eq!(w("80", Lang::FrCh), "huitante");
    assert_eq!(w("2003", Lang::It), "duemilatré");
    assert_eq!(
        w("123456", Lang::It),
        "centoventitremilaquattrocentocinquantasei"
    );
    assert_eq!(w("35", Lang::Es), "treinta y cinco");
    assert_eq!(w("2001", Lang::Pt), "dois mil e um");
    assert_eq!(w("1100", Lang::Ro), "o mie o sută");
    assert_eq!(w("66", Lang::Ro), "șaizeci și șase");
    assert_eq!(w("5000000", Lang::Pl), "pięć milionów");
    assert_eq!(w("1000", Lang::Sv), "ett tusen");
    assert_eq!(w("101", Lang::Da), "et hundrede og et");
    assert_eq!(w("123", Lang::Nl), "honderddrieëntwintig");
    assert_eq!(w("3.500", Lang::El), "τρεις χιλιάδες πεντακόσια");
    assert_eq!(w("200.000", Lang::El), "διακόσιες χιλιάδες");
    assert_eq!(
        w("15/08/2025", Lang::El),
        "δεκαπέντε Αυγούστου δύο χιλιάδες είκοσι πέντε"
    );
    assert_eq!(w("12,50 €", Lang::El), "δώδεκα ευρώ και πενήντα λεπτά");
    assert_eq!(w("2η", Lang::El), "δεύτερη");
    assert_eq!(w("κ.λπ. και", Lang::El), "και λοιπά και");
    assert_eq!(w("105", Lang::Vi), "một trăm linh năm");
    assert_eq!(w("1.005", Lang::Vi), "một nghìn không trăm linh năm");
    assert_eq!(w("24", Lang::Vi), "hai mươi tư");
    assert_eq!(w("15", Lang::Vi), "mười lăm");
    assert_eq!(w("105", Lang::ViSouth), "một trăm lẻ năm");
    assert_eq!(
        w("ngày 15/8/2025", Lang::Vi),
        "ngày mười lăm tháng tám năm hai nghìn không trăm hai mươi lăm"
    );
    assert_eq!(w("10:30", Lang::Vi), "mười giờ ba mươi phút");
}

/// Phonemising the normalised text says what phonemising the digits says.
/// The voices read some number words differently from the same word
/// written in letters (Danish "6" sεɡs, "seks" sʔeks; Turkish "12" onici,
/// "on iki" ɔn ikɪ; German "14" fɪɾtseːn, "vierzehn" fiːɾtseːn; Greek "45"
/// sarˌandapˈente, "σαράντα πέντε" sarˈada pˈede; Vietnamese, where the
/// written words are the language's and the voice says "1000" một ngàn
/// không trăm), so the
/// readings are compared with stress, length and the glottal stop left out,
/// and each language has its own bound on the share of phonemes that
/// differ (measured, with a margin).
#[test]
fn latin_numbers_round_trip() {
    fn strip(s: &str) -> Vec<char> {
        s.chars()
            .filter(|c| !matches!(c, 'ˈ' | 'ˌ' | 'ː' | 'ʔ' | ' ' | '-' | '.' | ','))
            .collect()
    }
    fn dist(a: &[char], b: &[char]) -> usize {
        let mut prev: Vec<usize> = (0..=b.len()).collect();
        for i in 1..=a.len() {
            let mut cur = vec![i; b.len() + 1];
            for j in 1..=b.len() {
                cur[j] = (prev[j] + 1)
                    .min(cur[j - 1] + 1)
                    .min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
            }
            prev = cur;
        }
        prev[b.len()]
    }
    let mut nums: Vec<String> = (0..=130).map(|n| n.to_string()).collect();
    for n in [
        150, 200, 222, 345, 999, 1000, 1001, 1100, 1234, 1999, 2001, 2023, 12345, 99999, 123456,
        1000000, 2500000, 7654321,
    ] {
        nums.push(n.to_string());
    }
    for s in ["3,5", "0,25", "50%", "1 500", "12 500"] {
        nums.push(s.to_string());
    }
    // Largest share of differing phonemes allowed, in per cent.
    let bounds: &[(Lang, f64)] = &[
        (Lang::Es, 1.5),
        (Lang::De, 6.5),
        (Lang::Nl, 7.0),
        (Lang::Fr, 3.5),
        (Lang::FrBe, 2.5),
        (Lang::FrCh, 1.5),
        (Lang::It, 8.0),
        (Lang::PtBr, 4.5),
        (Lang::Pt, 11.5),
        (Lang::Pl, 3.5),
        (Lang::Tr, 28.0),
        (Lang::Cs, 4.0),
        (Lang::Sv, 21.0),
        (Lang::Ca, 4.0),
        (Lang::Ro, 7.0),
        (Lang::Hu, 2.0),
        (Lang::Fi, 5.5),
        (Lang::Nb, 12.0),
        (Lang::Da, 32.0),
        (Lang::El, 14.0),
        (Lang::Id, 3.5),
        (Lang::Ms, 1.0),
        (Lang::Ru, 0.5),
        (Lang::Sw, 1.0),
        (Lang::Lv, 5.0),
        (Lang::Lt, 17.5),
        (Lang::Et, 6.0),
        (Lang::Is, 18.0),
        (Lang::Vi, 18.0),
        (Lang::Uk, 0.5),
        (Lang::Tl, 0.5),
        (Lang::Sr, 7.0),
        (Lang::Hr, 10.0),
        (Lang::Bs, 12.0),
        (Lang::Sk, 12.0),
        (Lang::Sl, 14.0),
        (Lang::Ka, 5.0),
        (Lang::Kk, 10.0),
        (Lang::Cy, 14.0),
        (Lang::Lb, 13.0),
    ];
    for &(l, bound) in bounds {
        for mode in [Mode::Compatible, Mode::Improved] {
            let mut o = Options::new(l);
            o.mode = mode;
            let no = NormOptions {
                mode,
                ..NormOptions::default()
            };
            let (mut wrong, mut total) = (0usize, 0usize);
            for t in &nums {
                let spoken = normalize(p(), t, l, &no).text;
                assert!(
                    !spoken.chars().any(|c| c.is_ascii_digit()),
                    "{l:?} {t}: {spoken}"
                );
                let a = strip(&p().phonemize(t, &o));
                let b = strip(&p().phonemize(&spoken, &o));
                wrong += dist(&a, &b);
                total += a.len();
            }
            let per = 100.0 * wrong as f64 / total as f64;
            assert!(per <= bound, "{l:?} {mode:?}: {per:.1} % > {bound} %");
        }
    }
}

/// Every non-Latin language writes its numbers in its own script: no
/// digits, no letters of another block, and words that read back to
/// (nearly) the phonemes of the digits. Sinhala and Sindhi number tables
/// hold keys of the word table, not words: these must not leak out.
#[test]
fn indic_numbers_in_their_own_script() {
    use uccharan::text::script_of;
    fn strip(s: &str) -> Vec<char> {
        s.chars()
            .filter(|c| !matches!(c, 'ˈ' | 'ˌ' | 'ː' | 'ʔ' | ' ' | '-' | '.' | ','))
            .collect()
    }
    fn dist(a: &[char], b: &[char]) -> usize {
        let mut prev: Vec<usize> = (0..=b.len()).collect();
        for i in 1..=a.len() {
            let mut cur = vec![i; b.len() + 1];
            for j in 1..=b.len() {
                cur[j] = (prev[j] + 1)
                    .min(cur[j - 1] + 1)
                    .min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
            }
            prev = cur;
        }
        prev[b.len()]
    }
    let twenty_five: &[(Lang, &str)] = &[
        (Lang::Hi, "पच्चीस"),
        (Lang::Bn, "পঁচিশ"),
        (Lang::Mr, "पंचवीस"),
        (Lang::Te, "ఇరవై ఐదు"),
        (Lang::Ne, "पच्चीस"),
        (Lang::Kn, "ಇಪ್ಪತ್ತೈದು"),
        (Lang::Ta, "இருபத்து ஐந்து"),
        (Lang::Ml, "ഇരുപത്തിയഞ്ച്"),
        (Lang::As, "পঁচিশ"),
        (Lang::Gu, "પચ્ચીસ"),
        (Lang::Pa, "ਪੱਚੀ"),
        (Lang::Or, "ପଚିଶ"),
        (Lang::Kok, "पंचवीस"),
        (Lang::Si, "විසිපහ"),
        (Lang::Sa, "पच्चीस"),
        (Lang::Ur, "پچیس"),
        (Lang::Sd, "پنجويهه"),
        (Lang::Bho, "पच्चीस"),
        (Lang::Mai, "पच्चीस"),
        (Lang::Mag, "पच्चीस"),
        (Lang::Doi, "पच्चीस"),
        (Lang::Brx, "पच्चीस"),
        (Lang::Sat, "ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ"),
        (Lang::Mni, "ꯀꯨꯟꯃꯉꯥ"),
        (Lang::Ks, "پٕنٛژٕہ"),
        (Lang::Fa, "بیست و پنج"),
    ];
    for (l, want) in twenty_five {
        assert_eq!(norm("25", *l).text, *want, "{l:?}");
    }
    let cases: &[(Lang, &str, &str)] = &[
        (Lang::Si, "1,234", "එක්දහස් දෙසිය තිස්හතර"),
        (
            Lang::Si,
            "100 1000 200 2000 300",
            "සියය දහස දෙසියය දෙදහස තුන්සියය",
        ),
        (
            Lang::Si,
            "120 1100 2500",
            "එකසිය විස්ස එක්දහස් එකසියය දෙදහස් පන්සියය",
        ),
        (Lang::Si, "50%", "පනහ ප්\u{200d}රතිශතය"),
        (Lang::Si, "3.5", "තුන දශම පහ"),
        (Lang::Si, "₹500", "පන්සියය රුපියල්"),
        (Lang::Si, "6 7 16 70 99", "හය හත දහසය හැත්තෑව අනූනවය"),
        (Lang::Sd, "1,234", "هڪ هزار ٻه سؤ چوٽيهه"),
        (Lang::Sd, "3.5", "ٽي ڏهائي پنج"),
        (Lang::Sd, "₹500", "پنج سؤ رپيا"),
        (Lang::Sd, "50%", "پنجاهه فيصد"),
        (Lang::Sd, "0 9 20 60 99", "ٻڙي نو ويهه سٺ نوانوي"),
        (Lang::Ur, "₹500", "پانچ سو روپے"),
        (Lang::Kok, "3.5", "तीन दशमलव पांच"),
        (
            Lang::Kok,
            "6 9 10 11 19 90 99",
            "स णव धा इकरा एकुणीस णव्वद णव्याण्णव",
        ),
        (
            Lang::Kok,
            "100 101 300 1000 125000",
            "शंबर एकशे एक तिनशे एक हजार एक लाख पंचवीस हजार",
        ),
    ];
    for (l, t, want) in cases {
        let n = norm(t, *l);
        check(t, &n);
        assert_eq!(n.text, *want, "{l:?} {t}");
    }
    // Sanskrit: Hindi number words in compatible mode (as the reference
    // reads digits), Sanskrit ones in improved mode.
    let improved = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    assert_eq!(
        normalize(p(), "25 3.5", Lang::Sa, &improved).text,
        "पञ्चविंशतिः त्रीणि दशमलव पञ्च"
    );
    // Dogri likewise: Hindi words in compatible mode, Dogri ones in
    // improved mode, with ordinals, clock times and the rupee.
    for (t, want) in [
        ("25 3.5", "पंजी त्रै दशमलव पंज"),
        ("1,23,456", "इक लक्ख त्रेई ज्हार चार सौ छपंजा"),
        ("₹25 ₹5.50", "पंजी रपेऽ पंज रपेऽ पंजाह्"),
        ("12मीं 1ला 5मां", "बारांमीं पैह्ला पंजमां"),
        ("10:30 10:00", "दस बजियै त्रीह् मिंट दस बजे"),
        ("15/08/2024", "पंदरां अगस्त दो ज्हार चौबी"),
        ("50%", "पंजाह् प्रतिशत"),
        ("कि’यां", "कि’यां"),
    ] {
        let n = normalize(p(), t, Lang::Doi, &improved);
        check(t, &n);
        assert_eq!(n.text, want, "doi {t}");
    }
    // Bodo: native number words up to the thousands, लाख and कौटि above,
    // the ordinal ending -थि, clock times, the rupee and dates.
    for (t, want) in [
        ("25 3.5", "नैजिबा थाम पइन्ट बा"),
        ("2021 1500", "नै रोजा नैजिसे रोजासे बा जौ"),
        ("1,50,000 100", "से लाख बाजि रोजा जौसे"),
        ("₹25 6", "नैजिबा रां द’"),
        ("1थि 21थि", "सेथि नैजिसेथि"),
        ("10:30", "जि रिंगा थामजि मिनिट"),
        ("15/08/2024", "जिबा आगष्ट नै रोजा नैजिब्रै"),
        ("50%", "बाजि प्रतिशत"),
        ("कर’ना", "कर’ना"),
    ] {
        let n = normalize(p(), t, Lang::Brx, &improved);
        check(t, &n);
        assert_eq!(n.text, want, "brx {t}");
    }
    // Santali: native number words with ᱥᱟᱭ for 100, ᱦᱟᱡᱟᱨ ᱞᱟᱠᱷ ᱠᱳᱴᱤ above,
    // Ol Chiki or ASCII digits, the rupee and dates (CLDR month names).
    for (t, want) in [
        ("25 ᱓.᱕", "ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ ᱯᱮ ᱯᱚᱭᱮᱱᱴ ᱢᱚᱬᱮ"),
        ("2021 ᱑᱕᱐᱐", "ᱵᱟᱨ ᱦᱟᱡᱟᱨ ᱵᱟᱨ ᱜᱮᱞ ᱢᱤᱫ ᱢᱤᱫ ᱦᱟᱡᱟᱨ ᱢᱚᱬᱮ ᱥᱟᱭ"),
        ("1,50,000 100", "ᱢᱤᱫ ᱞᱟᱠᱷ ᱢᱚᱬᱮ ᱜᱮᱞ ᱦᱟᱡᱟᱨ ᱢᱤᱫ ᱥᱟᱭ"),
        ("₹25 6", "ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ ᱴᱟᱠᱟ ᱛᱩᱨᱩᱭ"),
        ("15/08/2024", "ᱜᱮᱞ ᱢᱚᱬᱮ ᱟᱜᱟᱥᱛ ᱵᱟᱨ ᱦᱟᱡᱟᱨ ᱵᱟᱨ ᱜᱮᱞ ᱯᱩᱱ"),
        ("50%", "ᱢᱚᱬᱮ ᱜᱮᱞ ᱥᱟᱭ ᱠᱟᱲᱟ"),
    ] {
        let n = normalize(p(), t, Lang::Sat, &improved);
        check(t, &n);
        assert_eq!(n.text, want, "sat {t}");
    }
    // Manipuri: Meitei number words as Meetei Mayek text spells them (ꯀꯨꯟꯃꯉꯥ
    // 25, ꯆꯥꯅꯤꯒ ꯁꯨꯞꯅ 200 and..., the scale word before its count: ꯂꯤꯁꯤꯡ ꯑꯅꯤ
    // 2000), the rupee and dates; in Bengali script for Bengali-script text.
    for (t, want) in [
        ("25 ꯳.꯵", "ꯀꯨꯟꯃꯉꯥ ꯑꯍꯨꯝ ꯄꯣꯏꯟꯇ ꯃꯉꯥ"),
        ("2021 ꯱꯵꯰꯰", "ꯂꯤꯁꯤꯡ ꯑꯅꯤ ꯀꯨꯟꯃꯊꯣꯏ ꯂꯤꯁꯤꯡ ꯑꯃꯥ ꯆꯥꯝꯉꯥ"),
        ("1,50,000 201", "ꯂꯥꯈ ꯑꯃꯥ ꯂꯤꯁꯤꯡ ꯌꯥꯡꯈꯩ ꯆꯥꯅꯤꯒ ꯁꯨꯞꯅ ꯑꯃꯥ"),
        ("₹25 6", "ꯀꯨꯟꯃꯉꯥ ꯂꯨꯄꯥ ꯇꯔꯨꯛ"),
        ("15/08/2024", "ꯇꯔꯥꯃꯉꯥ ꯑꯣꯒꯁ꯭ꯠ ꯂꯤꯁꯤꯡ ꯑꯅꯤ ꯀꯨꯟꯃꯔꯤ"),
        ("অমা 25 লৈবা", "অমা কুন্মঙা লৈবা"),
        ("১৫ ২০", "তরামঙা কুন"),
    ] {
        let n = normalize(p(), t, Lang::Mni, &improved);
        check(t, &n);
        assert_eq!(n.text, want, "mni {t}");
    }
    // Kashmiri: number words as Wiktionary spells them (پٕنٛژٕہ 25, ٲٹھ شَتھ
    // 800, اَکھ ساس 1000), the rupee and dates (CLDR month names); in
    // Devanagari for Devanagari-script text.
    for (t, want) in [
        ("25 ۳.۵", "پٕنٛژٕہ ترٛےٚ پۄیِنٹ پانٛژھ"),
        ("2021 ۱۵۰۰", "زٕ ساس اَکہٕ وُہ اَکھ ساس پانٛژھ ہَتھ"),
        ("1,50,000 201", "اَکھ لَچھ پَنٛژاہ ساس زٕ ہَتھ اَکھ"),
        ("₹25 6", "پٕنٛژٕہ رۄپَے شےٚ"),
        ("15/08/2024", "پَنٛداہ اَگَست زٕ ساس ژۆوُہ"),
        ("25%", "پٕنٛژٕہ فیصَد"),
        ("کٲشُر 25 زَبان", "کٲشُر پٕنٛژٕہ زَبان"),
        ("कॉशुर 25", "कॉशुर पॖंच़ॖह"),
        ("२५ ३०", "पॖंच़ॖह त्रॖह"),
    ] {
        let n = normalize(p(), t, Lang::Ks, &improved);
        check(t, &n);
        assert_eq!(n.text, want, "ks {t}");
    }
    // Persian: CLDR number words with و, ordinals with -م, -ام and -مین,
    // decimals with ٫ or the slash, clock times, rial and dollar amounts,
    // and dates with Solar Hijri or Gregorian month names, in both modes.
    for mode in [Mode::Compatible, Mode::Improved] {
        let no = NormOptions {
            mode,
            ..NormOptions::default()
        };
        for (t, want) in [
            ("25 ۱۲۳۴", "بیست و پنج هزار و دویست و سی و چهار"),
            ("۱۰۰۰ ۲۰۰۰", "هزار دو هزار"),
            ("۳م ۵ام ۳۰ام ۲۱مین", "سوم پنجم سی\u{200c}ام بیست و یکمین"),
            ("۳٫۵ ۲/۵", "سه ممیز پنج دو ممیز پنج"),
            ("۱۰:۳۰ ۶:۰۰", "ده و سی دقیقه شش"),
            ("۵۰۰﷼ $20", "پانصد ریال بیست دلار"),
            ("۱۴۰۲/۰۵/۱۲", "دوازدهم مرداد هزار و چهارصد و دو"),
            ("12/05/2024", "دوازدهم مه دو هزار و بیست و چهار"),
            ("50%", "پنجاه درصد"),
        ] {
            let n = normalize(p(), t, Lang::Fa, &no);
            check(t, &n);
            assert_eq!(n.text, want, "fa {mode:?} {t}");
        }
    }
    let mut nums: Vec<String> = (0..=110).map(|n| n.to_string()).collect();
    for n in [
        150, 200, 222, 345, 999, 1000, 1234, 2024, 12345, 99999, 123456,
    ] {
        nums.push(n.to_string());
    }
    for s in ["1,234", "3.5", "₹500", "15/08/2024", "50%"] {
        nums.push(s.to_string());
    }
    // Largest share of differing phonemes allowed, in per cent, in
    // compatible and improved mode. The words are read by the letter
    // rules, the digits by the reference's number words: Perso-Arabic
    // script without vowel marks (ur, sd, fa) and the Odia reference differ
    // most. Compatible Nepali reads digits in English and compatible
    // Konkani names its vowel signs, as the reference does: not checked.
    let bounds: &[(Lang, Option<f64>, f64)] = &[
        (Lang::Hi, Some(11.5), 1.0),
        (Lang::Bn, Some(8.5), 8.5),
        (Lang::Mr, Some(9.5), 9.5),
        (Lang::Te, Some(12.0), 11.0),
        (Lang::Ne, None, 6.0),
        (Lang::Kn, Some(11.5), 11.5),
        (Lang::Ta, Some(12.5), 12.5),
        (Lang::Ml, Some(10.0), 10.0),
        (Lang::As, Some(1.5), 1.5),
        (Lang::Gu, Some(3.0), 3.0),
        (Lang::Pa, Some(18.5), 18.5),
        (Lang::Or, Some(43.0), 43.0),
        (Lang::Kok, None, 1.0),
        (Lang::Si, Some(18.0), 1.0),
        (Lang::Sa, Some(11.5), 1.0),
        (Lang::Ur, Some(33.0), 33.0),
        (Lang::Sd, Some(45.5), 45.5),
        (Lang::Bho, Some(13.0), 1.0),
        (Lang::Mai, Some(12.5), 1.0),
        (Lang::Mag, Some(13.0), 1.0),
        (Lang::Doi, Some(11.5), 1.0),
        (Lang::Brx, Some(11.5), 1.0),
        (Lang::Sat, Some(1.0), 1.0),
        (Lang::Mni, Some(1.0), 1.0),
        (Lang::Ks, Some(1.0), 1.0),
        (Lang::Fa, Some(23.0), 4.0),
    ];
    for &(l, compat_bound, improved_bound) in bounds {
        for (mode, bound) in [
            (Mode::Compatible, compat_bound),
            (Mode::Improved, Some(improved_bound)),
        ] {
            let mut o = Options::new(l);
            o.mode = mode;
            let no = NormOptions {
                mode,
                ..NormOptions::default()
            };
            let (mut wrong, mut total) = (0usize, 0usize);
            for t in &nums {
                let n = normalize(p(), t, l, &no);
                check(t, &n);
                let spoken = n.text;
                for c in spoken.chars() {
                    let s = script_of(c);
                    // Bodo writes 6 and 0 with the apostrophe (द’, लाथिख’).
                    assert!(
                        s == l.script()
                            || matches!(c, ' ' | '\u{200c}' | '\u{200d}')
                            || (l == Lang::Brx && c == '’'),
                        "{l:?} {mode:?} {t}: {spoken:?} has {c:?} ({s:?})"
                    );
                }
                let a = strip(&p().phonemize(t, &o));
                let b = strip(&p().phonemize(&spoken, &o));
                wrong += dist(&a, &b);
                total += a.len();
            }
            let per = 100.0 * wrong as f64 / total as f64;
            if let Some(bound) = bound {
                assert!(per <= bound, "{l:?} {mode:?}: {per:.1} % > {bound} %");
            }
        }
    }
}

/// Korean: Sino-Korean numbers by default, native ones before the counters
/// that take them (한 두 세 네 스무), 유월 and 시월, dates, clock times with
/// native hours, money, decimals and ordinals.
#[test]
fn korean_forms() {
    for (t, want) in [
        ("사과 3개", "사과 세개"),
        ("3 개", "세 개"),
        ("학생 20명", "학생 스무명"),
        ("21살", "스물한살"),
        ("1000원", "천원"),
        ("₩25,000", "이만 오천원"),
        ("2024년 6월 10일", "이천이십사년 유월 십일"),
        ("2024.3.1", "이천이십사년 삼월 일일"),
        ("10:30", "열시 삼십분"),
        ("3.14", "삼 점 일사"),
        ("50%", "오십 퍼센트"),
        ("1번째", "첫번째"),
        ("3번", "삼번"),
        ("12,345", "만 이천삼백사십오"),
        ("010-1234-5678", "공일공 일이삼사 오육칠팔"),
    ] {
        let n = norm(t, Lang::Ko);
        check(t, &n);
        assert_eq!(n.text, want, "{t}");
    }
}

/// A currency sign written apart after the amount ("25 €") is read as when
/// it is written on it ("25€"), in both modes of the phonemiser and in
/// normalise-only mode: Persian, Korean, the languages read with Hindi
/// numbers, and the rupee sign of the other Indian languages.
#[test]
fn currency_sign_written_apart_after_the_amount() {
    let improved = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    for (t, l, want) in [
        ("25 €", Lang::Fa, "بیست و پنج یورو"),
        ("۲۵ €", Lang::Fa, "بیست و پنج یورو"),
        ("3 $", Lang::Fa, "سه دلار"),
        ("25 €", Lang::Ko, "이십오 유로"),
        ("3 $", Lang::Ko, "삼 달러"),
        ("500 ¥", Lang::Ko, "오백엔"),
        ("25 €", Lang::Hi, "पच्चीस यूरो"),
        ("2 £", Lang::Hi, "दो पाउंड"),
        ("25 €", Lang::Bho, "पच्चीस यूरो"),
        ("10 %", Lang::Tl, "sampung porsiyento"),
    ] {
        for o in [NormOptions::default(), improved.clone()] {
            let n = normalize(p(), t, l, &o);
            check(t, &n);
            assert_eq!(n.text, want, "{t} ({l:?}, {:?})", o.mode);
            assert!(n
                .spans
                .iter()
                .any(|s| matches!(s.kind, SpanKind::Money | SpanKind::Percent)));
        }
    }
    // Sanskrit reads Hindi numbers (and their currency words) in compatible
    // mode only.
    assert_eq!(norm("25 €", Lang::Sa).text, "पच्चीस यूरो");
    for (spaced, glued, l, modes) in [
        ("25 €", "25€", Lang::Fa, &[Mode::Improved][..]),
        ("3 $", "3$", Lang::Fa, &[Mode::Improved]),
        ("25 €", "25€", Lang::Ko, &[Mode::Improved]),
        ("3 $", "3$", Lang::Ko, &[Mode::Improved]),
        ("25 €", "25€", Lang::Hi, &[Mode::Compatible, Mode::Improved]),
        (
            "25 €",
            "25€",
            Lang::Mai,
            &[Mode::Compatible, Mode::Improved],
        ),
        ("25 €", "25€", Lang::Doi, &[Mode::Compatible]),
        ("100 ₹", "₹100", Lang::Gu, &[Mode::Improved]),
        ("100 ₹", "₹100", Lang::Ta, &[Mode::Improved]),
        ("10 %", "10%", Lang::Tl, &[Mode::Compatible, Mode::Improved]),
    ] {
        for &mode in modes {
            let mut o = Options::new(l);
            o.mode = mode;
            let a = p().phonemize(spaced, &o);
            let b = p().phonemize(glued, &o);
            let bare = p().phonemize(spaced.trim_matches(|c: char| !c.is_ascii_digit()), &o);
            assert_eq!(a, b, "{spaced} ({l:?}, {mode:?})");
            assert_ne!(a, bare, "{spaced} ({l:?}, {mode:?}): the sign is read");
        }
    }
}

/// A number next to a Latin-script word is read in the request language
/// (Russian, Greek, Arabic, Korean, ...), digits written on a Latin word
/// too ("iPhone15", "COVID-19"); only the Indian languages read it in English
/// by default (`digits: context`).
#[test]
fn latin_words_keep_the_numbers_of_the_request_language() {
    for (t, l, want) in [
        (
            "Я купил 25 apples",
            Lang::Ru,
            "Я купил двадцать пять apples",
        ),
        ("Купив 25 apples", Lang::Uk, "Купив двадцять пʼять apples"),
        ("Αγόρασα 25 apples", Lang::El, "Αγόρασα είκοσι πέντε apples"),
        ("나는 25 apples", Lang::Ko, "나는 이십오 apples"),
        ("من 25 apples", Lang::Fa, "من بیست و پنج apples"),
        ("لدي 25 apples", Lang::Ar, "لدي خمسة وعشرون apples"),
        ("לי 25 apples", Lang::He, "לי עשרים וחמש apples"),
        ("Мен 25 apples", Lang::Kk, "Мен жиырма бес apples"),
        ("მე 25 apples", Lang::Ka, "მე ოცდახუთი apples"),
        ("لدي iPhone15", Lang::Ar, "لدي iPhone خمسة عشر"),
        ("לי iPhone15", Lang::He, "לי iPhone חמש עשרה"),
        ("कुल 12 students", Lang::Hi, "कुल twelve students"),
        ("நான் 25 apples", Lang::Ta, "நான் twenty five apples"),
    ] {
        let n = norm(t, l);
        check(t, &n);
        assert_eq!(n.text, want, "{t} ({l:?})");
    }
    // The phonemiser reads them in the request language in both modes.
    for (t, l) in [
        ("لدي iPhone15 و COVID-19", Lang::Ar),
        ("יש לי iPhone15 ו COVID-19", Lang::He),
        ("Я купил 25 apples", Lang::Ru),
        ("나는 25 apples", Lang::Ko),
    ] {
        for mode in [Mode::Compatible, Mode::Improved] {
            let mut o = Options::new(l);
            o.mode = mode;
            let ipa = p().phonemize(t, &o);
            for en in ["fɪft", "nˈaɪnt", "twˈɛnt", "fˈaɪv"] {
                assert!(!ipa.contains(en), "{t} ({l:?}, {mode:?}): {ipa}");
            }
        }
    }
}
