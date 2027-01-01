//! Modern Standard Arabic.
//!
//! Arabic is usually written without its short vowels (fatha, kasra, damma),
//! without sukun and often without shadda, so one spelling can stand for
//! several words (كتب: kataba, kutiba, kutub). The reader works in two layers:
//!
//! 1. **Marks** ([`complete`]): the marks that are written are kept; a word
//!    missing some gets them from a short hand-written list of frequent words
//!    (`ar/words.txt`) and otherwise from rules: the article and its sun and
//!    moon letters, the letters that write long vowels (ا و ي ى) and the
//!    consonants that carry them, ta marbuta, the hamza seats, tanwin with
//!    its alif, and, for the consonants left, syllables of the shape CV(C)
//!    with the vowel a. An optional diacritisation model
//!    ([`crate::model`], a `diac-ar` pack you build) can restore the marks of whole
//!    sentences before this step; marks it writes are read as written.
//! 2. **Reading** ([`read_word`]): the fully marked word is turned into
//!    phonemes, with pausal forms at the end of a clause (improved mode: the
//!    final short vowel and the tanwin are not said, -an becomes -aː, ta
//!    marbuta is -a) and wasla (improved mode: the alif of the article is
//!    not said after another word), and stressed.
//!
//! Compatible mode writes what espeak-ng's Arabic voice writes for marked
//! text (the voices were trained on its reading of marked text): its stress
//! on the antepenult with secondary stress two syllables away, a vowel after
//! an emphatic consonant followed by `.`, the diphthongs as two vowels, the
//! article said `ʔal` unless its lam carries sukun. These were found by
//! running espeak-ng as a black box; nothing comes from its data files. The
//! phonology follows Ryding, *A Reference Grammar of Modern Standard Arabic*
//! (2005), Holes, *Modern Arabic* (2004), and the Wikipedia articles "Arabic
//! phonology" and "Help:IPA/Arabic".

pub mod norm;
pub mod numbers;

use crate::norm::Item;
use crate::{Lang, WordOut};
use std::collections::HashMap;
use std::sync::OnceLock;

/// A vowel mark of a letter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mark {
    /// No mark written (to be filled in).
    None,
    /// Fatha.
    A,
    /// Kasra.
    I,
    /// Damma.
    U,
    /// Tanwin fath (-an).
    An,
    /// Tanwin damm (-un).
    Un,
    /// Tanwin kasr (-in).
    In,
    /// Sukun: no vowel.
    Sukun,
}

impl Mark {
    fn vowel(self) -> Option<char> {
        match self {
            Mark::A | Mark::An => Some('a'),
            Mark::I | Mark::In => Some('i'),
            Mark::U | Mark::Un => Some('u'),
            _ => None,
        }
    }
    fn tanwin(self) -> bool {
        matches!(self, Mark::An | Mark::Un | Mark::In)
    }
}

/// One letter with its marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unit {
    /// The letter (variants folded: ی ي, ک ك, ہ ه …).
    pub(crate) c: char,
    pub(crate) m: Mark,
    pub(crate) shadda: bool,
    /// A superscript (dagger) alif after the letter: a long a.
    pub(crate) dagger: bool,
}

impl Unit {
    fn new(c: char) -> Unit {
        Unit {
            c,
            m: Mark::None,
            shadda: false,
            dagger: false,
        }
    }
}

/// True for the Arabic short-vowel marks, tanwin, shadda, sukun and the
/// superscript alif.
pub fn is_mark(c: char) -> bool {
    matches!(c, '\u{064b}'..='\u{0655}' | '\u{0670}' | '\u{06e1}' | '\u{08f0}'..='\u{08f2}')
}

/// The text without its Arabic short-vowel marks, shadda, sukun, tanwin
/// and superscript alif.
pub fn strip_marks(s: &str) -> String {
    s.chars().filter(|&c| !is_mark(c) && c != 'ـ').collect()
}

/// True when the word has Arabic letters.
pub fn has_arabic(s: &str) -> bool {
    s.chars().any(|c| letter(c).is_some())
}

/// The letter a code point stands for, with the Persian and Urdu forms of
/// shared letters folded into the Arabic ones; `None` for anything else.
fn letter(c: char) -> Option<char> {
    Some(match c {
        'ء' | 'آ' | 'أ' | 'ؤ' | 'إ' | 'ئ' | 'ا' | 'ب' | 'ة' | 'ت' | 'ث' | 'ج' | 'ح' | 'خ' | 'د'
        | 'ذ' | 'ر' | 'ز' | 'س' | 'ش' | 'ص' | 'ض' | 'ط' | 'ظ' | 'ع' | 'غ' | 'ف' | 'ق' | 'ك'
        | 'ل' | 'م' | 'ن' | 'ه' | 'و' | 'ى' | 'ي' => c,
        'ٱ' => 'ٱ',
        'ی' | 'ې' | 'ۍ' => 'ي',
        'ک' | 'ڪ' => 'ك',
        'ہ' | 'ە' | 'ھ' => 'ه',
        'ۀ' => 'ه',
        'ۃ' => 'ة',
        'ٲ' | 'ٳ' => 'ا',
        // Letters of loanwords (Persian, Maghrebi spellings).
        'پ' | 'چ' | 'ژ' | 'ڤ' | 'ڥ' | 'گ' | 'ڨ' => c,
        _ => return None,
    })
}

/// Presentation forms (FE70–FEFC) to the letters they show.
fn presentation(c: char) -> Option<&'static str> {
    let u = c as u32;
    // FE80 ء (1 form), FE81 آ (2), FE83 أ (2), FE85 ؤ (2), FE87 إ (2),
    // FE89 ئ (4), FE8D ا (2), FE8F ب (4), FE93 ة (2), FE95 ت (4) …
    const STARTS: [(u32, &str); 36] = [
        (0xfe80, "ء"),
        (0xfe81, "آ"),
        (0xfe83, "أ"),
        (0xfe85, "ؤ"),
        (0xfe87, "إ"),
        (0xfe89, "ئ"),
        (0xfe8d, "ا"),
        (0xfe8f, "ب"),
        (0xfe93, "ة"),
        (0xfe95, "ت"),
        (0xfe99, "ث"),
        (0xfe9d, "ج"),
        (0xfea1, "ح"),
        (0xfea5, "خ"),
        (0xfea9, "د"),
        (0xfeab, "ذ"),
        (0xfead, "ر"),
        (0xfeaf, "ز"),
        (0xfeb1, "س"),
        (0xfeb5, "ش"),
        (0xfeb9, "ص"),
        (0xfebd, "ض"),
        (0xfec1, "ط"),
        (0xfec5, "ظ"),
        (0xfec9, "ع"),
        (0xfecd, "غ"),
        (0xfed1, "ف"),
        (0xfed5, "ق"),
        (0xfed9, "ك"),
        (0xfedd, "ل"),
        (0xfee1, "م"),
        (0xfee5, "ن"),
        (0xfee9, "ه"),
        (0xfeed, "و"),
        (0xfeef, "ى"),
        (0xfef1, "ي"),
    ];
    match u {
        0xfef5 | 0xfef6 => return Some("لآ"),
        0xfef7 | 0xfef8 => return Some("لأ"),
        0xfef9 | 0xfefa => return Some("لإ"),
        0xfefb | 0xfefc => return Some("لا"),
        0xfdf2 => return Some("الله"),
        _ => {}
    }
    if !(0xfe80..0xfef5).contains(&u) {
        return None;
    }
    STARTS.iter().rev().find(|(s, _)| *s <= u).map(|(_, l)| *l)
}

/// The letters and marks of a word. Tatweel, joiners and bidirectional
/// controls are dropped; آ is split into hamza with fatha and alif.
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
    for c in src.chars() {
        if let Some(l) = letter(c) {
            if l == 'آ' {
                out.push(Unit {
                    m: Mark::A,
                    ..Unit::new('ء')
                });
                out.push(Unit::new('ا'));
            } else {
                out.push(Unit::new(l));
            }
            continue;
        }
        let Some(last) = out.last_mut() else {
            continue;
        };
        match c {
            '\u{064e}' => last.m = Mark::A,
            '\u{0650}' => last.m = Mark::I,
            '\u{064f}' => last.m = Mark::U,
            '\u{064b}' | '\u{08f0}' => last.m = Mark::An,
            '\u{064c}' | '\u{08f1}' => last.m = Mark::Un,
            '\u{064d}' | '\u{08f2}' => last.m = Mark::In,
            '\u{0652}' | '\u{06e1}' => last.m = Mark::Sukun,
            '\u{0651}' => last.shadda = true,
            '\u{0670}' => last.dagger = true,
            // Combining hamza and madda on a seat.
            '\u{0654}' => {
                last.c = match last.c {
                    'ا' => 'أ',
                    'و' => 'ؤ',
                    'ي' | 'ى' => 'ئ',
                    x => x,
                }
            }
            '\u{0655}' => {
                if last.c == 'ا' {
                    last.c = 'إ';
                }
            }
            '\u{0653}' if last.c == 'ا' => {
                last.c = 'ء';
                last.m = Mark::A;
                out.push(Unit::new('ا'));
            }
            _ => {}
        }
    }
    out
}

/// The sun letters: the lam of the article is assimilated to them.
fn sun(c: char) -> bool {
    matches!(
        c,
        'ت' | 'ث' | 'د' | 'ذ' | 'ر' | 'ز' | 'س' | 'ش' | 'ص' | 'ض' | 'ط' | 'ظ' | 'ل' | 'ن'
    )
}

/// Letters that are always consonants (everything but ا و ي ى ة).
fn consonant(c: char) -> bool {
    !matches!(c, 'ا' | 'ٱ' | 'و' | 'ي' | 'ى' | 'ة')
}

/// The key used to look a spelling up: letters only, the hamza seats of
/// alif, alif maqsura and ta marbuta folded.
fn fold_key(units: &[Unit]) -> String {
    units
        .iter()
        .map(|u| match u.c {
            'أ' | 'إ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            c => c,
        })
        .collect()
}

fn exact_key(units: &[Unit]) -> String {
    units.iter().map(|u| u.c).collect()
}

struct Lexicon {
    exact: HashMap<String, Vec<Unit>>,
    folded: HashMap<String, Vec<Unit>>,
}

fn lexicon() -> &'static Lexicon {
    static L: OnceLock<Lexicon> = OnceLock::new();
    L.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut folded = HashMap::new();
        for line in crate::texts::get("ar-words.txt").lines() {
            let w = line.trim();
            if w.is_empty() || w.starts_with('#') {
                continue;
            }
            let u = parse(w);
            if u.is_empty() {
                continue;
            }
            exact.entry(exact_key(&u)).or_insert_with(|| u.clone());
            folded.entry(fold_key(&u)).or_insert(u);
        }
        Lexicon { exact, folded }
    })
}

/// The list's spelling of `units`, when the list has the word and agrees
/// with the marks that are written.
fn listed(units: &[Unit]) -> Option<Vec<Unit>> {
    let l = lexicon();
    let e = l
        .exact
        .get(&exact_key(units))
        .or_else(|| l.folded.get(&fold_key(units)))?;
    if e.len() != units.len() {
        return None;
    }
    let agrees = units.iter().zip(e).all(|(a, b)| {
        (a.m == Mark::None || a.m == b.m || (a.m == Mark::Sukun && b.m == Mark::None))
            && (!a.shadda || b.shadda)
    });
    if !agrees {
        return None;
    }
    Some(
        units
            .iter()
            .zip(e)
            .map(|(a, b)| Unit {
                // The list's letter (أ for a bare ا), the written marks first.
                c: b.c,
                m: if a.m == Mark::None { b.m } else { a.m },
                shadda: a.shadda || b.shadda,
                dagger: a.dagger || b.dagger,
            })
            .collect(),
    )
}

/// What a letter does once the word's marks are complete.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    /// A consonant, followed by the vowel of its mark.
    Cons,
    /// A letter that writes a long vowel (ا و ي ى): it lengthens the vowel
    /// before it, or is that long vowel.
    Long,
    /// A word-initial alif without hamza or mark, said as a short a without
    /// a glottal stop (the reference's reading of اجْلِسْ).
    ShortA,
    /// Not said (the alif of the article after a prefix, the alif after
    /// tanwin or after the plural و, an assimilated lam, a final ة in a
    /// word without marks).
    Silent,
}

/// The article of a word.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Article {
    /// Index of its lam.
    lam: usize,
    /// The lam has sukun (written, or given by the rules before a moon
    /// letter): the reference then says no glottal stop.
    lam_sukun: bool,
    /// The lam is assimilated to the sun letter after it.
    sun: bool,
    /// The sun letter was written with shadda.
    shadda_written: bool,
}

/// A word with its marks complete.
#[derive(Clone, Debug)]
pub(crate) struct Word {
    pub(crate) u: Vec<Unit>,
    pub(crate) role: Vec<Role>,
    /// The first letter is an alif of wasla (the article's or ٱ): its
    /// glottal stop and vowel are not said after another word.
    pub(crate) wasl: bool,
    /// Index of the first letter of the stem (after prefixes and article):
    /// stress never falls before it.
    pub(crate) stem: usize,
    pub(crate) art: Option<Article>,
}

/// True when a word is written with marks on most of its letters: the
/// reference reads such a word as written, and so does compatible mode.
pub(crate) fn mostly_marked(units: &[Unit]) -> bool {
    let cons = units.iter().filter(|u| consonant(u.c)).count();
    let marked = units
        .iter()
        .filter(|u| u.m != Mark::None || u.shadda)
        .count();
    marked > 0 && 2 * marked >= cons
}

/// Complete the marks of a word: the written ones, the word list's, then
/// the rules'. With `literal`, the written marks only, as the reference
/// reads them (a letter without a mark has no vowel).
pub(crate) fn complete(units: Vec<Unit>, literal: bool) -> Word {
    let mut u = units;
    if !literal {
        if let Some(l) = listed(&u) {
            u = l;
        }
    }
    let n = u.len();
    let mut role = vec![Role::Cons; n];
    let mut w = Word {
        u: Vec::new(),
        role: Vec::new(),
        wasl: false,
        stem: 0,
        art: None,
    };
    if let Some((stem, art)) = prefixes(&u) {
        // Prefixes (و ف ب ك ل) and the article.
        for k in 0..stem {
            let c = u[k].c;
            if art == Some(k) && matches!(c, 'ا' | 'ٱ') {
                if k == 0 {
                    if u[k].m == Mark::None {
                        u[k].m = Mark::A;
                    }
                    w.wasl = true;
                    if literal && c == 'ٱ' {
                        role[k] = Role::Silent;
                    }
                } else if literal && u[k - 1].m == Mark::I {
                    // The reference says بِالْ as bi-aːl.
                    role[k] = Role::Long;
                } else {
                    role[k] = Role::Silent;
                }
                continue;
            }
            if art.is_some() && k == stem - 1 {
                // The lam of the article.
                let next = u.get(stem).map_or('ب', |x| x.c);
                let written_sukun = u[k].m == Mark::Sukun;
                let mut a = Article {
                    lam: k,
                    lam_sukun: written_sukun,
                    sun: false,
                    shadda_written: u.get(stem).is_some_and(|x| x.shadda),
                };
                if sun(next) && !(literal && written_sukun) {
                    a.sun = true;
                    role[k] = Role::Silent;
                    if !literal {
                        u[stem].shadda = true;
                        // A diacritiser writes the shadda; the reference
                        // then reads the sun letter as written doubled.
                        a.shadda_written = true;
                    }
                } else if u[k].m == Mark::None && !literal {
                    // A diacritiser writes sukun on the lam before a moon
                    // letter.
                    u[k].m = Mark::Sukun;
                    a.lam_sukun = true;
                }
                w.art = Some(a);
                continue;
            }
            if u[k].m == Mark::None && !literal {
                u[k].m = match c {
                    'ب' | 'ل' => Mark::I,
                    _ => Mark::A,
                };
            }
        }
        w.stem = stem;
        // The stem may be a listed word (بالكتاب, والسيارة).
        if stem < n && !literal {
            // The shadda the article gave a sun letter is not the word's own.
            let mut bare_stem = u[stem..].to_vec();
            if w.art.is_some_and(|a| a.sun) {
                bare_stem[0].shadda = false;
            }
            if let Some(l) = listed(&bare_stem) {
                let gem = u[stem].shadda;
                for (k, x) in l.into_iter().enumerate() {
                    u[stem + k] = x;
                }
                u[stem].shadda |= gem;
            }
        }
    }
    let s = w.stem;
    if literal {
        fill_literal(&mut u, &mut role, s);
    } else {
        fill(&mut u, &mut role, s, &mut w.wasl, w.art.is_some());
    }
    w.u = u;
    w.role = role;
    w
}

/// The roles of the letters of a word read as written: ا and ى write long
/// vowels, a final ك without a mark is -ka (as the reference reads the
/// pronoun), any other letter without a mark has no vowel.
fn fill_literal(u: &mut [Unit], role: &mut [Role], start: usize) {
    let n = u.len();
    for i in start..n {
        let prev = if i > 0 { u[i - 1].m } else { Mark::Sukun };
        match u[i].c {
            'ا' | 'ٱ' if i == 0 => {
                if u[i].m == Mark::None {
                    role[i] = Role::ShortA;
                } else if u[i].c == 'ٱ' {
                    role[i] = Role::Silent;
                }
            }
            'ا' | 'ٱ' => {
                role[i] = if prev == Mark::An {
                    Role::Silent
                } else {
                    Role::Long
                }
            }
            'ى' if i > 0 => {
                if prev == Mark::An {
                    u[i - 1].m = Mark::A;
                    role[i] = Role::Silent;
                } else {
                    role[i] = Role::Long;
                }
            }
            'ك' if i == n - 1 && i > 0 && u[i].m == Mark::None => u[i].m = Mark::A,
            _ => {}
        }
    }
}

/// The prefixes of a word without its own list entry: the index of the
/// first letter of the stem and, when there is an article, the index of
/// its alif (or of its lam in لل).
fn prefixes(u: &[Unit]) -> Option<(usize, Option<usize>)> {
    let n = u.len();
    let c = |k: usize| u.get(k).map_or('\0', |x| x.c);
    let alif = |k: usize| matches!(c(k), 'ا' | 'ٱ');
    // Proclitics before the article: و ف, then ب ك.
    let mut p = 0;
    if matches!(c(p), 'و' | 'ف') && (alif(p + 1) || matches!(c(p + 1), 'ب' | 'ك' | 'ل')) {
        p += 1;
    }
    if matches!(c(p), 'ب' | 'ك') && alif(p + 1) && c(p + 2) == 'ل' {
        p += 1;
    }
    let plain_lam =
        |k: usize| c(k) == 'ل' && !u[k].shadda && matches!(u[k].m, Mark::None | Mark::Sukun);
    if alif(p) && plain_lam(p + 1) && n >= p + 4 {
        return Some((p + 2, Some(p)));
    }
    // li + article: لل.
    if c(p) == 'ل' && plain_lam(p + 1) && n >= p + 4 && matches!(u[p].m, Mark::None | Mark::I) {
        return Some((p + 2, Some(p + 1)));
    }
    None
}

/// The marks the rules give to letters that have none.
fn fill(u: &mut [Unit], role: &mut [Role], start: usize, wasl: &mut bool, article: bool) {
    let n = u.len();
    // Long-vowel letters, ta marbuta, alif maqsura, hamza seats.
    for i in start..n {
        let c = u[i].c;
        let prev_mark = if i > 0 { u[i - 1].m } else { Mark::Sukun };
        let at_start = i == 0 || i == start;
        match c {
            'ا' | 'ٱ' if i == 0 => {
                // A word-initial alif without hamza: a hamza with its vowel
                // (أنا written انا), or the alif of wasla before two
                // consonants (ابن, استخدام: i).
                if u[i].m == Mark::None {
                    let cluster = u
                        .get(1)
                        .is_some_and(|x| consonant(x.c) && x.m == Mark::Sukun)
                        || (1..3).all(|k| {
                            u.get(k)
                                .is_some_and(|x| consonant(x.c) && x.m == Mark::None && !x.shadda)
                        });
                    u[i].m = if cluster || c == 'ٱ' {
                        Mark::I
                    } else {
                        Mark::A
                    };
                    *wasl |= cluster || c == 'ٱ';
                } else {
                    *wasl |= c == 'ٱ';
                }
            }
            'ا' | 'ٱ' => {
                let final_after_waw = i == n - 1 && i >= 2 && u[i - 1].c == 'و';
                if prev_mark == Mark::An || final_after_waw {
                    role[i] = Role::Silent;
                } else {
                    role[i] = Role::Long;
                    if u[i - 1].m == Mark::None && role[i - 1] == Role::Cons {
                        u[i - 1].m = Mark::A;
                    }
                }
            }
            'ى' if i > 0 => {
                if prev_mark == Mark::An {
                    // -an written on alif maqsura (مستشفًى).
                    role[i] = Role::Silent;
                } else {
                    role[i] = Role::Long;
                    if u[i - 1].m == Mark::None && role[i - 1] == Role::Cons {
                        u[i - 1].m = Mark::A;
                    }
                }
            }
            'ة' if i > 0 => {
                if u[i].m == Mark::None || u[i].m == Mark::Sukun {
                    role[i] = Role::Silent;
                }
                if u[i - 1].m == Mark::None && role[i - 1] == Role::Cons {
                    u[i - 1].m = Mark::A;
                }
            }
            'أ' if u[i].m == Mark::None && at_start => u[i].m = Mark::A,
            'إ' if u[i].m == Mark::None => u[i].m = Mark::I,
            'و' | 'ي' => {
                let v = if c == 'و' { Mark::U } else { Mark::I };
                let own = u[i].m;
                // A consonant: first letter, doubled, with a vowel, after a
                // long vowel, or before the alif of a long a (دوام).
                let before_alif =
                    i + 1 < n && matches!(u[i + 1].c, 'ا' | 'ى') && !(c == 'و' && i + 2 == n);
                if at_start
                    || u[i].shadda
                    || own.vowel().is_some()
                    || role[i - 1] != Role::Cons
                    || before_alif
                {
                    continue;
                }
                match u[i - 1].m {
                    // A diphthong: aw, ay.
                    Mark::A => {
                        if own == Mark::None {
                            u[i].m = Mark::Sukun;
                        }
                    }
                    Mark::None => {
                        u[i - 1].m = v;
                        role[i] = Role::Long;
                    }
                    p if p == v => role[i] = Role::Long,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    // The consonants left: syllables CV(C), the vowel a.
    let mut after_vowel = false;
    let mut last_run: Option<usize> = None;
    let mut assigned_a = vec![false; n];
    // Marks given by this loop (the only ones the end rule may change).
    let mut ruled = vec![false; n];
    for i in 0..n {
        match role[i] {
            Role::Silent => continue,
            Role::Long | Role::ShortA => {
                after_vowel = true;
                continue;
            }
            Role::Cons => {}
        }
        if u[i].m != Mark::None {
            after_vowel = u[i].m.vowel().is_some() && !u[i].m.tanwin();
            continue;
        }
        // Followed by a letter that lengthens a vowel: the onset of it
        // (handled above unless that letter took a vowel of its own).
        let gem = u[i].shadda;
        let final_cons = (i + 1..n).all(|k| role[k] == Role::Silent && u[k].c != 'ة');
        // Two consonants at the start of the stem before a vowel are both
        // open (كتبوا katabū), unless the first is the م of a participle or
        // place noun (مكتوب maktūb).
        let open_pair = i == start + 1
            && u[start].m == Mark::A
            && assigned_a[start]
            && u[start].c != 'م'
            && u.get(i + 1)
                .is_some_and(|x| role[i + 1] == Role::Cons && x.m.vowel().is_some());
        if !after_vowel || (gem && !final_cons) || open_pair {
            u[i].m = Mark::A;
            assigned_a[i] = true;
            after_vowel = true;
        } else {
            u[i].m = Mark::Sukun;
            after_vowel = false;
        }
        ruled[i] = true;
        last_run = Some(i);
    }
    // A word ends in a consonant, not in a vowel the rules made up. The
    // consonant before it then opens a syllable again: after a long a with
    // i (طالب ṭālib, the active participle; Arabic has no final āCC),
    // elsewhere with a, but not in a word with the article, whose
    // short-vowelled stem keeps a final cluster (الشمس aš-šams).
    if let Some(i) = last_run {
        let final_cons = (i + 1..n).all(|k| role[k] == Role::Silent && u[k].c != 'ة');
        if final_cons && assigned_a[i] && i > start {
            u[i].m = Mark::Sukun;
            let p = i - 1;
            let after_long = p > 0 && role[p - 1] == Role::Long;
            if (after_long || !article)
                && role[p] == Role::Cons
                && u[p].m == Mark::Sukun
                && ruled[p]
                && p >= start
            {
                u[p].m = if after_long { Mark::I } else { Mark::A };
            }
        }
    }
}

/// A phoneme of a word: a consonant (by its letter; ء for every hamza, ت
/// for ta marbuta), the reference's copy of a sun letter for the lam of
/// the article (never merged into a double consonant), or a vowel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Seg {
    C(char),
    Copy(char),
    V(char, bool),
}

fn cons_key(c: char) -> char {
    match c {
        'أ' | 'إ' | 'ؤ' | 'ئ' | 'ء' => 'ء',
        'ة' => 'ت',
        'ا' | 'ٱ' => 'ء',
        'ى' => 'ي',
        c => c,
    }
}

/// The phonemes of a completed word, and the index of the first phoneme of
/// its stem.
fn segments(w: &Word, pausal: bool, elide: bool, compat: bool) -> (Vec<Seg>, usize) {
    let n = w.u.len();
    let mut u = w.u.clone();
    let mut role = w.role.clone();
    if pausal {
        pause(&mut u, &mut role);
    }
    let mut segs: Vec<Seg> = Vec::with_capacity(n * 2);
    let mut stem_seg = 0;
    for i in 0..n {
        if i == w.stem {
            stem_seg = segs.len();
        }
        if i == 0 && elide && w.wasl {
            continue;
        }
        if i == 0 && compat && w.wasl && w.art.is_some_and(|a| a.lam_sukun) {
            // The reference says an article whose lam has sukun without
            // its glottal stop (الْكِتَاب al-).
            if role[0] != Role::Silent {
                segs.push(Seg::V('a', false));
            }
            continue;
        }
        let x = u[i];
        if compat && role[i] == Role::Silent {
            if let Some(a) = w.art.filter(|a| a.sun && a.lam == i) {
                // The reference writes the lam as a copy of the sun letter
                // (التَّمْر at-tː, الشَّمْس aʃʃ, الطَّالِب at̪ː).
                let next = u.get(i + 1).map_or('ب', |x| x.c);
                if !(a.shadda_written && matches!(next, 'ش' | 'ط')) {
                    segs.push(Seg::Copy(cons_key(next)));
                }
            }
        }
        match role[i] {
            Role::Silent => {}
            Role::ShortA => segs.push(Seg::V('a', false)),
            Role::Long => {
                let q = match x.c {
                    'و' => 'u',
                    'ي' => 'i',
                    _ => 'a',
                };
                match segs.last_mut() {
                    Some(Seg::V(p, long)) if *p == q => *long = true,
                    _ => segs.push(Seg::V(q, true)),
                }
            }
            Role::Cons => {
                let k = cons_key(x.c);
                if x.shadda {
                    segs.push(Seg::C(k));
                }
                segs.push(Seg::C(k));
                if let Some(v) = x.m.vowel() {
                    segs.push(Seg::V(v, x.dagger));
                    if x.m.tanwin() {
                        segs.push(Seg::C('ن'));
                    }
                } else if x.dagger {
                    segs.push(Seg::V('a', true));
                }
            }
        }
    }
    if w.stem >= n {
        stem_seg = 0;
    }
    (segs, stem_seg)
}

/// The reference reads و after a or u and ي after any vowel as a vowel (a
/// diphthong as two vowels, a doubled glide as a long vowel): قَوِيَ qa u iː
/// a, بُيُوت bu i uːt.
fn vocalise_glides(segs: &mut Vec<Seg>) {
    let mut k = 1;
    while k < segs.len() {
        let g = match segs[k] {
            Seg::C(g @ ('و' | 'ي')) => g,
            _ => {
                k += 1;
                continue;
            }
        };
        let Seg::V(q, false) = segs[k - 1] else {
            k += 1;
            continue;
        };
        if g == 'و' && q == 'i' {
            k += 1;
            continue;
        }
        let v = if g == 'و' { 'u' } else { 'i' };
        let double = segs.get(k + 1) == Some(&Seg::C(g));
        if double {
            segs.remove(k + 1);
        }
        if q == v {
            segs[k - 1] = Seg::V(q, true);
            segs.remove(k);
            continue;
        }
        segs[k] = Seg::V(v, double);
        k += 1;
    }
}

/// Pausal form: the final short vowel and the tanwin are not said; -an
/// written with alif or alif maqsura is -aː; ta marbuta is not said.
fn pause(u: &mut [Unit], role: &mut [Role]) {
    let n = u.len();
    let Some(last) = (0..n)
        .rev()
        .find(|&k| role[k] != Role::Silent || u[k].c == 'ة')
    else {
        return;
    };
    // -an + silent alif (كتابًا): -aː.
    if last + 1 < n
        && role[last + 1] == Role::Silent
        && matches!(u[last + 1].c, 'ا' | 'ى')
        && u[last].m == Mark::An
    {
        u[last].m = Mark::A;
        role[last + 1] = Role::Long;
        return;
    }
    match (u[last].c, role[last]) {
        ('ة', _) => role[last] = Role::Silent,
        ('ى', Role::Long) => {}
        (_, Role::Cons) => {
            if u[last].m == Mark::An && u[last].c == 'ى' {
                u[last].m = Mark::A;
            } else if u[last].m.vowel().is_some() {
                u[last].m = Mark::Sukun;
            }
        }
        _ => {
            // A long vowel letter after a consonant with tanwin (مستشفًى).
            if last > 0 && u[last - 1].m.tanwin() {
                u[last - 1].m = Mark::A;
            }
        }
    }
}

/// A syllable: the index of its vowel in the segments, its weight (1
/// light, 2 heavy, 3 superheavy).
struct Syl {
    v: usize,
    weight: u8,
}

fn syllables(segs: &[Seg]) -> Vec<Syl> {
    let vs: Vec<usize> = segs
        .iter()
        .enumerate()
        .filter(|(_, s)| matches!(s, Seg::V(..)))
        .map(|(i, _)| i)
        .collect();
    let mut out = Vec::with_capacity(vs.len());
    for (k, &v) in vs.iter().enumerate() {
        let next = vs.get(k + 1).copied().unwrap_or(segs.len());
        // Consonants after the vowel; the last one before the next vowel is
        // that syllable's onset.
        let mut codas = next - v - 1;
        if k + 1 < vs.len() && codas > 0 {
            codas -= 1;
        }
        let long = matches!(segs[v], Seg::V(_, true));
        let weight = 1 + u8::from(long) + codas.min(2) as u8;
        out.push(Syl {
            v,
            weight: weight.min(3),
        });
    }
    out
}

/// The stressed syllable by the rule of Modern Standard Arabic: a final
/// superheavy syllable, else a heavy penult, else the antepenult (never
/// before the stem).
fn stress_improved(syl: &[Syl], first: usize) -> Option<usize> {
    let k = syl.len();
    if k == 0 {
        return None;
    }
    if k - 1 < first {
        return Some(k - 1);
    }
    let last = k - 1;
    let pick = if syl[last].weight >= 3 || k == 1 {
        last
    } else if k >= 2 && syl[k - 2].weight >= 2 {
        k - 2
    } else {
        k.saturating_sub(3)
    };
    Some(pick.max(first).min(last))
}

/// The reference's stress: the antepenult (the first syllable of a shorter
/// word), never on the article or a prefix, with secondary stress on every
/// second syllable around it. A word that begins with one of the letters of
/// the prefixes ف ب ل ك س (`weak`) is read as prefix and rest: its first
/// syllable is skipped and the rest has only secondary stress, from its
/// first syllable on (the clause promotes one of them when no word of it
/// has primary stress).
fn stress_compat(syl: &[Syl], first: usize, weak: bool) -> (Option<usize>, Vec<usize>) {
    let k = syl.len();
    if k == 0 {
        return (None, Vec::new());
    }
    if weak {
        // A word of one syllable (فِي, لَا, لَمْ) has no stress at all.
        return (None, (1..k).step_by(2).collect());
    }
    let p = k.saturating_sub(3).max(first).min(k - 1);
    // After the primary every second syllable; before it every second one
    // from the first that may be stressed, up to two before the primary.
    let mut sec: Vec<usize> = (p + 2..k).step_by(2).collect();
    sec.extend((first..p.saturating_sub(1)).step_by(2));
    (Some(p), sec)
}

fn emphatic(c: char) -> bool {
    matches!(c, 'ص' | 'ض' | 'ط' | 'ظ')
}

fn symbol(c: char, compat: bool) -> &'static str {
    match c {
        'ء' => "ʔ",
        'ب' => "b",
        'ت' => "t",
        'ث' => "θ",
        'ج' => "dʒ",
        'ح' => "ħ",
        'خ' => {
            if compat {
                "χ"
            } else {
                "x"
            }
        }
        'د' => "d",
        'ذ' => "ð",
        'ر' => "r",
        'ز' => "z",
        'س' => "s",
        'ش' => "ʃ",
        'ص' => {
            if compat {
                "s̪"
            } else {
                "sˤ"
            }
        }
        'ض' => "dˤ",
        'ط' => {
            if compat {
                "t̪"
            } else {
                "tˤ"
            }
        }
        'ظ' => {
            if compat {
                "ð"
            } else {
                "ðˤ"
            }
        }
        'ع' => "ʕ",
        'غ' => "ɣ",
        'ف' => "f",
        'ق' => "q",
        'ك' => "k",
        'ل' => "l",
        'م' => "m",
        'ن' => "n",
        'ه' => "h",
        'و' => "w",
        'ي' => "j",
        'پ' => "p",
        'چ' => "tʃ",
        'ژ' => "ʒ",
        'ڤ' | 'ڥ' => "v",
        'گ' | 'ڨ' => "ɡ",
        _ => "",
    }
}

/// Consonants the reference writes doubled with a length mark (bː) rather
/// than written twice (ss).
fn long_double(c: char) -> bool {
    matches!(c, 'ء' | 'ب' | 'ت' | 'ج' | 'د' | 'ص' | 'ط' | 'ق' | 'ك')
}

/// The phonemes of one word.
pub(crate) fn read_word(w: &Word, compat: bool, pausal: bool, elide: bool) -> String {
    let (mut segs, stem) = segments(w, pausal, elide, compat);
    if compat {
        vocalise_glides(&mut segs);
    }
    let syl = syllables(&segs);
    let mut first = syl.iter().position(|s| s.v >= stem).unwrap_or(0);
    let starts = |a: char, b: char| {
        w.u.first().is_some_and(|x| x.c == a) && w.u.get(1).is_some_and(|x| x.c == b)
    };
    if compat && first == 0 && syl.len() > 2 && (starts('ا', 'ل') || starts('ٱ', 'ل')) {
        // The reference skips the first syllable of any word written with
        // ال first (الَّذِي).
        first = 1;
    }
    // A prefix with the article before a sun letter (بِالدِّين, لِلنَّاس), and
    // فَ كَ with the article (فَالْ, كَالْ), are read as one prefix: the word
    // is not weak.
    let prefixed_article = w.art.is_some_and(|a| a.lam > 0)
        && (w.art.is_some_and(|a| a.sun) || w.role.get(1) == Some(&Role::Silent));
    let weak = compat
        && !prefixed_article
        && w.u
            .first()
            .is_some_and(|x| matches!(x.c, 'ف' | 'ب' | 'ل' | 'ك' | 'س') && x.m.vowel().is_some());
    let (primary, secondary) = if compat {
        stress_compat(&syl, first, weak)
    } else {
        (stress_improved(&syl, first), Vec::new())
    };
    let mut out = String::with_capacity(segs.len() * 2);
    let mut prev_cons: Option<char> = None;
    let mut i = 0;
    while i < segs.len() {
        match segs[i] {
            Seg::Copy(c) => {
                out.push_str(symbol(c, compat));
                prev_cons = Some(c);
            }
            Seg::C(c) => {
                let sym = symbol(c, compat);
                if segs.get(i + 1) == Some(&Seg::C(c)) {
                    if compat {
                        out.push_str(sym);
                        if long_double(c) {
                            out.push('ː');
                        } else {
                            out.push_str(sym);
                        }
                    } else if c == 'ج' {
                        out.push_str("ddʒ");
                    } else {
                        out.push_str(sym);
                        out.push_str(sym);
                    }
                    i += 1;
                } else {
                    out.push_str(sym);
                }
                prev_cons = Some(c);
            }
            Seg::V(q, long) => {
                let si = syl.iter().position(|x| x.v == i);
                if si.is_some() && si == primary {
                    out.push('ˈ');
                } else if si.is_some_and(|x| secondary.contains(&x)) {
                    out.push('ˌ');
                }
                out.push(q);
                if compat && prev_cons.is_some_and(emphatic) {
                    out.push('.');
                }
                if long {
                    out.push('ː');
                }
                prev_cons = None;
            }
        }
        i += 1;
    }
    out
}

/// Read the words of one span of a clause.
pub fn span(items: &[Item], clause_final: bool, compat: bool, lang: Lang) -> Vec<WordOut> {
    let n = items.len();
    let mut out = Vec::with_capacity(n);
    for (i, it) in items.iter().enumerate() {
        if !has_arabic(&it.text) {
            continue;
        }
        let units = parse(&it.text);
        let literal = compat && mostly_marked(&units);
        let w = complete(units, literal);
        let pausal = !compat && clause_final && i + 1 == n;
        let elide = !compat && i > 0;
        let ipa = read_word(&w, compat, pausal, elide);
        out.push(WordOut::new(&it.text, ipa, lang, it.glue));
    }
    if compat && clause_final && !out.iter().any(|w| w.ipa.contains('ˈ')) {
        // A clause has at least one primary stress: the reference promotes
        // the first stressed syllable of its last word.
        if let Some(w) = out.last_mut() {
            if let Some(k) = w.ipa.find('ˌ') {
                w.ipa.replace_range(k..k + 'ˌ'.len_utf8(), "ˈ");
            }
        }
    }
    out
}

/// The phonemes of one word read alone (no pausal form, no wasla).
pub fn word_ipa(word: &str, compat: bool) -> String {
    let units = parse(word);
    let literal = compat && mostly_marked(&units);
    read_word(&complete(units, literal), compat, !compat, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(w: &str) -> String {
        word_ipa(w, true)
    }
    fn i(w: &str) -> String {
        word_ipa(w, false)
    }

    #[test]
    fn marked_words() {
        assert_eq!(c("زَغَطَ"), "zˈaɣat̪ˌa.");
        assert_eq!(c("زَغْطَنَ"), "zˈaɣt̪a.nˌa");
        assert_eq!(c("الْمَدِينَةِ"), "almadˈiːnatˌi");
        assert_eq!(i("كِتَابٌ"), "kitˈaːb");
        assert_eq!(i("مَدْرَسَةٌ"), "mˈadrasa");
        assert_eq!(i("الشَّمْسُ"), "ʔaʃʃˈams");
        assert_eq!(i("كَتَبْتُ"), "katˈabt");
    }

    #[test]
    fn bare_words() {
        assert_eq!(i("الشمس"), "ʔaʃʃˈams");
        assert_eq!(i("مكتب"), "mˈaktab");
        assert_eq!(i("مدرسة"), "mˈadrasa");
        assert_eq!(i("كتبوا"), "kˈatabuː");
        assert_eq!(i("انا"), "ʔˈanaː");
    }
}
