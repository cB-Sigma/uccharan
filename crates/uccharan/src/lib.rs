//! # uccharan
//!
//! Text-to-phoneme conversion (G2P) for neural text-to-speech, written from
//! scratch under the Apache-2.0 licence. It produces the phoneme streams that
//! espeak-trained voices expect (Piper, Kokoro, Kitten TTS, Matcha-TTS,
//! sherpa-onnx) for en-US, en-GB and Hindi, including code-mixed
//! Hindi + English.
//!
//! ```
//! use uccharan::{Lang, Options, Phonemizer};
//!
//! let p = Phonemizer::new();
//! let ipa = p.phonemize("Hello, world.", &Options::new(Lang::EnUs));
//! assert_eq!(ipa, "həlˈoʊ, wˈɜːld.");
//! ```
//!
//! The pipeline is: segment → normalise → per-token language routing →
//! lexicon / morphology / letter-to-sound → clause-level pass → render to a
//! [`profile`]. See `docs/architecture.md` in the repository.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod african;
pub mod ar;
pub mod bho;
pub mod brx;
pub mod compose;
pub mod cyr;
pub mod data;
pub mod doi;
pub mod en;
pub mod fa;
pub mod gnorm;
pub mod he;
pub mod hi;
pub mod indic;
pub mod ipa;
pub mod ja;
pub mod kaithi;
pub mod kk;
pub mod known;
pub mod ko;
pub mod kokoro;
pub mod ks;
pub mod langdef;
pub mod latin;
pub mod lex2;
pub mod minijson;
pub mod mni;
pub mod model;
pub mod names;
pub mod norm;
pub mod normalize_api;
mod pa;
pub mod packs;
pub mod profile;
pub mod rbnf;
pub mod respell;
pub mod rules;
pub mod sat;
mod scale;
pub mod sh;
pub mod soundalike;
pub mod spoken;
pub mod text;
pub mod th;
pub mod tl;
pub mod translit;
pub mod vi;
pub mod wiki;
pub mod wordlist;
pub mod zh;

use data::{Data, DataError};
pub use text::Terminator;

/// Declares the languages: enum variant, canonical tag, other accepted
/// names, script, and the language file for data-driven languages.
macro_rules! languages {
    ($( $(#[$doc:meta])* $v:ident $tag:literal [$($alias:literal),*] $script:expr, $file:expr; )*) => {
        /// Languages (and accents) with a front end.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Lang {
            $( $(#[$doc])* $v, )*
        }

        /// Number of [`Lang`] values.
        pub const LANGS: usize = [$($tag),*].len();

        impl Lang {
            /// All languages.
            pub const ALL: [Lang; LANGS] = [$(Lang::$v),*];

            /// Parse a language tag or an espeak voice name.
            pub fn parse(s: &str) -> Option<Lang> {
                let s = s.to_ascii_lowercase().replace('_', "-");
                match s.as_str() {
                    $( $tag $(| $alias)* => Some(Lang::$v), )*
                    _ => None,
                }
            }

            /// Canonical tag.
            pub fn tag(self) -> &'static str {
                match self { $( Lang::$v => $tag, )* }
            }

            /// The writing system the language is read from.
            pub fn script(self) -> text::Script {
                match self { $( Lang::$v => $script, )* }
            }

            fn file(self) -> Option<&'static str> {
                match self { $( Lang::$v => $file, )* }
            }
        }
    };
}

use text::Script::{Brahmic, Cyrillic, Devanagari, Georgian, Greek, Han, Latin};

languages! {
    /// General American English (espeak voice `en-us`).
    EnUs "en-us" ["en", "a"] Latin, None;
    /// British English, Received Pronunciation (espeak voice `en-gb-x-rp`).
    EnGb "en-gb" ["en-gb-x-rp", "en-uk", "b"] Latin, None;
    /// Hindi in Devanagari (espeak voice `hi`).
    Hi "hi" ["hi-in", "h", "hin"] Devanagari, None;
    /// Bengali (espeak voice `bn`).
    Bn "bn" ["bn-in", "bn-bd", "ben"] Brahmic(0x0980), Some(include_str!("../lang/bn.lang"));
    /// Marathi in Devanagari (espeak voice `mr`).
    Mr "mr" ["mr-in", "mar"] Devanagari, Some(include_str!("../lang/mr.lang"));
    /// Telugu (espeak voice `te`).
    Te "te" ["te-in", "tel"] Brahmic(0x0c00), Some(include_str!("../lang/te.lang"));
    /// Nepali (espeak voice `ne`).
    Ne "ne" ["ne-np", "nep"] Devanagari, Some(include_str!("../lang/ne.lang"));
    /// Kannada (espeak voice `kn`).
    Kn "kn" ["kn-in", "kan"] Brahmic(0x0c80), Some(include_str!("../lang/kn.lang"));
    /// Tamil (espeak voice `ta`).
    Ta "ta" ["ta-in", "tam"] Brahmic(0x0b80), Some(include_str!("../lang/ta.lang"));
    /// Malayalam (espeak voice `ml`).
    Ml "ml" ["ml-in", "mal"] Brahmic(0x0d00), Some(include_str!("../lang/ml.lang"));
    /// Assamese (espeak voice `as`).
    As "as" ["as-in", "asm"] Brahmic(0x0980), Some(include_str!("../lang/as.lang"));
    /// Gujarati (espeak voice `gu`).
    Gu "gu" ["gu-in", "guj"] Brahmic(0x0a80), Some(include_str!("../lang/gu.lang"));
    /// Odia (espeak voice `or`).
    Or "or" ["or-in", "ori", "ory", "odia", "oriya"] Brahmic(0x0b00), Some(include_str!("../lang/or.lang"));
    /// Konkani in Devanagari (espeak voice `kok`).
    Kok "kok" ["kok-in", "gom", "konkani"] Devanagari, Some(include_str!("../lang/kok.lang"));
    /// Sinhala (espeak voice `si`).
    Si "si" ["si-lk", "sin", "sinhala"] Brahmic(0x0d80), Some(include_str!("../lang/si.lang"));
    /// Sanskrit in Devanagari (no espeak voice: compatible mode is the `hi` reading).
    Sa "sa" ["sa-in", "san", "sanskrit"] Devanagari, Some(include_str!("../lang/sa.lang"));
    /// Urdu in Perso-Arabic script (espeak voice `ur`).
    Ur "ur" ["ur-pk", "ur-in", "urd", "urdu"] Brahmic(0x0600), Some(include_str!("../lang/ur.lang"));
    /// Sindhi in Perso-Arabic script (espeak voice `sd`).
    Sd "sd" ["sd-pk", "snd", "sindhi"] Brahmic(0x0600), Some(include_str!("../lang/sd.lang"));
    /// Punjabi in Gurmukhi (espeak voice `pa`).
    Pa "pa" ["pa-in", "pan", "pa-guru"] Brahmic(0x0a00), Some(include_str!("../lang/pa.lang"));
    /// Bhojpuri in Devanagari or Kaithi (no espeak voice: compatible mode is the `hi` reading).
    Bho "bho" ["bho-in", "bhojpuri"] Devanagari, None;
    /// Maithili in Devanagari or Kaithi (no espeak voice: compatible mode is the `hi` reading).
    Mai "mai" ["mai-in", "maithili"] Devanagari, None;
    /// Magahi in Devanagari or Kaithi (no espeak voice: compatible mode is the `hi` reading).
    Mag "mag" ["mag-in", "magahi"] Devanagari, None;
    /// Dogri in Devanagari (no espeak voice: compatible mode is the `hi` reading).
    Doi "doi" ["doi-in", "dgo", "dogri"] Devanagari, Some(include_str!("../lang/doi.lang"));
    /// Bodo (Boro) in Devanagari (no espeak voice: compatible mode is the `hi` reading).
    Brx "brx" ["brx-in", "bodo", "boro"] Devanagari, Some(include_str!("../lang/brx.lang"));
    /// Santali in Ol Chiki (no espeak voice, and espeak-ng cannot read the
    /// script: both modes give the improved reading).
    Sat "sat" ["sat-in", "sat-olck", "santali"] Brahmic(0x1c00), Some(include_str!("../lang/sat.lang"));
    /// Manipuri (Meitei) in Meetei Mayek or Bengali script (no espeak voice,
    /// and espeak-ng cannot read Meetei Mayek: both modes give the improved
    /// reading).
    Mni "mni" ["mni-in", "mni-mtei", "mni-beng", "manipuri", "meitei", "meetei"] Brahmic(0xabc0), Some(include_str!("../lang/mni.lang"));
    /// Kashmiri in Perso-Arabic script or Devanagari (no espeak voice: both
    /// modes give the improved reading).
    Ks "ks" ["ks-in", "ks-arab", "ks-deva", "kas", "kashmiri", "koshur"] Brahmic(0x0600), Some(include_str!("../lang/ks.lang"));
    /// Persian (Iran) in Perso-Arabic script (espeak voice `fa`).
    Fa "fa" ["fa-ir", "fas", "per", "pes", "persian", "farsi"] Brahmic(0x0600), Some(include_str!("../lang/fa.lang"));
    /// Spanish (espeak voice `es`).
    Es "es" ["es-es", "spa", "spanish"] Latin, Some(include_str!("../lang/es.lang"));
    /// German (espeak voice `de`).
    De "de" ["de-de", "deu", "ger", "german"] Latin, Some(include_str!("../lang/de.lang"));
    /// Dutch (espeak voice `nl`).
    Nl "nl" ["nl-nl", "nl-be", "nld", "dut", "dutch"] Latin, Some(include_str!("../lang/nl.lang"));
    /// French (espeak voice `fr`).
    Fr "fr" ["fr-fr", "fra", "fre", "french"] Latin, Some(include_str!("../lang/fr.lang"));
    /// Italian (espeak voice `it`).
    It "it" ["it-it", "ita", "italian"] Latin, Some(include_str!("../lang/it.lang"));
    /// Portuguese (Brazil) (espeak voice `pt-br`).
    PtBr "pt-br" ["por-br", "brazilian"] Latin, Some(include_str!("../lang/pt-br.lang"));
    /// Portuguese (Portugal) (espeak voice `pt`).
    Pt "pt" ["pt-pt", "por", "portuguese"] Latin, Some(include_str!("../lang/pt.lang"));
    /// Polish (espeak voice `pl`).
    Pl "pl" ["pl-pl", "pol", "polish"] Latin, Some(include_str!("../lang/pl.lang"));
    /// Turkish (espeak voice `tr`).
    Tr "tr" ["tr-tr", "tur", "turkish"] Latin, Some(include_str!("../lang/tr.lang"));
    /// Czech (espeak voice `cs`).
    Cs "cs" ["cs-cz", "ces", "cze", "czech"] Latin, Some(include_str!("../lang/cs.lang"));
    /// Swedish (espeak voice `sv`).
    Sv "sv" ["sv-se", "swe", "swedish"] Latin, Some(include_str!("../lang/sv.lang"));
    /// Catalan (espeak voice `ca`).
    Ca "ca" ["ca-es", "cat", "catalan"] Latin, Some(include_str!("../lang/ca.lang"));
    /// Romanian (espeak voice `ro`).
    Ro "ro" ["ro-ro", "ron", "rum", "romanian"] Latin, Some(include_str!("../lang/ro.lang"));
    /// Hungarian (espeak voice `hu`).
    Hu "hu" ["hu-hu", "hun", "hungarian"] Latin, Some(include_str!("../lang/hu.lang"));
    /// Finnish (espeak voice `fi`).
    Fi "fi" ["fi-fi", "fin", "finnish"] Latin, Some(include_str!("../lang/fi.lang"));
    /// Norwegian Bokmål (espeak voice `nb`).
    Nb "nb" ["nb-no", "no", "nob", "nor", "norwegian"] Latin, Some(include_str!("../lang/nb.lang"));
    /// Danish (espeak voice `da`).
    Da "da" ["da-dk", "dan", "danish"] Latin, Some(include_str!("../lang/da.lang"));
    /// French as spoken in Belgium (espeak voice `fr-be`; read with the French word table).
    FrBe "fr-be" ["fr-be-x-be"] Latin, Some(include_str!("../lang/fr-be.lang"));
    /// French as spoken in Switzerland (espeak voice `fr-ch`; read with the French word table).
    FrCh "fr-ch" ["fr-ch-x-ch"] Latin, Some(include_str!("../lang/fr-ch.lang"));
    /// Modern Greek in the Greek alphabet (espeak voice `el`).
    El "el" ["el-gr", "ell", "gre", "greek"] Greek, Some(include_str!("../lang/el.lang"));
    /// Indonesian (espeak voice `id`).
    Id "id" ["id-id", "ind", "indonesian"] Latin, Some(concat!(include_str!("../lang/id.lang"), "\n", include_str!("../lang/id-ms-words.lang")));
    /// Malay (espeak voice `ms`; shares its word list with Indonesian).
    Ms "ms" ["ms-my", "msa", "zsm", "may", "malay"] Latin, Some(concat!(include_str!("../lang/ms.lang"), "\n", include_str!("../lang/id-ms-words.lang")));
    /// Russian (espeak voice `ru`).
    Ru "ru" ["ru-ru", "rus", "russian"] Cyrillic, Some(include_str!("../lang/ru.lang"));
    /// Swahili (espeak voice `sw`).
    Sw "sw" ["sw-ke", "sw-tz", "sw-cd", "swa", "swh", "swahili", "kiswahili"] Latin, Some(include_str!("../lang/sw.lang"));
    /// Modern Standard Arabic (espeak voice `ar`), with or without its
    /// short-vowel marks (see [`ar`]).
    Ar "ar" ["ara", "arb", "ar-sa", "arabic"] Brahmic(0x0600), None;
    /// Vietnamese, Northern (Hanoi) standard (espeak voice `vi`).
    Vi "vi" ["vi-vn", "vie", "vietnamese"] Latin, Some(include_str!("../lang/vi.lang"));
    /// Vietnamese, Southern (Saigon) variety (espeak voice `vi-vn-x-south`;
    /// read with the Vietnamese rules and its own).
    ViSouth "vi-vn-x-south" ["vi-south", "vi-x-south"] Latin, Some(include_str!("../lang/vi-vn-x-south.lang"));
    /// Ukrainian (espeak voice `uk`).
    Uk "uk" ["uk-ua", "ukr", "ukrainian"] Cyrillic, Some(include_str!("../lang/uk.lang"));
    /// Korean in Hangul (espeak voice `ko`), read by its own front end.
    Ko "ko" ["ko-kr", "kor", "korean"] Brahmic(0xac00), None;
    /// Mandarin Chinese in simplified or traditional characters (espeak
    /// voice `cmn`); its tables are the `cmn` pack.
    Cmn "cmn" ["zh", "zh-cn", "zh-hans", "zh-sg", "zh-tw", "zh-hant", "zho", "chi", "cmn-hans", "cmn-hant", "mandarin", "chinese"] Han, None;
    /// Cantonese (Hong Kong) in traditional or simplified characters
    /// (espeak voice `yue`); its tables are the `yue` pack.
    Yue "yue" ["yue-hk", "zh-hk", "zh-yue", "yue-hant", "yue-hans", "zh-mo", "cantonese"] Han, None;
    /// Tagalog (Filipino). espeak-ng has no voice for it: both modes give
    /// the language file's reading.
    Tl "tl" ["tgl", "fil", "tl-ph", "fil-ph", "tagalog", "filipino"] Latin, Some(include_str!("../lang/tl.lang"));
    /// Georgian in Mkhedruli (espeak voice `ka`).
    Ka "ka" ["ka-ge", "kat", "geo", "georgian"] Georgian, Some(include_str!("../lang/ka.lang"));
    /// Kazakh in Cyrillic (espeak voice `kk`).
    Kk "kk" ["kk-kz", "kaz", "kazakh"] Cyrillic, Some(include_str!("../lang/kk.lang"));
    /// Welsh (espeak voice `cy`).
    Cy "cy" ["cy-gb", "cym", "wel", "welsh"] Latin, Some(include_str!("../lang/cy.lang"));
    /// Luxembourgish (espeak voice `lb`).
    Lb "lb" ["lb-lu", "ltz", "luxembourgish", "letzeburgesch"] Latin, Some(include_str!("../lang/lb.lang"));
    /// Modern Hebrew, with or without its vowel points (see [`he`]).
    He "he" ["heb", "iw", "he-il", "hebrew"] Brahmic(0x0590), None;
    /// Thai, read by its own front end; its segmentation dictionary is the
    /// `th` pack. espeak-ng's voice `th` reads Thai letter by letter (see
    /// [`Lang::no_reference`]).
    Th "th" ["tha", "th-th", "thai"] Brahmic(0x0e00), None;
    /// Japanese in kana and kanji (espeak voice `ja`, which reads kana
    /// only); words and readings come from the `ja` dictionary pack (see
    /// [`ja`]).
    Ja "ja" ["jpn", "ja-jp", "japanese"] Brahmic(0x3040), None;
    /// Latvian (espeak voice `lv`).
    Lv "lv" ["lv-lv", "lav", "lvs", "latvian"] Latin, Some(include_str!("../lang/lv.lang"));
    /// Lithuanian (espeak voice `lt`).
    Lt "lt" ["lt-lt", "lit", "lithuanian"] Latin, Some(include_str!("../lang/lt.lang"));
    /// Estonian (espeak voice `et`).
    Et "et" ["et-ee", "est", "ekk", "estonian"] Latin, Some(include_str!("../lang/et.lang"));
    /// Icelandic (espeak voice `is`).
    Is "is" ["is-is", "isl", "ice", "icelandic"] Latin, Some(include_str!("../lang/is.lang"));
    /// Serbian in Cyrillic or Latin script (espeak voice `sr`; rules shared
    /// with Croatian and Bosnian, see [`sh`]).
    Sr "sr" ["srp", "sr-rs", "sr-latn", "sr-cyrl", "sr-latn-rs", "sr-cyrl-rs", "sr-me", "serbian"] Latin, Some(concat!(include_str!("../lang/sh.lang"), "\n", include_str!("../lang/sr.lang")));
    /// Croatian (espeak voice `hr`; Serbian's rules with its own, see [`sh`]).
    Hr "hr" ["hrv", "hr-hr", "croatian"] Latin, Some(concat!(include_str!("../lang/sh.lang"), "\n", include_str!("../lang/hr.lang")));
    /// Bosnian in Latin or Cyrillic script (espeak voice `bs`; Serbian's
    /// rules with its own, see [`sh`]).
    Bs "bs" ["bos", "bs-ba", "bs-latn", "bs-cyrl", "bosnian"] Latin, Some(concat!(include_str!("../lang/sh.lang"), "\n", include_str!("../lang/bs.lang")));
    /// Slovak (espeak voice `sk`).
    Sk "sk" ["slk", "slo", "sk-sk", "slovak"] Latin, Some(include_str!("../lang/sk.lang"));
    /// Slovenian (espeak voice `sl`).
    Sl "sl" ["slv", "sl-si", "slovenian", "slovene"] Latin, Some(include_str!("../lang/sl.lang"));
}

impl Lang {
    /// The error message for a language tag that [`Lang::parse`] does not
    /// know, listing every supported tag.
    pub fn unknown_message(tag: &str) -> String {
        let tags: Vec<&str> = Lang::ALL.iter().map(|l| l.tag()).collect();
        format!("unknown language {tag:?} (expected {})", tags.join(", "))
    }

    /// True for the English accents.
    pub fn is_english(self) -> bool {
        matches!(self, Lang::EnUs | Lang::EnGb)
    }

    /// True for Hindi and the languages read with the Hindi front end
    /// (Bhojpuri, Maithili).
    pub fn hindi_like(self) -> bool {
        matches!(self, Lang::Hi | Lang::Bho | Lang::Mai | Lang::Mag)
    }

    /// Languages with a language file of their own that espeak-ng has no
    /// voice for: compatible mode is the reference's Hindi reading
    /// (Sanskrit, Dogri, Bodo).
    pub fn hindi_voice(self) -> bool {
        matches!(self, Lang::Sa | Lang::Doi | Lang::Brx)
    }

    /// Languages whose script espeak-ng cannot read at all (Santali in Ol
    /// Chiki, Manipuri in Meetei Mayek: it says the code points of the
    /// letters under every voice). There is no reference reading to
    /// reproduce, so compatible mode gives the improved reading (Manipuri in
    /// Bengali script too: espeak-ng has no Meitei voice). Kashmiri too:
    /// espeak-ng has no Kashmiri voice, and no voice of its script writes
    /// the Kashmiri vowels. Tagalog: espeak-ng has no Tagalog voice, and no
    /// open voice reads espeak-ng's phonemes of a related language for it.
    /// Thai: espeak-ng's voice reads Thai letter by letter (vowels written
    /// before their consonant out of order, no tones from the spelling) and
    /// no open voice was trained on its phonemes.
    pub fn no_reference(self) -> bool {
        matches!(self, Lang::Sat | Lang::Mni | Lang::Ks | Lang::Tl | Lang::Th)
    }

    /// Serbian, Croatian and Bosnian: one set of rules (`lang/sh.lang`),
    /// Cyrillic read as the Latin spelling (see [`sh`]).
    pub fn serbo_croatian(self) -> bool {
        matches!(self, Lang::Sr | Lang::Hr | Lang::Bs)
    }

    /// Languages typed in Latin letters with the habits of romanised Hindi:
    /// the `hinglish` option and `transliterate` without a pack read them
    /// with the Hindi list and rules (Dogri after its own word list).
    pub fn romanised_as_hindi(self) -> bool {
        self.hindi_like() || self == Lang::Doi
    }

    /// The name used in espeak-style language-switch flags (`(en)`, `(hi)`).
    pub fn flag(self) -> &'static str {
        if self.is_english() {
            "en"
        } else if self.hindi_like() || self.hindi_voice() {
            // Bhojpuri, Maithili, Sanskrit, Dogri and Bodo are read with the reference's Hindi voice.
            "hi"
        } else {
            self.tag()
        }
    }

    /// The default language of a script (`None` for scripts without one).
    pub fn for_script(s: text::Script) -> Option<Lang> {
        match s {
            Latin => Some(Lang::EnUs),
            Devanagari => Some(Lang::Hi),
            _ => Lang::ALL.into_iter().find(|l| l.script() == s),
        }
    }

    /// The data-driven description of a language, for languages built on the
    /// shared engines (`None` for English and Hindi).
    pub fn indic(self) -> Option<&'static indic::Indic> {
        use std::sync::OnceLock;
        static CELLS: [OnceLock<indic::Indic>; LANGS] = [const { OnceLock::new() }; LANGS];
        if self.alphabetic() {
            return None;
        }
        let text = self.file()?;
        Some(CELLS[self.index()].get_or_init(|| {
            indic::Indic::from_text(text)
                .unwrap_or_else(|e| panic!("lang/{}.lang: {e}", self.tag()))
        }))
    }

    /// True for languages written in an alphabet (Latin, Greek, Cyrillic or
    /// Georgian letters), read by the [`latin`] engine when they have a language file.
    pub fn alphabetic(self) -> bool {
        matches!(
            self.script(),
            text::Script::Latin
                | text::Script::Greek
                | text::Script::Cyrillic
                | text::Script::Georgian
        )
    }

    /// The alphabetic front end of a data-driven language (Spanish, Greek,
    /// Russian, ...).
    pub fn latin(self) -> Option<&'static latin::Latin> {
        use std::sync::OnceLock;
        static CELLS: [OnceLock<latin::Latin>; LANGS] = [const { OnceLock::new() }; LANGS];
        if !self.alphabetic() {
            return None;
        }
        let text = self.file()?;
        Some(CELLS[self.index()].get_or_init(|| {
            // An accent's file is read after its base language's (the base
            // text is kept once in the library).
            let full;
            let text = match self.base_file() {
                Some(base) => {
                    full = format!("{base}\n{text}");
                    full.as_str()
                }
                None => text,
            };
            latin::Latin::from_text(text)
                .unwrap_or_else(|e| panic!("lang/{}.lang: {e}", self.tag()))
        }))
    }

    /// The language file an accent's own file is read after (Belgian and
    /// Swiss French after French, Southern Vietnamese after Vietnamese).
    fn base_file(self) -> Option<&'static str> {
        match self {
            Lang::FrBe | Lang::FrCh => Lang::Fr.file(),
            Lang::ViSouth => Lang::Vi.file(),
            _ => None,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// How numbers, dates and symbols are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Normalize {
    /// Natural readings: "$5.50" → "five dollars and fifty cents".
    #[default]
    Natural,
    /// The reference phonemizer's readings: "$5.50" → "dollar five point five zero".
    EspeakLike,
    /// No expansion; digits and symbols are dropped.
    Off,
}

/// Which behaviour to reproduce where the reference phonemizer is known to
/// be idiosyncratic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// Match the phoneme streams existing voices were trained on, quirks included.
    #[default]
    Compatible,
    /// Linguistically cleaner output (see `docs/improved-mode.md`). Not what
    /// existing voices were trained on.
    Improved,
}

/// Request options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// Language of the text. Tokens in another script are routed per token.
    pub lang: Lang,
    /// Number and symbol reading.
    pub normalize: Normalize,
    /// Compatible or improved behaviour.
    pub mode: Mode,
    /// Detect romanised Hindi ("kya haal hai") in Latin-script tokens of a
    /// Hindi request. Experimental.
    pub hinglish: bool,
    /// Keep `(en)`…`(hi)` language-switch flags in phonemizer-shaped output.
    pub keep_language_flags: bool,
    /// Accent used for Latin-script words inside Hindi text.
    pub embedded_english: Lang,
    /// Chotu-specific Mandarin tone rules for the Kokoro profile (opt-in).
    /// Applies the deterministic tone sandhi / neutral-second conventions used
    /// by the Chotu v13 training labels. Off by default so existing Kokoro
    /// Mandarin voices keep their reference-compatible readings.
    pub chotu_tone: bool,
}

impl Options {
    /// Defaults for a language.
    pub fn new(lang: Lang) -> Options {
        Options {
            lang,
            normalize: Normalize::Natural,
            mode: Mode::Compatible,
            hinglish: false,
            keep_language_flags: false,
            // Filipinos speak American English.
            embedded_english: if lang == Lang::Tl {
                Lang::EnUs
            } else {
                Lang::EnGb
            },
            chotu_tone: false,
        }
    }
}

/// One output word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordOut {
    /// The source text of the word (after normalisation).
    pub text: String,
    /// Phonemes in espeak-style IPA with stress marks.
    pub ipa: String,
    /// Language whose rules produced the phonemes.
    pub lang: Lang,
    /// Joined to the previous word without a space.
    pub glue: bool,
}

impl WordOut {
    pub(crate) fn new(text: &str, ipa: String, lang: Lang, glue: bool) -> WordOut {
        WordOut {
            text: text.to_string(),
            ipa,
            lang,
            glue,
        }
    }
}

/// One clause: words and the punctuation that ended it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    /// Words in order.
    pub words: Vec<WordOut>,
    /// The clause terminator.
    pub terminator: Terminator,
}

/// One sentence: one or more clauses, the last of which ends the sentence.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sentence {
    /// Clauses in order.
    pub clauses: Vec<Clause>,
}

/// The phonemizer. Cheap to share between threads (`&Phonemizer` is `Sync`).
#[derive(Clone, Debug)]
pub struct Phonemizer {
    /// Word tables by language (on the heap: the per-language arrays of
    /// `Data` would make the struct large to move around).
    data: Box<[std::sync::OnceLock<Data>; LANGS]>,
    /// misaki dictionaries for the Kokoro English front end (US, GB).
    misaki: [std::sync::OnceLock<std::sync::Arc<kokoro::MisakiLexicon>>; 2],
    /// Compiled Kokoro English packs loaded at run time (US, GB); dictionaries
    /// given to `load_misaki` take precedence.
    kokoro_packs: [std::sync::OnceLock<std::sync::Arc<kokoro::MisakiLexicon>>; 2],
    /// Optional WikiPron packs (CC BY-SA, loaded at run time), used by the
    /// improved mode.
    wikipron: Box<[std::sync::OnceLock<Data>; LANGS]>,
    /// Optional transliteration packs (`xlit-<lang>.ucd`, loaded at run time).
    translit: [std::sync::OnceLock<std::sync::Arc<translit::TranslitPack>>; LANGS],
    /// Optional diacritisation models (`diac-<lang>.ucd`, loaded at run time).
    #[cfg(feature = "models")]
    diacritisers: [std::sync::OnceLock<std::sync::Arc<model::diacritise::Diacritiser>>; LANGS],
    /// Read a language whose word table is not available with its letter
    /// rules alone instead of stopping.
    rules_fallback: bool,
    /// Look for the pack of a language at its first use.
    auto: bool,
    /// Languages whose pack was looked for and not found (rules fallback only).
    looked: [std::sync::OnceLock<()>; LANGS],
    /// The Japanese analyser's tables, read from the `ja` pack on first use.
    ja: std::sync::OnceLock<Option<std::sync::Arc<ja::dict::Dict>>>,
}

impl Default for Phonemizer {
    fn default() -> Phonemizer {
        Phonemizer {
            data: Box::new(std::array::from_fn(|_| std::sync::OnceLock::new())),
            misaki: Default::default(),
            kokoro_packs: Default::default(),
            wikipron: Box::new(std::array::from_fn(|_| std::sync::OnceLock::new())),
            translit: std::array::from_fn(|_| std::sync::OnceLock::new()),
            #[cfg(feature = "models")]
            diacritisers: std::array::from_fn(|_| std::sync::OnceLock::new()),
            rules_fallback: false,
            auto: true,
            looked: std::array::from_fn(|_| std::sync::OnceLock::new()),
            ja: std::sync::OnceLock::new(),
        }
    }
}

impl Phonemizer {
    /// A phonemizer with the language data that was compiled in (see the
    /// `embed-*` cargo features).
    pub fn new() -> Phonemizer {
        #[allow(unused_mut)]
        let mut p = Phonemizer::default();
        #[cfg(feature = "embed-en-us")]
        {
            if let Ok(d) = Data::from_static(include_bytes!("../data/en-us.ucd")) {
                p.data[0] = d.into();
            }
        }
        #[cfg(feature = "embed-en-gb")]
        {
            if let Ok(d) = Data::from_static(include_bytes!("../data/en-gb.ucd")) {
                p.data[1] = d.into();
            }
        }
        #[cfg(feature = "embed-hi")]
        {
            if let Ok(d) = Data::from_static(include_bytes!("../data/hi.ucd")) {
                p.data[2] = d.into();
            }
        }
        // Word tables compiled in with `bundle` or an `embed-<tag>` feature.
        #[cfg(feature = "tables")]
        for l in Lang::ALL {
            if let Some(d) = uccharan_data::table(l.tag()).and_then(|b| Data::from_static(b).ok()) {
                p.data[l.index()] = d.into();
            }
        }
        p
    }

    /// A phonemizer with no data; load languages with [`Phonemizer::load`]
    /// or [`Phonemizer::load_pack`]. It never looks for packs by itself and
    /// reads a language whose word table is not loaded with the letter rules
    /// alone (see [`Phonemizer::rules_fallback`]).
    pub fn empty() -> Phonemizer {
        let mut p = Phonemizer::default().rules_fallback(true);
        p.auto = false;
        p
    }

    /// Choose what happens when the word table of the requested language is
    /// neither compiled in nor found as a pack. By default (`false`) that is
    /// an error: [`Phonemizer::ensure`] returns it and the infallible calls
    /// ([`Phonemizer::phonemize`], [`Phonemizer::analyze`] …) panic with the
    /// same message, because the letter rules alone read such a language far
    /// less accurately. With `true` the rules are used.
    pub fn rules_fallback(mut self, yes: bool) -> Phonemizer {
        self.rules_fallback = yes;
        self
    }

    /// The language whose data image `lang` is read with.
    fn data_lang(lang: Lang) -> Lang {
        // Bhojpuri, Maithili and Magahi are read with the Hindi data, the
        // Belgian and Swiss French with the French word table.
        if lang.hindi_like() {
            Lang::Hi
        } else if matches!(lang, Lang::FrBe | Lang::FrCh) {
            Lang::Fr
        } else {
            lang
        }
    }

    /// Names of the packs `lang` needs that are not loaded: its word table
    /// when it has one. Empty for a language that is ready or needs no data.
    pub fn missing_packs(&self, lang: Lang) -> Vec<&'static str> {
        let l = Self::data_lang(lang);
        match packs::pack(l.tag()) {
            Some(p) if self.data[l.index()].get().is_none() => vec![p.name],
            _ => Vec::new(),
        }
    }

    /// Make `lang` ready: load its word table from `$UCCHARAN_DATA_DIR`, the
    /// cache or (cargo feature `download`) the release when it is not loaded
    /// yet. Call this once per language to get an error instead of a panic
    /// in [`Phonemizer::phonemize`].
    pub fn ensure(&self, lang: Lang) -> Result<(), packs::PackError> {
        for name in self.missing_packs(lang) {
            let bytes = packs::find(name)?;
            self.load_pack(bytes)
                .map_err(|reason| packs::PackError::Invalid {
                    name: name.to_string(),
                    reason,
                })?;
        }
        Ok(())
    }

    /// `ensure` for the infallible calls. `main` is the requested language:
    /// without its table the call stops unless the rules fallback is on. A
    /// language met inside the text (another script) is loaded when its pack
    /// is at hand and read with its rules otherwise.
    fn want(&self, lang: Lang, main: bool) {
        let l = Self::data_lang(lang);
        if self.data[l.index()].get().is_some() || self.looked[l.index()].get().is_some() {
            return;
        }
        if packs::pack(l.tag()).is_none() {
            return;
        }
        if !self.auto {
            // An empty phonemizer is filled by its owner.
            let _ = self.looked[l.index()].set(());
            return;
        }
        match self.ensure(l) {
            Ok(()) => {}
            Err(e) if main && !self.rules_fallback => panic!("uccharan: {e}"),
            Err(_) => {
                let _ = self.looked[l.index()].set(());
            }
        }
    }

    /// Load (or replace) the data image of a language.
    pub fn load(&mut self, lang: Lang, bytes: Vec<u8>) -> Result<(), DataError> {
        self.data[Self::data_lang(lang).index()] = Data::from_vec(bytes)?.into();
        Ok(())
    }

    /// Load a language pack (`en-us.ucd`, `en-gb.ucd`, `hi.ucd`,
    /// `kokoro-en-us.ucd` or `kokoro-en-gb.ucd`) into a shared phonemizer.
    /// The pack names its language in its metadata. Returns that name.
    /// A language that already has data keeps it (the call still succeeds),
    /// so that a pack can be loaded on first use from several threads.
    pub fn load_pack(&self, bytes: Vec<u8>) -> Result<String, String> {
        if translit::pack::pack_language(&bytes).is_some() {
            return self.load_translit(bytes);
        }
        if model::is_model_pack(&bytes) {
            return self.load_model(&bytes);
        }
        let d = Data::from_vec(bytes).map_err(|e| e.to_string())?;
        let name = d.meta("lang").unwrap_or("").to_string();
        if let Some(accent) = name.strip_prefix("kokoro-") {
            let lang =
                Lang::parse(accent).ok_or_else(|| format!("unknown pack language {name:?}"))?;
            if self.has_misaki(lang) {
                return Ok(name);
            }
            return match self.load_kokoro_data(d) {
                Ok(_) => Ok(name),
                Err(_) if self.has_misaki(lang) => Ok(name),
                Err(e) => Err(e),
            };
        }
        if let Some(l) = name.strip_prefix("stress-") {
            // Russian and Ukrainian stress (CC BY-SA): the language's data slot.
            let lang = Lang::parse(l).ok_or_else(|| format!("unknown pack language {name:?}"))?;
            let _ = self.data[lang.index()].set(d);
            return Ok(name);
        }
        if let Some(l) = name.strip_prefix("wikipron-") {
            let lang = Lang::parse(l).ok_or_else(|| format!("unknown pack language {name:?}"))?;
            let _ = self.wikipron[lang.index()].set(d);
            return Ok(name);
        }
        let lang = Lang::parse(&name).ok_or_else(|| format!("unknown pack language {name:?}"))?;
        let _ = self.data[lang.index()].set(d);
        Ok(name)
    }

    /// True when the language's data is loaded: its data image or word
    /// table, or nothing at all for a language read by compiled-in rules
    /// alone.
    pub fn has(&self, lang: Lang) -> bool {
        let l = Self::data_lang(lang);
        self.data[l.index()].get().is_some()
            || ((lang.file().is_some() || matches!(lang, Lang::Ar | Lang::Ko))
                && packs::pack(l.tag()).is_none())
    }

    /// Load a model pack (a `diac-ar.ucd` built with `tools/model_packs/`).
    /// Needs the `models` cargo feature.
    #[cfg(feature = "models")]
    fn load_model(&self, bytes: &[u8]) -> Result<String, String> {
        let name = model::meta_value(bytes, "lang").unwrap_or("").to_string();
        let pack = model::ModelPack::parse(bytes)?;
        match pack.meta("task") {
            Some("diacritise") => {
                let lang = pack
                    .meta("language")
                    .and_then(Lang::parse)
                    .ok_or_else(|| format!("model pack {name:?} names no known language"))?;
                let d = model::diacritise::Diacritiser::from_pack(&pack)?;
                let _ = self.diacritisers[lang.index()].set(std::sync::Arc::new(d));
                Ok(name)
            }
            other => Err(format!("model pack {name:?}: unknown task {other:?}")),
        }
    }

    #[cfg(not(feature = "models"))]
    fn load_model(&self, bytes: &[u8]) -> Result<String, String> {
        let name = model::meta_value(bytes, "lang").unwrap_or("");
        Err(format!(
            "{name} is a model pack: this build of uccharan has no model support (cargo feature `models`)"
        ))
    }

    /// True when a diacritisation model (`diac-<lang>` pack) is loaded for
    /// `lang`: text in that language is then given its short-vowel marks
    /// by the model before it is read.
    pub fn has_diacritiser(&self, lang: Lang) -> bool {
        #[cfg(feature = "models")]
        {
            self.diacritisers[lang.index()].get().is_some()
        }
        #[cfg(not(feature = "models"))]
        {
            let _ = lang;
            false
        }
    }

    /// `text` with the short-vowel marks restored by the loaded
    /// diacritisation model of `lang` (marks already written are kept), or
    /// `None` when no model is loaded for it.
    pub fn diacritise(&self, text: &str, lang: Lang) -> Option<String> {
        #[cfg(feature = "models")]
        {
            self.diacritisers[lang.index()]
                .get()
                .map(|d| d.diacritise(text))
        }
        #[cfg(not(feature = "models"))]
        {
            let _ = (text, lang);
            None
        }
    }

    /// [`Phonemizer::diacritise`], leaving the words of the language's
    /// frequent-word list unpointed (Hebrew improved mode).
    fn diacritise_listed(&self, text: &str, lang: Lang) -> Option<String> {
        #[cfg(feature = "models")]
        {
            let table = self.data[lang.index()].get();
            let keep = |w: &str| he::is_listed(w, table);
            self.diacritisers[lang.index()]
                .get()
                .map(|d| d.diacritise_with(text, Some(&keep)))
        }
        #[cfg(not(feature = "models"))]
        {
            let _ = (text, lang);
            None
        }
    }

    /// True when the optional WikiPron pack of the language is loaded.
    pub fn has_wikipron(&self, lang: Lang) -> bool {
        self.wikipron[lang.index()].get().is_some()
    }

    /// The loaded data image of a language.
    pub fn data(&self, lang: Lang) -> Option<&Data> {
        self.data[Self::data_lang(lang).index()].get()
    }

    fn english(&self, lang: Lang) -> Option<en::English<'_>> {
        // Fall back to the other accent's data rather than produce nothing.
        let d = self.data[lang.index()]
            .get()
            .or(self.data[0].get())
            .or(self.data[1].get())?;
        Some(en::English::new(d, lang))
    }

    /// Analyse text into sentences, clauses and words.
    pub fn analyze(&self, text: &str, opt: &Options) -> Vec<Sentence> {
        let compat = opt.mode == Mode::Compatible && !opt.lang.no_reference();
        self.want(opt.lang, true);
        if opt.lang == Lang::Ja {
            return ja::analyze(self, text, opt);
        }
        // Decomposed Latin and Greek letters (Vietnamese tone marks typed
        // as combining marks) are read as the precomposed letters.
        let owned_composed;
        let text = match compose::compose(text) {
            Some(t) => {
                owned_composed = t;
                owned_composed.as_str()
            }
            None => text,
        };
        // Latin letters typed among Cyrillic ones in a Kazakh word are the
        // Cyrillic letters (improved mode).
        let owned_kk;
        let text = match (opt.lang == Lang::Kk && !compat)
            .then(|| kk::fold_latin(text))
            .flatten()
        {
            Some(t) => {
                owned_kk = t;
                owned_kk.as_str()
            }
            None => text,
        };
        // A soft hyphen (U+00AD) only marks where a word may be broken:
        // the word is read whole.
        let owned_shy;
        let text = if text.contains('\u{ad}') {
            owned_shy = text.replace('\u{ad}', "");
            owned_shy.as_str()
        } else {
            text
        };
        // Kaithi is read as the Devanagari it transliterates to.
        let owned_kaithi;
        let text = if kaithi::has_kaithi(text) {
            owned_kaithi = kaithi::to_devanagari(text);
            owned_kaithi.as_str()
        } else {
            text
        };
        let owned_avagraha;
        let text = match (!compat && (opt.lang.hindi_like() || opt.lang == Lang::Doi))
            .then(|| bho::avagraha_s(text, opt.lang == Lang::Doi))
            .flatten()
        {
            Some(t) => {
                owned_avagraha = t;
                owned_avagraha.as_str()
            }
            None => text,
        };
        // Dogri: the reference's Hindi voice reads a word written with the
        // apostrophe of a lost h (कि’यां) as one word without it; improved
        // mode keeps the apostrophe (a tone mark) and joins a word that a
        // zero-width space splits (आह्​ली).
        let owned_apostrophe;
        let marks: &[char] = if compat {
            &['\'', '’', 'ʼ']
        } else {
            &['\u{200b}']
        };
        let text = match (opt.lang == Lang::Doi || (opt.lang == Lang::Brx && compat))
            .then(|| text::drop_inside_indic(text, marks))
            .flatten()
        {
            Some(t) => {
                owned_apostrophe = t;
                owned_apostrophe.as_str()
            }
            None => text,
        };
        // Bodo: the apostrophe after a consonant says its inherent vowel
        // (बर’, कर’ना); improved mode reads it as that vowel's sign.
        let owned_bodo;
        let text = match (opt.lang == Lang::Brx && !compat)
            .then(|| brx::apostrophe_vowel(text))
            .flatten()
        {
            Some(t) => {
                owned_bodo = t;
                owned_bodo.as_str()
            }
            None => text,
        };
        // Manipuri in Bengali script is read as the Meetei Mayek it is
        // written in letter for letter.
        let owned_meetei;
        let text = match (opt.lang == Lang::Mni)
            .then(|| mni::bengali_to_meetei(text))
            .flatten()
        {
            Some(t) => {
                owned_meetei = t;
                owned_meetei.as_str()
            }
            None => text,
        };
        // Kashmiri in Devanagari is read as the Perso-Arabic spelling of
        // the same word.
        let owned_kashmiri;
        let text = match (opt.lang == Lang::Ks)
            .then(|| ks::devanagari_to_arabic(text))
            .flatten()
        {
            Some(t) => {
                owned_kashmiri = t;
                owned_kashmiri.as_str()
            }
            None => text,
        };
        // Serbian (and Bosnian) in Cyrillic is read as the Latin spelling of
        // the same words.
        let owned_serbian;
        let text = match opt
            .lang
            .serbo_croatian()
            .then(|| sh::to_latin(text))
            .flatten()
        {
            Some(t) => {
                owned_serbian = t;
                owned_serbian.as_str()
            }
            None => text,
        };
        // Meetei Mayek: closed syllables and suffix vowels the spelling
        // leaves to the reader.
        let owned_meetei_read;
        let text = match (opt.lang == Lang::Mni)
            .then(|| mni::prepare(text))
            .flatten()
        {
            Some(t) => {
                owned_meetei_read = t;
                owned_meetei_read.as_str()
            }
            None => text,
        };
        // Santali: a full stop typed for ᱹ, a hyphen typed for ᱼ.
        let owned_santali;
        let text = match (opt.lang == Lang::Sat)
            .then(|| sat::prepare(text))
            .flatten()
        {
            Some(t) => {
                owned_santali = t;
                owned_santali.as_str()
            }
            None => text,
        };
        // Persian: Arabic letter forms as Persian ones; compatible mode says
        // the punctuation written straight before a letter, as the reference.
        // Mandarin and Cantonese: numbers in characters, Chinese punctuation as clause
        // signs, words of other scripts set apart.
        let owned_mandarin;
        let text = if matches!(opt.lang, Lang::Cmn | Lang::Yue) {
            owned_mandarin = zh::prepare(text, compat, opt.normalize, opt.lang == Lang::Yue);
            owned_mandarin.as_str()
        } else {
            text
        };
        let owned_persian;
        let text = match (opt.lang == Lang::Fa)
            .then(|| fa::prepare(text, compat))
            .flatten()
        {
            Some(t) => {
                owned_persian = t;
                owned_persian.as_str()
            }
            None => text,
        };
        // Arabic: with a diacritisation model loaded, the text gets its
        // short-vowel marks first (as the Arabic Piper voices do before
        // espeak-ng reads it).
        // Hebrew: the same (as Piper's Hebrew phonemiser runs Nakdimon);
        // improved mode leaves the words of its frequent-word list to it.
        let owned_marked;
        let marked = if opt.lang == Lang::He && !compat {
            self.diacritise_listed(text, opt.lang)
        } else {
            self.diacritise(text, opt.lang)
        };
        let text = match marked {
            Some(t) => {
                owned_marked = t;
                owned_marked.as_str()
            }
            None => text,
        };
        // Thai: ำ typed as ํ and า, แ as เเ.
        let owned_thai;
        let text = match (opt.lang == Lang::Th).then(|| th::prepare(text)).flatten() {
            Some(t) => {
                owned_thai = t;
                owned_thai.as_str()
            }
            None => text,
        };
        // Korean: Chinese characters read in Hangul (improved mode).
        let owned_korean;
        let text = match (opt.lang == Lang::Ko)
            .then(|| ko::prepare(text, compat))
            .flatten()
        {
            Some(t) => {
                owned_korean = t;
                owned_korean.as_str()
            }
            None => text,
        };
        // The reference's Urdu voice drops the Extended Arabic-Indic digits.
        let owned_digits;
        let text = if compat
            && opt.lang == Lang::Ur
            && text.contains(|c| ('\u{06f0}'..='\u{06f9}').contains(&c))
        {
            owned_digits = text.replace(|c| ('\u{06f0}'..='\u{06f9}').contains(&c), "");
            owned_digits.as_str()
        } else {
            text
        };
        let mut sentences: Vec<Sentence> = Vec::new();
        let mut cur = Sentence::default();
        let context = match opt.lang.latin() {
            Some(l) if !compat => l.numbers.ordinal_context(),
            _ => text::OrdinalContext::default(),
        };
        for raw in text::clauses_with(text, &context) {
            let mut items: Vec<norm::Item> = Vec::new();
            // "10 000": groups of three digits after a space are one number
            // where the language writes numbers so.
            let grouped;
            let chunks: &[text::Chunk] = if opt
                .lang
                .latin()
                .is_some_and(|l| l.numbers.joins_groups(compat))
            {
                grouped = gnorm::join_groups(&raw.chunks, if compat { 6 } else { 3 }, compat);
                &grouped
            } else {
                &raw.chunks
            };
            // "25,50 €": an amount and its currency sign read together.
            let with_sign;
            let chunks: &[text::Chunk] = match opt.lang.latin() {
                Some(l) if !compat => {
                    with_sign =
                        gnorm::join_times(&gnorm::join_currency(chunks, &l.numbers), &l.numbers);
                    &with_sign
                }
                None if opt.lang.is_english() && opt.normalize == Normalize::Natural => {
                    with_sign = norm::join_currency(chunks);
                    &with_sign
                }
                // "25 €" in Persian, Korean and the languages read with
                // Hindi numbers: the reader knows "25€".
                None if opt.normalize == Normalize::Natural
                    && !norm::signs_after_amount(opt.lang, !compat).is_empty() =>
                {
                    with_sign =
                        norm::join_signs_after(chunks, norm::signs_after_amount(opt.lang, !compat));
                    &with_sign
                }
                _ => chunks,
            };
            let mut skip_next = false;
            let mut skip = 0usize;
            // Arabic: numbers, money, dates and abbreviations (ar::norm).
            let ar_texts: Vec<&str> = if opt.lang == Lang::Ar {
                chunks.iter().map(|c| c.text.as_str()).collect()
            } else {
                Vec::new()
            };
            let he_texts: Vec<&str> = if opt.lang == Lang::He {
                chunks.iter().map(|c| c.text.as_str()).collect()
            } else {
                Vec::new()
            };
            // Thai: the chunks with the full stops that end them.
            let th_owned: Vec<String> = if opt.lang == Lang::Th {
                chunks
                    .iter()
                    .map(|c| {
                        if c.dot {
                            format!("{}.", c.text)
                        } else {
                            c.text.clone()
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let th_texts: Vec<&str> = th_owned.iter().map(String::as_str).collect();
            // Tagalog: numbers, money, clock times and dates (tl.rs).
            let tl_texts: Vec<&str> = if opt.lang == Lang::Tl {
                chunks.iter().map(|c| c.text.as_str()).collect()
            } else {
                Vec::new()
            };
            let ar_style = match (compat, opt.normalize) {
                (false, _) => ar::norm::Style::Full,
                (true, Normalize::EspeakLike) => ar::norm::Style::Plain,
                (true, _) => ar::norm::Style::Pausal,
            };
            for (ci, chunk) in chunks.iter().enumerate() {
                if std::mem::take(&mut skip_next) {
                    continue;
                }
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                if matches!(opt.lang, Lang::Cmn | Lang::Yue) {
                    if chunk.text.chars().any(zh::is_han) {
                        // A number word of the reference voice is marked
                        // by zh::prepare.
                        let generated = chunk.text.starts_with(zh::NUMBER_MARK);
                        items.push(norm::Item {
                            text: chunk.text.replace(zh::NUMBER_MARK, ""),
                            spell: false,
                            glue: false,
                            generated,
                            hyphen: false,
                            number_tail: false,
                        });
                    } else {
                        items.extend(norm::expand_with(
                            chunk,
                            opt.embedded_english,
                            opt.normalize,
                            !compat,
                        ));
                    }
                    continue;
                }
                if opt.lang == Lang::He {
                    // Hebrew: numbers, money, dates and abbreviations (he::norm).
                    if opt.normalize != Normalize::Off {
                        let natural = opt.normalize == Normalize::Natural;
                        if let Some(r) = he::norm::read(&he_texts, ci, natural) {
                            items.extend(r.words.iter().map(|w| norm::Item::word(w)));
                            skip = r.used.saturating_sub(1);
                            continue;
                        }
                    }
                    // "iPhone15" in Hebrew text: the digits in Hebrew.
                    if opt.normalize != Normalize::Off {
                        let natural = opt.normalize == Normalize::Natural;
                        if let Some(runs) = norm::latin_digit_runs(&chunk.text) {
                            for (digits, r) in runs {
                                match digits.then(|| he::norm::read(&[r], 0, natural)).flatten() {
                                    Some(n) => {
                                        items.extend(n.words.iter().map(|w| norm::Item::word(w)))
                                    }
                                    None => items.extend(norm::expand_with(
                                        &text::Chunk {
                                            text: r.to_string(),
                                            dot: false,
                                            tight: false,
                                        },
                                        opt.embedded_english,
                                        opt.normalize,
                                        !compat,
                                    )),
                                }
                            }
                            continue;
                        }
                    }
                    if he::has_hebrew(&chunk.text) {
                        items.push(norm::Item {
                            text: chunk.text.clone(),
                            spell: false,
                            glue: false,
                            generated: false,
                            hyphen: false,
                            number_tail: false,
                        });
                        continue;
                    }
                }
                if opt.lang == Lang::Ar {
                    if opt.normalize != Normalize::Off {
                        if let Some(r) = ar::norm::read(&ar_texts, ci, ar_style) {
                            items.extend(r.words.iter().map(|w| norm::Item::word(w)));
                            skip = r.used.saturating_sub(1);
                            continue;
                        }
                    }
                    // "iPhone15" in Arabic text: the digits in Arabic.
                    if opt.normalize != Normalize::Off {
                        if let Some(runs) = norm::latin_digit_runs(&chunk.text) {
                            for (digits, r) in runs {
                                match digits.then(|| ar::norm::read(&[r], 0, ar_style)).flatten() {
                                    Some(n) => {
                                        items.extend(n.words.iter().map(|w| norm::Item::word(w)))
                                    }
                                    None => items.extend(norm::expand_with(
                                        &text::Chunk {
                                            text: r.to_string(),
                                            dot: false,
                                            tight: false,
                                        },
                                        opt.embedded_english,
                                        opt.normalize,
                                        !compat,
                                    )),
                                }
                            }
                            continue;
                        }
                    }
                    if ar::has_arabic(&chunk.text) {
                        items.push(norm::Item {
                            text: chunk.text.clone(),
                            spell: false,
                            glue: false,
                            generated: false,
                            hyphen: false,
                            number_tail: false,
                        });
                        continue;
                    }
                }
                let natural = opt.normalize == Normalize::Natural;
                // "т. е.", "и т. д.": abbreviations the language file lists,
                // written in several chunks (improved mode).
                if natural && !compat {
                    if let Some(l) = opt.lang.latin() {
                        let rest: Vec<(&str, bool)> = chunks[ci..]
                            .iter()
                            .take(3)
                            .map(|c| (c.text.as_str(), c.dot))
                            .collect();
                        let end = ci + rest.len() == chunks.len()
                            && raw.terminator == text::Terminator::Period;
                        if let Some((k, words)) = l.abbreviation(&rest, end) {
                            items.extend(words.split_whitespace().map(norm::Item::word));
                            skip = k - 1;
                            continue;
                        }
                    }
                }
                // Thai: numbers, money, dates, times and abbreviations as
                // Thai words; Thai runs and runs of other scripts apart.
                if opt.lang == Lang::Th {
                    let (its, used) = th::expand(&th_texts, ci, opt.normalize);
                    items.extend(its);
                    skip = used.saturating_sub(1);
                    continue;
                }
                if opt.lang == Lang::Tl && opt.normalize != Normalize::Off {
                    if let Some(r) = tl::read(&tl_texts, ci) {
                        items.extend(r.words.split(' ').map(norm::Item::word));
                        skip = r.used.saturating_sub(1);
                        continue;
                    }
                }
                // "₹5 करोड़", "$2 million": the currency after the scale word.
                if natural {
                    let near: Vec<(&str, bool)> = chunks[ci..]
                        .iter()
                        .take(3)
                        .map(|c| (c.text.as_str(), c.dot))
                        .collect();
                    if let Some((used, its)) = self.scaled_money(&near, opt, compat) {
                        items.extend(its);
                        skip = used - 1;
                        continue;
                    }
                }
                let next = chunks.get(ci + 1).map(|c| c.text.as_str());
                // "3:30 बजे": Hindi clock idioms (साढ़े तीन बजे), read as
                // normalize() reads them.
                if natural
                    && (opt.lang.hindi_like() || (compat && opt.lang.hindi_voice()))
                    && next == Some("बजे")
                    && !chunk.dot
                {
                    let a = norm::to_ascii_digits(&chunk.text);
                    if let Some((w, keeps)) = normalize_api::hindi_clock(&a) {
                        items.extend(w.split(' ').map(norm::Item::word));
                        skip_next = !keeps;
                        continue;
                    }
                }
                // "Jan 5": an English month abbreviation before a day.
                if natural && opt.lang.is_english() && !chunk.dot {
                    if let Some(month) = norm::month_before_day(&chunk.text, next) {
                        items.push(norm::Item::word(month));
                        continue;
                    }
                }
                // "January 5": the day of the month is an ordinal.
                if natural && opt.lang.is_english() {
                    let prev = ci.checked_sub(1).map(|k| chunks[k].text.as_str());
                    let day = prev
                        .and_then(|p| norm::day_after_month(p, &chunk.text))
                        .or_else(|| norm::day_before_month(&chunk.text, next));
                    if let Some(day) = day {
                        let c = text::Chunk {
                            text: day,
                            ..chunk.clone()
                        };
                        items.extend(norm::expand_with(&c, opt.lang, opt.normalize, !compat));
                        continue;
                    }
                }
                // "Maple Dr." / "Baker St.": after a capitalised name and not before
                // another one, these are "drive" and "street", not titles.
                if opt.normalize == Normalize::Natural
                    && chunk.dot
                    && ci > 0
                    && opt.lang.is_english()
                {
                    let capital =
                        |c: &text::Chunk| c.text.chars().next().is_some_and(|x| x.is_uppercase());
                    let road = match chunk.text.as_str() {
                        "Dr" => Some("drive"),
                        "St" => Some("street"),
                        "Rd" => Some("road"),
                        "Ave" => Some("avenue"),
                        "Blvd" => Some("boulevard"),
                        _ => None,
                    };
                    let prev = &chunks[ci - 1];
                    let next_is_name = chunks.get(ci + 1).is_some_and(capital);
                    if let Some(word) = road {
                        if capital(prev) && !prev.dot && !next_is_name {
                            items.push(norm::Item::word(word));
                            continue;
                        }
                    }
                }
                // Korean: numbers by the counter after them, Latin and
                // Hangul parts of a chunk apart.
                if opt.lang == Lang::Ko {
                    if opt.normalize == Normalize::Off {
                        let t: String =
                            chunk.text.chars().filter(|c| !c.is_ascii_digit()).collect();
                        items.extend(ko::expand(&t, compat, next, opt.normalize));
                    } else {
                        items.extend(ko::expand(&chunk.text, compat, next, opt.normalize));
                    }
                    continue;
                }
                let generic = if (compat && opt.lang.hindi_voice())
                    || matches!(opt.lang, Lang::Ar | Lang::He)
                {
                    None
                } else {
                    self.generic_for_chunk(&chunk.text, opt.lang)
                };
                // Persian dates, clock times, ordinals, decimals and money.
                if !compat && natural && opt.lang == Lang::Fa {
                    let nums = generic
                        .and_then(|g| g.numbers_text.as_ref())
                        .unwrap_or(&Lang::Fa.indic().expect("fa.lang").numbers);
                    if let Some(ws) = fa::expand_chunk(&chunk.text, nums) {
                        items.extend(ws.iter().map(|w| norm::Item::word(w)));
                        continue;
                    }
                }
                if let Some(l) = opt.lang.latin() {
                    let prev = ci.checked_sub(1).map(|k| chunks[k].text.as_str());
                    // "5 мая": an ordinal before a month name (improved mode).
                    if let Some(w) = (natural && !compat)
                        .then(|| l.numbers.ordinal_before_word(&chunk.text, next))
                        .flatten()
                    {
                        items.extend(w.split_whitespace().map(norm::Item::word));
                        continue;
                    }
                    // "5 km" said unit first where the language does so
                    // (Swahili "kilomita tano").
                    if let Some(unit) = chunks.get(ci + 1).filter(|u| {
                        !compat && l.numbers.unit_before(&chunk.text, chunk.dot, &u.text)
                    }) {
                        items.extend(gnorm::expand(unit, &l.numbers, false, false, true, None));
                        items.extend(gnorm::expand(chunk, &l.numbers, false, false, true, prev));
                        skip_next = true;
                        continue;
                    }
                    items.extend(gnorm::expand(
                        chunk,
                        l.numbers_for(compat),
                        false,
                        compat,
                        !compat,
                        prev,
                    ));
                } else if let Some(g) = generic {
                    let written = !compat && g.improved_written_numbers;
                    let nums = match &g.numbers_text {
                        Some(t) if written => t,
                        _ => &g.numbers,
                    };
                    let start = items.len();
                    items.extend(gnorm::expand(
                        chunk,
                        nums,
                        compat && g.ascii_digits_english,
                        false,
                        !compat,
                        None,
                    ));
                    if written && g.numbers_text.is_some() && opt.lang != Lang::Fa {
                        // Written number words are read as words, not as
                        // the keys of the number table (Persian reads them
                        // in src/fa.rs, which knows them as number words).
                        for it in &mut items[start..] {
                            it.generated = false;
                        }
                    }
                    // Improved mode says the currency and percent signs that
                    // the generic reader leaves out (as normalize() does).
                    let after_number = chunk.text == "%"
                        && ci > 0
                        && chunks[ci - 1].text.ends_with(char::is_numeric);
                    if !compat && (items.len() > start || after_number) {
                        if let Some(w) = Lang::parse(&g.tag)
                            .and_then(|l| normalize_api::sign_word(l, &chunk.text, nums))
                        {
                            items.push(norm::Item::word(w));
                        }
                    }
                } else {
                    let nl = if opt.lang.hindi_like() || opt.lang.hindi_voice() {
                        Lang::Hi
                    } else if matches!(opt.lang, Lang::Ar | Lang::He) {
                        // Latin words and symbols inside Arabic or Hebrew text.
                        opt.embedded_english
                    } else {
                        opt.lang
                    };
                    let start = items.len();
                    items.extend(norm::expand_with(chunk, nl, opt.normalize, !compat));
                    if !compat && matches!(opt.lang, Lang::Bho | Lang::Mai | Lang::Mag) {
                        bho::adapt_numbers(&mut items[start..], opt.lang);
                    }
                }
            }
            if compat {
                // The reference writes hyphenated compounds as one word.
                for it in &mut items {
                    it.glue |= it.hyphen;
                }
            }
            let words = self.clause_words(&items, opt, compat);
            if words.is_empty() {
                continue;
            }
            let ends = raw.terminator.ends_sentence();
            cur.clauses.push(Clause {
                words,
                terminator: raw.terminator,
            });
            if ends {
                sentences.push(std::mem::take(&mut cur));
            }
        }
        if !cur.clauses.is_empty() {
            sentences.push(cur);
        }
        sentences
    }

    /// An amount before a scale word ([`scale::money`]), in the modes that
    /// say a currency after its amount.
    fn scaled_money(
        &self,
        near: &[(&str, bool)],
        opt: &Options,
        compat: bool,
    ) -> Option<(usize, Vec<norm::Item>)> {
        let lang = opt.lang;
        let chunk = |t: &str| text::Chunk {
            text: t.to_string(),
            dot: false,
            tight: false,
        };
        if lang.is_english() || lang.hindi_like() {
            let l = if lang.is_english() { lang } else { Lang::Hi };
            return scale::money(near, lang, None, &|t| {
                norm::expand_with(&chunk(t), l, opt.normalize, !compat)
            });
        }
        if compat {
            return None;
        }
        if let Some(l) = lang.latin() {
            return scale::money(near, lang, Some(&l.numbers), &|t| {
                gnorm::expand(&chunk(t), &l.numbers, false, false, true, None)
            });
        }
        let g = lang.indic()?;
        let written = g.improved_written_numbers;
        let nums = match &g.numbers_text {
            Some(t) if written => t,
            _ => &g.numbers,
        };
        scale::money(near, lang, None, &|t| {
            let mut v = gnorm::expand(&chunk(t), nums, false, false, true, None);
            if written && g.numbers_text.is_some() {
                v.iter_mut().for_each(|i| i.generated = false);
            }
            v
        })
    }

    /// The data-driven language that should normalise a chunk: the request
    /// language when it is one, else the language of another Indic script
    /// found in the chunk.
    fn generic_for_chunk(&self, chunk: &str, lang: Lang) -> Option<&'static indic::Indic> {
        if let Some(g) = lang.indic() {
            return Some(g);
        }
        for c in chunk.chars() {
            if let text::Script::Brahmic(b) = text::script_of(c) {
                return Lang::for_script(text::Script::Brahmic(b)).and_then(Lang::indic);
            }
        }
        None
    }

    /// Route each item to a language front end, span by span.
    fn clause_words(&self, items: &[norm::Item], opt: &Options, compat: bool) -> Vec<WordOut> {
        // English words in Tagalog text (Taglish) are read by English.
        let tl_english = (opt.lang == Lang::Tl)
            .then(|| self.english(opt.embedded_english))
            .flatten();
        let is_tl_english = |it: &norm::Item| -> bool {
            match (&tl_english, Lang::Tl.latin()) {
                (Some(e), Some(l)) if !it.generated => tl::is_english(
                    &it.text,
                    |w| l.is_listed(w),
                    |w| e.knows(w) || e.in_lexicon(&format!("^{w}")),
                ),
                _ => false,
            }
        };
        let route = |it: &norm::Item| -> Lang {
            let script = it
                .text
                .chars()
                .map(text::script_of)
                .find(|s| !matches!(s, text::Script::Digit | text::Script::Other))
                .unwrap_or(text::Script::Latin);
            // Russian loanwords in Kazakh (improved mode) are read by the
            // Russian rules.
            if opt.lang == Lang::Kk && !compat && !it.generated && kk::russian(&it.text) {
                return Lang::Ru;
            }
            if script == opt.lang.script() {
                // Foreign words in Vietnamese text are read by English.
                match opt.lang.latin() {
                    Some(l) if !it.generated && l.is_foreign(&it.text) => opt.embedded_english,
                    Some(_) if is_tl_english(it) => opt.embedded_english,
                    _ => opt.lang,
                }
            } else if script == text::Script::Latin {
                // Roman numerals in Georgian text (XXI საუკუნე) are
                // Georgian numbers.
                if opt
                    .lang
                    .latin()
                    .is_some_and(|l| l.reads_roman(&it.text, compat))
                {
                    return opt.lang;
                }
                // Latin letters inside a Kazakh word (тiлiн), glued to it in
                // compatible mode, are read by the language's letter names.
                if it.glue
                    && opt
                        .lang
                        .latin()
                        .is_some_and(|l| l.numbers.glue_scripts_compat)
                {
                    return opt.lang;
                }
                if opt.lang.is_english() {
                    opt.lang
                } else {
                    opt.embedded_english
                }
            } else {
                Lang::for_script(script).unwrap_or(opt.lang)
            }
        };
        let mut hi = hi::Hindi::new(self.data[Lang::Hi.index()].get());
        if !compat {
            hi = hi.with_wiki(self.wikipron[Lang::Hi.index()].get());
        }
        // Romanised Hindi: rewrite Latin items as Devanagari where the classifier says so.
        let mut owned: Vec<norm::Item>;
        let mut items = items;
        if opt.hinglish && opt.lang.romanised_as_hindi() {
            owned = items.to_vec();
            if opt.lang == Lang::Bho && !compat {
                bho::rewrite_roman(&mut owned);
            }
            if opt.lang == Lang::Doi {
                doi::rewrite_roman(&mut owned);
            }
            // With the Hindi transliteration pack loaded, it decides; otherwise
            // the hand list and rules.
            if !translit::rewrite_items(self, opt.lang, &mut owned) {
                let english = self.english(opt.embedded_english);
                hi::roman::rewrite(&mut owned, &hi, english.as_ref());
            }
            items = &owned;
        }
        // Romanised Bodo: Latin words that are not English are written in
        // Devanagari by the Bodo rules.
        if opt.hinglish && opt.lang == Lang::Brx {
            owned = items.to_vec();
            let english = self.english(opt.embedded_english);
            brx::rewrite_roman(&mut owned, |w| {
                english.as_ref().is_some_and(|e| e.in_lexicon(w))
            });
            items = &owned;
        }
        // Romanised Santali: Latin words that are not English are written in
        // Ol Chiki by the Santali rules.
        if opt.hinglish && opt.lang == Lang::Sat {
            owned = items.to_vec();
            let english = self.english(opt.embedded_english);
            sat::rewrite_roman(&mut owned, |w| {
                english.as_ref().is_some_and(|e| e.in_lexicon(w))
            });
            items = &owned;
        }
        // Romanised Meitei: Latin words that are not English are written in
        // Meetei Mayek by the Meitei rules.
        if opt.hinglish && opt.lang == Lang::Mni {
            owned = items.to_vec();
            let english = self.english(opt.embedded_english);
            mni::rewrite_roman(&mut owned, |w| {
                english.as_ref().is_some_and(|e| e.in_lexicon(w))
            });
            for it in &mut owned {
                if let Some(t) = mni::prepare(&it.text) {
                    it.text = t;
                }
            }
            items = &owned;
        }
        // Romanised Kashmiri: Latin words that are not English are written
        // in Perso-Arabic script by the Kashmiri rules.
        if opt.hinglish && opt.lang == Lang::Ks {
            owned = items.to_vec();
            let english = self.english(opt.embedded_english);
            ks::rewrite_roman(&mut owned, |w| {
                english.as_ref().is_some_and(|e| e.in_lexicon(w))
            });
            items = &owned;
        }
        let mut out: Vec<WordOut> = Vec::with_capacity(items.len());
        let n = items.len();
        let mut i = 0;
        while i < n {
            let lang = route(&items[i]);
            let mut j = i + 1;
            while j < n && route(&items[j]) == lang {
                j += 1;
            }
            let last = j == n;
            let span = &items[i..j];
            match lang {
                Lang::Hi => out.extend(hi.span(span, last, compat)),
                Lang::Ar => out.extend(ar::span(span, last, compat, lang)),
                Lang::Cmn | Lang::Yue => {
                    self.want(lang, false);
                    let d = self.data[lang.index()].get();
                    out.extend(zh::span(span, last, compat, d, lang));
                }
                Lang::He => out.extend(he::span(
                    span,
                    last,
                    compat,
                    lang,
                    self.data[Lang::He.index()].get(),
                )),
                Lang::Bho | Lang::Mai | Lang::Mag => {
                    out.extend(bho::span(&hi, span, last, compat, lang))
                }
                l if compat && l.hindi_voice() => {
                    out.extend(bho::span(&hi, span, last, true, lang))
                }
                l if l.latin().is_some() => {
                    self.want(l, false);
                    let t = self.data[Self::data_lang(l).index()].get();
                    out.extend(l.latin().unwrap().span(span, last, compat, l, t));
                }
                Lang::Ko => out.extend(ko::span(span, i == 0, compat)),
                Lang::Th => {
                    self.want(Lang::Th, false);
                    out.extend(th::span(span, self.data[Lang::Th.index()].get()));
                }
                Lang::Fa if !compat => {
                    self.want(Lang::Fa, false);
                    let g = Lang::Fa.indic().expect("fa.lang");
                    out.extend(fa::span(g, span, last, self.data[Lang::Fa.index()].get()));
                }
                l if l.indic().is_some() => {
                    let g = l.indic().unwrap();
                    self.want(l, false);
                    out.extend(g.span(span, last, compat, l, self.data[l.index()].get()));
                }
                l => {
                    if let Some(e) = self.english(l) {
                        let mut ws = e.span(span, last, compat);
                        // Compatible mode leaves the pack out: on the development
                        // set it moved agreement with the reference slightly away
                        // (en-US PER 1.16 -> 1.18 %, en-GB 1.41 -> 1.42 %).
                        let wiki = if compat {
                            None
                        } else {
                            self.wikipron[l.index()].get()
                        };
                        let mut from_pack = vec![false; ws.len()];
                        if let Some(wd) = wiki {
                            // Words and names outside the own lexicon: the WikiPron pack.
                            for (w, hit) in ws.iter_mut().zip(from_pack.iter_mut()) {
                                let t = w.text.as_str();
                                if t.contains(' ') || !t.chars().all(char::is_alphabetic) {
                                    continue;
                                }
                                let lower = t.to_lowercase();
                                if e.knows(&lower) {
                                    continue;
                                }
                                let capital = t.chars().next().is_some_and(char::is_uppercase);
                                let mut s = String::new();
                                let keys = if capital {
                                    [format!("^{lower}"), lower.clone()]
                                } else {
                                    [lower.clone(), format!("^{lower}")]
                                };
                                if keys.iter().any(|k| wd.lookup(k, &mut s)) {
                                    w.ipa = wiki::with_stress(&s, &w.ipa, l);
                                    *hit = true;
                                }
                            }
                        }
                        if !compat && opt.lang.is_english() {
                            // Indian names in English text (improved mode).
                            for (w, _) in ws.iter_mut().zip(&from_pack).filter(|x| !*x.1) {
                                let t = w.text.as_str();
                                let capital = t.chars().next().is_some_and(char::is_uppercase)
                                    && t.chars().skip(1).all(char::is_lowercase);
                                // Listed Arabic given names: English dictionaries
                                // give many of them English stress (Mahmoud, Khaled).
                                if capital
                                    && african::arabic_name(t)
                                    && !e.in_lexicon(&format!("^{}", t.to_lowercase()))
                                {
                                    let ar = african::read_arabic(t, l == Lang::EnGb);
                                    if !african::english_reading_fits(&w.ipa, &ar) {
                                        w.ipa = ar;
                                    }
                                    continue;
                                }
                                if capital && !t.contains(' ') && !e.knows(&t.to_lowercase()) {
                                    let horn = african::horn_name(t)
                                        && names::indic_score(e.name_model(), t)
                                            < 2 * names::INDIC_THRESHOLD;
                                    if horn
                                        || african::strongly_african(t)
                                        || african::prefer_over_indian(t)
                                    {
                                        w.ipa = african::read(t, l == Lang::EnGb);
                                    } else if let Some(ipa) =
                                        names::indian_name(e.name_model(), t, &hi)
                                    {
                                        w.ipa = ipa;
                                    } else if african::looks_african(t) {
                                        // African names (improved mode).
                                        w.ipa = african::read(t, l == Lang::EnGb);
                                    }
                                }
                            }
                        }
                        if opt.lang.hindi_like() {
                            hi::adapt_english(&mut ws, compat);
                        }
                        out.extend(ws);
                    }
                }
            }
            i = j;
        }
        out.retain(|w| !w.ipa.is_empty());
        out
    }

    /// Load misaki's dictionaries from their JSON text (`us_gold.json` and
    /// `us_silver.json`, or the `gb_` files for [`Lang::EnGb`]) in place of the
    /// built-in copy, for example a newer misaki release. Takes `&self` so that
    /// a shared phonemizer can be given them once; a second call for the same
    /// accent is an error.
    pub fn load_misaki(
        &self,
        lang: Lang,
        gold_json: &str,
        silver_json: &str,
    ) -> Result<(), String> {
        let slot = match lang {
            Lang::EnUs => 0,
            Lang::EnGb => 1,
            _ => return Err("misaki dictionaries exist for en-us and en-gb only".into()),
        };
        let lex = kokoro::MisakiLexicon::from_json(gold_json, silver_json, slot == 1)?;
        self.misaki[slot]
            .set(std::sync::Arc::new(lex))
            .map_err(|_| "misaki dictionaries are already loaded for this accent".to_string())
    }

    /// Load a compiled Kokoro English image (`kokoro-en-us.ucd` or
    /// `kokoro-en-gb.ucd`) at run time, for builds without the
    /// `embed-kokoro` feature (the WebAssembly package fetches it on demand).
    pub fn load_kokoro(&self, bytes: Vec<u8>) -> Result<Lang, String> {
        self.load_kokoro_data(Data::from_vec(bytes).map_err(|e| e.to_string())?)
    }

    fn load_kokoro_data(&self, data: Data) -> Result<Lang, String> {
        let lex = kokoro::MisakiLexicon::from_image(data)?;
        let (slot, lang) = if lex.british() {
            (1, Lang::EnGb)
        } else {
            (0, Lang::EnUs)
        };
        self.kokoro_packs[slot]
            .set(std::sync::Arc::new(lex))
            .map_err(|_| "Kokoro English data is already loaded for this accent".to_string())?;
        Ok(lang)
    }

    /// True when the Kokoro English front end has its dictionaries for
    /// `lang` (loaded, or compiled in).
    pub fn has_misaki(&self, lang: Lang) -> bool {
        self.misaki_lexicon(lang).is_some()
    }

    /// The dictionaries in use: ones loaded explicitly win over the built-in ones.
    fn misaki_lexicon(&self, lang: Lang) -> Option<&kokoro::MisakiLexicon> {
        let slot = match lang {
            Lang::EnUs => 0,
            Lang::EnGb => 1,
            _ => return None,
        };
        if let Some(l) = self.misaki[slot].get().or(self.kokoro_packs[slot].get()) {
            return Some(l);
        }
        #[cfg(feature = "embed-kokoro")]
        {
            static BUILT_IN: [std::sync::OnceLock<Option<kokoro::MisakiLexicon>>; 2] =
                [std::sync::OnceLock::new(), std::sync::OnceLock::new()];
            let bytes: &'static [u8] = if slot == 0 {
                include_bytes!("../data/kokoro-en-us.ucd")
            } else {
                include_bytes!("../data/kokoro-en-gb.ucd")
            };
            return BUILT_IN[slot]
                .get_or_init(|| {
                    Data::from_static(bytes)
                        .ok()
                        .and_then(|d| kokoro::MisakiLexicon::from_image(d).ok())
                })
                .as_ref();
        }
        #[allow(unreachable_code)]
        None
    }

    /// Kokoro tokens for English text with misaki's conventions (the front end
    /// Kokoro's English voices were trained on), or `None` when no misaki
    /// dictionaries are available for `lang` (built without `embed-kokoro`
    /// and nothing loaded). Words outside those
    /// dictionaries are read by uccharan's own rules and mapped to misaki's
    /// phone set; Devanagari words by the Hindi rules.
    pub fn kokoro_english(&self, text: &str, lang: Lang) -> Option<String> {
        let lex = self.misaki_lexicon(lang)?;
        // The role misaki gives to espeak-ng: read the token with uccharan's own
        // (reference-compatible) rules and map the result to misaki's phones.
        let mut opt = Options::new(lang);
        opt.normalize = Normalize::EspeakLike;
        let fallback = |word: &str| -> Option<String> {
            let mut parts: Vec<String> = Vec::new();
            for s in self.analyze(word, &opt) {
                for c in s.clauses {
                    for w in c.words {
                        parts.push(if !w.lang.is_english() {
                            w.ipa.replace('-', "")
                        } else {
                            kokoro::espeak_style_to_misaki(&w.ipa, lang == Lang::EnGb)
                        });
                    }
                }
            }
            (!parts.is_empty()).then(|| parts.join(" "))
        };
        let out = kokoro::phonemize(lex, &scale::english_amounts(text), &fallback);
        Some(
            profile::nfd(&out)
                .chars()
                .filter(|c| profile::KOKORO_VOCAB.iter().any(|v| v.0 == *c))
                .collect(),
        )
    }

    /// Official Chotu mixed-text English token: spell letter acronyms and use
    /// the project's technical-word IPA before falling back to Kokoro English.
    fn chotu_english_token(&self, tok: &str) -> Option<String> {
        let upper = tok.to_ascii_uppercase();
        if let Some(ipa) = chotu_tech_ipa(&upper) {
            return Some(ipa.to_string());
        }
        if chotu_is_letter_acronym(tok) {
            let parts: Vec<String> = tok
                .chars()
                .filter_map(chotu_letter_ipa)
                .map(str::to_string)
                .collect();
            if parts.len() == tok.chars().count() && !parts.is_empty() {
                return Some(chotu_join_compact(&parts));
            }
        }
        self.kokoro_english(tok, Lang::EnUs)
    }

    /// One line of output in a profile, as [`profile::render_text`] but with
    /// the Kokoro English front end used for [`profile::Profile::Kokoro`]
    /// when its dictionaries are loaded.
    pub fn render(
        &self,
        text: &str,
        opt: &Options,
        prof: profile::Profile,
        punctuation: bool,
    ) -> String {
        if prof == profile::Profile::Kokoro && opt.lang.is_english() {
            if let Some(k) = self.kokoro_english(text, opt.lang) {
                return k;
            }
        }
        if prof == profile::Profile::Kokoro && opt.lang == Lang::Ja {
            // misaki's Japanese front end, as the Kokoro Japanese voices were trained.
            self.want(Lang::Ja, true);
            return profile::nfd(&ja::kokoro(self, text))
                .chars()
                .filter(|c| profile::KOKORO_VOCAB.iter().any(|v| v.0 == *c))
                .collect();
        }
        if prof == profile::Profile::Kokoro && opt.lang == Lang::Cmn {
            // misaki's Chinese front end, as the Kokoro Chinese voices were trained.
            self.want(Lang::Cmn, true);
            let d = self.data[Lang::Cmn.index()].get();
            // Official Chotu mixed-text frontends phonemise each English word
            // separately; doing it as one span changes function-word stress.
            // Keep the opt-in Chotu mode word-level for mixed text only.
            let has_han = text.chars().any(zh::is_han);
            let english = |t: &str| {
                if opt.chotu_tone && has_han {
                    let words: Vec<&str> = t.split_whitespace().collect();
                    let parts: Vec<String> = words
                        .iter()
                        .filter_map(|w| self.chotu_english_token(w))
                        .collect();
                    if !words.is_empty() && parts.len() == words.len() {
                        return Some(parts.join(" "));
                    }
                }
                self.kokoro_english(t, Lang::EnUs)
            };
            return profile::nfd(&zh::misaki(text, d, &english, opt.chotu_tone))
                .chars()
                .filter(|c| profile::KOKORO_VOCAB.iter().any(|v| v.0 == *c))
                .collect();
        }
        if prof == profile::Profile::Kokoro && !opt.lang.is_english() {
            // misaki's espeak-ng front end, as Kokoro's Spanish, French,
            // Hindi, Italian and Portuguese voices were trained.
            return profile::kokoro_espeak_text(text, &|t| self.analyze(t, opt));
        }
        let sentences = self.analyze(text, opt);
        match prof {
            profile::Profile::EspeakIpa => profile::espeak_ipa(
                &sentences,
                punctuation,
                opt.keep_language_flags.then_some(opt.lang),
            ),
            other => profile::render_text(&sentences, other, opt.lang, punctuation),
        }
    }

    /// Phonemize to a single espeak-style IPA string with punctuation kept
    /// (`həlˈoʊ, wˈɜːld.`). Use [`profile`] for the other output shapes.
    pub fn phonemize(&self, text: &str, opt: &Options) -> String {
        profile::espeak_ipa(
            &self.analyze(text, opt),
            true,
            opt.keep_language_flags.then_some(opt.lang),
        )
    }

    /// Phonemize several texts with all available cores on native targets
    /// and sequentially elsewhere.
    pub fn phonemize_batch(&self, texts: &[&str], opt: &Options) -> Vec<String> {
        self.render_batch(texts, opt, profile::Profile::EspeakIpa, true, 0)
    }

    /// Render several texts to one line each (see [`profile::render_text`])
    /// on `threads` worker threads; `0` means one per available core. The
    /// phonemizer is shared by reference: no locks, no per-thread state.
    pub fn render_batch(
        &self,
        texts: &[&str],
        opt: &Options,
        profile: profile::Profile,
        punctuation: bool,
        threads: usize,
    ) -> Vec<String> {
        let one = |t: &&str| -> String { self.render(t, opt, profile, punctuation) };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let wanted = if threads == 0 {
                std::thread::available_parallelism().map_or(1, |n| n.get())
            } else {
                threads
            };
            let workers = wanted.min(texts.len() / 4).max(1);
            if workers > 1 {
                let chunk = texts.len().div_ceil(workers);
                let mut out: Vec<String> = Vec::with_capacity(texts.len());
                std::thread::scope(|s| {
                    let handles: Vec<_> = texts
                        .chunks(chunk)
                        .map(|part| s.spawn(move || part.iter().map(one).collect::<Vec<_>>()))
                        .collect();
                    for h in handles {
                        out.extend(h.join().unwrap_or_default());
                    }
                });
                return out;
            }
        }
        let _ = threads;
        texts.iter().map(one).collect()
    }
}

/// Technical acronyms read as words by the official Chotu English frontend.
fn chotu_tech_ipa(tok: &str) -> Option<&'static str> {
    match tok {
        "JSON" => Some("ʤˈAsᵊn"),
        "ONNX" => Some("ˈɑnɪks"),
        "CUDA" => Some("kˈudə"),
        "WASM" => Some("wˈɑzᵊm"),
        "YAML" => Some("jˈæmᵊl"),
        "INT" => Some("ˈɪnt"),
        "UINT" => Some("jˈuˌɪnt"),
        "NUMPY" => Some("nˈʌmpˌI"),
        "PYTORCH" => Some("pˈItˌɔɹʧ"),
        "PYTHON" => Some("pˈIθˌɑn"),
        "GITHUB" => Some("ɡˈɪthˌʌb"),
        "GITLAB" => Some("ɡˈɪtlˌæb"),
        "RUST" => Some("ɹˈʌst"),
        "LINUX" => Some("lˈɪnəks"),
        "DOCKER" => Some("dˈɑkɚ"),
        "MACOS" => Some("mˈækˌOˌɛs"),
        "IOS" => Some("ˈIˌOˌɛs"),
        "LORA" => Some("lˈɔɹə"),
        "DORA" => Some("dˈɔɹə"),
        "GGUF" => Some("ʤˈiʤˌijˌuˌɛf"),
        "SAFETENSORS" => Some("sˈAftˌɛnsɚz"),
        "KUBERNETES" => Some("kˌubɚnˈɛtiz"),
        "TENSA" => Some("tˈɛnsə"),
        "TENSOR" => Some("tˈɛnsɚ"),
        "QWEN" => Some("ʧwˈɛn"),
        "LLAMA" => Some("lˈɑmə"),
        "DEEPSEEK" => Some("dˈipsˌik"),
        "GEMINI" => Some("ʤˈɛmənˌI"),
        "CLAUDE" => Some("klˈɔd"),
        "OPENAI" => Some("ˈOpənˌAˌI"),
        "AWS" => Some("ˈAdˌʌbᵊljˌuˌɛs"),
        "GCP" => Some("ʤˈisˌipˌi"),
        "GRPC" => Some("ʤˈiˌɑɹpˌisˌi"),
        "OAUTH" => Some("ˈOˌɔθ"),
        "JWT" => Some("ʤˈAdˌʌbᵊljˌutˌi"),
        "SIMD" => Some("sˈɪmdˌi"),
        "WEBGPU" => Some("wˈɛbʤˌipˌijˌu"),
        "TYPESCRIPT" => Some("tˈIpskɹˌɪpt"),
        "JAVASCRIPT" => Some("ʤˈɑvəskɹˌɪpt"),
        "POSTGRES" => Some("pˈOstɡɹˌɛs"),
        "REDIS" => Some("ɹˈɛdɪs"),
        "KAFKA" => Some("kˈɑfkə"),
        "FASTAPI" => Some("fˈæstˌApˌiˌI"),
        "NEXTJS" => Some("nˈɛkstʤˌAˌɛs"),
        _ => None,
    }
}

/// Acronyms the official Chotu frontend spells letter by letter.
const CHOTU_SPELL_ACRONYMS: &[&str] = &[
    "AI", "API", "ASR", "CD", "CI", "CLI", "CPU", "CSS", "CSV", "DB", "DNS", "FPS", "GPU", "HTML",
    "HTTP", "HTTPS", "ID", "IO", "LLM", "ML", "OS", "PDF", "PNG", "PR", "QA", "QPS", "RGB", "RPC",
    "RTF", "RTT", "SDK", "SQL", "SSH", "SSL", "TCP", "TLS", "TPS", "TTS", "UDP", "UI", "URI",
    "URL", "UTF", "UX", "WAV", "XML",
];

fn chotu_is_letter_acronym(tok: &str) -> bool {
    if tok.len() < 2 || tok.len() > 5 || !tok.chars().all(|c| c.is_ascii_uppercase()) {
        return false;
    }
    if chotu_tech_ipa(tok).is_some() {
        return false;
    }
    if CHOTU_SPELL_ACRONYMS.contains(&tok) {
        return true;
    }
    !tok.chars().any(|c| "AEIOU".contains(c))
}

fn chotu_letter_ipa(c: char) -> Option<&'static str> {
    match c {
        'A' => Some("ˈA"),
        'B' => Some("bˈi"),
        'C' => Some("sˈi"),
        'D' => Some("dˈi"),
        'E' => Some("ˈi"),
        'F' => Some("ˈɛf"),
        'G' => Some("ʤˈi"),
        'H' => Some("ˈAʧ"),
        'I' => Some("ˈI"),
        'J' => Some("ʤˈA"),
        'K' => Some("kˈA"),
        'L' => Some("ˈɛl"),
        'M' => Some("ˈɛm"),
        'N' => Some("ˈɛn"),
        'O' => Some("ˈO"),
        'P' => Some("pˈi"),
        'Q' => Some("kjˈu"),
        'R' => Some("ˈɑɹ"),
        'S' => Some("ˈɛs"),
        'T' => Some("tˈi"),
        'U' => Some("jˈu"),
        'V' => Some("vˈi"),
        'W' => Some("dˈʌbᵊljˌu"),
        'X' => Some("ˈɛks"),
        'Y' => Some("wˈI"),
        'Z' => Some("zˈi"),
        _ => None,
    }
}

/// Join letter names into one compact acronym; only the first keeps primary stress.
fn chotu_join_compact(parts: &[String]) -> String {
    let clean: Vec<&str> = parts
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if clean.len() == 1 {
        return clean[0].to_string();
    }
    let mut out = clean[0].to_string();
    for p in &clean[1..] {
        out.push_str(&p.replace('ˈ', "ˌ"));
    }
    out
}
