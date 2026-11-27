//! Persian (Iran): letter forms, the reference voice's habits, and the
//! improved-mode reader with ezafe and stress.
//!
//! Persian is written in the Arabic script without most short vowels: كتاب
//! is ketɑb, but the spelling shows only k, t, ɑ, b. Arabic-script text
//! mixes two forms of ye and kaf (Arabic ي ك, Persian ی ک), which read the
//! same; [`prepare`] writes the Persian forms. Words are often written in
//! parts joined by the zero-width non-joiner (ZWNJ, U+200C, the
//! "half-space": می‌روم, کتاب‌ها), which stays inside the word.
//!
//! **Compatible mode** reads a word with the language file `lang/fa.lang`
//! and the word table (`fa.ucd`), as for Urdu and Sindhi. The reference
//! voice also says the name of a full stop, comma, colon, semicolon,
//! question or exclamation mark written straight before a letter
//! (`سلام.چطوری` "salˈɑm nˈoqteː tʃetˈori"), which [`prepare`] reproduces.
//!
//! **Improved mode** ([`span`]) reads a word from the vowelled word list of
//! the table (entries `~word`, from the HomoRich dataset, CC0); a word not
//! in the list is split into a known stem and its affixes (the plural ها,
//! the verbal prefixes می and نمی, the personal endings and the pronoun
//! clitics); what is still unknown is read with the compatible reading,
//! whose vowels come from the corpus word list. Stress and ezafe follow the
//! grammars (A. K. S. Lambton, "Persian Grammar", 1953; G. Windfuhr,
//! "Persian Grammar: History and State of its Study", 1979; Wikipedia,
//! "Persian grammar", "Persian phonology", CC BY-SA 4.0):
//!
//! - a word is stressed on its last syllable, the plural ها and the
//!   comparative تر, ترین included;
//! - the personal endings, the pronoun clitics (ـم ـت ـش ـمان ـتان ـشان),
//!   the indefinite ـی, the copula (است, ـم ـی ـیم ـید ـند) and the ezafe
//!   are unstressed: کتابم ketˈɑbam, کردند kˈardand;
//! - the verbal prefixes می, نمی (on its ne), ن and ب take the stress:
//!   می‌روم mˈiravam, نمی‌روم nˈemiravam, نرفت nˈaraft, برو bˈoro;
//! - prepositions, conjunctions and را are unstressed.
//!
//! The ezafe (ـِ, after a vowel ـیِ) links a noun to the word that
//! describes it (کتاب من ketˈɑbe man). It is rarely written; the word list
//! records, for each word, how often HomoRich's speakers add it when another
//! word follows in the clause, and how often the word before takes it, and
//! [`span`] adds it where both are likely. A written ezafe (ۀ, هٔ, or ی after
//! ها) is always read.
//!
//! [`expand_chunk`] reads what Persian writes with digits in improved and
//! normalise-only mode: ordinals (۵م, ۵ام, ۵مین), decimals (۳٫۵, ۳/۵),
//! dates (۱۴۰۲/۰۵/۱۲ with the Solar Hijri months, ۲۰۲۴/۰۵/۱۲ and
//! ۱۲/۰۵/۲۰۲۴ with the Gregorian ones), clock times (۱۰:۳۰) and amounts
//! with the rial sign ﷼, $ and €.

use crate::data::Data;
use crate::indic::Indic;
use crate::langdef::Numbers;
use crate::norm::Item;
use crate::{Lang, WordOut};

const ZWNJ: char = '\u{200c}';

/// Arabic letter forms written as their Persian equivalents, tatweel and
/// bidirectional marks removed; in compatible mode, punctuation written
/// straight before a letter becomes the word the reference voice says for
/// it. `None` when nothing changes.
pub fn prepare(text: &str, compat: bool) -> Option<String> {
    let cs: Vec<char> = text.chars().collect();
    let letter = |c: Option<&char>| c.is_some_and(|&c| is_letter(c));
    let mut out = String::with_capacity(text.len() + 16);
    let mut changed = false;
    for (i, &c) in cs.iter().enumerate() {
        let r = match c {
            'ي' | 'ى' => Some("ی"),
            'ك' => Some("ک"),
            'ـ' | '\u{200e}' | '\u{200f}' => Some(""),
            _ => None,
        };
        if let Some(r) = r {
            out.push_str(r);
            changed = true;
            continue;
        }
        if compat && letter(cs.get(i + 1)) {
            if let Some(name) = punct_name(c) {
                out.push(' ');
                out.push_str(name);
                out.push(' ');
                changed = true;
                continue;
            }
        }
        out.push(c);
    }
    changed.then_some(out)
}

/// The word (a key of `lang/fa.lang`'s `[words]`) that the reference voice
/// says for a punctuation mark written straight before a letter.
fn punct_name(c: char) -> Option<&'static str> {
    Some(match c {
        '.' => "ـنقطه",
        '،' => "ـویرگول",
        ':' => "ـدونقطه",
        '؛' => "ـنقطه‌ویرگول",
        '!' => "ـعلامت‌تعجب",
        '؟' => "ـعلامت‌سوال",
        _ => return None,
    })
}

/// A letter of the Persian alphabet (or an Arabic letter form, or a mark).
pub fn is_letter(c: char) -> bool {
    matches!(c, '\u{0621}'..='\u{063a}' | '\u{0641}'..='\u{0655}' | '\u{0670}'
        | 'پ' | 'چ' | 'ژ' | 'ک' | 'گ' | 'ی' | 'ۀ')
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'o' | 'i' | 'u' | 'ɑ')
}

/// Prepositions, conjunctions and the object marker: no stress in running
/// text.
const UNSTRESSED: &[&str] = &[
    "به", "از", "در", "با", "بر", "تا", "که", "و", "را", "یا", "چون", "اگر", "پس",
];

/// Common present stems and their readings (Lambton, appendix of verbs),
/// without the ب of the subjunctive.
const PRESENT: &[(&str, &str)] = &[
    ("کن", "kon"),
    ("شو", "ʃav"),
    ("دار", "dɑr"),
    ("رو", "rav"),
    ("گو", "ɡu"),
    ("ده", "deh"),
    ("آی", "ɑj"),
    ("خواه", "xɑh"),
    ("توان", "tavɑn"),
    ("باش", "bɑʃ"),
    ("بین", "bin"),
    ("گیر", "ɡir"),
    ("زن", "zan"),
    ("خور", "xor"),
    ("ساز", "sɑz"),
    ("آور", "ɑvar"),
    ("مان", "mɑn"),
    ("رس", "ras"),
    ("دان", "dɑn"),
    ("نویس", "nevis"),
    ("خوان", "xɑn"),
    ("پرس", "pors"),
    ("گذار", "ɡozɑr"),
    ("گرد", "ɡard"),
    ("کش", "keʃ"),
    ("فرست", "ferest"),
    ("پوش", "puʃ"),
    ("شنو", "ʃenav"),
    ("یاب", "jɑb"),
    ("افت", "oft"),
    ("اندیش", "andiʃ"),
    ("نشین", "neʃin"),
    ("خند", "xand"),
    ("پذیر", "pazir"),
    ("فروش", "foruʃ"),
    ("خر", "xar"),
    ("بند", "band"),
    ("ریز", "riz"),
    ("بر", "bar"),
    ("شناس", "ʃenɑs"),
    ("گذر", "ɡozar"),
    ("کوش", "kuʃ"),
    ("ترس", "tars"),
    ("جو", "dʒu"),
    ("دو", "dav"),
    ("بخش", "baxʃ"),
    ("سوز", "suz"),
    ("پز", "paz"),
    ("شکن", "ʃekan"),
    ("رسان", "resɑn"),
    ("نما", "nemɑ"),
    ("گشا", "ɡoʃɑ"),
    ("خواب", "xɑb"),
    ("چین", "tʃin"),
    ("ران", "rɑn"),
    ("خیز", "xiz"),
    ("آموز", "ɑmuz"),
    ("پرداز", "pardɑz"),
    ("انداز", "andɑz"),
    ("ایست", "ist"),
];

/// Common past stems and their readings.
const PAST: &[(&str, &str)] = &[
    ("کرد", "kard"),
    ("شد", "ʃod"),
    ("داشت", "dɑʃt"),
    ("رفت", "raft"),
    ("گفت", "ɡoft"),
    ("داد", "dɑd"),
    ("آمد", "ɑmad"),
    ("خواست", "xɑst"),
    ("توانست", "tavɑnest"),
    ("بود", "bud"),
    ("دید", "did"),
    ("گرفت", "ɡereft"),
    ("زد", "zad"),
    ("خورد", "xord"),
    ("ساخت", "sɑxt"),
    ("آورد", "ɑvard"),
    ("ماند", "mɑnd"),
    ("رسید", "resid"),
    ("دانست", "dɑnest"),
    ("نوشت", "neveʃt"),
    ("خواند", "xɑnd"),
    ("پرسید", "porsid"),
    ("گذاشت", "ɡozɑʃt"),
    ("گشت", "ɡaʃt"),
    ("کشید", "keʃid"),
    ("فرستاد", "ferestɑd"),
    ("پوشید", "puʃid"),
    ("شنید", "ʃenid"),
    ("یافت", "jɑft"),
    ("افتاد", "oftɑd"),
    ("اندیشید", "andiʃid"),
    ("نشست", "neʃast"),
    ("خندید", "xandid"),
    ("پذیرفت", "paziroft"),
    ("فروخت", "foruxt"),
    ("خرید", "xarid"),
    ("بست", "bast"),
    ("ریخت", "rixt"),
    ("برد", "bord"),
    ("شناخت", "ʃenɑxt"),
    ("گذشت", "ɡozaʃt"),
    ("کوشید", "kuʃid"),
    ("ترسید", "tarsid"),
    ("جست", "dʒost"),
    ("دوید", "david"),
    ("بخشید", "baxʃid"),
    ("سوخت", "suxt"),
    ("پخت", "poxt"),
    ("شکست", "ʃekast"),
    ("رساند", "resɑnd"),
    ("کاشت", "kɑʃt"),
    ("نمود", "nemud"),
    ("گشود", "ɡoʃud"),
    ("خوابید", "xɑbid"),
    ("چید", "tʃid"),
    ("راند", "rɑnd"),
    ("خاست", "xɑst"),
    ("زیست", "zist"),
    ("نهاد", "nehɑd"),
    ("آموخت", "ɑmuxt"),
    ("آفرید", "ɑfarid"),
    ("پرداخت", "pardɑxt"),
    ("انداخت", "andɑxt"),
    ("ایستاد", "istɑd"),
];

/// Personal endings of the verb, longest first: written form and reading.
const ENDINGS: &[(&str, &str)] = &[
    ("ند", "and"),
    ("ید", "id"),
    ("یم", "im"),
    ("م", "am"),
    ("ی", "i"),
    ("د", "ad"),
    ("", ""),
];

/// Pronoun clitics and the indefinite ـی after a noun, longest first:
/// written form, reading after a consonant, reading after a vowel.
const CLITICS: &[(&str, &str, &str)] = &[
    ("‌هایی", "hɑji", "hɑji"),
    ("‌شان", "eʃɑn", "ʃɑn"),
    ("‌تان", "etɑn", "tɑn"),
    ("‌مان", "emɑn", "mɑn"),
    ("شان", "eʃɑn", "ʃɑn"),
    ("تان", "etɑn", "tɑn"),
    ("مان", "emɑn", "mɑn"),
    ("‌ای", "i", "ʔi"),
    ("‌ام", "am", "ʔam"),
    ("‌ات", "at", "ʔat"),
    ("‌اش", "aʃ", "ʔaʃ"),
    ("‌اند", "and", "ʔand"),
    ("‌ایم", "im", "ʔim"),
    ("‌اید", "id", "ʔid"),
    ("‌است", "ʔast", "ʔast"),
    ("ای", "i", "ʔi"),
    ("ام", "am", "m"),
    ("ات", "at", "t"),
    ("اش", "aʃ", "ʃ"),
    ("ی", "i", "ji"),
    ("م", "am", "m"),
    ("ت", "at", "t"),
    ("ش", "aʃ", "ʃ"),
];

/// Stressed suffixes: written form, reading after a consonant, after a
/// vowel.
const SUFFIXES: &[(&str, &str, &str)] = &[
    ("‌های", "hɑj", "hɑj"),
    ("‌ها", "hɑ", "hɑ"),
    ("‌ترین", "tarin", "tarin"),
    ("‌تر", "tar", "tar"),
    ("های", "hɑj", "hɑj"),
    ("ها", "hɑ", "hɑ"),
    ("ترین", "tarin", "tarin"),
    ("تر", "tar", "tar"),
    ("‌ان", "ɑn", "jɑn"),
    ("ان", "ɑn", "jɑn"),
    ("‌مین", "omin", "omin"),
    ("مین", "omin", "omin"),
];

/// A word's reading: phonemes without stress, the vowel that takes the
/// stress (`None`: none), and its ezafe statistics.
#[derive(Clone, Debug, Default)]
struct Reading {
    ipa: String,
    stress: Option<usize>,
    /// How often the word takes the ezafe before another word (tenths).
    ez: Option<u8>,
    /// How often the word before it takes the ezafe (tenths).
    rc: Option<u8>,
    /// The word is a verb form (never takes the ezafe).
    verb: bool,
}

fn vowels(s: &str) -> usize {
    s.chars().filter(|&c| is_vowel(c)).count()
}

/// The vowelled list's reading of a word: (reading, ezafe, before).
fn listed(word: &str, table: Option<&Data>) -> Option<(String, Option<u8>, Option<u8>)> {
    let t = table?;
    let mut s = String::new();
    if !t.lookup(&format!("~{word}"), &mut s) {
        return None;
    }
    let first = s.split('|').next().unwrap_or("");
    let mut f = first.split(';');
    let ipa = f.next()?.to_string();
    let num = |x: Option<&str>| x.and_then(|v| v.parse::<u8>().ok());
    let ez = num(f.next());
    let rc = num(f.next());
    Some((ipa, ez, rc))
}

/// The reading of a word in improved mode, with its stress.
fn read_word(word: &str, table: Option<&Data>, g: &Indic) -> Reading {
    let mut r = if let Some((ipa, ez, rc)) = listed(word, table) {
        // A verb form whose listed reading has the consonants of its parts
        // but other vowels is a colloquial form (رفتم roftam): its parts give
        // the standard one.
        // Only a past stem, without a prefix or with می, and an ending that
        // makes no other word (شدید, رسید are also adjectives and nouns).
        let consonants = |s: &str| s.chars().filter(|&c| !is_vowel(c)).collect::<String>();
        let standard = verb_parts(word)
            .filter(|p| p.past && matches!(p.prefix, "" | "می‌" | "می" | "نمی‌" | "نمی"))
            .filter(|p| !matches!(p.ending, "id" | "ad"))
            .and_then(|_| verb(word));
        match standard {
            Some(v) if v.ipa != ipa && consonants(&v.ipa) == consonants(&ipa) => v,
            _ => Reading {
                ipa,
                stress: None,
                ez,
                rc,
                verb: false,
            },
        }
    } else if let Some(r) = analyse(word, table) {
        r
    } else if word.contains(ZWNJ) {
        // Parts joined by the ZWNJ: each read by itself.
        let mut ipa = String::new();
        for p in word.split(ZWNJ).filter(|p| !p.is_empty()) {
            ipa.push_str(&read_word(p, table, g).ipa);
        }
        Reading {
            ipa,
            ..Reading::default()
        }
    } else {
        Reading {
            ipa: from_compat(&g.read(word, true, false, table)),
            ..Reading::default()
        }
    };
    if r.stress.is_none() {
        stress_by_spelling(word, &mut r, table);
    }
    // No glottal stop is written before a word's first vowel.
    if r.ipa.starts_with('ʔ') && r.ipa[2..].starts_with(is_vowel) {
        r.ipa.drain(..2);
        r.stress = r.stress.map(|s| s.min(vowels(&r.ipa).saturating_sub(1)));
    }
    r
}

/// Compatible-mode phonemes as improved-mode ones.
fn from_compat(s: &str) -> String {
    let s = crate::ipa::strip_stress(s);
    s.replace("q1", "ɢ").replace(['ː', ' '], "")
}

/// A word not in the list, read as a stem in the list with its affixes.
fn analyse(word: &str, table: Option<&Data>) -> Option<Reading> {
    // A verb: prefix, stem, ending.
    if let Some(r) = verb(word) {
        return Some(r);
    }
    // Stem + clitic (unstressed).
    for &(suf, after_c, after_v) in CLITICS {
        let Some(stem) = word.strip_suffix(suf) else {
            continue;
        };
        let stem = stem.trim_end_matches(ZWNJ);
        if stem.chars().count() < 2 {
            continue;
        }
        let Some(mut s) = stem_reading(stem, table) else {
            continue;
        };
        let v = s.ipa.ends_with(is_vowel);
        let stress = vowels(&s.ipa).checked_sub(1).or(s.stress);
        s.ipa.push_str(if v { after_v } else { after_c });
        s.stress = s.stress.or(stress);
        return Some(s);
    }
    // Stem + stressed suffix.
    for &(suf, after_c, after_v) in SUFFIXES {
        let Some(stem) = word.strip_suffix(suf) else {
            continue;
        };
        let stem = stem.trim_end_matches(ZWNJ);
        if stem.chars().count() < 2 {
            continue;
        }
        let Some((mut ipa, ez, rc)) = listed(stem, table) else {
            continue;
        };
        let v = ipa.ends_with(is_vowel);
        ipa.push_str(if v { after_v } else { after_c });
        return Some(Reading {
            ipa,
            stress: None,
            ez: if suf.ends_with('ی') { Some(9) } else { ez },
            rc,
            verb: false,
        });
    }
    None
}

/// A stem's reading: from the list, or a plural or comparative of a listed
/// word.
fn stem_reading(stem: &str, table: Option<&Data>) -> Option<Reading> {
    if let Some((ipa, ez, rc)) = listed(stem, table) {
        return Some(Reading {
            ipa,
            stress: None,
            ez,
            rc,
            verb: false,
        });
    }
    for &(suf, after_c, after_v) in SUFFIXES {
        if let Some(s) = stem.strip_suffix(suf) {
            if let Some((mut ipa, ez, rc)) = listed(s.trim_end_matches(ZWNJ), table) {
                let v = ipa.ends_with(is_vowel);
                ipa.push_str(if v { after_v } else { after_c });
                return Some(Reading {
                    ipa,
                    stress: None,
                    ez,
                    rc,
                    verb: false,
                });
            }
        }
    }
    None
}

/// The parts of a verb form: prefix as written, stem reading, ending.
struct VerbParts {
    prefix: &'static str,
    stem: &'static str,
    ending: &'static str,
    /// A past stem.
    past: bool,
}

fn verb_parts(word: &str) -> Option<VerbParts> {
    let found = ["نمی‌", "نمی", "می‌", "می", "ن", "ب"]
        .iter()
        .find_map(|p| word.strip_prefix(p).map(|r| (*p, r)));
    if let Some((prefix, rest)) = found {
        let rest = rest.trim_start_matches(ZWNJ);
        if let Some(v) = stem_and_ending(rest, prefix) {
            return Some(v);
        }
        // ن and ب before a stem written with آ: نیامد, بیاورد.
        if matches!(prefix, "ن" | "ب") {
            if let Some(r) = rest.strip_prefix("یا") {
                if let Some(v) = stem_and_ending(&format!("آ{r}"), prefix) {
                    return Some(v);
                }
            }
        }
    }
    stem_and_ending(word, "")
}

fn stem_and_ending(rest: &str, prefix: &'static str) -> Option<VerbParts> {
    let rest = rest.to_string();
    let rest = rest.as_str();
    for &(end, end_ipa) in ENDINGS {
        let Some(stem) = rest.strip_suffix(end) else {
            continue;
        };
        let stem = stem.trim_end_matches(ZWNJ);
        if let Some(&(_, ipa)) = PAST.iter().find(|x| x.0 == stem) {
            // Past stems take no ending د.
            if end != "د" {
                return Some(VerbParts {
                    prefix,
                    stem: ipa,
                    ending: end_ipa,
                    past: true,
                });
            }
        }
        if let Some(&(_, ipa)) = PRESENT.iter().find(|x| x.0 == stem) {
            // A bare present stem is a verb only with a prefix (دار, بر
            // and کار alone are nouns and prepositions).
            if !prefix.is_empty() || !end.is_empty() {
                return Some(VerbParts {
                    prefix,
                    stem: ipa,
                    ending: end_ipa,
                    past: false,
                });
            }
        }
    }
    None
}

/// The reading of a verbal prefix before a stem, and whether it is one.
fn prefix_ipa(prefix: &str, stem: &str) -> &'static str {
    match prefix {
        "نمی‌" | "نمی" => "nemi",
        "می‌" | "می" => "mi",
        "ن" if stem.starts_with(is_vowel) => "naj",
        "ن" => "na",
        "ب" if stem.starts_with(is_vowel) => "bij",
        "ب" if first_vowel(stem) == Some('o') => "bo",
        "ب" => "be",
        _ => "",
    }
}

/// A verb form not in the list, read from its parts.
fn verb(word: &str) -> Option<Reading> {
    let p = verb_parts(word)?;
    let pre = prefix_ipa(p.prefix, p.stem);
    let mut ipa = String::from(pre);
    ipa.push_str(p.stem);
    ipa.push_str(p.ending);
    let stress = if pre.is_empty() {
        vowels(p.stem).checked_sub(1)
    } else {
        Some(0)
    };
    Some(Reading {
        ipa,
        stress,
        ez: Some(0),
        rc: Some(0),
        verb: true,
    })
}

fn first_vowel(s: &str) -> Option<char> {
    s.chars().find(|&c| is_vowel(c))
}

/// Stress of a word read whole (from the list or the compatible reading),
/// from its spelling: a verbal prefix, a verb's personal ending, a clitic.
fn stress_by_spelling(word: &str, r: &mut Reading, table: Option<&Data>) {
    let n = vowels(&r.ipa);
    if n == 0 {
        return;
    }
    if word == "است" {
        r.stress = None;
        r.verb = true;
        return;
    }
    if let Some(p) = verb_parts(word) {
        // A verb form: the reading must have the vowels of its parts.
        let pre = prefix_ipa(p.prefix, p.stem);
        let (vp, vs, ve) = (vowels(pre), vowels(p.stem), vowels(p.ending));
        if vp + vs + ve == n {
            r.verb = true;
            r.ez = Some(0);
            r.stress = Some(if vp > 0 { 0 } else { vs.max(1) - 1 });
            return;
        }
    }
    for &(suf, after_c, after_v) in CLITICS {
        let Some(stem) = word.strip_suffix(suf) else {
            continue;
        };
        let stem = stem.trim_end_matches(ZWNJ);
        if stem.chars().count() < 2 {
            continue;
        }
        let Some((s, _, _)) = listed(stem, table) else {
            continue;
        };
        let tail = if s.ends_with(is_vowel) {
            after_v
        } else {
            after_c
        };
        if r.ipa.strip_suffix(tail) == Some(s.as_str()) {
            r.stress = vowels(&s).checked_sub(1);
            return;
        }
    }
    r.stress = Some(n - 1);
}

/// The reading with its stress mark before the stressed vowel, where the
/// reference voice puts it.
fn render(r: &Reading) -> String {
    let Some(k) = r.stress else {
        return r.ipa.clone();
    };
    let cs: Vec<char> = r.ipa.chars().collect();
    let mut seen = 0;
    let mut at = None;
    for (i, &c) in cs.iter().enumerate() {
        if is_vowel(c) {
            if seen == k {
                at = Some(i);
                break;
            }
            seen += 1;
        }
    }
    let Some(at) = at else {
        return r.ipa.clone();
    };
    let mut out: String = cs[..at].iter().collect();
    out.push('ˈ');
    out.extend(&cs[at..]);
    out
}

/// Readings of the number words that improved mode writes for digits
/// (lang/numbers/fa.txt) and of the words around them.
const NUMBER_READINGS: &[(&str, &str)] = &[
    ("صفر", "sefr"),
    ("یک", "jek"),
    ("دو", "do"),
    ("سه", "se"),
    ("چهار", "tʃɑhɑr"),
    ("پنج", "pandʒ"),
    ("شش", "ʃeʃ"),
    ("هفت", "haft"),
    ("هشت", "haʃt"),
    ("نه", "noh"),
    ("ده", "dah"),
    ("یازده", "jɑzdah"),
    ("دوازده", "davɑzdah"),
    ("سیزده", "sizdah"),
    ("چهارده", "tʃɑhɑrdah"),
    ("پانزده", "pɑnzdah"),
    ("شانزده", "ʃɑnzdah"),
    ("هفده", "hefdah"),
    ("هجده", "hedʒdah"),
    ("نوزده", "nuzdah"),
    ("بیست", "bist"),
    ("سی", "si"),
    ("چهل", "tʃehel"),
    ("پنجاه", "pandʒɑh"),
    ("شصت", "ʃast"),
    ("هفتاد", "haftɑd"),
    ("هشتاد", "haʃtɑd"),
    ("نود", "navad"),
    ("صد", "sad"),
    ("دویست", "devist"),
    ("سیصد", "sisad"),
    ("چهارصد", "tʃɑhɑrsad"),
    ("پانصد", "pɑnsad"),
    ("ششصد", "ʃeʃsad"),
    ("هفتصد", "haftsad"),
    ("هشتصد", "haʃtsad"),
    ("نهصد", "nohsad"),
    ("هزار", "hezɑr"),
    ("میلیون", "miljun"),
    ("میلیارد", "miljɑrd"),
    ("ممیز", "momajjez"),
    ("منفی", "manfi"),
    ("درصد", "darsad"),
    ("و", "o"),
    ("سوم", "sevom"),
    ("اول", "avval"),
    ("ریال", "rijɑl"),
    ("دقیقه", "daɢiɢe"),
    ("ثانیه", "sɑnije"),
    ("دلار", "dolɑr"),
    ("یورو", "joro"),
];

/// The reading of a number word written for digits, ordinals included
/// (پنجم panʤom, سی‌ام siʔom, یکمین jekomin).
fn number_reading(w: &str) -> Option<String> {
    let find = |w: &str| {
        NUMBER_READINGS
            .iter()
            .find(|x| x.0 == w)
            .map(|x| x.1.to_string())
    };
    if let Some(r) = find(w) {
        return Some(r);
    }
    for (suf, tail) in [
        ("‌امین", "ʔomin"),
        ("‌ام", "ʔom"),
        ("مین", "omin"),
        ("م", "om"),
    ] {
        if let Some(b) = w.strip_suffix(suf) {
            let b = if b == "سو" { "سه" } else { b };
            if let Some(mut r) = find(b) {
                if b == "سه" {
                    r = "sev".into();
                }
                r.push_str(tail);
                return Some(r);
            }
        }
    }
    None
}

/// Nouns that take the ezafe before a number they name.
const COUNTED: &[&str] = &[
    "ساعت",
    "سال",
    "صفحه",
    "شماره",
    "ماده",
    "فصل",
    "بند",
    "اتاق",
    "کلاس",
    "پلاک",
    "قرن",
    "دهه",
    "سطر",
    "خیابان",
    "کوچه",
    "طبقه",
    "سکوی",
    "اصل",
    "تبصره",
];

/// The month names of both calendars.
fn month_name(w: &str) -> bool {
    SOLAR.contains(&w)
        || [
            "ژانویه",
            "فوریه",
            "مارس",
            "آوریل",
            "مه",
            "ژوئن",
            "ژوئیه",
            "اوت",
            "سپتامبر",
            "اکتبر",
            "نوامبر",
            "دسامبر",
        ]
        .contains(&w)
}

/// A cardinal number word.
fn number_word_plain(w: &str) -> bool {
    !w.ends_with('م') && !w.ends_with("مین")
}

/// Number words (and their ordinals), for the و read o between them.
fn number_word(w: &str) -> bool {
    let w = ["مین", "\u{200c}ام", "م"]
        .iter()
        .find_map(|s| w.strip_suffix(s))
        .map(|b| if b == "سو" { "سه" } else { b })
        .unwrap_or(w);
    const W: &[&str] = &[
        "یک",
        "دو",
        "سه",
        "چهار",
        "پنج",
        "شش",
        "هفت",
        "هشت",
        "نه",
        "ده",
        "یازده",
        "دوازده",
        "سیزده",
        "چهارده",
        "پانزده",
        "شانزده",
        "هفده",
        "هجده",
        "نوزده",
        "بیست",
        "سی",
        "چهل",
        "پنجاه",
        "شصت",
        "هفتاد",
        "هشتاد",
        "نود",
        "صد",
        "دویست",
        "سیصد",
        "چهارصد",
        "پانصد",
        "ششصد",
        "هفتصد",
        "هشتصد",
        "نهصد",
        "هزار",
        "میلیون",
        "میلیارد",
    ];
    W.contains(&w)
}

/// Phonemes for a run of Persian words inside one clause (improved mode).
pub fn span(g: &Indic, items: &[Item], clause_final: bool, table: Option<&Data>) -> Vec<WordOut> {
    let n = items.len();
    let readings: Vec<Reading> = items
        .iter()
        .map(|it| {
            let w = it.text.as_str();
            if it.generated {
                if let Some(ipa) = number_reading(w) {
                    let n = vowels(&ipa);
                    return Reading {
                        stress: n.checked_sub(1),
                        ipa,
                        ez: Some(0),
                        rc: Some(0),
                        verb: false,
                    };
                }
            }
            if w == "و" {
                return Reading {
                    ipa: "va".into(),
                    ..Reading::default()
                };
            }
            read_word(w, table, g)
        })
        .collect();
    let mut out = Vec::with_capacity(n);
    for (i, it) in items.iter().enumerate() {
        let w = it.text.as_str();
        let mut r = readings[i].clone();
        if w == "و" && !it.generated {
            // Between a cardinal and another number word (بیست و یکم).
            let before = i
                .checked_sub(1)
                .and_then(|k| items.get(k))
                .is_some_and(|x| number_word(&x.text) && number_word_plain(&x.text));
            let after = items.get(i + 1).is_some_and(|x| number_word(&x.text));
            r.ipa = if before && after {
                "o".into()
            } else {
                "va".into()
            };
        }
        if UNSTRESSED.contains(&w) && !it.generated {
            r.stress = None;
        }
        if it.generated && w == "و" {
            r.stress = None;
        }
        // A date: the day's ordinal and the month take the ezafe
        // (دوازدهمِ مردادِ هزار و چهارصد و دو).
        let next_text = items.get(i + 1).map(|x| x.text.as_str()).unwrap_or("");
        // A noun that names a number takes the ezafe before it (ساعتِ ده,
        // صفحهٔ پنج, سالِ هزار و چهارصد).
        let counted = !it.generated
            && i + 1 < n
            && items[i + 1].generated
            && number_reading(next_text).is_some()
            && COUNTED.contains(&w);
        let date_link = counted
            || it.generated
                && i + 1 < n
                && ((w.ends_with('م') && month_name(next_text))
                    || (month_name(w)
                        && items[i + 1].generated
                        && number_reading(next_text).is_some()));
        // The ezafe before the next word of the clause.
        let last = i + 1 == n && clause_final;
        if date_link
            || !last
                && i + 1 < n
                && !it.generated
                && ezafe(
                    w,
                    &r,
                    items.get(i + 1).map(|x| x.text.as_str()),
                    readings.get(i + 1),
                )
        {
            if r.ipa.ends_with(is_vowel) {
                r.ipa.push_str("je");
            } else {
                r.ipa.push('e');
            }
        } else if w.ends_with('ۀ') || w.ends_with("هٔ") {
            r.ipa.push_str("je");
        }
        out.push(WordOut::new(w, render(&r), Lang::Fa, it.glue));
    }
    out
}

/// Whether word `w` takes the ezafe before `next`.
fn ezafe(w: &str, r: &Reading, next: Option<&str>, nr: Option<&Reading>) -> bool {
    let (Some(next), Some(nr)) = (next, nr) else {
        return false;
    };
    if w.ends_with('ۀ') || w.ends_with("هٔ") {
        return true;
    }
    if r.verb || nr.verb || UNSTRESSED.contains(&w) || UNSTRESSED.contains(&next) {
        return false;
    }
    // A word seen before others but never with the ezafe (این, آن, هر)
    // does not take it.
    if !next.chars().any(is_letter) || number_word(w) || r.ez == Some(0) {
        return false;
    }
    // The two rates combined as independent evidence against the rate of
    // the ezafe before any word (0.21 in HomoRich); the threshold was
    // chosen on HomoRich sentences held out from the word list (95.1 % of
    // decisions right, precision 88 %, recall 89 %).
    const BASE: f32 = 0.21;
    let logit = |x: f32| {
        let x = x.clamp(0.05, 0.95);
        (x / (1.0 - x)).ln()
    };
    let p =
        r.ez.map_or(if w.ends_with("های") { 0.8 } else { 0.25 }, |e| {
            (f32::from(e) + 0.5) / 10.0
        });
    let q = nr.rc.map_or(BASE, |c| (f32::from(c) + 0.5) / 10.0);
    logit(p) + logit(q) - logit(BASE) > -0.5
}

/// Ordinal words from cardinal words: سه → سوم, سی → سی‌ام, پنج → پنجم;
/// `min`: the attributive form (پنجمین).
pub fn ordinal(words: &str, min: bool) -> String {
    let mut ws: Vec<String> = words.split(' ').map(str::to_string).collect();
    if let Some(last) = ws.last_mut() {
        let base = match last.as_str() {
            "سه" => "سوم".to_string(),
            w if w.ends_with('ی') => format!("{w}{ZWNJ}ام"),
            w => format!("{w}م"),
        };
        *last = if min { format!("{base}ین") } else { base };
    }
    ws.join(" ")
}

/// Solar Hijri month names (the official calendar of Iran).
const SOLAR: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

fn ascii(s: &str) -> String {
    s.chars()
        .map(|c| match crate::text::indic_digit(c) {
            Some(d) if !c.is_ascii_digit() => char::from(b'0' + d),
            _ => c,
        })
        .collect()
}

fn cardinal(nums: &Numbers, n: u64) -> String {
    let mut w = Vec::new();
    nums.cardinal(n, &mut w);
    w.into_iter().map(|x| x.0).collect::<Vec<_>>().join(" ")
}

fn digits_ok(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Words for a chunk written with digits, in improved and normalise-only
/// mode (`None`: not one of the forms this reads). `nums` are the written
/// number words, with the Gregorian month names of the language file.
pub fn expand_chunk(text: &str, nums: &Numbers) -> Option<Vec<String>> {
    let months: &[String] = nums.dates.as_ref().map_or(&[], |d| &d.months);
    let t = ascii(text).replace(['٬', ','], "");
    let t = t.trim_end_matches(['.', '،']);
    if !t.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    // Ordinals: ۵م, ۵ام, ۵مین, ۵-ام.
    for (suf, min) in [("مین", true), ("ام", false), ("م", false)] {
        if let Some(n) = t.strip_suffix(suf) {
            let n = n.trim_end_matches(['-', ZWNJ]);
            if digits_ok(n) && n.len() <= 9 {
                let v: u64 = n.parse().ok()?;
                return Some(split(&ordinal(&cardinal(nums, v), min)));
            }
        }
    }
    // Money: ﷼, $ and € before or after the amount.
    for (sign, word) in [('﷼', "ریال"), ('$', "دلار"), ('€', "یورو")] {
        let a = t.strip_prefix(sign).or_else(|| t.strip_suffix(sign));
        if let Some(a) = a {
            let a = a.trim();
            if let Some(mut w) = number(a, nums) {
                w.push(word.to_string());
                return Some(w);
            }
        }
    }
    // Clock times: ۱۰:۳۰, ۱۰:۳۰:۱۵.
    let p: Vec<&str> = t.split(':').collect();
    if p.len() >= 2
        && p.len() <= 3
        && p.iter().all(|x| digits_ok(x))
        && p[1..].iter().all(|x| x.len() == 2)
    {
        let v: Vec<u64> = p.iter().map(|x| x.parse().unwrap_or(99)).collect();
        if v[0] <= 24 && v[1] < 60 && v.get(2).is_none_or(|&s| s < 60) {
            let mut w = split(&cardinal(nums, v[0]));
            if v[1] > 0 || v.len() == 3 {
                w.push("و".into());
                w.extend(split(&cardinal(nums, v[1])));
                w.push("دقیقه".into());
            }
            if let Some(&s) = v.get(2).filter(|&&s| s > 0) {
                w.push("و".into());
                w.extend(split(&cardinal(nums, s)));
                w.push("ثانیه".into());
            }
            return Some(w);
        }
    }
    // Dates: year/month/day or day/month/year, with / . or -.
    for sep in ['/', '-', '.'] {
        let p: Vec<&str> = t.split(sep).collect();
        if p.len() != 3 || !p.iter().all(|x| digits_ok(x)) {
            continue;
        }
        let (y, m, d) = if p[0].len() == 4 && p[1].len() <= 2 && p[2].len() <= 2 {
            (p[0], p[1], p[2])
        } else if p[2].len() == 4 && p[0].len() <= 2 && p[1].len() <= 2 {
            (p[2], p[1], p[0])
        } else {
            continue;
        };
        let (y, m, d): (u64, usize, u64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            continue;
        }
        let month = if y < 1700 {
            SOLAR[m - 1].to_string()
        } else {
            months.get(m - 1)?.clone()
        };
        let mut w = split(&ordinal(&cardinal(nums, d), false));
        w.push(month);
        w.extend(split(&cardinal(nums, y)));
        return Some(w);
    }
    // Decimals: ۳٫۵ and ۳/۵ (the slash is Persian's usual decimal sign).
    number(t, nums)
}

fn split(s: &str) -> Vec<String> {
    s.split(' ').map(str::to_string).collect()
}

/// Words of a plain or decimal number (`3`, `3.5`, `3٫5`, `3/5`).
fn number(t: &str, nums: &Numbers) -> Option<Vec<String>> {
    let (a, b) = match t.split_once(['٫', '/', '.']) {
        Some((a, b)) => (a, Some(b)),
        None => (t, None),
    };
    if !digits_ok(a) || a.len() > 15 || b.is_some_and(|b| !digits_ok(b) || b.len() > 6) {
        return None;
    }
    // A slash between digits is a decimal sign only with a short part after
    // it that does not look like a fraction of whole numbers ("1/2").
    let mut w = split(&cardinal(nums, a.parse().ok()?));
    if let Some(b) = b {
        w.extend(nums.point.iter().cloned());
        let zeros = b.len() - b.trim_start_matches('0').len();
        for _ in 0..zeros {
            w.extend(split(&cardinal(nums, 0)));
        }
        let rest = b.trim_start_matches('0');
        if !rest.is_empty() {
            w.extend(split(&cardinal(nums, rest.parse().ok()?)));
        }
    }
    Some(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letter_forms_and_punctuation_names() {
        assert_eq!(prepare("علي كتاب", false).as_deref(), Some("علی کتاب"));
        assert_eq!(prepare("سلام", false), None);
        assert_eq!(
            prepare("سلام.چطوری", true).as_deref(),
            Some("سلام ـنقطه چطوری")
        );
        assert_eq!(prepare("سلام. چطوری", true), None);
    }

    #[test]
    fn ordinals() {
        assert_eq!(ordinal("سه", false), "سوم");
        assert_eq!(ordinal("سی", false), "سی\u{200c}ام");
        assert_eq!(ordinal("بیست و پنج", true), "بیست و پنجمین");
    }

    #[test]
    fn stress_mark_before_the_syllable() {
        let r = Reading {
            ipa: "ketɑb".into(),
            stress: Some(1),
            ..Reading::default()
        };
        assert_eq!(render(&r), "ketˈɑb");
        let r = Reading {
            ipa: "dʒadid".into(),
            stress: Some(0),
            ..Reading::default()
        };
        assert_eq!(render(&r), "dʒˈadid");
    }
}
