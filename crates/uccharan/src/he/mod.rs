//! Modern Hebrew.
//!
//! Hebrew is written with its consonants and some vowel letters (ו, י, ה,
//! א); the vowel points (niqqud) are left out of almost all text, so one
//! spelling can stand for several words (ספר: *sefer*, *sapar*, *sipur*,
//! *safar*). The reader works in two layers:
//!
//! 1. **Points** ([`parse`], [`complete`]): a pointed word is read as it is
//!    written. A word without points gets them from a short hand-written
//!    list of frequent words (the word table `he.ucd`, built from
//!    `data/sources/he/words.tsv`), also after the prefixes ו ה
//!    ב כ ל מ ש and their combinations (the article merged into ב כ ל),
//!    and otherwise from rules: ו and י between consonants are the vowels
//!    o and i, final ה is -a, ים and ות are -im and -ot, and the consonants
//!    left take the vowel a. An optional diacritisation model
//!    ([`crate::model`], a `diac-he` pack you build) restores the points of whole
//!    sentences before this step; points it writes are read as written.
//! 2. **Reading** ([`read_word`]): the pointed word is turned into phonemes:
//!    dagesh in ב כ פ (b/v, k/χ, p/f), the shin and sin dots, holam and
//!    shuruk written with ו, the vowel letters that are not said, vocal
//!    and silent shva, the furtive patah of a final ח ע הּ (רוּחַ *ʁuaχ*),
//!    final forms, the geresh of loan sounds (ג׳ dʒ, ז׳ ʒ, צ׳ tʃ) and stress.
//!
//! Improved mode reads Modern Israeli Hebrew: ח and כ are χ, ע and א are
//! not said at the start of a word and are a glottal stop between vowels,
//! ר is ʁ, tsere before י is ej, the qamatz of a closed unstressed
//! syllable in the listed words is o; vocal shva (e) at the start of a word,
//! under the second of two shvas, before the same consonant and under a
//! doubled letter after a one-letter prefix; stress on the last syllable
//! except in segolates (סֵפֶר *ˈsefer*), before the furtive patah, before
//! the endings -ti, -ta, -nu of the past tense and -ajim, and in the
//! listed words. Sources: Coffin and Bolozky, *A Reference Grammar of
//! Modern Hebrew* (2005); Glinert, *Modern Hebrew: An Essential Grammar*
//! (2005); the Wikipedia articles "Modern Hebrew phonology", "Help:IPA/
//! Hebrew" and "Niqqud"; the Unicode Standard, chapter 9.1 (Hebrew).
//!
//! Compatible mode writes what Piper's Hebrew phonemiser writes for pointed
//! text (the `he_IL` Piper voice was trained on it; espeak-ng's Hebrew voice
//! reads points as letter names and is not what any voice learned): every
//! qamatz is a, a word of three or more syllables is stressed on its last
//! one, a word of two on its first unless it ends in a vowel, א and ע are
//! a glottal stop only before a vowel written with ו, g is the ASCII
//! letter. These were found by running that phonemiser as a black box;
//! nothing comes from its source.

pub mod norm;
pub mod numbers;

use crate::data::Data;
use crate::norm::Item;
use crate::{Lang, WordOut};

/// A vowel point of a letter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum V {
    /// No point written.
    None,
    /// Shva (vocal or silent).
    Shva,
    /// Hataf patah.
    HatafA,
    /// Hataf segol.
    HatafE,
    /// Hataf qamatz.
    HatafO,
    /// Hiriq.
    I,
    /// Tsere.
    Tsere,
    /// Segol.
    Segol,
    /// Patah.
    Patah,
    /// Qamatz (gadol, or qatan where it is not written apart).
    Qamatz,
    /// Qamatz qatan written as its own sign (U+05C7).
    QamatzQatan,
    /// Holam.
    Holam,
    /// Holam haser for vav (U+05BA): a consonant vav with o.
    HolamVav,
    /// Qubbuts.
    Qubbuts,
}

/// One letter with its points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Unit {
    /// The letter, final forms folded into the regular ones.
    pub(crate) l: char,
    /// Dagesh (or mappiq, or the dot of shuruk).
    pub(crate) dagesh: bool,
    /// Shin dot (1) or sin dot (2).
    pub(crate) dot: u8,
    /// Vowel point.
    pub(crate) v: V,
    /// Geresh after the letter (ג׳ צ׳ ז׳).
    pub(crate) geresh: bool,
    /// The list marks this letter's vowel as stressed.
    pub(crate) stress: bool,
}

impl Unit {
    fn new(l: char) -> Unit {
        Unit {
            l,
            dagesh: false,
            dot: 0,
            v: V::None,
            geresh: false,
            stress: false,
        }
    }
}

/// True for the Hebrew points (vowels, dagesh, the shin and sin dots,
/// rafe, meteg) and the cantillation marks.
pub fn is_mark(c: char) -> bool {
    matches!(
        c,
        '\u{0591}'
            ..='\u{05bd}'
                | '\u{05bf}'
                | '\u{05c1}'
                | '\u{05c2}'
                | '\u{05c4}'
                | '\u{05c5}'
                | '\u{05c7}'
    )
}

/// The text without its points and cantillation marks.
pub fn strip_marks(s: &str) -> String {
    s.chars().filter(|&c| !is_mark(c) && c != 'ˈ').collect()
}

/// True when the text has Hebrew letters.
pub fn has_hebrew(s: &str) -> bool {
    s.chars()
        .any(|c| ('\u{05d0}'..='\u{05ea}').contains(&c) || ('\u{fb1d}'..='\u{fb4f}').contains(&c))
}

/// True when the text has vowel points.
pub fn has_points(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{05b0}'..='\u{05bc}' | '\u{05c1}' | '\u{05c2}' | '\u{05c7}'
        )
    })
}

/// The regular form of a final letter.
fn regular(c: char) -> char {
    match c {
        'ך' => 'כ',
        'ם' => 'מ',
        'ן' => 'נ',
        'ף' => 'פ',
        'ץ' => 'צ',
        _ => c,
    }
}

/// Presentation forms (FB1D–FB4F) as a letter and its points.
fn presentation(c: char) -> Option<&'static str> {
    Some(match c {
        '\u{fb1d}' => "\u{05d9}\u{05b4}",
        '\u{fb1f}' => "\u{05f2}\u{05b7}",
        '\u{fb2a}' => "\u{05e9}\u{05c1}",
        '\u{fb2b}' => "\u{05e9}\u{05c2}",
        '\u{fb2c}' => "\u{05e9}\u{05bc}\u{05c1}",
        '\u{fb2d}' => "\u{05e9}\u{05bc}\u{05c2}",
        '\u{fb2e}' => "\u{05d0}\u{05b7}",
        '\u{fb2f}' => "\u{05d0}\u{05b8}",
        '\u{fb30}' => "\u{05d0}\u{05bc}",
        '\u{fb31}' => "\u{05d1}\u{05bc}",
        '\u{fb32}' => "\u{05d2}\u{05bc}",
        '\u{fb33}' => "\u{05d3}\u{05bc}",
        '\u{fb34}' => "\u{05d4}\u{05bc}",
        '\u{fb35}' => "\u{05d5}\u{05bc}",
        '\u{fb36}' => "\u{05d6}\u{05bc}",
        '\u{fb38}' => "\u{05d8}\u{05bc}",
        '\u{fb39}' => "\u{05d9}\u{05bc}",
        '\u{fb3a}' => "\u{05da}\u{05bc}",
        '\u{fb3b}' => "\u{05db}\u{05bc}",
        '\u{fb3c}' => "\u{05dc}\u{05bc}",
        '\u{fb3e}' => "\u{05de}\u{05bc}",
        '\u{fb40}' => "\u{05e0}\u{05bc}",
        '\u{fb41}' => "\u{05e1}\u{05bc}",
        '\u{fb43}' => "\u{05e3}\u{05bc}",
        '\u{fb44}' => "\u{05e4}\u{05bc}",
        '\u{fb46}' => "\u{05e6}\u{05bc}",
        '\u{fb47}' => "\u{05e7}\u{05bc}",
        '\u{fb48}' => "\u{05e8}\u{05bc}",
        '\u{fb49}' => "\u{05e9}\u{05bc}",
        '\u{fb4a}' => "\u{05ea}\u{05bc}",
        '\u{fb4b}' => "\u{05d5}\u{05b9}",
        '\u{fb4c}' => "\u{05d1}\u{05bf}",
        '\u{fb4d}' => "\u{05db}\u{05bf}",
        '\u{fb4e}' => "\u{05e4}\u{05bf}",
        _ => return None,
    })
}

/// The letters and points of a word; anything else (punctuation, the
/// gershayim of an abbreviation) is left out. `ˈ` before a letter marks
/// its vowel as stressed (word list).
pub(crate) fn parse(word: &str) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::with_capacity(word.len() / 2);
    let mut expanded = String::new();
    let src: &str = if word.chars().any(|c| presentation(c).is_some()) {
        for c in word.chars() {
            match presentation(c) {
                Some(s) => expanded.push_str(s),
                None => expanded.push(c),
            }
        }
        &expanded
    } else {
        word
    };
    let mut stress_next = false;
    let chars: Vec<char> = src.chars().collect();
    for (k, &c) in chars.iter().enumerate() {
        match c {
            'א'..='ת' => {
                let mut u = Unit::new(regular(c));
                u.stress = std::mem::take(&mut stress_next);
                out.push(u);
                continue;
            }
            // Yiddish digraphs: וו is v, יי and ײַ are j.
            'װ' => {
                out.push(Unit::new('ו'));
                out.push(Unit::new('ו'));
                continue;
            }
            'ײ' => {
                out.push(Unit::new('י'));
                out.push(Unit::new('י'));
                continue;
            }
            'ˈ' => {
                stress_next = true;
                continue;
            }
            _ => {}
        }
        let Some(last) = out.last_mut() else {
            continue;
        };
        match c {
            '\u{05b0}' => last.v = V::Shva,
            '\u{05b1}' => last.v = V::HatafE,
            '\u{05b2}' => last.v = V::HatafA,
            '\u{05b3}' => last.v = V::HatafO,
            '\u{05b4}' => last.v = V::I,
            '\u{05b5}' => last.v = V::Tsere,
            '\u{05b6}' => last.v = V::Segol,
            '\u{05b7}' => last.v = V::Patah,
            '\u{05b8}' => last.v = V::Qamatz,
            '\u{05c7}' => last.v = V::QamatzQatan,
            '\u{05b9}' => last.v = V::Holam,
            '\u{05ba}' => last.v = V::HolamVav,
            '\u{05bb}' => last.v = V::Qubbuts,
            '\u{05bc}' => last.dagesh = true,
            '\u{05c1}' => last.dot = 1,
            '\u{05c2}' => last.dot = 2,
            // Geresh (also written with an apostrophe) after a letter of a
            // loan sound; after the last letter of a longer word it marks an
            // abbreviation and is ignored.
            '\u{05f3}' | '\'' | '’' | '`' | '´' => {
                let more = chars[k + 1..].iter().any(|&n| ('א'..='ת').contains(&n));
                if matches!(last.l, 'ג' | 'ז' | 'צ' | 'ת' | 'ד' | 'ח' | 'ר' | 'ש' | 'ו')
                    && (more || out.len() <= 2)
                {
                    out.last_mut().expect("a letter").geresh = true;
                }
            }
            _ => {}
        }
    }
    out
}

/// True when a word has a vowel point (it is read as written).
fn pointed(u: &[Unit]) -> bool {
    u.iter().any(|x| x.v != V::None || x.dot != 0 || x.dagesh)
}

fn unit_key(u: &[Unit]) -> String {
    u.iter().map(|x| x.l).collect()
}

/// A word of the frequent-word list (the word table `he.ucd`, built from
/// `data/sources/he/words.tsv`): its pointed units.
fn lookup(table: Option<&Data>, key: &str) -> Option<Vec<Unit>> {
    let t = table?;
    let mut out = String::new();
    t.lookup(key, &mut out).then(|| parse(&out))
}

/// The prefixes that can come before a word, as written and as pointed
/// before a listed word, shortest first.
const PREFIXES: &[(&str, &str)] = &[
    ("ו", "וְ"),
    ("ה", "הַ"),
    ("ב", "בְּ"),
    ("כ", "כְּ"),
    ("ל", "לְ"),
    ("מ", "מִ"),
    ("ש", "שֶׁ"),
    ("וה", "וְהַ"),
    ("וב", "וּבְ"),
    ("וכ", "וּכְ"),
    ("ול", "וּלְ"),
    ("ומ", "וּמִ"),
    ("וש", "וְשֶׁ"),
    ("שה", "שֶׁהַ"),
    ("שב", "שֶׁבְּ"),
    ("שכ", "שֶׁכְּ"),
    ("של", "שֶׁלְּ"),
    ("שמ", "שֶׁמִּ"),
    ("כש", "כְּשֶׁ"),
    ("וכש", "וּכְשֶׁ"),
    ("מה", "מֵהַ"),
    ("ומה", "וּמֵהַ"),
    ("לכש", "לִכְשֶׁ"),
    ("שבה", "שֶׁבַּ"),
];

/// A listed word, also after prefixes: its pointed units.
fn listed(u: &[Unit], table: Option<&Data>) -> Option<Vec<Unit>> {
    table?;
    let key = unit_key(u);
    if let Some(w) = lookup(table, &key) {
        return Some(w);
    }
    for (p, pointed) in PREFIXES {
        let Some(rest) = key.strip_prefix(p) else {
            continue;
        };
        if rest.chars().count() < 2 {
            continue;
        }
        let Some(mut w) = lookup(table, rest) else {
            continue;
        };
        let mut pre = parse(pointed);
        let Some(first) = w.first_mut() else {
            continue;
        };
        let pv = pre.last().map(|x| x.v);
        if matches!(pv, Some(V::Patah | V::Segol | V::I))
            && !matches!(first.l, 'א' | 'ה' | 'ח' | 'ע' | 'ר')
        {
            // A prefix with a full vowel doubles the first letter (dagesh
            // forte) after the article, she-, mi-: ב כ פ keep b k p.
            first.dagesh = true;
        } else if matches!(first.l, 'ב' | 'כ' | 'פ') && pv == Some(V::Shva) {
            // After a prefix with shva, ב כ פ are spirants.
            first.dagesh = false;
        }
        // וּ before ב מ פ and before a shva; וְ otherwise.
        if pre.len() == 1
            && pre[0].l == 'ו'
            && (matches!(first.l, 'ב' | 'מ' | 'פ') || first.v == V::Shva)
        {
            pre[0].v = V::None;
            pre[0].dagesh = true;
        }
        if let Some(last) = pre.last_mut() {
            // A shva prefix before a shva takes hiriq (לִכְתּוֹב), before a
            // hataf its vowel (לַעֲבוֹד).
            if last.v == V::Shva {
                match first.v {
                    V::Shva => last.v = V::I,
                    V::HatafA => last.v = V::Patah,
                    V::HatafE => last.v = V::Segol,
                    V::HatafO => last.v = V::Qamatz,
                    _ => {}
                }
            }
            // מִ before a guttural or ר is מֵ.
            if last.l == 'מ' && last.v == V::I && matches!(first.l, 'א' | 'ה' | 'ח' | 'ע' | 'ר')
            {
                last.v = V::Tsere;
            }
        }
        // The stress of the listed word stays where it was.
        pre.extend(w);
        return Some(pre);
    }
    None
}

/// Points for an unpointed word that is not listed: vowel letters between
/// consonants and the usual endings, and the vowel a elsewhere.
fn guess(mut u: Vec<Unit>) -> Vec<Unit> {
    let n = u.len();
    if n == 0 {
        return u;
    }
    // Which letters are vowel letters (not said as consonants).
    let mut vowel_letter = vec![false; n];
    let letters: String = u.iter().map(|x| x.l).collect();
    // -ajim (dual and plural of -aj nouns): a, yod with hiriq, yod, mem.
    if n >= 4 && letters.ends_with("יימ") {
        u[n - 4].v = V::Patah;
        u[n - 3].v = V::I;
        vowel_letter[n - 2] = true;
    }
    // The past tense -ti, -nu after a stem of three letters or more: the
    // last letter of the stem has no vowel.
    if n >= 5
        && (letters.ends_with("תי") || letters.ends_with("נו"))
        && u[n - 3].l != 'ו'
        && u[n - 3].l != 'י'
    {
        u[n - 3].v = V::Shva;
        if letters.ends_with("תי") {
            u[n - 2].v = V::I;
            vowel_letter[n - 1] = true;
        } else {
            u[n - 1].dagesh = true;
            vowel_letter[n - 1] = true;
        }
    }
    for i in 0..n {
        if vowel_letter[i] || u[i].v != V::None {
            continue;
        }
        let c = u[i].l;
        let prev_cons = i > 0 && !vowel_letter[i - 1];
        let next = u.get(i + 1).map(|x| x.l);
        match c {
            'ו' if i > 0 && prev_cons && u[i - 1].l != 'ו' && next != Some('ו') => {
                u[i].v = V::Holam;
                vowel_letter[i] = true;
            }
            'י' if i > 0
                && prev_cons
                && u[i - 1].l != 'י'
                && next != Some('י')
                && u[i - 1].v == V::None =>
            {
                u[i - 1].v = V::I;
                vowel_letter[i] = true;
            }
            'ה' if i + 1 == n && i > 0 => {
                if u[i - 1].v == V::None {
                    u[i - 1].v = V::Qamatz;
                }
                vowel_letter[i] = true;
            }
            'א' if i > 0 && i + 1 < n && prev_cons => {
                u[i - 1].v = V::Patah;
                vowel_letter[i] = true;
            }
            _ => {}
        }
    }
    // The vowel a for the other consonants that have a consonant after
    // them; a word-initial ו is the conjunction ve-.
    for i in 0..n.saturating_sub(1) {
        if vowel_letter[i] || u[i].v != V::None {
            continue;
        }
        let next_is_vowel = vowel_letter[i + 1];
        if next_is_vowel {
            continue;
        }
        if u[i].l == 'ו' && i == 0 {
            u[i].v = V::Shva;
            continue;
        }
        if u[i].l == 'ו' && i > 0 && u[i - 1].l == 'ו' {
            continue;
        }
        if u[i].l == 'י' && i > 0 && u[i - 1].l == 'י' {
            continue;
        }
        u[i].v = V::Patah;
    }
    // ב כ פ at the start of the word are b k p.
    if matches!(u[0].l, 'ב' | 'כ' | 'פ') {
        u[0].dagesh = true;
    }
    if u[0].l == 'ש' {
        u[0].dot = 1;
    }
    u
}

/// True when the unpointed word (or the word after its prefixes) is in the
/// frequent-word list.
pub fn is_listed(word: &str, table: Option<&Data>) -> bool {
    let u = parse(word);
    !u.is_empty() && !pointed(&u) && listed(&u, table).is_some()
}

/// The points of a word: as written, from the list, or guessed.
pub(crate) fn complete(units: Vec<Unit>, table: Option<&Data>) -> Vec<Unit> {
    if pointed(&units) {
        return units;
    }
    if let Some(w) = listed(&units, table) {
        return w;
    }
    guess(units)
}

/// One sound of a word.
#[derive(Clone, Debug, PartialEq)]
enum Seg {
    /// A consonant (one or two symbols).
    C(&'static str),
    /// A vowel, the letter it belongs to, and whether it is a furtive
    /// patah (never stressed).
    V(char, usize, bool),
}

fn vowel_of(v: V) -> Option<char> {
    Some(match v {
        V::HatafA | V::Patah | V::Qamatz => 'a',
        V::HatafE | V::Tsere | V::Segol => 'e',
        V::I => 'i',
        V::HatafO | V::QamatzQatan | V::Holam | V::HolamVav => 'o',
        V::Qubbuts => 'u',
        V::None | V::Shva => return None,
    })
}

fn guttural(c: char) -> bool {
    matches!(c, 'א' | 'ה' | 'ח' | 'ע')
}

/// The consonant letters of a word that are vowel letters: holam and
/// shuruk written with ו, and the ו י א ה that are not said.
fn roles(u: &[Unit], compat: bool) -> Vec<Role> {
    let n = u.len();
    let mut r = vec![Role::Cons; n];
    for i in 0..n {
        let x = u[i];
        // The letter before, and the last one before that is said.
        let prev_bare = i > 0 && u[i - 1].v == V::None && !matches!(r[i - 1], Role::Vowel(_));
        let pk = (0..i).rev().find(|&k| r[k] != Role::Silent);
        match x.l {
            'ו' => {
                if x.dagesh && x.v == V::None && (i == 0 || prev_bare) {
                    r[i] = Role::Vowel('u');
                } else if x.v == V::Holam && !x.dagesh && (i == 0 || prev_bare) {
                    r[i] = Role::Vowel('o');
                } else if x.v == V::None && !x.dagesh && i > 0 {
                    if u[i - 1].l == 'ו' && r[i - 1] == Role::Cons && !compat {
                        // וו written for a consonant v.
                        r[i] = Role::Silent;
                    } else if matches!(u[i - 1].v, V::Holam | V::Qubbuts) {
                        r[i] = Role::Silent;
                    } else if prev_bare && i + 1 < n {
                        // Unpointed ו after a bare consonant: o.
                        r[i] = Role::Vowel('o');
                    }
                }
            }
            'י' if x.v == V::None && !x.dagesh && i > 0 => {
                let pv = pk.map_or(V::None, |k| u[k].v);
                let after_vowel_letter = pk.is_some_and(|k| matches!(r[k], Role::Vowel(_)));
                if pv == V::I {
                    // A vowel letter after hiriq.
                    r[i] = Role::Silent;
                } else if u[i - 1].l == 'י' && (u[i - 1].v != V::None || r[i - 1] == Role::Cons) {
                    // יי: one consonant j (a second j in compatible mode).
                    if !compat {
                        r[i] = Role::Silent;
                    }
                } else if pv == V::Segol && i + 1 < n && !compat {
                    // ֶי before a suffix (ֶיךָ, ֶיהָ).
                    r[i] = Role::Silent;
                } else if matches!(pv, V::Patah | V::Qamatz)
                    && !compat
                    && i + 2 == n
                    && u[i + 1].l == 'ו'
                    && u[i + 1].v == V::None
                {
                    // ָיו is -av.
                    r[i] = Role::Silent;
                } else if pv == V::None && !after_vowel_letter && pk.is_some() {
                    r[i] = Role::Vowel('i');
                }
            }
            'א' | 'ע' if x.v == V::None && !x.dagesh => r[i] = Role::Silent,
            'ה' if x.v == V::None && i + 1 == n && i > 0 && (!x.dagesh || !compat) => {
                // Final ה is not said; with mappiq it is h in compatible mode
                // only (Modern Hebrew drops it).
                r[i] = Role::Silent
            }
            _ => {}
        }
    }
    r
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Cons,
    Vowel(char),
    Silent,
}

/// Whether the shva of letter `i` is said (e).
fn vocal_shva(u: &[Unit], r: &[Role], said: &[bool], i: usize, compat: bool) -> bool {
    let n = u.len();
    let is_final = i + 1 >= n || r[i + 1..].iter().all(|x| *x == Role::Silent);
    if is_final {
        // A final shva (ךְ, אַתְּ) is silent; compatible mode says e after a
        // final letter with dagesh (אַתְּ ate).
        return compat && u[i].dagesh && u[i].l != 'כ';
    }
    // The first letter of the word: always in compatible mode; in improved
    // mode after a sonorant (or ב ו, the prefixes be-, ve-), before a
    // guttural or the same consonant, and otherwise not (sfaˈʁim, kvaʁ,
    // ʃmoˈne: Coffin and Bolozky 2005, ch. 3).
    if (0..i).all(|k| r[k] == Role::Silent) {
        if compat || matches!(u[i].l, 'ב' | 'ו' | 'ל' | 'מ' | 'נ' | 'ר' | 'י') {
            return true;
        }
        return match (i + 1..n).find(|&k| r[k] != Role::Silent) {
            Some(k) if r[k] == Role::Cons => {
                let c2 = u[k].l;
                guttural(c2)
                    || c2 == u[i].l
                    || (matches!(u[i].l, 'ד' | 'ת' | 'ט') && matches!(c2, 'ד' | 'ת' | 'ט'))
            }
            _ => true,
        };
    }
    // The second of two shvas, after a silent one (יִשְׁמְרוּ).
    if let Some(p) = (0..i).rev().find(|&k| r[k] != Role::Silent) {
        if u[p].v == V::Shva && r[p] == Role::Cons && !said[p] {
            return true;
        }
    }
    if compat {
        // A letter with dagesh (דִּבְּרוּ, הַדְּבָרִים).
        return u[i].dagesh;
    }
    // Before the same consonant (הַלְלוּ, סוֹבְבִים).
    if let Some(nx) = (i + 1..n).find(|&k| r[k] == Role::Cons) {
        let same = u[nx].l == u[i].l || matches!((u[i].l, u[nx].l), ('ת', 'ט') | ('ט', 'ת'));
        if same {
            return true;
        }
    }
    // A doubled letter right after a one-letter prefix (הַמְּבוּסֶּסֶת).
    i == 1 && u[i].dagesh && matches!(u[0].l, 'ה' | 'ו' | 'ש' | 'מ' | 'ב' | 'כ' | 'ל')
}

/// The consonant sound of letter `i`.
fn consonant(u: &[Unit], i: usize, first: bool, compat: bool) -> &'static str {
    let x = u[i];
    match x.l {
        'א' | 'ע' => "",
        'ב' => {
            if x.dagesh || (first && !compat) {
                "b"
            } else {
                "v"
            }
        }
        'ג' => {
            if x.geresh {
                "dʒ"
            } else {
                "g"
            }
        }
        'ד' => "d",
        'ה' => "h",
        'ו' => "v",
        'ז' => {
            if x.geresh {
                "ʒ"
            } else {
                "z"
            }
        }
        'ח' => "χ",
        'ט' => "t",
        'י' => "j",
        'כ' => {
            if x.dagesh || (first && !compat) {
                "k"
            } else {
                "χ"
            }
        }
        'ל' => "l",
        'מ' => "m",
        'נ' => "n",
        'ס' => "s",
        'פ' => {
            if x.dagesh || (first && !compat) {
                "p"
            } else {
                "f"
            }
        }
        'צ' => {
            if x.geresh {
                "tʃ"
            } else {
                "ts"
            }
        }
        'ק' => "k",
        'ר' => "ʁ",
        'ש' => {
            if x.dot == 2 {
                "s"
            } else {
                "ʃ"
            }
        }
        'ת' => "t",
        _ => "",
    }
}

/// The sounds of a pointed word.
fn segments(u: &[Unit], compat: bool) -> Vec<Seg> {
    let n = u.len();
    let r = roles(u, compat);
    let mut out: Vec<Seg> = Vec::with_capacity(n * 2);
    let first_sound = (0..n).find(|&k| r[k] != Role::Silent).unwrap_or(0);
    // Which shvas were said.
    let mut said = vec![false; n];
    for i in 0..n {
        let x = u[i];
        match r[i] {
            Role::Silent => {
                // א and ע: a glottal stop before a vowel written with ו
                // (compatible mode), between vowels (improved mode).
                if matches!(x.l, 'א' | 'ע') {
                    let next_ov = r
                        .get(i + 1)
                        .is_some_and(|ro| matches!(ro, Role::Vowel('o' | 'u')))
                        && u.get(i + 1).is_some_and(|nx| nx.l == 'ו');
                    let had_vowel = matches!(out.last(), Some(Seg::V(..)));
                    if next_ov && (compat || had_vowel) {
                        out.push(Seg::C("ʔ"));
                    }
                }
                continue;
            }
            Role::Vowel(q) => {
                out.push(Seg::V(q, i, false));
                continue;
            }
            Role::Cons => {}
        }
        let last = (i + 1..n).all(|k| r[k] == Role::Silent);
        // Furtive patah: a final ח ע הּ with patah after a vowel is read
        // with the a before the consonant.
        let furtive = !compat
            && last
            && i > 0
            && x.v == V::Patah
            && (matches!(x.l, 'ח' | 'ע') || (x.l == 'ה' && x.dagesh))
            && (u[i - 1].v != V::None && u[i - 1].v != V::Shva
                || matches!(r[i - 1], Role::Vowel(_) | Role::Silent));
        let c = consonant(u, i, i == first_sound, compat);
        let had_vowel = matches!(out.last(), Some(Seg::V(..)));
        if furtive {
            out.push(Seg::V('a', i, true));
            if x.l == 'ע' {
                if compat {
                    out.push(Seg::C("ʔ"));
                }
            } else if x.l == 'ח' || compat {
                out.push(Seg::C(c));
            }
            continue;
        }
        // א and ע with a vowel: a glottal stop after a vowel (improved mode).
        if matches!(x.l, 'א' | 'ע') {
            if !compat && had_vowel {
                out.push(Seg::C("ʔ"));
            }
        } else if !c.is_empty() {
            out.push(Seg::C(c));
        }
        let v = match x.v {
            V::Shva => {
                let v = vocal_shva(u, &r, &said, i, compat);
                said[i] = v;
                v.then_some('e')
            }
            V::Qamatz if !last => vowel_of(x.v),
            V::Qamatz => Some('a'),
            other => vowel_of(other),
        };
        if let Some(q) = v {
            out.push(Seg::V(q, i, false));
        }
    }
    out
}

/// The vowel letters of a word read with stress rules: a segolate, a word
/// before a furtive patah, past-tense endings.
fn stress_improved(u: &[Unit], segs: &[Seg]) -> Option<usize> {
    let vowels: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter_map(|(k, s)| matches!(s, Seg::V(..)).then_some(k))
        .collect();
    if vowels.is_empty() {
        return None;
    }
    let unit_of = |k: usize| match segs[k] {
        Seg::V(_, i, _) => i,
        Seg::C(_) => 0,
    };
    // A stress mark from the list.
    if let Some(s) = u.iter().position(|x| x.stress) {
        if let Some(&k) = vowels.iter().find(|&&k| unit_of(k) >= s) {
            return Some(k);
        }
    }
    let lastv = *vowels.last().expect("a vowel");
    if vowels.len() == 1 {
        return Some(lastv);
    }
    let prevv = vowels[vowels.len() - 2];
    // Furtive patah: the vowel before it.
    if let Seg::V(_, _, true) = segs[lastv] {
        return Some(prevv);
    }
    let n = u.len();
    let lu = unit_of(lastv);
    let pu = unit_of(prevv);
    let closed = lastv + 1 < segs.len();
    let letters: String = u.iter().map(|x| x.l).collect();
    let ends = |s: &str| letters.ends_with(s);
    // -ajim (dual) and bajit-type nouns: a, then yod with hiriq.
    if u[lu].l == 'י' && u[lu].v == V::I && closed && matches!(u[pu].v, V::Patah | V::Qamatz) {
        return Some(prevv);
    }
    let lv = u[lu].v;
    let pv = if u[pu].l == 'ו' && matches!(segs[prevv], Seg::V('o' | 'u', _, _)) {
        V::Holam
    } else {
        u[pu].v
    };
    // Segolates: a closed last syllable with segol after a full vowel
    // (סֵפֶר, בֹּקֶר, יֶלֶד, -ֶרֶת), not the suffixes -chem, -hem.
    if closed
        && lv == V::Segol
        && !matches!(pv, V::Shva | V::None | V::HatafA | V::HatafE | V::HatafO)
        && !(ends("כמ") || ends("כנ") || ends("המ") || ends("הנ"))
    {
        return Some(prevv);
    }
    // ... or patah after a guttural with patah before it (נַעַר, פַּעַם,
    // יוֹדַעַת).
    if closed && lv == V::Patah && pv == V::Patah && guttural(u[lu].l) {
        return Some(prevv);
    }
    if !closed && n >= 3 {
        // Past tense -ti after a consonant with shva, or -iti.
        if ends("תי")
            && u[n - 2].v == V::I
            && (u[n - 3].v == V::Shva || (n >= 4 && u[n - 3].l == 'י' && u[n - 4].v == V::I))
        {
            return Some(prevv);
        }
        // -ta after shva.
        if u[n - 1].l == 'ת' && u[n - 1].v == V::Qamatz && u[n - 2].v == V::Shva {
            return Some(prevv);
        }
        // -nu (past tense, and the suffix of lanu, shelanu).
        if ends("נו") && u[n - 1].dagesh {
            return Some(prevv);
        }
        // -ֶיהָ, -ֶיךָ.
        if (ends("יה") || ends("יכ")) && u[n - 3].v == V::Segol {
            return Some(prevv);
        }
    }
    Some(lastv)
}

/// Compatible mode: the last syllable of a word of three or more, the first
/// of a word of two unless it ends in a vowel.
fn stress_compat(u: &[Unit], segs: &[Seg]) -> Option<usize> {
    let vowels: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter_map(|(k, s)| matches!(s, Seg::V(..)).then_some(k))
        .collect();
    match vowels.len() {
        0 => None,
        1 => Some(vowels[0]),
        2 => {
            let ends_vowel = matches!(segs.last(), Some(Seg::V(..)))
                && !u.last().is_some_and(|x| matches!(x.l, 'א' | 'ע'));
            Some(if ends_vowel { vowels[1] } else { vowels[0] })
        }
        k => Some(vowels[k - 1]),
    }
}

/// The phonemes of a pointed word.
pub(crate) fn read_word(u: &[Unit], compat: bool) -> String {
    let segs = segments(u, compat);
    let stressed = if compat {
        stress_compat(u, &segs)
    } else {
        stress_improved(u, &segs)
    };
    let mut out = String::new();
    for (k, s) in segs.iter().enumerate() {
        match s {
            Seg::C(c) => {
                out.push_str(c);
            }
            Seg::V(q, _, _) => {
                if Some(k) == stressed {
                    out.push('ˈ');
                }
                out.push(*q);
            }
        }
    }
    if compat {
        out = out.replace('ɡ', "g");
    }
    out
}

/// Letters said one by one (a word written in capitals of Hebrew letters
/// does not exist; this is for single letters).
const LETTER_NAMES: &[(char, &str)] = &[
    ('א', "ˈalef"),
    ('ב', "bˈet"),
    ('ג', "gˈimel"),
    ('ד', "dˈalet"),
    ('ה', "hˈe"),
    ('ו', "vˈav"),
    ('ז', "zˈajin"),
    ('ח', "χˈet"),
    ('ט', "tˈet"),
    ('י', "jˈud"),
    ('כ', "kˈaf"),
    ('ל', "lˈamed"),
    ('מ', "mˈem"),
    ('נ', "nˈun"),
    ('ס', "sˈameχ"),
    ('ע', "ˈajin"),
    ('פ', "pˈe"),
    ('צ', "tsˈadi"),
    ('ק', "kˈuf"),
    ('ר', "ʁˈeʃ"),
    ('ש', "ʃˈin"),
    ('ת', "tˈav"),
];

fn letter_name(c: char) -> Option<&'static str> {
    LETTER_NAMES
        .iter()
        .find(|(l, _)| *l == regular(c))
        .map(|(_, n)| *n)
}

/// Split a token into words: at the maqaf and at hyphens between letters.
fn words_of(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if matches!(c, '\u{05be}' | '-' | '–' | '/') {
            if has_hebrew(&cur) {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if has_hebrew(&cur) {
        out.push(cur);
    }
    out
}

/// The phonemes of one written word (points as written, or completed).
pub fn word_ipa(word: &str, compat: bool, table: Option<&Data>) -> String {
    let units = parse(word);
    if units.is_empty() {
        return String::new();
    }
    // One letter alone (with a geresh, or after an abbreviation's dot) is
    // said by its name.
    if units.len() == 1 && !pointed(&units) {
        let c = units[0].l;
        if units[0].geresh || !matches!(c, 'ו' | 'ה' | 'ב' | 'ל' | 'כ' | 'מ' | 'ש') {
            let name = letter_name(c).unwrap_or("");
            return if compat {
                name.replace('ɡ', "g")
            } else {
                name.to_string()
            };
        }
    }
    let w = complete(units, table);
    read_word(&w, compat)
}

/// Read the words of one span of a clause.
pub fn span(
    items: &[Item],
    _clause_final: bool,
    compat: bool,
    lang: Lang,
    table: Option<&Data>,
) -> Vec<WordOut> {
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        if !has_hebrew(&it.text) {
            continue;
        }
        let parts = words_of(&it.text);
        for (k, w) in parts.iter().enumerate() {
            let ipa = word_ipa(w, compat, table);
            if ipa.is_empty() {
                continue;
            }
            out.push(WordOut::new(w, ipa, lang, it.glue && k == 0));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn imp(w: &str) -> String {
        word_ipa(w, false, None)
    }

    fn comp(w: &str) -> String {
        word_ipa(w, true, None)
    }

    #[test]
    fn pointed_words() {
        assert_eq!(imp("שָׁלוֹם"), "ʃalˈom");
        assert_eq!(imp("סֵפֶר"), "sˈefeʁ");
        assert_eq!(imp("בַּיִת"), "bˈajit");
        assert_eq!(imp("רוּחַ"), "ʁˈuaχ");
        assert_eq!(imp("יְלָדִים"), "jeladˈim");
        assert_eq!(imp("כָּתַבְתִּי"), "katˈavti");
        assert_eq!(imp("שְׂמֹאל"), "smˈol");
        assert_eq!(imp("הַלְלוּ"), "halelˈu");
        assert_eq!(imp("ג׳ִירָפָה"), "dʒiʁafˈa");
    }

    #[test]
    fn compatible_stress() {
        assert_eq!(comp("שָׁלוֹם"), "ʃˈalom");
        assert_eq!(comp("אֲנִי"), "anˈi");
        assert_eq!(comp("יְלָדִים"), "jeladˈim");
        assert_eq!(comp("מוֹצֵא"), "mˈotse");
        assert_eq!(comp("עוֹלָם"), "ʔˈolam");
    }
}
