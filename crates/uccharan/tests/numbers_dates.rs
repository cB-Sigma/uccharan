//! Number formats, ordinals and dates: compatible mode as the reference
//! voices read them (checked against espeak-ng 1.52.0), improved mode and
//! normalise-only mode in full words.

use uccharan::normalize_api::{normalize, NormOptions, SpanKind};
use uccharan::{Lang, Mode, Options, Phonemizer};

fn p() -> &'static Phonemizer {
    static P: std::sync::OnceLock<Phonemizer> = std::sync::OnceLock::new();
    P.get_or_init(Phonemizer::new)
}

fn ipa(lang: Lang, mode: Mode, text: &str) -> String {
    let mut o = Options::new(lang);
    o.mode = mode;
    uccharan::profile::nfd(&p().phonemize(text, &o))
}

fn norm(lang: Lang, text: &str) -> String {
    normalize(p(), text, lang, &NormOptions::default()).text
}

#[test]
fn compatible_mode_reads_number_formats_as_the_reference() {
    let cases: &[(Lang, &str, &str)] = &[
        (Lang::De, "Haus -5 Haus", "hˈaʊs mˈiːnʊs fˈʏnf hˈaʊs"),
        (Lang::De, "Haus 2.5 Haus", "hˈaʊs tsvˈaɪ pʊŋkt fˈʏnf hˈaʊs"),
        (Lang::Hu, "ház 2,5 ház", "hˈaːz kˈɛtːøː ɛɡeːs øttizɛd hˌaːz"),
        (
            Lang::Hu,
            "ház 1.000 ház",
            "hˈaːz ˈɛɟ pont nˈullɑnullɑ nullɑ hˌaːz",
        ),
        (
            Lang::It,
            "casa 3,25 casa",
            "kˈaza trˈe vˈirɡola ventitʃˈinkwe kˈaza",
        ),
        (Lang::Si, "පොත 100 පොත", "pˈotə sˈijəjə pˈotə"),
        (Lang::Si, "පොත 1000 පොත", "pˈotə ˈɐhəs pˈotə"),
        (Lang::Si, "පොත 200 පොත", "pˈotə dˈekəsˈijə pˈotə"),
        (Lang::Si, "පොත 1500 පොත", "pˈotə dˈɐhəs pˈɐhəsˈijə pˈotə"),
        (Lang::Si, "පොත 50% පොත", "pˈotə sˌijəjˌəʈə pˈɐnəhə pˈotə"),
        (
            Lang::Da,
            "Han blev nummer 3. i løbet",
            "han blˈʔe nˈɒmʔʌ tʁˈɛdjə i lˈœbəð",
        ),
        (Lang::Fr, "Le 1er mai", "lə- pʁəmjˈe mˈɛ"),
        (Lang::Sv, "Han kom 1:a och 2:a", "han kˈɔm fˈœʂta ɔk ˈandra"),
        (Lang::Nl, "de 1e keer", "də ˈɪːrstə ˈeː kˈɪːr"),
    ];
    for (l, t, want) in cases {
        assert_eq!(
            ipa(*l, Mode::Compatible, t),
            uccharan::profile::nfd(want),
            "{l:?} {t}"
        );
    }
    // Compatible mode keeps the reference's piece-by-piece date.
    assert!(ipa(Lang::De, Mode::Compatible, "15.08.2024").contains("nˈʊl"));
    assert!(ipa(Lang::De, Mode::Compatible, "am 3. Mai").contains("dɾˈaɪ"));
}

#[test]
fn improved_mode_reads_ordinals_and_dates() {
    assert!(ipa(Lang::De, Mode::Improved, "am 3. Mai").contains("dʁˈɪtən"));
    assert!(ipa(Lang::De, Mode::Improved, "2.5").contains("kɔmaː"));
    let fr = ipa(Lang::Fr, Mode::Improved, "15/08/2024");
    assert!(!fr.contains("zeʁo") && fr.contains("ut"), "{fr}");
    // Konkani and Sinhala numbers as their written words.
    assert!(ipa(Lang::Kok, Mode::Improved, "100").contains("ʃəmb"));
    assert_eq!(ipa(Lang::Si, Mode::Improved, "100"), "sˈijəjə");
}

#[test]
fn normalise_only_mode_writes_dates() {
    let cases: &[(Lang, &str, &str)] = &[
        (
            Lang::De,
            "15.08.2024",
            "fünfzehnter August zweitausend vierundzwanzig",
        ),
        (
            Lang::De,
            "am 15.08.2024",
            "am fünfzehnten August zweitausend vierundzwanzig",
        ),
        (
            Lang::De,
            "01.05.1984",
            "erster Mai neunzehnhundertvierundachtzig",
        ),
        (
            Lang::Fr,
            "15/08/2024",
            "quinze août deux mille vingt-quatre",
        ),
        (
            Lang::Fr,
            "01/05/2024",
            "premier mai deux mille vingt-quatre",
        ),
        (
            Lang::Es,
            "15/08/2024",
            "quince de agosto de dos mil veinticuatro",
        ),
        (
            Lang::Pt,
            "2024-08-15",
            "quinze de agosto de dois mil e vinte e quatro",
        ),
        (Lang::It, "1-5-2024", "primo maggio duemilaventiquattro"),
        (
            Lang::Ca,
            "15/04/2024",
            "quinze d'abril de dos mil vint-i-quatre",
        ),
        (
            Lang::Nl,
            "15-08-1984",
            "vijftien augustus negentienhonderdvierentachtig",
        ),
        (
            Lang::Pl,
            "15.08.2024",
            "piętnastego sierpnia dwa tysiące dwudziestego czwartego roku",
        ),
        (
            Lang::Cs,
            "15.08.2024",
            "patnáctého srpna dva tisíce dvacet čtyři",
        ),
        (
            Lang::Hu,
            "2024.08.15",
            "kétezer huszonnégy augusztus tizenötödike",
        ),
        (Lang::Hu, "2024.03.01", "kétezer huszonnégy március elseje"),
        (
            Lang::Fi,
            "15.08.2024",
            "viidestoista elokuuta kaksi tuhatta kaksikymmentäneljä",
        ),
        (
            Lang::Sv,
            "15/08/2024",
            "femtonde augusti två tusen tjugofyra",
        ),
        (Lang::Tr, "15.08.2024", "on beş Ağustos iki bin yirmi dört"),
        (
            Lang::EnGb,
            "15.08.2024",
            "the fifteenth of August twenty twenty four",
        ),
        (
            Lang::EnUs,
            "08/15/2024",
            "August fifteenth twenty twenty four",
        ),
        (Lang::Bn, "15/08/2024", "পনেরো আগস্ট দুই হাজার চব্বিশ"),
        (
            Lang::Ta,
            "15/08/2024",
            "பதினைந்து ஆகஸ்ட் இரண்டாயிரத்து இருபத்து நான்கு",
        ),
        (Lang::Kok, "15/08/2024", "पंदरा ऑगस्ट दोन हजार चोवीस"),
        (Lang::Si, "15/08/2024", "පහළොව අගෝස්තු දෙදහස් විසිහතර"),
    ];
    for (l, t, want) in cases {
        let n = normalize(p(), t, *l, &NormOptions::default());
        assert_eq!(n.text, *want, "{l:?} {t}");
        let date = n.spans.iter().any(|s| s.kind == SpanKind::Date);
        assert!(date, "{l:?} {t}: {:?}", n.spans);
    }
}

#[test]
fn normalise_only_mode_writes_ordinals() {
    let cases: &[(Lang, &str, &str)] = &[
        (Lang::De, "am 3. Mai", "am dritten Mai"),
        (Lang::De, "der 21. Sieger", "der einundzwanzigste Sieger"),
        (Lang::Da, "den 21. maj", "den etogtyvende maj"),
        (Lang::Nb, "på 3. plass", "på tredje plass"),
        (Lang::Fi, "3. kerran", "kolmas kerran"),
        (Lang::Hu, "a 21. század", "a huszonegyedik század"),
        (Lang::Cs, "3. místo", "třetí místo"),
        (Lang::Tr, "21. yüzyıl", "yirmi birinci yüzyıl"),
        (
            Lang::Fr,
            "le 1er mai, la 1re fois, le 2e jour",
            "le premier mai, la première fois, le deuxième jour",
        ),
        (Lang::Es, "el 1º y la 2ª", "el primero y la segunda"),
        (Lang::It, "il 2º", "il secondo"),
        (Lang::Pt, "a 2ª vez", "a segunda vez"),
        (Lang::Ca, "el 1r i el 2n", "el primer i el segon"),
        (Lang::Nl, "de 1e en de 2de", "de eerste en de tweede"),
        (Lang::Sv, "1:a och 3:e", "första och tredje"),
        (Lang::EnUs, "3rd and 21st", "third and twenty first"),
    ];
    for (l, t, want) in cases {
        let n = normalize(p(), t, *l, &NormOptions::default());
        assert_eq!(n.text, *want, "{l:?} {t}");
    }
    let n = normalize(p(), "le 1er", Lang::Fr, &NormOptions::default());
    assert!(
        n.spans.iter().any(|s| s.kind == SpanKind::Ordinal),
        "{:?}",
        n.spans
    );
}

#[test]
fn written_number_fixes() {
    assert_eq!(norm(Lang::Fr, "200 000"), "deux cent mille");
    assert_eq!(norm(Lang::Fr, "80 000"), "quatre-vingt mille");
    assert_eq!(norm(Lang::Fr, "200 et 80"), "deux cents et quatre-vingts");
    assert_eq!(norm(Lang::Fr, "200 000 000"), "deux cents millions");
    assert_eq!(norm(Lang::De, "2.5"), "zwei Komma fünf");
    assert_eq!(norm(Lang::Hu, "2,5"), "kettő egész öt tized");
    assert_eq!(norm(Lang::It, "3,25"), "tre virgola venticinque");
    assert_eq!(norm(Lang::Pt, "3,25"), "três vírgula vinte e cinco");
    assert_eq!(norm(Lang::Cs, "3,25"), "tři celá dvacet pět");
}

#[test]
fn money_with_cents() {
    let cases: &[(Lang, &str, &str)] = &[
        (
            Lang::De,
            "Es kostet 25,50 €.",
            "Es kostet fünfundzwanzig Euro fünfzig.",
        ),
        (Lang::De, "€25,50", "fünfundzwanzig Euro fünfzig"),
        (
            Lang::De,
            "1.250,05 €",
            "eintausend zweihundertfünfzig Euro fünf",
        ),
        (Lang::De, "3,00 €", "drei Euro"),
        (Lang::Es, "25,50 €", "veinticinco euros cincuenta"),
        (Lang::Fr, "25,50 €", "vingt-cinq euros cinquante"),
        (Lang::It, "25,50 €", "venticinque euro cinquanta"),
        (Lang::Pt, "25,50 €", "vinte e cinco euros cinquenta"),
        (Lang::Nl, "25,50 €", "vijfentwintig euro vijftig"),
        (Lang::EnUs, "$25.50", "twenty five dollars and fifty cents"),
        (Lang::De, "Am 3. Mai", "Am dritten Mai"),
    ];
    for (l, t, want) in cases {
        assert_eq!(norm(*l, t), *want, "{l:?} {t}");
    }
    let n = normalize(p(), "25,50 €", Lang::De, &NormOptions::default());
    assert!(
        n.spans.iter().any(|s| s.kind == SpanKind::Money),
        "{:?}",
        n.spans
    );
    let money = ipa(Lang::De, Mode::Improved, "25,50 €");
    assert!(
        money.contains(&uccharan::profile::nfd("ˈɔʏʁo fˈʏnftsɪç")),
        "{money}"
    );
    // Compatible mode keeps the reference reading.
    let money = ipa(Lang::De, Mode::Compatible, "25,50 €");
    assert!(money.contains(&uccharan::profile::nfd("kɔmɑː")), "{money}");
}

#[test]
fn vietnamese_letters_stay_inside_their_word() {
    for l in [Lang::EnUs, Lang::Es, Lang::Fr, Lang::De] {
        let o = p().phonemize("Nguyễn Phạm", &Options::new(l));
        assert_eq!(o.split(' ').count(), 2, "{l:?}: {o}");
    }
}

#[test]
fn clock_times_are_read_as_times() {
    let cases: &[(Lang, &str, &str)] = &[
        (Lang::Fr, "Il est 10h30.", "Il est dix heures trente."),
        (Lang::Fr, "à 10h", "à dix heures"),
        (Lang::Fr, "à 10 h 30", "à dix heures trente"),
        (Lang::Fr, "à 10h 30", "à dix heures trente"),
        (Lang::Fr, "à 1h05", "à une heure cinq"),
        (Lang::Fr, "à 21h", "à vingt et une heures"),
        (Lang::Fr, "à 10:30", "à dix heures trente"),
        (Lang::Pt, "às 10h30", "às dez horas e trinta"),
        (Lang::Pt, "às 1h", "às uma hora"),
        (Lang::Pt, "às 22h15", "às vinte e duas horas e quinze"),
        (Lang::PtBr, "às 10h30", "às dez horas e trinta"),
        (Lang::Es, "a las 10h30", "a las diez horas y treinta"),
        (Lang::Es, "a las 10:30", "a las diez treinta"),
        (Lang::Ca, "a les 10h30", "a les deu hores i trenta"),
        (Lang::De, "um 10.30 Uhr", "um zehn Uhr dreißig"),
        (Lang::De, "um 10:30 Uhr", "um zehn Uhr dreißig"),
        (Lang::De, "um 10.30", "um zehn Uhr dreißig"),
        (Lang::De, "um 1 Uhr", "um ein Uhr"),
        (Lang::De, "um 10:05", "um zehn Uhr fünf"),
        (Lang::Nl, "om 10.30 uur", "om tien uur dertig"),
        (
            Lang::Fi,
            "Kello on 10.30.",
            "Kello on kymmenen kolmekymmentä.",
        ),
        (Lang::Fi, "klo 10.05", "klo kymmenen nolla viisi"),
        (Lang::Sv, "kl 10.30", "kl tio trettio"),
        (Lang::Da, "kl 10.30", "kl ti tredive"),
        (Lang::Nb, "kl 10.30", "kl ti tretti"),
        (Lang::It, "alle 10.30", "alle dieci trenta"),
        (Lang::It, "alle 10:00", "alle dieci"),
    ];
    for (l, t, want) in cases {
        assert_eq!(norm(*l, t), *want, "{l:?} {t}");
    }
    let n = normalize(p(), "à 10 h 30", Lang::Fr, &NormOptions::default());
    let s = n.spans.iter().find(|s| s.kind == SpanKind::Time).unwrap();
    assert_eq!(&"à 10 h 30"[s.src.clone()], "10 h 30");
    // Improved mode says the hour word; compatible mode reads "h" as the
    // reference does.
    let imp = ipa(Lang::Fr, Mode::Improved, "Il est 10h30.");
    assert!(imp.contains(&uccharan::profile::nfd("ˈœʁ")), "{imp}");
    let compat = ipa(Lang::Fr, Mode::Compatible, "Il est 10h30.");
    assert!(compat.contains(&uccharan::profile::nfd("ˈaʃ")), "{compat}");
    let imp = ipa(Lang::Pt, Mode::Improved, "às 10h30");
    assert!(imp.contains(&uccharan::profile::nfd("ˈɔɾɐz")), "{imp}");
}

#[test]
fn a_number_at_the_end_of_a_sentence_is_a_cardinal() {
    let cases: &[(Lang, &str, &str)] = &[
        (
            Lang::De,
            "Ich kaufe das iPhone 15. Am Montag kommt es.",
            "Ich kaufe das iPhone fünfzehn. Am Montag kommt es.",
        ),
        (
            Lang::De,
            "Das sind 15. Der Rest fehlt.",
            "Das sind fünfzehn. Der Rest fehlt.",
        ),
        (Lang::De, "der 21. Sieger", "der einundzwanzigste Sieger"),
        (Lang::De, "Am 3. Mai.", "Am dritten Mai."),
        (
            Lang::De,
            "Er kam als 3. ins Ziel.",
            "Er kam als dritter ins Ziel.",
        ),
        (
            Lang::Da,
            "Jeg har en iPhone 15. Den var dyr.",
            "Jeg har en iPhone femten. Den var dyr.",
        ),
        (
            Lang::Nb,
            "Jeg har en iPhone 15. Den var dyr.",
            "Jeg har en iPhone femten. Den var dyr.",
        ),
        (
            Lang::Fi,
            "Ostin iPhone 15. Se oli kallis.",
            "Ostin iPhone viisitoista. Se oli kallis.",
        ),
        (
            Lang::Hu,
            "Vettem egy iPhone 15. A telefon jó.",
            "Vettem egy iPhone tizenöt. A telefon jó.",
        ),
        (
            Lang::Hu,
            "2024. május 15. A nap szép.",
            "kétezerhuszonnegyedik május tizenötödik. A nap szép.",
        ),
        (
            Lang::Cs,
            "Koupil jsem iPhone 15. To je dobré.",
            "Koupil jsem iPhone patnáct. To je dobré.",
        ),
        (
            Lang::Pl,
            "Kupiłem iPhone 15. To był błąd.",
            "Kupiłem iPhone piętnaście. To był błąd.",
        ),
        (
            Lang::Tr,
            "iPhone 15. Bu pahalı.",
            "iPhone on beş. Bu pahalı.",
        ),
    ];
    for (l, t, want) in cases {
        assert_eq!(norm(*l, t), *want, "{l:?} {t}");
    }
    let imp = ipa(Lang::De, Mode::Improved, "iPhone 15. Am Montag.");
    assert!(imp.contains(&uccharan::profile::nfd("fˈʏnftsen.")), "{imp}");
}

#[test]
fn a_full_stop_before_two_digits_does_not_group_thousands() {
    // Compatible mode: as the reference, the full stop is read.
    let fi = ipa(Lang::Fi, Mode::Compatible, "talo 10.30 talo");
    assert!(fi.contains("iste"), "{fi}");
    assert!(!fi.contains("tˈuhat"), "{fi}");
    let de = ipa(Lang::De, Mode::Compatible, "Haus 10.30 Haus");
    assert_eq!(
        de,
        uccharan::profile::nfd("hˈaʊs tsˈeːn pʊŋkt dɾˈaɪsɪç hˈaʊs")
    );
    // Three digits still make a thousand.
    assert_eq!(norm(Lang::Fi, "1.000"), "tuhat");
    assert_eq!(norm(Lang::De, "10.300"), "zehntausend dreihundert");
    // Improved mode and normalise-only mode: a time or a decimal.
    assert_eq!(norm(Lang::Fi, "10.30"), "kymmenen kolmekymmentä");
    assert_eq!(
        norm(Lang::Fi, "2.75"),
        "kaksi pilkku seitsemänkymmentäviisi"
    );
    assert_eq!(norm(Lang::De, "2.45"), "zwei Komma vier fünf");
}

#[test]
fn ordinals_before_a_hyphen() {
    let cases: &[(Lang, &str, &str)] = &[
        (Lang::EnUs, "the 3rd-floor flat", "the third floor flat"),
        (
            Lang::EnUs,
            "a 21st-century idea",
            "a twenty first century idea",
        ),
        (Lang::EnGb, "a 2nd-hand car", "a second hand car"),
        (Lang::Fr, "le 1er-mai", "le premier mai"),
        (Lang::Fr, "le 2e-étage", "le deuxième étage"),
        (Lang::Es, "el 2º-piso", "el segundo piso"),
        (Lang::Nl, "de 3e-klas", "de derde klas"),
    ];
    for (l, t, want) in cases {
        assert_eq!(norm(*l, t), *want, "{l:?} {t}");
    }
    // Compatible mode: the reference reads the ordinal and joins the word.
    let en = ipa(Lang::EnUs, Mode::Compatible, "the 3rd-floor flat");
    assert!(en.contains(&uccharan::profile::nfd("θˈɜːdflˈɔːɹ")), "{en}");
    let imp = ipa(Lang::EnUs, Mode::Improved, "the 3rd-floor flat");
    assert!(imp.contains(&uccharan::profile::nfd("θˈɜːd")), "{imp}");
    assert!(!imp.contains("ɑːɹdˈiː"), "{imp}");
}

#[test]
fn currency_words_agree_with_the_amount() {
    let cases: &[(Lang, &str, &str)] = &[
        (Lang::Fr, "25 €", "vingt-cinq euros"),
        (Lang::Fr, "1 €", "un euro"),
        (Lang::Fr, "1 £", "une livre"),
        (Lang::Fr, "25 $", "vingt-cinq dollars"),
        (Lang::Fr, "0,50 €", "zéro euro cinquante"),
        (Lang::Es, "25 €", "veinticinco euros"),
        (Lang::Es, "1 €", "un euro"),
        (Lang::Es, "21 €", "veintiún euros"),
        (Lang::Es, "3 $", "tres dólares"),
        (Lang::Es, "1 £", "una libra"),
        (Lang::It, "25 €", "venticinque euro"),
        (Lang::It, "1 $", "un dollaro"),
        (Lang::It, "3 $", "tre dollari"),
        (Lang::Pt, "25 €", "vinte e cinco euros"),
        (Lang::Pt, "2 £", "duas libras"),
        (Lang::Pt, "1 ¢", "um centavo"),
        (Lang::PtBr, "25 €", "vinte e cinco euros"),
        (Lang::Ca, "25 €", "vint-i-cinc euros"),
        (Lang::Ca, "1 £", "una lliura"),
        (Lang::Ro, "25 $", "douăzeci și cinci de dolari"),
        (Lang::Ro, "5 $", "cinci dolari"),
        (Lang::Ro, "1 €", "un euro"),
        (Lang::De, "25 €", "fünfundzwanzig Euro"),
        (Lang::De, "1 €", "ein Euro"),
        (Lang::De, "3 ₹", "drei Rupien"),
        (Lang::Nl, "5 €", "vijf euro"),
        (Lang::Sv, "1 €", "en euro"),
        (Lang::Fi, "25 €", "kaksikymmentäviisi euroa"),
        (Lang::Fi, "1 €", "yksi euro"),
        (Lang::Cs, "3 $", "tři dolary"),
        (Lang::Cs, "25 €", "dvacet pět eur"),
        (Lang::Cs, "1 €", "jedno euro"),
        (Lang::Pl, "5 $", "pięć dolarów"),
        (Lang::Pl, "22 $", "dwadzieścia dwa dolary"),
        (Lang::Pl, "12 $", "dwanaście dolarów"),
        (Lang::EnUs, "25 €", "twenty five euros"),
        (Lang::EnUs, "1 €", "one euro"),
        (Lang::EnUs, "5 ¢", "five cents"),
        (Lang::Es, "12,50 €", "doce euros cincuenta"),
        (Lang::Ru, "21 ₽", "двадцать один рубль"),
        (Lang::Ru, "3 ₽", "три рубля"),
        (Lang::Ru, "5 ₽", "пять рублей"),
        (Lang::Ru, "2 ₴", "две гривны"),
        (Lang::Ru, "11 $", "одиннадцать долларов"),
        (Lang::Ru, "21 ₴", "двадцать одна гривна"),
        (Lang::Uk, "21 ₴", "двадцять одна гривня"),
        (Lang::Uk, "2 ₴", "дві гривні"),
        (Lang::Uk, "5 ₴", "пʼять гривень"),
        (Lang::Uk, "3 $", "три долари"),
    ];
    for (l, t, want) in cases {
        assert_eq!(norm(*l, t), *want, "{l:?} {t}");
    }
    let imp = ipa(Lang::Fr, Mode::Improved, "Ça coûte 25 €.");
    assert!(imp.contains(&uccharan::profile::nfd("øʁˈo")), "{imp}");
    // Compatible mode keeps the reference reading.
    let compat = ipa(Lang::Fr, Mode::Compatible, "Ça coûte 25 €.");
    assert!(compat.contains(&uccharan::profile::nfd("əʁˌo")), "{compat}");
    let compat = ipa(Lang::EnUs, Mode::Compatible, "5 ¢");
    assert!(compat.contains("s"), "{compat}");
}

#[test]
fn improved_mode_reads_south_indian_numbers_in_written_words() {
    // Tamil, Kannada, Telugu and Malayalam read amounts with the written
    // number words (as normalize() does), not the table word by word
    // ("ஒன்று ஆயிரம் இரண்டு நூறு"), and say the rupee sign and percent.
    let cases: &[(Lang, &str, &str)] = &[
        (
            Lang::Ta,
            "₹1,250",
            "ˈaːjiɹˌʌttʉ ˌiɹʉnˌʉʈrʉ ˌaɪmbʌdʉ ɹˈuːbaːj",
        ),
        (Lang::Ta, "10%", "pˈʌttʉ sˈʌdʌvˌiːdʌm"),
        (
            Lang::Kn,
            "₹1,250",
            "sˈaːviɹˌɐdɐ ˈinnuːɹɐ ˈaɪvɐttu ɹˈuːpaːji",
        ),
        (
            Lang::Te,
            "₹1,250",
            "ʋˈejji rˌeɳɖu ʋˌandala jˌaːbʰaɪ rˈuːpaːjˌalu",
        ),
        (Lang::Ml, "₹1,250", "ˈaːjiɾˌɐtːi ˈiɾunˌuːʈʈi ˈɐnbəd ɾˈuːbɐ"),
    ];
    for &(lang, text, want) in cases {
        let want = uccharan::profile::nfd(want);
        assert_eq!(ipa(lang, Mode::Improved, text), want, "{lang:?} {text}");
    }
    // The other Indian languages keep their number table and gain the rupee.
    let bn = ipa(Lang::Bn, Mode::Improved, "₹500");
    assert!(bn.ends_with(&uccharan::profile::nfd("ʈˈaka")), "{bn}");
    // Compatible mode keeps the reference voices' reading.
    let ta = ipa(Lang::Ta, Mode::Compatible, "₹1,250");
    assert_eq!(
        ta,
        uccharan::profile::nfd("ˈonrʉ ˌaːjiɹʌm ˌiɹʌɳɖʉ nˌuːrʉ ˌaɪmbʌdʉ")
    );
}

#[test]
fn hindi_clock_times_before_baje_say_baje_once() {
    for mode in [Mode::Compatible, Mode::Improved] {
        for text in ["3:30 बजे", "3:20 बजे", "4:00 बजे"] {
            let out = ipa(Lang::Hi, mode, text);
            assert!(
                out.matches("bˈʌɟeː").count() <= 1 && !out.contains("mˈɪnəʈ bˈʌɟeː"),
                "{mode:?} {text}: {out}"
            );
        }
    }
    assert!(ipa(Lang::Hi, Mode::Compatible, "3:30 बजे").ends_with("tˈiːn bˈʌɟeː"));
    assert_eq!(norm(Lang::Hi, "3:30 बजे"), "साढ़े तीन बजे");
    assert_eq!(norm(Lang::Hi, "3:20 बजे"), "तीन बजकर बीस मिनट");
    assert_eq!(norm(Lang::Hi, "4:00 बजे"), "चार बजे");
}

#[test]
fn english_month_abbreviations_before_a_day() {
    assert_eq!(
        norm(Lang::EnUs, "Jan 5, 2024"),
        "January fifth, twenty twenty four"
    );
    assert_eq!(norm(Lang::EnUs, "Mar 3rd"), "March third");
    assert_eq!(norm(Lang::EnUs, "Sept 10"), "September tenth");
    // Not before a day, or not capitalised: left alone.
    assert_eq!(norm(Lang::EnUs, "Jan is here"), "Jan is here");
    assert_eq!(norm(Lang::EnUs, "mar 3"), "mar three");
    assert_eq!(norm(Lang::EnUs, "Dec 32"), "Dec thirty two");
    for mode in [Mode::Compatible, Mode::Improved] {
        let out = ipa(Lang::EnUs, mode, "Jan 5");
        assert!(out.starts_with("dʒˈænjuː"), "{mode:?}: {out}");
    }
}

#[test]
fn russian_dates_ordinals_and_abbreviations() {
    for (t, want) in [
        (
            "5 мая 2024 года",
            "пятое мая две тысячи двадцать четвертого года",
        ),
        (
            "05.05.2024",
            "пятое мая две тысячи двадцать четвертого года",
        ),
        ("в 2024 году", "в две тысячи двадцать четвертом году"),
        ("1-й этаж", "первый этаж"),
        ("21-го", "двадцать первого"),
        ("21 000", "двадцать одна тысяча"),
        ("2000", "две тысячи"),
        ("3,5", "три запятая пять"),
        ("12:30", "двенадцать тридцать"),
        ("т.е. всё", "то есть всё"),
        ("т. е.", "то есть."),
        ("и т.д.", "и так далее."),
        ("10 000 руб.", "десять тысяч рублей."),
    ] {
        assert_eq!(norm(Lang::Ru, t), want, "{t}");
    }
    // Improved mode says the same words; compatible mode keeps the
    // reference's cardinal reading of a day.
    let imp = ipa(Lang::Ru, Mode::Improved, "5 мая");
    assert!(
        imp.starts_with(&uccharan::profile::nfd("pʲˈatəjə")),
        "{imp}"
    );
    let compat = ipa(Lang::Ru, Mode::Compatible, "5 мая");
    assert!(
        compat.starts_with(&uccharan::profile::nfd("pʲˈɑtʲ")),
        "{compat}"
    );
}

#[test]
fn ukrainian_dates_ordinals_and_abbreviations() {
    for (t, want) in [
        (
            "5 травня 2024 року",
            "пʼяте травня дві тисячі двадцять четвертого року",
        ),
        ("у 2024 році", "у дві тисячі двадцять четвертому році"),
        ("1-й поверх", "перший поверх"),
        ("21 000", "двадцять одна тисяча"),
        ("3,5", "три кома пʼять"),
        ("і т. д.", "і так далі."),
        ("100 грн", "сто гривень"),
    ] {
        assert_eq!(norm(Lang::Uk, t), want, "{t}");
    }
}

#[test]
fn unknown_language_lists_every_tag() {
    let m = Lang::unknown_message("xx");
    assert!(m.contains("\"xx\""), "{m}");
    for l in Lang::ALL {
        assert!(m.contains(l.tag()), "{m} lacks {}", l.tag());
    }
}

#[test]
fn english_days_of_the_month_are_ordinals() {
    assert_eq!(
        norm(Lang::EnUs, "January 5, 2024"),
        "January fifth, twenty twenty four"
    );
    assert_eq!(norm(Lang::EnUs, "on March 22"), "on March twenty second");
    assert_eq!(
        norm(Lang::EnGb, "on 3 March 2024"),
        "on third March twenty twenty four"
    );
    assert_eq!(norm(Lang::EnGb, "21 June"), "twenty first June");
    // Not next to a month name, or not a day: a cardinal.
    assert_eq!(norm(Lang::EnUs, "5 apples"), "five apples");
    assert_eq!(norm(Lang::EnUs, "January 45"), "January forty five");
    let out = ipa(Lang::EnUs, Mode::Compatible, "January 5");
    assert!(out.contains("fˈɪfθ"), "{out}");
}

#[test]
fn english_day_and_month_without_a_year() {
    assert_eq!(norm(Lang::EnUs, "by 3/14"), "by March fourteenth");
    assert_eq!(norm(Lang::EnUs, "by 14/3"), "by March fourteenth");
    assert_eq!(norm(Lang::EnGb, "by 14/3"), "by the fourteenth of March");
    // Common fractions stay fractions.
    assert_eq!(norm(Lang::EnUs, "3/4 cup"), "three quarters cup");
    assert!(!norm(Lang::EnUs, "3/16 inch").contains("March"));
    assert!(!norm(Lang::EnUs, "3/5").contains("March"));
}

#[test]
fn english_long_digit_strings_are_read_digit_by_digit() {
    assert_eq!(
        norm(Lang::EnUs, "call 9876543210"),
        "call nine eight seven six five four three two one zero"
    );
    assert_eq!(
        norm(Lang::EnGb, "07700900123"),
        "zero seven seven zero zero nine zero zero one two three"
    );
    // Amounts written with commas, and shorter numbers, stay numbers.
    assert!(norm(Lang::EnUs, "1,234,567,890").starts_with("one billion"));
    assert!(norm(Lang::EnUs, "1234567").starts_with("one million"));
    let out = ipa(Lang::EnUs, Mode::Compatible, "9876543210");
    assert!(!out.contains("bˈɪliən"), "{out}");
}

#[test]
fn amounts_with_spaced_thousands_and_a_currency_sign() {
    assert_eq!(
        norm(Lang::Fr, "1 250,50 €"),
        "mille deux cent cinquante euros cinquante"
    );
    assert_eq!(norm(Lang::Fr, "1 250 €"), "mille deux cent cinquante euros");
    assert_eq!(norm(Lang::Fr, "10 000 €"), "dix mille euros");
    assert_eq!(
        norm(Lang::De, "1 250,50 €"),
        "eintausend zweihundertfünfzig Euro fünfzig"
    );
    // Compatible mode reads the amount as the reference does, without the sign.
    assert_eq!(
        ipa(Lang::Fr, Mode::Improved, "Ça coûte 1 250,50 €."),
        ipa(Lang::Fr, Mode::Improved, "Ça coûte 1250,50 €.")
    );
}

#[test]
fn serbian_numbers_money_dates_in_both_scripts() {
    for (t, want) in [
        ("21 €", "dvadeset jedan evro"),
        ("2 KM", "dve marke"),
        ("21 KM", "dvadeset jedna marka"),
        ("50 KM", "pedeset maraka"),
        ("100 din.", "sto dinara."),
        ("1.500 RSD", "hiljada petsto dinara"),
        (
            "21. maja 2024.",
            "dvadeset prvog maja dve hiljade dvadeset četvrte.",
        ),
        ("12.5.2024.", "dvanaesti maj dve hiljade dvadeset četvrte."),
        ("u 10:30", "u deset trideset"),
        ("3,5 %", "tri zarez pet posto"),
        ("npr. ovo", "na primer ovo"),
        ("Имам 5 €.", "Имам пет евра."),
        ("21. маја", "двадесет првог маја"),
        ("100 дин. и 2 KM", "сто динара и две марке"),
    ] {
        assert_eq!(norm(Lang::Sr, t), want, "{t}");
    }
}

#[test]
fn croatian_numbers_money_dates() {
    for (t, want) in [
        ("21 €", "dvadeset i jedan euro"),
        ("2 kn", "dvije kune"),
        ("50 kn", "pedeset kuna"),
        ("2000", "dvije tisuće"),
        (
            "5. svibnja 2024.",
            "peti svibnja dvije tisuće dvadeset četvrte.",
        ),
        (
            "12.5.2024.",
            "dvanaesti svibnja dvije tisuće dvadeset četvrte.",
        ),
        ("3,5 %", "tri zarez pet posto"),
        ("npr. ovo", "na primjer ovo"),
    ] {
        assert_eq!(norm(Lang::Hr, t), want, "{t}");
    }
}

#[test]
fn bosnian_numbers_money_dates() {
    for (t, want) in [
        ("21 KM", "dvadeset i jedna marka"),
        ("2 KM", "dvije marke"),
        ("2000", "dvije hiljade"),
        ("5. maja 2024.", "peti maja dvije hiljade dvadeset četvrte."),
        ("Имам 5 KM.", "Имам пет марака."),
        ("npr. ovo", "na primjer ovo"),
    ] {
        assert_eq!(norm(Lang::Bs, t), want, "{t}");
    }
}

#[test]
fn slovak_numbers_money_dates() {
    for (t, want) in [
        ("1 €", "jedno euro"),
        ("3 €", "tri eurá"),
        ("5 €", "päť eur"),
        ("5. mája", "piateho mája"),
        ("12.5.2024", "dvanásteho mája dve tisíc dvadsaťštyri"),
        ("3,5 %", "tri čiarka päť percent"),
        ("napr. to", "napríklad to"),
    ] {
        assert_eq!(norm(Lang::Sk, t), want, "{t}");
    }
}

#[test]
fn slovenian_numbers_money_dates() {
    for (t, want) in [
        ("1 €", "en evro"),
        ("2 €", "dva evra"),
        ("3 €", "trije evri"),
        ("5 €", "pet evrov"),
        ("102 €", "sto dva evra"),
        ("21", "enaindvajset"),
        ("5. maja 2024", "peti maja dva tisoč štiriindvajset"),
        ("npr. to", "na primer to"),
    ] {
        assert_eq!(norm(Lang::Sl, t), want, "{t}");
    }
}

/// An amount before a scale word: the currency belongs to the whole amount.
#[test]
fn currency_after_a_scale_word() {
    for (lang, text, want) in [
        (Lang::Hi, "₹5 करोड़", "पांच करोड़ रुपये"),
        (Lang::Hi, "₹ 5 करोड़", "पांच करोड़ रुपये"),
        (Lang::Hi, "₹2.5 लाख", "ढाई लाख रुपये"),
        (Lang::Hi, "रु. 50 लाख", "पचास लाख रुपये"),
        (Lang::Mr, "₹5 कोटी", "पाच कोटी रुपये"),
        (Lang::Bn, "₹5 কোটি", "পাঁচ কোটি টাকা"),
        (Lang::Ta, "₹5 கோடி", "ஐந்து கோடி ரூபாய்"),
        (Lang::Gu, "₹5 કરોડ", "પાંચ કરોડ રૂપિયા"),
        (Lang::EnUs, "$2 million", "two million dollars"),
        (
            Lang::EnUs,
            "£3.5 billion",
            "three point five billion pounds",
        ),
        (Lang::EnUs, "Rs. 5 crore", "five crore rupees"),
        (Lang::EnUs, "$1 trillion", "one trillion dollars"),
        (Lang::Es, "2 millones €", "dos millones de euros"),
        (Lang::Es, "$2 millones", "dos millones de dólares"),
        (Lang::Fr, "2 millions €", "deux millions d'euros"),
        (Lang::De, "€2 Millionen", "zwei Millionen Euro"),
        (Lang::It, "2 milioni €", "due milioni di euro"),
        (Lang::PtBr, "R$ 2 milhões", "dois milhões de reais"),
    ] {
        let n = norm(lang, text);
        assert_eq!(n, want, "{lang:?} {text}");
        assert!(!n.contains(['#', '¤']), "{n}");
        // The phonemiser reads the same words.
        let said = ipa(lang, Mode::Improved, text);
        assert_eq!(
            said.split(' ').count(),
            ipa(lang, Mode::Improved, want).split(' ').count(),
            "{lang:?} {text}: {said}"
        );
    }
    let v = normalize(
        p(),
        "Raised $2 million today",
        Lang::EnUs,
        &NormOptions::default(),
    );
    let money: Vec<_> = v
        .spans
        .iter()
        .filter(|s| s.kind == SpanKind::Money)
        .collect();
    assert_eq!(money.len(), 1);
    assert_eq!(
        &"Raised $2 million today"[money[0].src.clone()],
        "$2 million"
    );
}

#[test]
fn dollars_and_reais_written_with_letters() {
    for (lang, text, want) in [
        (Lang::EnUs, "US$50", "fifty U S dollars"),
        (Lang::EnUs, "US$ 50", "fifty U S dollars"),
        (Lang::EnUs, "A$1", "one Australian dollar"),
        (Lang::EnUs, "CA$20", "twenty Canadian dollars"),
        (Lang::EnUs, "R$ 50", "fifty Brazilian reals"),
        (Lang::Hi, "US$50", "पचास अमेरिकी डॉलर"),
        (Lang::PtBr, "R$ 1", "um real"),
        (Lang::PtBr, "R$ 5", "cinco reais"),
        (
            Lang::PtBr,
            "Custa R$ 1.250,00 hoje.",
            "Custa mil duzentos e cinquenta reais hoje.",
        ),
    ] {
        assert_eq!(norm(lang, text), want, "{lang:?} {text}");
    }
    let i = |t: &str| ipa(Lang::Es, Mode::Improved, t);
    assert_eq!(i("US$ 50"), i("$50"));
    // Compatible mode reads the letters, as the reference voice does.
    assert_eq!(
        ipa(Lang::PtBr, Mode::Compatible, "R$ 5"),
        "ˈɛxe dˈolar sˈiŋkʊ"
    );
}

/// "1,2,3" was read as nothing in languages with a decimal comma.
#[test]
fn a_list_without_spaces_is_read() {
    for (lang, compatible, improved) in [
        (Lang::Fr, "œ\u{303} viʁɡyl dˈø tʁwˈa", "ˈœ\u{303} dˈø tʁwˈa"),
        (Lang::Es, "ˈuno koma ðˈos tɾˈes", "ˈuno ðˈos tɾˈes"),
        (Lang::De, "ˈaɪns kɔmɑː tsvˈaɪ dɾˈaɪ", "ˈaɪns tsvˈaɪ dʁˈaɪ"),
    ] {
        assert_eq!(ipa(lang, Mode::Compatible, "1,2,3"), compatible);
        assert_eq!(ipa(lang, Mode::Improved, "1,2,3"), improved);
    }
    assert_eq!(norm(Lang::Ko, "1.2.3"), "일 점 이 점 삼");
    assert_eq!(norm(Lang::Bn, "1.234,56"), norm(Lang::Bn, "1,234.56"));
    // Nothing with digits in it is ever read as nothing.
    for lang in uccharan::Lang::ALL {
        for mode in [Mode::Compatible, Mode::Improved] {
            for text in [
                "1,2,3",
                "3,14,15,92",
                "1,234,5",
                "1.2.3",
                "10.0.0.1",
                "1.234,56",
                "1:2:3:4",
            ] {
                assert!(
                    !ipa(lang, mode, text).is_empty(),
                    "{lang:?} {mode:?} {text}"
                );
            }
        }
    }
}

/// The Kokoro profile cut the text at the marks inside a number.
#[test]
fn kokoro_reads_a_number_as_one() {
    let k = |lang: Lang, mode: Mode, text: &str| {
        let mut o = Options::new(lang);
        o.mode = mode;
        p().render(text, &o, uccharan::profile::Profile::Kokoro, true)
    };
    for mode in [Mode::Compatible, Mode::Improved] {
        for (lang, text, words) in [
            (Lang::Hi, "₹1,25,000", "एक लाख पच्चीस हजार रुपये"),
            (Lang::Hi, "२,५०० लोग", "दो हजार पांच सौ लोग"),
            (Lang::It, "9.000 persone", "nove mila persone"),
            (Lang::PtBr, "9.000 pessoas", "nove mil pessoas"),
        ] {
            let (n, w) = (k(lang, mode, text), k(lang, mode, words));
            let plain = |s: &str| s.replace([' ', 'ˈ', 'ˌ'], "").chars().count();
            assert!(
                plain(&n).abs_diff(plain(&w)) <= 2,
                "{lang:?} {text}: {n} / {w}"
            );
            assert!(!n.contains([',', '.', ':']), "{lang:?} {text}: {n}");
        }
        // Marks between words stay.
        assert_eq!(
            k(Lang::Hi, mode, "एक, दो, 3, 4. ठीक!")
                .matches([',', '.', '!'])
                .count(),
            5
        );
    }
    let en = |t: &str| k(Lang::EnUs, Mode::Compatible, t);
    assert_eq!(en("$2 million"), en("2 million dollars"));
    assert_eq!(en("₹5 crore."), en("5 crore rupees."));
    assert_eq!(en("US$50"), en("50 U.S. dollars"));
}

/// The currency and percent words that the reference voices leave out.
#[test]
fn signs_are_said_in_improved_mode() {
    let n = |lang: Lang, text: &str| {
        let o = NormOptions {
            mode: Mode::Improved,
            ..NormOptions::default()
        };
        normalize(p(), text, lang, &o).text
    };
    for (lang, text, want) in [
        (Lang::Ta, "$5", "ஐந்து டாலர்"),
        (Lang::Ta, "5 €", "ஐந்து யூரோ"),
        (Lang::Ta, "$5 மில்லியன்", "ஐந்து மில்லியன் டாலர்"),
        (Lang::Bn, "£5", "পাঁচ পাউন্ড"),
        (Lang::Mr, "5€", "पाच युरो"),
        (Lang::Gu, "5%", "પાંચ ટકા"),
        (Lang::Ur, "$5", "پانچ ڈالر"),
        (Lang::Pl, "5 €", "pięć euro"),
        (Lang::Nb, "£5 og 20€", "fem pund og tjue euro"),
        (Lang::Tl, "5 €", "limang euro"),
        (Lang::Th, "5 €", "ห้ายูโร"),
        (Lang::EnUs, "¥500", "five hundred yen"),
        (Lang::Hi, "¥500", "पांच सौ येन"),
    ] {
        assert_eq!(n(lang, text), want, "{lang:?} {text}");
    }
    // Every language says dollars, euros and per cent, before the amount and
    // after it (Manipuri has no plain word for the first two).
    for lang in Lang::ALL {
        let said = |t: &str| ipa(lang, Mode::Improved, t);
        let five = said("5");
        for text in ["$5", "5 $", "5$", "€5", "5 €", "5€", "5%", "5 %"] {
            if lang == Lang::Mni && !text.contains('%') {
                continue;
            }
            assert_ne!(said(text), five, "{lang:?} {text}");
        }
    }
    // Compatible mode leaves them out where the reference voice does.
    let c = |t: &str| ipa(Lang::Ta, Mode::Compatible, t);
    assert_eq!(c("$5"), c("5"));
}

/// English measures, fractions and number signs.
#[test]
fn english_measures() {
    for (text, want) in [
        ("The bag weighs 10 kg.", "The bag weighs ten kilograms."),
        ("1 kg and 10kg", "one kilogram and ten kilograms"),
        ("10-15 kg", "ten to fifteen kilograms"),
        ("-5 °C", "minus five degrees Celsius"),
        ("2.4 GHz", "two point four gigahertz"),
        ("10 MB/s", "ten megabytes per second"),
        ("1 1/2 cups", "one and a half cups"),
        ("1/2 cup", "one half cup"),
        ("open 24/7", "open twenty four seven"),
        ("We are #1!", "We are number one!"),
        // No unit without a number, and no measure after a price.
        ("a kg of it", "a kg of it"),
        ("a $20 m deal", "a twenty dollars m deal"),
        ("#hashtag", "hash hashtag"),
    ] {
        let n = normalize(p(), text, Lang::EnUs, &NormOptions::default());
        assert_eq!(n.text, want, "{text}");
    }
    let o = Options::new(Lang::EnUs);
    let kokoro = |t: &str| p().render(t, &o, uccharan::profile::Profile::Kokoro, true);
    for (a, b) in [
        ("30 mph", "30 miles per hour"),
        ("5 mm", "5 millimeters"),
        ("1/2 cup", "one half cup"),
        ("#1", "number 1"),
        ("3-5 days", "3 to 5 days"),
    ] {
        assert_eq!(kokoro(a), kokoro(b), "{a}");
    }
}

/// English times of day and lengths of time, in both modes.
#[test]
fn english_times() {
    for (text, want) in [
        ("at 3:00 PM", "at three P M"),
        ("at 9am.", "at nine A M."),
        ("at 9 am", "at nine A M"),
        ("09:00 AM", "nine A M"),
        ("at 3:00", "at three o'clock"),
        ("3:00 o'clock", "three o'clock"),
        ("9:00-17:00", "nine o'clock to seventeen hundred"),
        ("It took 5h 20m.", "It took five hours twenty minutes."),
        ("1h 1m", "one hour one minute"),
        ("5m 30s", "five minutes thirty seconds"),
        ("45 min", "forty five minutes"),
        // Not times.
        ("a 20m pool", "a twenty meters pool"),
        ("the 30s", "the thirties"),
        ("I am 9", "I am nine"),
    ] {
        let n = normalize(p(), text, Lang::EnUs, &NormOptions::default());
        assert_eq!(n.text, want, "{text}");
    }
    assert_eq!(
        ipa(Lang::EnUs, Mode::Compatible, "9am"),
        ipa(Lang::EnUs, Mode::Compatible, "9 a.m")
    );
    let o = Options::new(Lang::EnUs);
    let kokoro = |t: &str| p().render(t, &o, uccharan::profile::Profile::Kokoro, true);
    assert_eq!(kokoro("salt & pepper"), "sˈɔlt ænd pˈɛpəɹ");
    assert_eq!(kokoro("2 + 2 = 4"), "tˈu plˈʌs tˈu ˈikwᵊlz fˈɔɹ");
    assert_eq!(kokoro("at 3:00 PM"), kokoro("at 3 PM"));
    assert_eq!(kokoro("9am"), "nˈIn ˌAˈɛm");
}

/// Names and brands of today: improved mode and the Kokoro profile.
#[test]
fn names_of_today() {
    let o = Options::new(Lang::EnUs);
    let kokoro = |t: &str| p().render(t, &o, uccharan::profile::Profile::Kokoro, true);
    for (word, ipa, tokens) in [
        ("Kubernetes", "kˌuːbɚnˈɛɾiːz", "kˌubəɹnˈɛTiz"),
        ("JSON", "dʒˈeɪsən", "ʤˈAsən"),
        ("Bezos's", "bˈeɪzoʊsᵻz", "bˈAzOsᵻz"),
        ("Mbappé", "ɛmbˈɑːpeɪ", "ɛmbˈɑpA"),
        ("PyTorch", "pˈaɪtɔːɹtʃ", "pˈItɔɹʧ"),
    ] {
        assert_eq!(self::ipa(Lang::EnUs, Mode::Improved, word), ipa, "{word}");
        assert_eq!(kokoro(word), tokens, "{word}");
    }
    // The default mode reads them as espeak-ng's rules do.
    assert_eq!(
        ipa(Lang::EnUs, Mode::Compatible, "Kubernetes"),
        "kˈuːbɜːnts"
    );
}
