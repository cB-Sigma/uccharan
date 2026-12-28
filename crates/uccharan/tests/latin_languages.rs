//! A few words and phrases per Latin-script data-driven language, written
//! from the language descriptions, in compatible mode.

use uccharan::{Lang, Options, Phonemizer};

fn check(lang: Lang, pairs: &[(&str, &str)]) {
    let p = Phonemizer::new();
    let opt = Options::new(lang);
    for (text, want) in pairs {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{} {text}", lang.tag());
    }
}

#[test]
fn spanish() {
    check(
        Lang::Es,
        &[
            ("casa", "kˈasa"),
            ("cantó", "kantˈo"),
            ("hablar", "aβlˈaɾ"),
            ("ciudadano", "θjˌuðaðˈano"),
            ("gente", "xˈɛnte"),
            ("hay", "ˈaɪ"),
            ("el perro de la casa", "el pˈero ðe la kˈasa"),
            ("en Barcelona", "em bˌaɾθelˈona"),
            ("rápidamente", "rˈapiðamˈente"),
            ("1984", "mˈil nˌoβeθjˈɛntos otʃˌɛntaikwˈatɾo"),
            ("siglo XIX", "sˈiɣlo ðjˌeθinwˈeβe"),
        ],
    );
}

#[test]
fn german() {
    check(
        Lang::De,
        &[
            ("Krankenhaus", "kɾˈankənhˌaʊs"),
            ("verstehen", "fɛɾʃtˈeːən"),
            ("Entschuldigung", "ɛntʃˈʊldɪɡˌʊŋ"),
            ("Universität", "ˌuːniːvˌɛɾziːtˈɛːt"),
            ("Geschichte", "ɡəʃˈɪçtə"),
            ("Wie geht es Ihnen", "viː ɡˈeːt ɛs ˈiːnən"),
            ("21", "ˈaɪn ʊnttsvˈantsɪç"),
            ("1984", "ˈaɪn tˈaʊzənt nˈɔønhˈʊndɜt fˈiːɾ ʊntˈaxtsɪç"),
            ("3,14", "dɾˈaɪ kɔmɑː ˈaɪns fˈiːɾ"),
        ],
    );
    // A word outside the table, read by the rules alone.
    let l = Lang::De.latin().unwrap();
    assert_eq!(
        l.rule_word("Regenbogenfarben", true),
        "rˈeːɡənbˌoːɡənfˌaɾbən"
    );
}

#[test]
fn dutch() {
    check(
        Lang::Nl,
        &[
            ("gelopen", "ɣəlˈoːpən"),
            ("school", "sxˈoːl"),
            ("onmogelijk", "ɔnmˈoːɣələk"),
            ("Hoe gaat het met je", "hˈu ɣˈaːt hət mɛt jə"),
            ("met de man", "mɛ tə mˈɑn"),
            ("21", "ˈeːnɛntʋˌɪntəx"),
            ("1984", "nˈeːɣəntˌinhˌɔndərt vˌirɛntˌɑxtəx"),
        ],
    );
}

#[test]
fn improved_mode_notation() {
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::De);
    opt.mode = uccharan::Mode::Improved;
    assert_eq!(p.phonemize("Mutter", &opt), "mˈʊtɐ");
}

#[test]
fn french() {
    check(
        Lang::Fr,
        &[
            ("maison", "mɛzˈɔ̃"),
            ("les amis", "le-z amˈi"),
            ("les livres", "le- lˈivʁ"),
            ("je ne sais pas", "ʒə- nə- sˈɛ pˈa"),
            ("l'école", "lekˈɔl"),
            ("un ami", "œ̃n amˈi"),
            ("21", "vɛ̃teˈœ̃"),
            ("1984", "mil nœfsɑ̃ katʁəvɛ̃kˈatʁ"),
            ("3,14", "tʁwa viʁɡyl katˈɔʁz"),
        ],
    );
    let l = Lang::Fr.latin().unwrap();
    assert_eq!(l.rule_word("ornithologique", true), "ɔʁnitoloʒˈik");
}

#[test]
fn french_liaison_numbers_and_variants() {
    check(
        Lang::Fr,
        &[
            // h aspiré blocks liaison; h muet links.
            ("les haricots sont verts", "le- aʁikˈo sˈɔ̃ vˈɛʁ"),
            ("les hôtels sont pleins", "le-z otˈɛl sˈɔ̃ plˈɛ̃"),
            ("les huit enfants", "le- yˈit ɑ̃fˈɑ̃"),
            ("le onze novembre", "lə- ˈɔ̃z novˈɑ̃bʁ"),
            // Number words before a vowel, a consonant and at the end.
            ("six enfants et six livres", "sˈiz ɑ̃fˈɑ̃z e sˈi lˈivʁ"),
            ("neuf ans", "nˈœv ˈɑ̃"),
            // sont / ont after a clitic pronoun.
            ("ils ont faim", "ilz ɔ̃ fˈɛ̃"),
            ("les enfants ont faim", "le-z ɑ̃fˈɑ̃z ˈɔ̃ fˈɛ̃"),
            // A space between groups of three digits.
            ("1 000 000 euros", "œ̃ miljˈɔ̃ øʁˈo"),
            ("de 11\u{a0}000 euros", "də- ˈɔ̃z zeʁozeʁo zeʁˈo øʁˈo"),
        ],
    );
    check(
        Lang::FrBe,
        &[
            ("70 ans", "sɛptˈɑ̃t ˈɑ̃"),
            ("80", "katʁəvˈɛ̃"),
            ("90", "nonˈɑ̃t"),
        ],
    );
    check(Lang::FrCh, &[("80 ans", "yitˈɑ̃t ˈɑ̃"), ("96", "nonɑ̃tsˈis")]);
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Fr);
    opt.mode = uccharan::Mode::Improved;
    let got = p.phonemize("de 11\u{a0}000 euros", &opt);
    assert!(got.contains("mˈil"), "{got}");
}

#[test]
fn italian() {
    check(
        Lang::It,
        &[
            ("delle", "dˈelle"),
            ("questa", "kwˈesta"),
            ("tutti", "tˈutːɪ"),
            ("prima", "prˈima"),
            ("lavoro", "lavˈɔro"),
            ("qualcosa", "kwalkˈɔza"),
            ("vanno", "vˈanno"),
            ("parte", "pˈarte"),
            ("21", "ventˈuno"),
        ],
    );
}

#[test]
fn portuguese_brazil() {
    check(
        Lang::PtBr,
        &[
            ("fazer", "fazˈer"),
            ("estava", "estˌavæ"),
            ("estão", "estˌɐ̃ʊ̃"),
            ("tenho", "tˌeɲʊ"),
            ("grande", "ɡrˈɐ̃ŋdʒy"),
            ("trabalho", "trˌabˈaljʊ"),
            ("apenas", "ˌapˈenæs"),
            ("maria", "mˌaɾˈiæ"),
            ("21", "vˈiŋtʃyiˈũŋ"),
        ],
    );
}

#[test]
fn portuguese_portugal() {
    check(
        Lang::Pt,
        &[
            ("ainda", "ˌɐˈiŋdɐ"),
            ("todos", "tˈodʊʃ"),
            ("pessoas", "pˌɨsˈoɐʃ"),
            ("minha", "mˈiɲɐ"),
            ("sempre", "sˈeɪmpɹɨ"),
            ("governo", "ɡˌuvˈeɾənʊ"),
            ("grande", "ɡɹˈɐ̃ŋdɨ"),
            ("mundo", "mˈũŋdʊ"),
            ("21", "vˈiŋtɨiˈum"),
        ],
    );
}

#[test]
fn polish() {
    check(
        Lang::Pl,
        &[
            ("także", "tˈaɡʒɛ"),
            ("jeszcze", "jˈɛʃtʃɛ"),
            ("polski", "pˈɔlski"),
            ("teraz", "tˈɛras"),
            ("dzieci", "dʑˈɛtɕi"),
            ("wszystko", "fʃˈɨstkɔ"),
            ("którym", "ktˈurɨm"),
            ("dzień", "dʑˈɛɲ"),
            ("21", "dvadʑˈɛɕtɕajˈɛdɛn"),
        ],
    );
}

#[test]
fn russian() {
    // Compatible mode: the reference voice's symbols (ɭ, ʃ, tʃʲ, y, ʌ).
    check(
        Lang::Ru,
        &[
            ("молоко", "mʌɭʌkˈo"),
            ("хорошо", "xʌrʌʃˈo"),
            ("его", "jɪvˈo"),
            ("ещё", "jɪɕˈɵ"),
            ("сделать", "ʑdʲˈeɭʌtʲ"),
            ("вокзал", "vʌɡzˈɑɭ"),
            ("в школе", "f ʃkˈoɭʲi"),
            ("здравствуйте", "zdrˈɑstvujtʲi"),
            // A stress mark in the text is kept (моло́ко: a made-up stress).
            ("моло́ко", "mʌɭˈokʌ"),
        ],
    );
}

#[test]
fn russian_improved_mode() {
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Ru);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("молоко", "məɫɐkˈo"),
        ("сделать", "zʲdʲˈeɫətʲ"),
        ("улыбается", "ʊɫɨbˈajɪtsə"),
        ("солнце", "sˈontsɨ"),
        ("из дома", "ɪz dˈomə"),
        ("к другу", "ɡ drˈuɡʊ"),
        ("в школе", "f ʂkˈolʲɪ"),
        ("лёгкий", "lʲˈoxkʲɪj"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
}

#[test]
fn russian_stress_pack() {
    // The optional stress pack (CC BY-SA, data/packs): skipped when absent.
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/packs/stress-ru.ucd");
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Ru);
    opt.mode = uccharan::Mode::Improved;
    // Without the pack the default rule stresses Москве on its first vowel.
    assert_eq!(p.phonemize("Москве", &opt), "mˈoskvʲɪ");
    assert_eq!(p.load_pack(bytes).unwrap(), "stress-ru");
    assert_eq!(p.phonemize("Москве", &opt), "mɐskvʲˈe");
    // ё written as е is restored from the pack.
    assert_eq!(p.phonemize("елка", &opt), "jˈoɫkə");
    // The text's own stress mark wins.
    assert_eq!(p.phonemize("за́мок", &opt), "zˈamək");
    assert_eq!(p.phonemize("замо́к", &opt), "zɐmˈok");
}

#[test]
fn ukrainian() {
    // Compatible mode: the reference voice's symbols (t̪, β, iː, ɲ ʎ) and
    // its default stress on the second syllable from the end.
    check(
        Lang::Uk,
        &[
            ("молоко", "molˈoko"),
            ("в Києві", "f kɪjˈɛβiː"),
            ("життя", "ʒˈɪt̪t̪ja"),
            ("сміється", "smiːjˈɛtsja"),
            ("п'ять", "pjˈat"),
        ],
    );
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Uk);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("молоко", "mɔlɔkˈɔ"),
        ("в Києві", "u̯ kˈɪjeʋʲi"),
        ("життя", "ʒɪtʲːˈa"),
        ("з тобою", "s tɔbˈɔju"),
        ("сміється", "smʲijˈɛtsʲːɐ"),
        ("легко", "lˈɛxkɔ"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
    // The optional stress pack (CC BY-SA, data/packs): skipped when absent.
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/packs/stress-uk.ucd");
    if let Ok(bytes) = std::fs::read(path) {
        assert_eq!(p.phonemize("боротьба", &opt), "bɔrˈɔdʲbɐ");
        assert_eq!(p.load_pack(bytes).unwrap(), "stress-uk");
        assert_eq!(p.phonemize("боротьба", &opt), "bɔrɔdʲbˈa");
    }
}

#[test]
fn turkish() {
    check(
        Lang::Tr,
        &[
            ("mary'nin", "marjnˈɪn"),
            ("devam", "devˈam"),
            ("bugün", "buɡˈøn"),
            ("tom'a", "tomˈa"),
            ("bunun", "bunˈʊn"),
            ("şimdi", "ʃɪmdˈɪ"),
            ("önemli", "œnæmlˈɪ"),
            ("verdi", "vɛrdˈɪ"),
            ("21", "jirmˌibˈir"),
        ],
    );
}

#[test]
fn czech() {
    check(
        Lang::Cs,
        &[
            ("která", "ktˈeraː"),
            ("kvůli", "kvˈuːli"),
            ("velmi", "vˈelmi"),
            ("například", "nˈapr̝̊iːklat"),
            ("české", "tʃˈeskeː"),
            ("letech", "lˈetex"),
            ("navíc", "nˈaviːts"),
            ("tento", "tˈento"),
            ("21", "dvˈatsetjˈeden"),
        ],
    );
}

#[test]
fn swedish() {
    check(
        Lang::Sv,
        &[
            ("sedan", "sˈeːdan"),
            ("skulle", "skˌɵlə"),
            ("flera", "flˈeːra"),
            ("bland", "blˈand"),
            ("mellan", "mˈɛlan"),
            ("stora", "stˈuːra"),
            ("redan", "rˈeːdan"),
            ("huset", "hˈʉsət"),
            ("21", "ɕˌʉɡɔˈɛt"),
        ],
    );
}

#[test]
fn catalan() {
    check(
        Lang::Ca,
        &[
            ("aquesta", "əkˈɛstə"),
            ("segons", "səɣˈons"),
            ("sense", "sˈensə"),
            ("contra", "kˈontɾə"),
            ("altres", "ˈaltɾəs"),
            ("moment", "mumˈen"),
            ("milions", "miliˈons"),
            ("21", "bˌintiˈu"),
            ("el ben", "əl βˈen"),
        ],
    );
}

#[test]
fn romanian() {
    check(
        Lang::Ro,
        &[
            ("acest", "atʃˈest"),
            ("românia", "rˌomɨnˈia"),
            ("toate", "tˈɔate"),
            ("potrivit", "pˌotrivˈit"),
            ("fiind", "fiˈind"),
            ("putin", "putˈin"),
            ("persoane", "persˈɔane"),
            ("există", "eɡzˌistə"),
            ("21", "dˈouˌəzetʃʲʃiˈunu"),
        ],
    );
}

#[test]
fn hungarian() {
    check(
        Lang::Hu,
        &[
            ("három", "hˈaːrom"),
            ("egész", "ˈɛɡeːs"),
            ("saját", "ʃˈɑjaːt"),
            ("21", "hˈusonɛɟ"),
            ("1984", "ˈɛzɛr kilɛntssaːz ɲoltsvɑnneːɟ"),
            ("és százalék", "ˌeːʃ sˈaːzɑleːk"),
            // 2,000 as one word; from 10,000 one stress per group of digits.
            ("2024", "kˈeːtɛzɛr husonneːɟ"),
            ("15300", "tˈizɛnøt ɛzɛr hˈaːromsaːz"),
            (
                "1234567",
                "ˈɛɟmillioː kˈeːtsaːz hɑrmintsneːɟ ɛzɛr ˈøtsaːz hɑtvɑnheːt",
            ),
            // Secondary stress at the end of a clause, and the article before it.
            ("A város", "ˈɑ vˌaːroʃ"),
            ("Megjött a tavasz", "mˈɛɡjøtː ˌɑ tˈɑvɑs"),
        ],
    );
}

#[test]
fn finnish() {
    check(
        Lang::Fi,
        &[
            ("olisi", "ˌolɪsɪ"),
            ("venäjän", "vˈenæjæn"),
            ("aikana", "ˈaikana"),
            ("sillä", "sˈillæ"),
            ("kaksi", "kˈaksɪ"),
            ("prosenttia", "prˈosentːˌia"),
            ("suomessa", "sˈuomessa"),
            ("siihen", "sˈiːhen"),
            ("21", "kˌaksikymmentæˈyksi"),
        ],
    );
}

#[test]
fn norwegian() {
    check(
        Lang::Nb,
        &[
            ("første", "fˈœrʃta"),
            ("blant", "blˈɑnt"),
            ("mellom", "mˈɛlluːm"),
            ("mange", "mˈɑŋa"),
            ("drept", "drˈɛpt"),
            ("samme", "sˈɑmma"),
            ("største", "stˈœrʃta"),
            ("senere", "sˈeːneːra"),
            ("21", "ʂˈʉːaˈeːn"),
        ],
    );
}

#[test]
fn danish() {
    check(
        Lang::Da,
        &[
            ("bliver", "blˈʔiɐ̯"),
            ("havde", "hˈaðə"),
            ("noget", "nˈɒwð"),
            ("danske", "dˈanskə"),
            ("blandt", "blˈant"),
            ("tidligere", "tˈʔiðliˌʌʔʌ"),
            ("tilbage", "telbˈajə"),
            ("denne", "dˈεnə"),
            ("21", "ˈeːnʌtˈyːʔu"),
        ],
    );
}

#[test]
fn indonesian() {
    // Compatible mode: e is ɛ when stressed and ə when not, as the
    // reference voice says it; a prefix-like first syllable is unstressed.
    check(
        Lang::Id,
        &[
            ("rumah", "rˈumah"),
            ("dengan", "dˈɛŋan"),
            ("mereka", "mərˈɛka"),
            ("pengetahuan", "pəŋˌɛtahˈuan"),
            ("telah", "təlˈah"),
            ("bentuk", "bəntˈuk"),
            ("lainnya", "lˈaɪnɲa"),
            ("khusus", "xˈusus"),
            ("Djakarta", "dʒakˈarta"),
            ("25", "dˈuapˌuluhlˈima"),
            ("2024", "dˈua rˈibu dˈuapˌuluhˈəmpat"),
            ("sebelas", "sˈəbəlas"),
            ("Rp 15.000", "ˌɛrpˈe lˈimabəlas rˈibu"),
            ("Bapak pergi ke pasar.", "bˈapak pˈɛrɡi kə pˈasar."),
        ],
    );
}

#[test]
fn indonesian_improved() {
    // Improved mode: e is ə unless the word list has é; stress on the last
    // syllable when the penult has ə; final k is ʔ.
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Id);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("dengan", "dəŋˈan"),
        ("besar", "bəsˈar"),
        ("meja", "mˈedʒa"),
        ("mejanya", "medʒˈaɲa"),
        ("sendok", "sˈendoʔ"),
        ("sore", "sˈore"),
        ("pantai", "pˈantai̯"),
        ("laut", "lˈaut"),
        ("bapak", "bˈapaʔ"),
        ("pengetahuan", "pəŋətahˈuan"),
        ("ke-3", "kətˈiɡa"),
        ("Rp 15.000", "lˌimabəlˈas rˈibu rupˈiah"),
        ("dll.", "dan lˌain-lˈain."),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn malay() {
    // Compatible mode: e is a schwa that takes stress (the reference
    // voice's reading); final a is ə, i and u in a closed last syllable are
    // e and o, final k is ʔ, both modes.
    check(
        Lang::Ms,
        &[
            ("saya", "sˈajə"),
            ("besar", "bˈəsar"),
            ("meja", "mˈɛdʒə"),
            ("pukul", "pˈukol"),
            ("kecil", "kˈətʃel"),
            ("masuk", "mˈasoʔ"),
            ("adalah", "adˌəlah"),
            ("pertama", "pəɾrtˈamə"),
            ("8", "lˈapan"),
            ("25", "dˈuəpˌulohlˈimə"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Ms);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("besar", "bəsˈar"),
        ("meja", "mˈedʒə"),
        ("kecil", "kətʃˈel"),
        ("kereta", "kərˈetə"),
        ("RM12.50", "dˌuəbəlˈas rˈiŋɡet lˌiməpˈuloh sˈen"),
        ("ke-3", "kətˈiɡə"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn swahili() {
    // Penultimate stress, a syllabic m or n counting as a syllable, the
    // digraphs, prenasalised stops, and the counting numbers with na.
    check(
        Lang::Sw,
        &[
            ("habari", "habˈari"),
            ("mtu", "ˈm̩tu"),
            ("nchi", "ˈn̩tʃi"),
            ("ng'ombe", "ŋˈombe"),
            ("nyumba", "ɲˈumba"),
            ("dhahabu", "ðahˈabu"),
            ("lugha", "lˈuɣa"),
            ("maji", "mˈaɟi"),
            ("25", "ˌiʃirˈininatˈano"),
            ("101", "mˈia mˈoɟa na mˈoɟa"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Sw);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("mtoto", "m̩tˈoto"),
        ("mbwa", "ˈm̩bwa"),
        ("mbili", "mbˈili"),
        ("9:30", "sˈaa tˈatu na nˈusu"),
        ("KSh 500", "ʃilˈiŋɡi mˈia tˈano"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn tagalog() {
    // Stress and the final glottal stop from the word list and the accent
    // marks, the glottal stop of two vowels and of a hyphen, ng and mga,
    // Spanish names, English words read by American English, and numbers
    // with the linker. No reference voice: both modes read the same.
    let pairs = [
        ("salamat", "salˈamat"),
        ("hindi", "hindˈiʔ"),
        ("batà", "bˈataʔ"),
        ("hindî", "hindˈiʔ"),
        ("tao", "tˈaʔo"),
        ("mag-aral", "maɡʔˈaɾal"),
        ("ngayon", "ŋajˈon"),
        ("ng mga bata", "naŋ maŋa bˈataʔ"),
        ("ako'y", "akˈoj"),
        ("Jose", "hosˈɛ"),
        ("Quezon", "kˈɛson"),
        ("tsinelas", "tʃinˈɛlas"),
        ("Jonathan", "dʒˈɑːnəθən"),
        ("3 aso", "tatlˈoŋ ˈaso"),
        ("₱50", "siŋkuwˈɛnta pˈɛsos"),
    ];
    check(Lang::Tl, &pairs);
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Tl);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in pairs {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
    for tag in ["tgl", "fil", "tl-ph", "fil-ph", "filipino", "tagalog"] {
        assert_eq!(Lang::parse(tag), Some(Lang::Tl), "{tag}");
    }
}

#[test]
fn georgian() {
    // Mkhedruli letters, the three series of stops, initial stress with
    // secondary stress on every other syllable, never on the last; the
    // reference voice's ə in some r clusters; vigesimal numbers.
    check(
        Lang::Ka,
        &[
            ("გამარჯობა", "ɡˈamardʒˌoba"),
            ("საქართველო", "sˈakʰartʰvˌelo"),
            ("წყალი", "tsqˈali"),
            ("ჭამა", "cˈama"),
            ("ჩიტი", "tʃˈiti"),
            ("მკვლევარი", "mkvlˈevari"),
            ("გრძნობა", "ɡrədznˈoba"),
            ("გრძელი", "ɡrdzˈeli"),
            ("ᲡᲐᲥᲐᲠᲗᲕᲔᲚᲝ", "sˈakʰartʰvˌelo"),
            ("21", "ˈotsʰdaˈertʰi"),
            ("40", "ˈormotsi"),
            ("1999", "ˈatʰas tsʰxrˈaas ˈotʰxmotsdatsʰxrˈameti"),
            ("XXI საუკუნე", "mˈesame ˈotsʰdaˈertʰi sˈaukˌune"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Ka);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("წყალი", "tsʼqʼˈali"),
        ("ჭიქა", "tʃʼˈikʰa"),
        ("ჩიტი", "tʃʰˈitʼi"),
        ("ღვინო ხე", "ʁvˈino χˈe"),
        ("გრძნობა", "ɡrdznˈoba"),
        ("XXI საუკუნე", "ˈotsʰdamˌeertʰe sˈaukʼˌune"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn kazakh() {
    // Compatible mode: the reference voice's letters (у w, и əj, ы an ə
    // that never takes stress, ғ ʀ), stress on the vowel before the first ə
    // or the last vowel, none when the first vowel is ə; its number words;
    // Latin letters inside a word glued to it.
    check(
        Lang::Kk,
        &[
            ("балалар", "bɑɫɑɫˈɑɾ"),
            ("сәлем", "sælˈem"),
            ("машина", "mˈɑʃəjnɑ"),
            ("қызмет", "qəzmet"),
            ("оқу", "ˈoqw"),
            ("ғалым", "ʀˈɑɫəm"),
            ("21", "ʒəjərmˈɑbˈɪr"),
            ("1999", "bˈɪr mˈəŋ tˈoʀəzʒˈuz toqsˈɑntˈoʀəz"),
            ("5-ке", "bˈeskˈe"),
            ("тiлiн", "təˈaɪɫəˈaɪnə"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Kk);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("қызмет", "qəzmˈet"),
        ("оқу", "woqˈʊw"),
        ("келу", "kelˈɪw"),
        ("ғалым", "ʁɑɫˈəm"),
        ("тiлiн", "tɪlˈɪn"),
        ("5-ке", "beskˈe"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn welsh() {
    // Digraphs, the two values of y, w as a vowel, penultimate stress and
    // vowel length, diphthongs; the reference voice's decimal numbers.
    check(
        Lang::Cy,
        &[
            ("mab", "mˈɑːb"),
            ("llyn", "ɬˈøn"),
            ("mynydd", "mˈʌnøð"),
            ("Cymru", "kˈʌmrø"),
            ("rhif", "hrˈiːv"),
            ("gwlad", "ɡwəlˈɑːd"),
            ("chwech", "xwˈeːç"),
            ("bwyd", "bˈuɨd"),
            ("21", "dˈaɨðˌeːɡˈøn"),
            ("300", "trˈiːxˌant"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Cy);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("rhif", "r̥ˈiːv"),
        ("mynydd", "mˈənɨð"),
        ("chwech", "χwˈeːχ"),
        ("tywydd", "tˈəwɨð"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn luxembourgish() {
    // The reference voice's notation and penultimate stress; the
    // diphthongs, ch after back and front vowels, final devoicing.
    check(
        Lang::Lb,
        &[
            ("Haus", "hˈæːʊs"),
            ("Zäit", "ʦˈæːɪt"),
            ("Buch", "bˈuX"),
            ("Kand", "kˈɑnt"),
            ("Nuecht", "nˈuəɕt"),
            ("kënnen", "kˈənən"),
            ("Telefon", "təlˈəfon"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Lb);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("Telefon", "tˈələfon"),
        ("Buch", "bˈuχ"),
        ("Bréif", "bʁˈəɪf"),
        ("Informatioun", "ˌinfoʁmaːsjˈəʊn"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

/// Roman numerals and short capitals follow each voice in compatible mode:
/// cardinals (Spanish, Portuguese, Czech), "römisch" and "romain" (German,
/// French), ordinals (Italian, Danish), or letters (Swedish, Dutch, Finnish
/// with the main stress first, Turkish with its dotless I).
#[test]
fn greek() {
    check(
        Lang::El,
        &[
            // Stress from the tonos; κ γ χ palatal before front vowels.
            ("καλημέρα", "kˌalimˈera"),
            ("γυναίκα", "jinˈeka"),
            ("χέρι", "çˈeri"),
            // Digraphs: ευ before a voiceless sound, μπ ντ γκ, τσ.
            ("ευχαριστώ", "ˌefxaristˈo"),
            ("ευρώ", "evrˈo"),
            ("μπορούν", "borˈun"),
            ("κοντά", "kodˈa"),
            ("συγκεκριμένο", "sˌiŋɡekrimˈeno"),
            ("τσέπη", "tsˈepi"),
            // Synizesis after λ ν, a diaeresis, final ς.
            ("τα χρόνια", "ta xrˈoɲa"),
            ("χιλιάδες", "çiʎˈaðes"),
            ("ευρωπαϊκή", "ˌevropaɪcˈi"),
            // Clause: elision, final ν before a stop, s before a voiced sound.
            ("να αλλάξει", "n alˈaksi"),
            ("στην Πάτρα", "stim bˈatra"),
            ("της μητέρας", "tiz mitˈeras"),
            (
                "Η Αθήνα είναι η πρωτεύουσα της Ελλάδας.",
                "i aθˈina ˌine i protˈevusˌa tis elˈaðas.",
            ),
            // Numbers: tens and units as one word, feminine thousands.
            ("1945", "çˈiʎa ˌeɲakˈoʂa sarˌandapˈente"),
            ("27", "ˌikosˌieptˈa"),
            ("3.500", "trˈis çiʎˈaðes pˌendakˈoʂa"),
            // Polytonic and decomposed letters.
            ("ἐστὶ", "estˈi"),
            ("Αθη\u{301}να", "aθˈina"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::El);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("γυναίκα και παιδιά", "ʝinˈeka ce peðʝˈa"),
        ("κόσμος", "kˈozmos"),
        ("12,50 €", "ðˈoðekˌa evrˈo ce penˈinda leptˈa"),
        ("21.000", "ˌikosˌimˈia çiʎˈaðes"),
        ("ΗΠΑ", "ˈipa"),
    ] {
        assert_eq!(p.phonemize(text, &o), want, "{text}");
    }
}

#[test]
fn vietnamese() {
    check(
        Lang::Vi,
        &[
            // The six tones, written after the nucleus as the voice writes
            // them (ngang none, huyền 2, sắc ɜ, hỏi 4, ngã 5, nặng 6).
            ("ba", "bˈaː"),
            ("bà", "bˈaː2"),
            ("bá", "bˈaːɜ"),
            ("bả", "bˈaː4"),
            ("bã", "bˈaː5"),
            ("bạ", "bˈaː6"),
            (
                "Tiếng Việt có sáu thanh điệu.",
                "t̪ˈiɛɜŋ vˈiɛ6t̪ kˈɔɜ sˈaɜw tˈe-ɲ ɗˈiɛ6w.",
            ),
            // Initial and final clusters, medial w, diphthongs.
            ("người", "ŋˈyə2j"),
            ("nghiêng", "ŋˈiɛŋ"),
            ("quốc", "kˈuəɜc"),
            ("khuya", "xwˈiə"),
            ("chuyện", "tʃwˈiɛ6n"),
            ("trường", "tʃˈyə2ŋ"),
            ("giếng", "zˈiɛɜŋ"),
            ("học", "hˈɔ6k"),
            ("sách", "sˈe-ɜc"),
            // Function words with weaker stress.
            ("và", "vˌaː2"),
            // Words of other languages are read by English, capitals spelled.
            ("TV", "tˌevˈe"),
            // Numbers: mốt, lăm, linh, ngàn and không trăm as the voice says them.
            ("21", "hˈaːɪ mˈyə7j mˈoɜt̪"),
            ("105", "mˈo6t̪tʃˈam lˌiɲ nˈam"),
            // Combining tone marks.
            ("Vie\u{323}\u{302}t", "vˈiɛ6t̪"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Vi);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("người", "ŋˈɨə˨˩j"),
        ("Tiếng Việt", "tˈiə˨˦ŋ vˈiə˨˩ʔt"),
        ("sách", "sˈɛ˨˦c"),
        ("2025", "hˈaː˧j ŋˈi˨˩n xˌo˧ŋ cˈa˧m hˈaː˧j mˈɨə˧j lˈa˧m"),
    ] {
        assert_eq!(p.phonemize(text, &o), want, "{text}");
    }
    // The Southern variant.
    check(
        Lang::ViSouth,
        &[("trời", "cˈə-2"), ("tin", "t̪ˈəŋ"), ("một", "mˈo6kh")],
    );
}

#[test]
fn roman_numerals_and_capitals() {
    check(
        Lang::Es,
        &[
            ("Carlos IV fue rey", "kˈaɾlos kwˈatɾo fwˈe rˈeɪ"),
            ("el plan B es mejor", "el plˈam bˈe ˈes mexˈoɾ"),
        ],
    );
    check(
        Lang::De,
        &[
            ("Ludwig XIV war da", "lˈʊdvɪç rˌøːmɪʃ fˈɪɾtseːn vɑːɾ dˈɑː"),
            ("die USA sind groß", "diː ˌuːˌɛsˈɑː zɪnt ɡɾˈoːs"),
        ],
    );
    check(
        Lang::Fr,
        &[
            ("Louis XIV est roi", "lwˈi katɔʁz ʁomˈɛ̃ ɛ ʁwˈa"),
            ("le roi VIII dort", "lə- ʁwˈa yi ʁomˈɛ̃ dˈɔʁ"),
        ],
    );
    check(
        Lang::It,
        &[
            (
                "papa Giovanni XXIII parla",
                "pˈapa dʒovˈannɪ vˈentɪtreˈɛzimo pˈarla",
            ),
            ("nel XIX secolo", "nel ditʃannovˈɛzimo sˈɛkolo"),
        ],
    );
    check(
        Lang::Da,
        &[("Christian IV var konge", "kʁˈʔistʔiˌan fjˈeʌ ʋɑ kˈʔʌŋə")],
    );
    check(
        Lang::Pt,
        &[("o século XIX foi longo", "ʊ sˈɛkulʊ dˌɨzɐnˈɔvɨ foɪ lˈoŋɡʊ")],
    );
    check(
        Lang::Cs,
        &[("Karel IV byl král", "kˈarel tʃtˈir̝i bil krˈaːl")],
    );
    check(
        Lang::Sv,
        &[("Karl XII var kung", "kˈarl ˌɛksˌiːˈiː vɑːr kˈɵŋ")],
    );
    check(
        Lang::Nl,
        &[("Willem II was koning", "ʋˈɪləm ˌiːˈiː ʋˈɑs kˈoːnɪŋ")],
    );
    check(Lang::Fi, &[("karl XI tak", "kˈarl ˈæksˌiː tˈak")]);
    check(Lang::Tr, &[("karl II tak", "kˈarl ˌɯˈɯ tˈak")]);
    // Improved mode reads the numeral as a number everywhere.
    let p = Phonemizer::new();
    let improved = |lang, text| {
        let mut o = Options::new(lang);
        o.mode = uccharan::Mode::Improved;
        p.phonemize(text, &o)
    };
    assert_eq!(
        improved(Lang::Sv, "Karl XII var kung"),
        "kˈarl tˈɔlv vɑːr kˈɵŋ"
    );
    assert_eq!(
        improved(Lang::Fr, "Louis XIV est roi"),
        "lwˈi katˈɔʁz ɛ ʁwˈa"
    );
    // IV is four, not five; XIIII and IL are not numerals.
    assert_eq!(improved(Lang::Es, "IV"), improved(Lang::Es, "4"));
    assert_ne!(improved(Lang::Es, "IL"), improved(Lang::Es, "49"));
}

/// Letters of other alphabets in names are read as their base letters, as
/// the reference voices read them, instead of passing into the phonemes.
#[test]
fn letters_of_other_alphabets() {
    check(Lang::Es, &[("Łódź", "lˈoðθ"), ("Erdoğan", "eɾðˈoɣan")]);
    check(Lang::Fi, &[("Łódź", "lˈodts"), ("Dvořák", "dvˈorak")]);
    check(Lang::Ro, &[("Erdoğan", "ˌerdoɡˈan"), ("Łódź", "lˈodz")]);
    let p = Phonemizer::new();
    let names = "Erdoğan Łódź Dvořák Gödel Ærø Øresund Şahin Ångström Ñandú Mõisaküla Straße Þór";
    // (æ and ø are also IPA symbols: not checked.)
    let foreign = "ğłźřöşåñúõüßþ";
    for l in [
        Lang::Es,
        Lang::Fr,
        Lang::Ro,
        Lang::Fi,
        Lang::Pt,
        Lang::PtBr,
        Lang::It,
        Lang::Ca,
        Lang::Nl,
        Lang::Cs,
        Lang::Sv,
    ] {
        let got = p.phonemize(names, &Options::new(l));
        assert!(
            !got.chars().any(|c| foreign.contains(c)),
            "{}: {got}",
            l.tag()
        );
    }
    // A letter the language has keeps its own reading.
    check(Lang::Pl, &[("Łódź", "wˈutɕ")]);
    check(Lang::Tr, &[("Erdoğan", "ɛrdoːˈan")]);
}

/// Currency signs are read where they stand, as the reference voices read
/// them; Spanish reads the comma as the decimal sign.
#[test]
fn currency_signs_and_decimal_comma() {
    check(Lang::De, &[("x 5 € x", "ˈɪks fˈʏnf ˈɔøroː ˈɪks")]);
    check(Lang::Fr, &[("x $5 x", "ˈiks dɔlˈaʁ sˈɛ̃k ˈiks")]);
    check(
        Lang::Es,
        &[
            ("Tengo 3,5 kilos.", "tˈɛŋɡo tɾˈes koma θˈinko kˈilos."),
            ("Tengo 1.000 kilos.", "tˈɛŋɡo mˈil kˈilos."),
        ],
    );
    // Improved mode: the amount first, and "1 500" as one number.
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::De);
    o.mode = uccharan::Mode::Improved;
    assert_eq!(p.phonemize("€5", &o), p.phonemize("5 €", &o));
    o.lang = Lang::Es;
    assert_eq!(p.phonemize("1 500", &o), p.phonemize("1500", &o));
}

#[test]
fn latvian() {
    // Initial stress, long vowels with macrons, ķ ģ ļ ņ, o as uo, the open
    // ē before a back vowel, and the reference voice's habits in compatible
    // mode (doubled l, velar n before d, syllabic m, z- before v).
    check(
        Lang::Lv,
        &[
            ("māja", "mˈaːja"),
            ("ķēniņš", "cˈeːniɲʃ"),
            ("ģimene", "ɟˈimene"),
            ("ļoti", "ʎˈuoti"),
            ("varētu", "ʋˈaræːtu"),
            ("cilvēks", "t͡sˈillʋæːks"),
            ("gandrīz", "ɡˈaŋdriːz"),
            ("pirms", "pˈirm̩s"),
            ("uzvarēt", "ˈuz-ʋareːt"),
            ("vairāk", "ʋˈairaːːk"),
            ("25", "dˈiʋdesmit pˈiet͡si"),
            ("101", "sˈimt͡s ʋˈiens"),
            ("2024", "dˈiʋi tˈuːkstuoːʃi dˈiʋdesmit t͡ʃˈetri"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Lv);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("cilvēks", "t͡sˈilʋæːks"),
        ("gandrīz", "ɡˈandriːz"),
        ("uzvarēt", "ˈuzʋareːt"),
        (
            "1998. gadā",
            "tˈuːkstuoʃ dˈeʋiɲsimt dˈeʋiɲdesmit ˈastuotajaː ɡˈadaː",
        ),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn serbian() {
    // Compatible mode: the reference voice's reduced unstressed vowels,
    // secondary stress on the third syllable, voicing across words; the
    // same reading for Cyrillic and Latin.
    check(
        Lang::Sr,
        &[
            ("Добар дан", "dˈobɑr dˈan"),
            ("Dobar dan", "dˈobɑr dˈan"),
            ("Ђорђе једе џем", "dʑˈordʑɛ jˈedɛ dʒˈɛm"),
            ("љубав и њива", "ʎˈubɐv ɪ ɲˈivɐ"),
            ("покушајима", "pˈokʊʃˌɑjɪmɐ"),
            ("уз тебе", "ˈus tˈɛbɛ"),
            ("хлеб", "xlˈɛb"),
        ],
    );
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Sr);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("Добар дан", "dˈobar dˈan"),
        ("crn prst", "tsˈr̩n pˈr̩st"),
        ("Србија", "sˈr̩bija"),
        ("политика", "polˈitika"),
        ("istorija", "istˈorija"),
        ("kultura", "kultˈura"),
        ("gospodin", "ɡospˈodin"),
        ("banka", "bˈaŋka"),
        ("hvala", "xvˈala"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
}

#[test]
fn croatian() {
    // Compatible mode: the reference voice's æ for unstressed a and its
    // tap after a consonant; improved mode with ijekavian forms.
    check(
        Lang::Hr,
        &[
            ("Dobar dan", "dˈobɑr dˈan"),
            ("pravi", "pɾˈavɪ"),
            ("vrijeme", "vɾˈijemɛ"),
            ("Hvala ti", "xvˈalæ tˈi"),
            ("otac živi", "ˈotædʑ ʒˈivɪ"),
        ],
    );
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Hr);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("vrijeme", "vrˈijeme"),
        ("Hrvatska", "xˈr̩vatska"),
        ("ljepota", "ʎepˈota"),
        ("banka", "bˈaŋka"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
}

#[test]
fn bosnian() {
    // Serbian's rules with the Croatian voice's habits; both alphabets.
    check(
        Lang::Bs,
        &[
            ("Добар дан", "dˈobɑr dˈan"),
            ("Dobar dan", "dˈobɑr dˈan"),
            ("šta radiš", "ʃtæ ɾˈadɪʃ"),
        ],
    );
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Bs);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("Сарајево", "sˈarajevo"),
        ("ljepota", "ʎepˈota"),
        ("Evropa", "evrˈopa"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
}

#[test]
fn lithuanian() {
    // Penultimate stress by default with the listed words, palatalisation
    // before front vowels and a soft i, ia as e, the ogonek vowels long, and
    // the reference voice's numbers (tens and units as one word, tūkstantis
    // after a count ending in 1).
    check(
        Lang::Lt,
        &[
            ("labas", "l̩ˈabas"),
            ("žmonių", "ʒmˈoːnʲʲuː"),
            ("kurią", "kˈurʲaː"),
            ("tačiau", "tatɕˈeu"),
            ("buvo", "bˈuvoː"),
            ("reikia", "rʲeˈɪkʲe"),
            ("šiaurės", "ɕeˈurʲees"),
            ("21", "dvʲˈɪdʲeɕimtvʲˈienas"),
            ("22000", "dvʲˈɪdʲeɕimtdu tˈuːkstantɕei"),
            ("101", "ɕimtas vʲˈienas"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Lt);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("vanduo", "vandˈuo"),
        ("informacijos", "infoːrmˈatsʲijoːs"),
        ("dažnai", "daʒnˈai"),
    ] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn slovak() {
    // Compatible mode: the reference voice's w, prepositions said with a
    // short next word, ô and ie; improved mode with u̯, the rising
    // diphthongs and voicing before a vowel across words.
    check(
        Lang::Sk,
        &[
            ("na stole", "nˈastole"),
            ("dievča", "dʲiˈewtʃa"),
            ("mäso", "mˈeso"),
            ("krv", "kˈr̩w"),
        ],
    );
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Sk);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("dievča", "dʲˈi̯eu̯tʃa"),
        ("kôň", "kˈu̯oɲ"),
        ("brat otca", "brˈad ˈottsa"),
        ("politika", "pˈolitˌika"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
}

#[test]
fn slovenian() {
    // Compatible mode: the reference voice's long stressed vowels, its open
    // o before another o, ə in sem, w and the fused v and z; improved mode
    // with the stress list and u̯.
    check(
        Lang::Sl,
        &[
            (
                "Naučila sem se francosko.",
                "nawtʃˈiːla səm sˈeː frantsˈɔːskɔ.",
            ),
            ("v hiši", "uxˈiːʃi"),
            ("z mano", "zmˈaːnɔ"),
            ("volk", "ʋˈoːwk"),
        ],
    );
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Sl);
    opt.mode = uccharan::Mode::Improved;
    for (text, want) in [
        ("otrok", "ɔtrˈɔːk"),
        ("govorim", "ɡɔʋɔrˈiːm"),
        ("volk", "ʋˈoːu̯k"),
        ("dober", "dˈoːbər"),
    ] {
        let got = uccharan::profile::nfd(&p.phonemize(text, &opt));
        assert_eq!(got, uccharan::profile::nfd(want), "{text}");
    }
}

#[test]
fn estonian() {
    // Initial stress, õ ä ö ü, the reference voice's quantity marks (an
    // overlong monosyllable, a long stop after a long vowel or diphthong,
    // the lax vowel of a Q1 word's second syllable), its ^ and secondary
    // stress, and its numbers.
    check(
        Lang::Et,
        &[
            ("tere", "tˈerɛ"),
            ("õun", "ˈɵun"),
            ("käsi", "kˈæs^ɪ"),
            ("kasutada", "kˈasʊtˌada"),
            ("saab", "sˈaaːb"),
            ("näiteks", "nˈæitːeks"),
            ("21", "kˈaks kˌymmendˈykːs"),
            ("101", "sˌadɑ ˈykːs"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Et);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [("kool", "kˈoːːl"), ("saata", "sˈaːtːa"), ("käsi", "kˈæsi")] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

#[test]
fn icelandic() {
    // Initial stress, long vowels before one consonant, preaspiration, ll
    // and nn, voiceless sonorants (the reference voice's #), palatal k and
    // g, f and g between vowels, the epenthetic ə before r, and numbers in
    // the counting forms with og.
    check(
        Lang::Is,
        &[
            ("til", "tˈɪːl#"),
            ("fólk", "fˈoʊl#ɡ"),
            ("ekki", "ˈɛhɟɪ"),
            ("einn", "ˈeɪdn"),
            ("frá", "fərˈaʊː"),
            ("allt", "ˈatl#d"),
            ("hafa", "hˈaːʋa"),
            ("kemur", "cˈɛːmyr"),
            ("21", "tˈyhdyɣˌyɔːɣˈeɪdn"),
        ],
    );
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Is);
    o.mode = uccharan::Mode::Improved;
    for (text, want) in [("til", "tˈɪːl̥"), ("fólk", "fˈoʊl̥ɡ"), ("frá", "frˈaʊː")] {
        assert_eq!(
            uccharan::profile::nfd(&p.phonemize(text, &o)),
            uccharan::profile::nfd(want),
            "{text}"
        );
    }
}

/// The `kokoro` profile for the languages Kokoro reads through espeak-ng:
/// each language's affricates, diphthongs and geminates renamed with misaki's
/// table, punctuation where it is written.
#[test]
fn kokoro_profile_renames_units_as_misaki_does() {
    use uccharan::profile::Profile;
    let p = Phonemizer::new();
    for (lang, text, want) in [
        (
            Lang::It,
            "Ciao, questa pizza è buonissima, grazie ragazzi.",
            "ʧˈao, kwˌesta pˈiʦːa e bʊonˈiSima, ɡrˈaʦje raɡˈaʦːɪ.",
        ),
        (
            Lang::PtBr,
            "Olá, tudo bem? Não sei, mas acho que sim.",
            "olˈa, tˈudʊ bˈAŋ? nˌɐ\u{303}ʊ\u{303} sˈA, maz ˈaʃʊ ky sˈiŋ.",
        ),
        (
            Lang::Es,
            "¡Hola, mundo! El niño llegó (muchas gracias).",
            "ˈola, mˈundo! el nˈiɲo ʎeɣˈo (mˈuʧas ɣɾˈaθjas).",
        ),
        (
            Lang::Fr,
            "Bonjour, j'utilise Windows et un «chien» brun.",
            "bɔ\u{303}ʒˈuʁ, ʒytilˈiz wˈɪndQz e ˈœ\u{303} “ʃjˈɛ\u{303}” bʁˈœ\u{303}.",
        ),
    ] {
        let got = p.render(text, &Options::new(lang), Profile::Kokoro, true);
        assert_eq!(got, want, "{}", lang.tag());
        assert!(uccharan::profile::unmapped(&got, Profile::Kokoro).is_empty());
    }
    // Hindi keeps espeak-ng's symbols; an English word inside it gets Kokoro's.
    let hi = Options::new(Lang::Hi);
    assert_eq!(
        p.render("नमस्ते दुनिया, आप कैसे हैं?", &hi, Profile::Kokoro, true),
        "nəmˈʌsteː dˈʊnɪjˌaː, ˌaːp kˈɛːseː hɛ\u{303}?"
    );
}

#[test]
fn norwegian_and_danish_improved_mode() {
    let p = Phonemizer::new();
    let mut opt = Options::new(Lang::Nb);
    assert_eq!(p.phonemize("ikke kirke", &opt), "ˌɪkːa xˈɪrka");
    opt.mode = uccharan::Mode::Improved;
    assert_eq!(p.phonemize("ikke kirke", &opt), "ɪkə çˈɪrkə");
    assert_eq!(p.phonemize("25 skole", &opt), "çˈʉːəfˈɛm skˈuːlə");
    let mut opt = Options::new(Lang::Da);
    assert!(p.phonemize("fotosyntese", &opt).contains('ʔ'));
    opt.mode = uccharan::Mode::Improved;
    let said = p.phonemize("fotosyntese", &opt);
    assert!(!said.contains(['ʔ', '?']), "{said}");
}
