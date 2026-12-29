//! Russian and Ukrainian in Cyrillic script: where the stress falls, and
//! how a word with its stress marked is said.
//!
//! Neither language writes its stress, and in Russian the stress decides
//! the quality of every other vowel (unstressed о and а merge, е and я
//! become [ɪ]). A word is read in two steps:
//!
//! 1. [`mark`] writes U+0301 after the stressed vowel. The stress comes
//!    from, in order: a mark the text already has (`моло́ко`) or a ё; the
//!    language file's `[stress]` list (frequent words, written for this
//!    project); the optional stress pack (`stress-ru`, `stress-uk`:
//!    Wiktionary's inflection tables, CC BY-SA, a separate download); the
//!    `[stress.suffix]` list of endings that fix the stress; a default
//!    position.
//! 2. [`read`] turns the marked spelling into phonemes.
//!
//! The rules follow the descriptions of standard Russian and Ukrainian
//! pronunciation in the phonology literature and in Wikipedia's "Russian
//! phonology", "Ukrainian phonology", "Help:IPA/Russian" and
//! "Help:IPA/Ukrainian" pages: for Russian, vowel reduction (аканье after
//! hard consonants: [ɐ] in the syllable before the stress and at the start
//! of a word, [ə] elsewhere; иканье after soft ones: [ɪ]), palatalisation
//! before е ё и ю я and ь, final devoicing and regressive voicing
//! assimilation, the simplified clusters (стн, здн, лнц, вств, рдц), г as
//! [v] in the endings -ого/-его, and -тся/-ться as [tsə]; for Ukrainian,
//! no vowel reduction beyond a raised unstressed е and и, г as [ɦ] and ґ
//! as [ɡ], и [ɪ] against і [i], ї [ji], the apostrophe before a
//! j-vowel, в as [u̯] before a consonant and at the end of a syllable,
//! long soft consonants (життя), no final devoicing, and -ться as [tsʲːa].
//!
//! The same reading is printed in two symbol styles: `improved` (IPA as in
//! the descriptions above) and `compat`, the symbols of the espeak-ng
//! voices `ru` and `uk` that the Piper voices for these languages were
//! trained on (hard л as ɭ, ш ж as ʃ ʒ, ч as tʃʲ, ы as y, unstressed о as
//! ʌ). The compatible symbol habits were set by comparing the output of an
//! installed espeak-ng with uccharan's on the development sentences only;
//! nothing of espeak-ng's rules or word lists is used.

use std::collections::HashMap;

use crate::data::Data;

/// The two languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Russian.
    Ru,
    /// Ukrainian.
    Uk,
}

impl Kind {
    /// From a `reader =` value of a language file.
    pub fn parse(s: &str) -> Option<Kind> {
        match s {
            "ru" => Some(Kind::Ru),
            "uk" => Some(Kind::Uk),
            _ => None,
        }
    }

    fn vowels(self) -> &'static str {
        match self {
            Kind::Ru => "аеёиоуыэюя",
            Kind::Uk => "аеєиіїоуюя",
        }
    }

    /// True for a vowel letter of the language.
    pub fn is_vowel(self, c: char) -> bool {
        self.vowels().contains(c)
    }
}

const ACUTE: char = '\u{301}';
const GRAVE: char = '\u{300}';

/// Stress data of a language file: the `[stress]` list (plain spelling →
/// spelling with its stress marked, possibly respelled) and the
/// `[stress.suffix]` endings (with their stress marked), longest first.
#[derive(Clone, Debug, Default)]
pub struct StressList {
    /// Words.
    pub words: HashMap<String, String>,
    /// Endings: (ending without marks, ending with its mark).
    pub suffixes: Vec<(String, String)>,
    /// `[stress.prefix]`: beginnings whose own vowel never takes the stress
    /// of the default rule (Russian по-, при-, за-).
    pub prefixes: Vec<String>,
}

impl StressList {
    /// Read the sections of a language file.
    pub fn parse(words: &[String], suffixes: &[String], prefixes: &[String]) -> StressList {
        let mut m = HashMap::new();
        // Tokens: a spelling with its stress marked (`молоко́`), or
        // `word=respelling` (`что=што́`).
        for tok in words.iter().flat_map(|l| l.split_whitespace()) {
            let tok = tok.to_lowercase();
            let tok = tok.as_str();
            match tok.split_once('=') {
                Some((a, b)) => {
                    m.insert(a.to_string(), b.to_string());
                }
                None => {
                    let tok = tok.trim_start_matches('^');
                    let plain: String = tok.chars().filter(|&c| c != ACUTE).collect();
                    // Russian text often writes ё as е.
                    if plain.contains('ё') {
                        m.insert(plain.replace('ё', "е"), tok.to_string());
                    }
                    m.insert(plain, tok.to_string());
                }
            }
        }
        let mut s: Vec<(String, String)> = suffixes
            .iter()
            .flat_map(|l| l.split_whitespace())
            .map(|w| {
                // `'ость`: an ending without stress (the stem's last vowel
                // takes it).
                let w = w.trim_start_matches('\'');
                (w.chars().filter(|&c| c != ACUTE).collect(), w.to_string())
            })
            .collect();
        s.sort_by_key(|(p, _)| std::cmp::Reverse(p.chars().count()));
        StressList {
            words: m,
            suffixes: s,
            prefixes: prefixes
                .iter()
                .filter_map(|l| l.split_whitespace().next())
                .map(str::to_string)
                .collect(),
        }
    }
}

/// Lower-case `word` with the stressed vowel marked by U+0301 (see the
/// module documentation). A word of one vowel, and a Russian word with ё,
/// are returned without a mark: the reader knows where their stress is.
pub fn mark(kind: Kind, word: &str, list: &StressList, pack: Option<&Data>) -> String {
    mark_name(kind, word, false, list, pack)
}

/// [`mark`]; `capital`: the word was written with a capital first letter,
/// so the list's `^word` entries (names: Тому, the dative of Том) come
/// first.
pub fn mark_name(
    kind: Kind,
    word: &str,
    capital: bool,
    list: &StressList,
    pack: Option<&Data>,
) -> String {
    let w: String = word
        .to_lowercase()
        .replace(['’', 'ʼ', '`', '´'], "'")
        .replace(GRAVE, "");
    if w.contains(ACUTE) {
        return w;
    }
    if capital {
        if let Some(s) = list.words.get(&format!("^{w}")) {
            return s.clone();
        }
    }
    if let Some(s) = list.words.get(&w) {
        return s.clone();
    }
    // Hyphenated words: the whole spelling, else each part.
    if w.contains('-') {
        if let Some(s) = from_pack(kind, &w, pack) {
            return s;
        }
        return w
            .split('-')
            .map(|p| {
                if p.is_empty() {
                    String::new()
                } else {
                    mark(kind, p, list, pack)
                }
            })
            .collect::<Vec<_>>()
            .join("-");
    }
    let n = w.chars().filter(|&c| kind.is_vowel(c)).count();
    if n <= 1 || (kind == Kind::Ru && w.contains('ё')) {
        return w;
    }
    if let Some(s) = from_pack(kind, &w, pack) {
        return s;
    }
    fallback(kind, &w, n, list)
}

/// `word`, whose writer marked the stress (`коне́чно`), with the spelling the
/// list gives it by sound (`коне́шно`) where the list agrees about the vowels and
/// the stress; otherwise as it is. In compatible mode only что and чтобы, the
/// ones the reference voice still knows when they are marked.
pub fn respell_marked(kind: Kind, word: &str, list: &StressList, compat: bool) -> String {
    let strip = |w: &str| w.replace(ACUTE, "");
    let vowels = |w: &str| w.chars().filter(|&c| kind.is_vowel(c)).collect::<String>();
    // The vowel that is marked, counted from 1.
    let stress = |w: &str| {
        w.find(ACUTE)
            .map(|i| w[..i].chars().filter(|&c| kind.is_vowel(c)).count())
    };
    word.split('-')
        .map(|part| {
            let plain = strip(part);
            if compat && !matches!(plain.as_str(), "что" | "чтобы") {
                return part.to_string();
            }
            let Some(said) = list.words.get(&plain) else {
                return part.to_string();
            };
            if vowels(&strip(said)) != vowels(&plain) {
                return part.to_string();
            }
            match stress(part) {
                None => strip(said),
                s if s == stress(said) => said.clone(),
                _ => part.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// `w` with its second vowel from the end marked (the first of a word of
/// two), as the reference's Ukrainian voice stresses the words it does not
/// list (`compat-stress = penult`).
pub fn mark_penult(kind: Kind, word: &str) -> String {
    let w = word.to_lowercase().replace(['’', 'ʼ'], "'");
    if w.contains(ACUTE) {
        return w;
    }
    w.split('-')
        .map(|p| {
            let n = p.chars().filter(|&c| kind.is_vowel(c)).count();
            if n <= 1 {
                p.to_string()
            } else {
                apply_code(kind, p, n - 1, &[])
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// The pack's reading of `w`, if the pack lists it.
fn from_pack(kind: Kind, w: &str, pack: Option<&Data>) -> Option<String> {
    let pack = pack?;
    let key = if kind == Kind::Ru {
        w.replace('ё', "е")
    } else {
        w.to_string()
    };
    let mut code = String::new();
    if !pack.lookup(&key, &mut code) {
        return None;
    }
    let code = code.split('|').next().unwrap_or("");
    let mut parts = code.split('.');
    let stress: usize = parts.next()?.parse().ok()?;
    let yo: Vec<usize> = parts.filter_map(|p| p.parse().ok()).collect();
    Some(apply_code(kind, &key, stress, &yo))
}

/// `w` with vowel `stress` (from 1) marked and the vowels `yo` written ё.
fn apply_code(kind: Kind, w: &str, stress: usize, yo: &[usize]) -> String {
    let mut out = String::with_capacity(w.len() + 2);
    let mut n = 0;
    for c in w.chars() {
        if kind.is_vowel(c) {
            n += 1;
            if yo.contains(&n) && c == 'е' {
                out.push('ё');
            } else {
                out.push(c);
            }
            // ё carries its own stress.
            if n == stress && !(yo.contains(&n) && c == 'е') {
                out.push(ACUTE);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The default stress: a listed ending, else the language's usual place.
fn fallback(kind: Kind, w: &str, n: usize, list: &StressList) -> String {
    for (plain, marked) in &list.suffixes {
        if let Some(stem) = w.strip_suffix(plain.as_str()) {
            let stem_vowels = stem.chars().filter(|&c| kind.is_vowel(c)).count();
            let suffix_vowels = plain.chars().filter(|&c| kind.is_vowel(c)).count();
            // A mark-less ending (written with `'` before it) puts the
            // stress on the last vowel of the stem.
            if !marked.contains(ACUTE) {
                if stem_vowels == 0 {
                    continue;
                }
                return apply_code(kind, w, stem_vowels, &[]);
            }
            if stem_vowels + suffix_vowels == n && (stem_vowels > 0 || suffix_vowels == n) {
                let mut s = stem.to_string();
                s.push_str(marked);
                return s;
            }
        }
    }
    // Russian: the stem's last vowel before a vowel ending, the last vowel
    // otherwise for short words; Ukrainian: the second vowel from the end.
    let last = w.chars().last().unwrap_or(' ');
    let mut at = match kind {
        Kind::Ru if kind.is_vowel(last) || last == 'й' => n - 1,
        Kind::Ru if last == 'ь' => n - 1,
        Kind::Ru => n,
        Kind::Uk => n - 1,
    };
    if at == 0 {
        at = 1;
    }
    // A prefix of the list does not take the default stress.
    for p in &list.prefixes {
        if w.starts_with(p.as_str()) && at == 1 && n > 1 {
            at = 2;
        }
    }
    apply_code(kind, w, at, &[])
}

// ---------------------------------------------------------------------------
// Reading

/// The consonants, by place and manner; voicing pairs are found by
/// [`Cons::voiced`] and [`Cons::voiceless`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cons {
    P,
    B,
    T,
    D,
    K,
    G,
    /// Ukrainian г.
    H,
    F,
    V,
    S,
    Z,
    Sh,
    Zh,
    /// Russian щ.
    Shch,
    /// The voiced partner of щ.
    Zhzh,
    Ch,
    /// The voiced partner of ч.
    Dzh,
    Ts,
    Dz,
    X,
    /// The voiced partner of х.
    Gh,
    /// Ukrainian т in compatible mode (the reference writes it dental).
    Tt,
    /// The voiced partner of [`Cons::Tt`].
    Dd,
    M,
    N,
    L,
    R,
    J,
}

impl Cons {
    fn obstruent(self) -> bool {
        !matches!(self, Cons::M | Cons::N | Cons::L | Cons::R | Cons::J)
    }
    fn is_voiced(self) -> bool {
        matches!(
            self,
            Cons::B
                | Cons::D
                | Cons::G
                | Cons::H
                | Cons::V
                | Cons::Z
                | Cons::Zh
                | Cons::Zhzh
                | Cons::Dzh
                | Cons::Dz
                | Cons::Gh
                | Cons::Dd
        )
    }
    fn voiced(self) -> Cons {
        match self {
            Cons::P => Cons::B,
            Cons::T => Cons::D,
            Cons::K => Cons::G,
            Cons::F => Cons::V,
            Cons::S => Cons::Z,
            Cons::Sh => Cons::Zh,
            Cons::Shch => Cons::Zhzh,
            Cons::Ch => Cons::Dzh,
            Cons::Ts => Cons::Dz,
            Cons::X => Cons::Gh,
            Cons::Tt => Cons::Dd,
            c => c,
        }
    }
    fn voiceless(self) -> Cons {
        match self {
            Cons::B => Cons::P,
            Cons::D => Cons::T,
            Cons::G => Cons::K,
            Cons::V => Cons::F,
            Cons::Z => Cons::S,
            Cons::Zh => Cons::Sh,
            Cons::Zhzh => Cons::Shch,
            Cons::Dzh => Cons::Ch,
            Cons::Dz => Cons::Ts,
            Cons::Gh | Cons::H => Cons::X,
            Cons::Dd => Cons::Tt,
            c => c,
        }
    }
}

/// A vowel's quality before reduction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vow {
    A,
    O,
    U,
    E,
    I,
    /// ы (Russian), и (Ukrainian).
    Y,
    /// э (Russian).
    Eh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seg {
    C {
        c: Cons,
        soft: bool,
        long: bool,
    },
    V {
        v: Vow,
        /// The vowel letter.
        letter: char,
        stressed: bool,
        /// After a soft consonant, ч щ, or j.
        after_soft: bool,
        /// A j was inserted before it (я ю е ё after a vowel, at the start,
        /// after ь ъ or the apostrophe).
        iot: bool,
        /// No consonant letter before it (start of the word or a vowel).
        after_vowel: bool,
        /// ь or ъ before it.
        after_sign: bool,
    },
    /// A hyphen inside the word.
    Break,
}

fn cons_of(kind: Kind, c: char) -> Option<Cons> {
    Some(match c {
        'б' => Cons::B,
        'в' => Cons::V,
        'г' if kind == Kind::Uk => Cons::H,
        'г' | 'ґ' => Cons::G,
        'д' => Cons::D,
        'ж' => Cons::Zh,
        'з' => Cons::Z,
        'й' => Cons::J,
        'к' => Cons::K,
        'л' => Cons::L,
        'м' => Cons::M,
        'н' => Cons::N,
        'п' => Cons::P,
        'р' => Cons::R,
        'с' => Cons::S,
        'т' => Cons::T,
        'ф' => Cons::F,
        'х' => Cons::X,
        'ц' => Cons::Ts,
        'ч' => Cons::Ch,
        'ш' => Cons::Sh,
        'щ' if kind == Kind::Ru => Cons::Shch,
        _ => return None,
    })
}

/// One letter of the word: the letter and whether a stress mark follows.
#[derive(Clone, Copy, Debug)]
struct Letter {
    c: char,
    stressed: bool,
}

fn letters(kind: Kind, w: &str) -> (Vec<Letter>, bool) {
    let mut out: Vec<Letter> = Vec::with_capacity(w.len());
    // `°` before a word: read it without stress (a clitic).
    let unstressed = w.starts_with('°');
    for c in w.chars() {
        if c == ACUTE {
            if let Some(l) = out.last_mut() {
                l.stressed = true;
            }
            continue;
        }
        let c = match c {
            '’' | 'ʼ' | '`' => '\'',
            c => c,
        };
        if c.is_alphabetic() || c == '\'' || c == '-' {
            out.push(Letter { c, stressed: false });
        }
    }
    if unstressed {
        for l in &mut out {
            l.stressed = false;
        }
        return (out, true);
    }
    // Without a mark: Russian ё, else a single vowel, is stressed.
    if !out.iter().any(|l| l.stressed) {
        if kind == Kind::Ru {
            if let Some(l) = out.iter_mut().find(|l| l.c == 'ё') {
                l.stressed = true;
                return (out, false);
            }
        }
        // Each hyphen-separated part with one vowel.
        let mut start = 0;
        while start < out.len() {
            let end = out[start..]
                .iter()
                .position(|l| l.c == '-')
                .map_or(out.len(), |p| start + p);
            let vs: Vec<usize> = (start..end).filter(|&i| kind.is_vowel(out[i].c)).collect();
            if vs.len() == 1 {
                out[vs[0]].stressed = true;
            }
            start = end + 1;
        }
    }
    (out, false)
}

fn word_of(ls: &[Letter]) -> String {
    ls.iter().map(|l| l.c).collect()
}

/// Russian spellings that are not said letter by letter, rewritten before
/// reading (the letters only; stress marks are kept). `compat`: the
/// reference voice's habits (double consonants and -ться kept).
fn ru_clusters(ls: &mut Vec<Letter>, compat: bool) {
    let s = word_of(ls);
    // г as [v] in the endings -ого, -его (adjectives and pronouns).
    let n = ls.len();
    if n >= 3 {
        let end: String = ls[n - 3..].iter().map(|l| l.c).collect();
        let keep = matches!(
            s.as_str(),
            "много"
                | "немного"
                | "строго"
                | "нестрого"
                | "дорого"
                | "недорого"
                | "убого"
                | "полого"
                | "отлого"
                | "разлого"
        );
        if (end == "ого" || end == "его") && !keep {
            ls[n - 2].c = 'в';
        }
    }
    if s.starts_with("сегодн") {
        ls[2].c = 'в';
    }
    // Clusters: (written, said).
    const RULES: &[(&str, &str)] = &[
        ("вств", "ств"),
        ("стн", "сн"),
        ("здн", "зн"),
        ("лнц", "нц"),
        ("рдц", "рц"),
        ("ндск", "нск"),
        ("нтск", "нск"),
        ("стск", "сск"),
        ("стл", "сл"),
        ("сч", "щ"),
        ("зч", "щ"),
        ("жч", "щ"),
        ("тч", "ч"),
        ("дч", "ч"),
        ("тц", "ц"),
        ("дц", "ц"),
        ("тьс", "ц"),
        ("тс", "ц"),
        ("дс", "ц"),
        ("сш", "ш"),
        ("зш", "ш"),
        ("сж", "ж"),
        ("зж", "ж"),
        ("чш", "тш"),
        ("гк", "хк"),
        ("гч", "хч"),
    ];
    let mut i = 0;
    while i < ls.len() {
        let mut hit = None;
        for (from, to) in RULES {
            let k = from.chars().count();
            if i + k <= ls.len() && ls[i..i + k].iter().map(|l| l.c).eq(from.chars()) {
                // тс, дс, тьс only in -тся, -ться, -дский, -тский; the
                // reference voice keeps -ться apart.
                let ending = matches!(*from, "тс" | "дс" | "тьс");
                if ending && !ls.get(i + k).is_some_and(|l| l.c == 'я' || l.c == 'к') {
                    continue;
                }
                // The reference voice simplifies only щ-like and hushing
                // clusters (and keeps both consonants of the latter).
                // The reference voice keeps л in лнц, both consonants of
                // ндск, нтск, тц, дц, тч, дч (as a long one), and the
                // hushing doubles (сж, сш).
                if compat && matches!(*from, "лнц" | "ндск" | "нтск" | "тц" | "дц" | "тч" | "дч")
                {
                    continue;
                }
                hit = Some((k, *to));
                break;
            }
        }
        let hit = match hit {
            Some((k, "ш")) if compat => Some((k, "шш")),
            Some((k, "ж")) if compat => Some((k, "жж")),
            h => h,
        };
        match hit {
            Some((k, to)) => {
                let new: Vec<Letter> = to.chars().map(|c| Letter { c, stressed: false }).collect();
                let m = new.len();
                ls.splice(i..i + k, new);
                i += m;
            }
            None => i += 1,
        }
    }
    // Double consonants are said once (the reference voice keeps them).
    if !compat {
        ls.dedup_by(|b, a| a.c == b.c && cons_of(Kind::Ru, a.c).is_some());
    }
}

/// Ukrainian spellings read as one sound: -ться, -шся, -чся.
fn uk_clusters(ls: &mut Vec<Letter>, compat: bool) {
    // д т before ц merge with it (двадцять, тридцять).
    if !compat {
        let mut i = 0;
        while i + 1 < ls.len() {
            if matches!(ls[i].c, 'д' | 'т') && ls[i + 1].c == 'ц' {
                ls.remove(i);
            }
            i += 1;
        }
    }
    let n = ls.len();
    let s = word_of(ls);
    // The reference voice says -ться, -тся as [tsja].
    let endings: &[(&str, &str)] = if compat {
        &[("ться", "ця"), ("тся", "ця")]
    } else {
        &[
            ("ться", "цця"),
            ("шся", "сся"),
            ("чся", "цся"),
            ("жся", "зся"),
        ]
    };
    for &(end, to) in endings {
        if s.ends_with(end) {
            let k = end.chars().count();
            let stressed = ls[n - 1].stressed;
            ls.truncate(n - k);
            ls.extend(to.chars().map(|c| Letter { c, stressed: false }));
            if let Some(l) = ls.last_mut() {
                l.stressed = stressed;
            }
            break;
        }
    }
}

fn cons(c: Cons) -> Seg {
    Seg::C {
        c,
        soft: false,
        long: false,
    }
}

/// Segments of a word.
fn segments(kind: Kind, ls: &[Letter]) -> Vec<Seg> {
    let mut out: Vec<Seg> = Vec::with_capacity(ls.len() + 2);
    let len = ls.len();
    let mut i = 0;
    // True when the next j-vowel starts with j (after a vowel, at the
    // start, after ь ъ or the apostrophe).
    let mut iotate = true;
    let mut sign = false;
    while i < len {
        let l = ls[i];
        let next = ls.get(i + 1).map(|x| x.c);
        if l.c == '-' {
            out.push(Seg::Break);
            iotate = true;
            sign = false;
            i += 1;
            continue;
        }
        if l.c == 'ь' {
            if let Some(Seg::C { c, soft, .. }) = out.last_mut() {
                let hard_always =
                    kind == Kind::Ru && matches!(c, Cons::Sh | Cons::Zh) || *c == Cons::J;
                if !hard_always {
                    *soft = true;
                }
            }
            iotate = true;
            sign = true;
            i += 1;
            continue;
        }
        if l.c == 'ъ' || l.c == '\'' {
            iotate = true;
            sign = true;
            i += 1;
            continue;
        }
        if kind.is_vowel(l.c) {
            let prev_cons = match out.last() {
                Some(Seg::C { c, .. }) if !iotate => Some(*c),
                _ => None,
            };
            let after_vowel = !sign && !matches!(out.last(), Some(Seg::C { .. }));
            let (v, j, soft) = vowel(kind, l.c);
            let mut after_soft = false;
            let mut iot = false;
            match prev_cons {
                Some(pc) => {
                    if soft {
                        // The consonant before is soft, unless it is one
                        // that is always hard.
                        let always_hard = match kind {
                            Kind::Ru => matches!(pc, Cons::Sh | Cons::Zh | Cons::Ts),
                            Kind::Uk => false,
                        };
                        // Ukrainian ї after a consonant (rare) keeps its j.
                        if kind == Kind::Uk && l.c == 'ї' {
                            out.push(cons(Cons::J));
                            iot = true;
                            after_soft = true;
                        } else if !always_hard {
                            if let Some(Seg::C { soft: s, .. }) = out.last_mut() {
                                *s = true;
                            }
                            after_soft = true;
                        }
                    }
                    if matches!(pc, Cons::Ch | Cons::Shch | Cons::J) && kind == Kind::Ru {
                        after_soft = true;
                    }
                    if let Some(Seg::C { soft: true, .. }) = out.last() {
                        after_soft = true;
                    }
                }
                None => {
                    let soft_i = kind == Kind::Ru && l.c == 'и' && sign;
                    if j || (kind == Kind::Uk && l.c == 'ї') || soft_i {
                        out.push(cons(Cons::J));
                        iot = true;
                        after_soft = true;
                    } else if matches!(out.last(), Some(Seg::C { c: Cons::J, .. })) {
                        after_soft = true;
                    }
                }
            }
            out.push(Seg::V {
                v,
                letter: l.c,
                stressed: l.stressed,
                after_soft,
                iot,
                after_vowel,
                after_sign: sign,
            });
            iotate = true;
            sign = false;
            i += 1;
            continue;
        }
        sign = false;
        // Ukrainian дж, дз in one syllable.
        if kind == Kind::Uk && l.c == 'д' && matches!(next, Some('ж') | Some('з')) {
            out.push(cons(if next == Some('ж') {
                Cons::Dzh
            } else {
                Cons::Dz
            }));
            iotate = false;
            i += 2;
            continue;
        }
        if kind == Kind::Uk && l.c == 'щ' {
            out.push(cons(Cons::Sh));
            out.push(cons(Cons::Ch));
            iotate = false;
            i += 1;
            continue;
        }
        let Some(c) = cons_of(kind, l.c) else {
            // A letter of another language: read as nothing.
            i += 1;
            continue;
        };
        let soft = kind == Kind::Ru && matches!(c, Cons::Ch | Cons::Shch);
        // Ukrainian long consonants: the same letter twice before a soft
        // vowel or ь (життя, знання).
        if kind == Kind::Uk && next == Some(l.c) {
            let after = ls.get(i + 2).map(|x| x.c);
            if matches!(after, Some('я' | 'ю' | 'є' | 'і' | 'ь')) {
                out.push(Seg::C {
                    c,
                    soft: false,
                    long: true,
                });
                iotate = false;
                i += 2;
                continue;
            }
        }
        out.push(Seg::C {
            c,
            soft,
            long: false,
        });
        iotate = c == Cons::J;
        i += 1;
    }
    out
}

/// (quality, starts with j after a vowel, softens the consonant before).
fn vowel(kind: Kind, c: char) -> (Vow, bool, bool) {
    match (kind, c) {
        (_, 'а') => (Vow::A, false, false),
        (_, 'о') => (Vow::O, false, false),
        (_, 'у') => (Vow::U, false, false),
        (Kind::Ru, 'ы') => (Vow::Y, false, false),
        (Kind::Ru, 'э') => (Vow::Eh, false, false),
        (Kind::Ru, 'е') => (Vow::E, true, true),
        (Kind::Ru, 'ё') => (Vow::O, true, true),
        (Kind::Ru, 'и') => (Vow::I, false, true),
        (Kind::Uk, 'е') => (Vow::E, false, false),
        (Kind::Uk, 'и') => (Vow::Y, false, false),
        (Kind::Uk, 'і') => (Vow::I, false, true),
        (Kind::Uk, 'ї') => (Vow::I, true, false),
        (Kind::Uk, 'є') => (Vow::E, true, true),
        (_, 'ю') => (Vow::U, true, true),
        (_, 'я') => (Vow::A, true, true),
        _ => (Vow::Y, false, false),
    }
}

/// Voicing: obstruents take the voicing of the obstruent after them
/// (в does not voice what is before it); Russian also devoices at the end
/// of a word that has a vowel (not the prepositions в, к, с, whose voicing
/// the next word decides). Ukrainian keeps voiced obstruents voiced, and
/// devoices only г before к т (легко, нігті).
fn voicing(kind: Kind, segs: &mut [Seg], compat: bool) {
    if kind == Kind::Uk && compat {
        // The reference voice: т is dental; an obstruent takes the voicing
        // of the obstruent after it, в included (свято zβ, книжку ʃk,
        // розповіла sp); г and a consonant softened by ь stay as they are;
        // no final devoicing.
        for s in segs.iter_mut() {
            if let Seg::C { c: c @ Cons::T, .. } = s {
                *c = Cons::Tt;
            }
        }
        let mut next: Option<bool> = None;
        for i in (0..segs.len()).rev() {
            match segs[i] {
                Seg::C { c, soft, long } if c.obstruent() => {
                    let new = match next {
                        _ if soft || c == Cons::H => c,
                        Some(true) => c.voiced(),
                        Some(false) => c.voiceless(),
                        None => c,
                    };
                    segs[i] = Seg::C { c: new, soft, long };
                    next = Some(new.is_voiced() || new == Cons::H);
                }
                Seg::C { .. } | Seg::V { .. } | Seg::Break => next = None,
            }
        }
        return;
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Next {
        Free,
        Voiced,
        Voiceless,
    }
    let has_vowel = segs.iter().any(|s| matches!(s, Seg::V { .. }));
    let edge = if kind == Kind::Ru && has_vowel {
        Next::Voiceless
    } else {
        Next::Free
    };
    let mut next = edge;
    for i in (0..segs.len()).rev() {
        match segs[i] {
            Seg::C { c, soft, long } if c.obstruent() && !(kind == Kind::Uk && c == Cons::V) => {
                let new = match (kind, next) {
                    (_, Next::Voiced) => c.voiced(),
                    (Kind::Ru, Next::Voiceless) => c.voiceless(),
                    (Kind::Uk, Next::Voiceless) if c == Cons::H => {
                        let kt = matches!(
                            segs.get(i + 1),
                            Some(Seg::C {
                                c: Cons::K | Cons::T,
                                ..
                            })
                        );
                        if kt {
                            Cons::X
                        } else {
                            c
                        }
                    }
                    _ => c,
                };
                segs[i] = Seg::C { c: new, soft, long };
                next = if c == Cons::V {
                    // в voices nothing before it.
                    if new.is_voiced() {
                        Next::Free
                    } else {
                        Next::Voiceless
                    }
                } else if new.is_voiced() {
                    Next::Voiced
                } else {
                    Next::Voiceless
                };
            }
            Seg::C { .. } | Seg::V { .. } => next = Next::Free,
            Seg::Break => next = edge,
        }
    }
}

/// Russian: с з before a soft д т н, and т д before a soft т д, are soft
/// too (здесь, сделать, есть, идти). The reference voice softens с before
/// т only when a vowel follows (новости, not есть).
fn ru_soft_clusters(segs: &mut [Seg], compat: bool) {
    for i in (0..segs.len().saturating_sub(1)).rev() {
        let next = segs[i + 1];
        if let Seg::C {
            c,
            soft: false,
            long,
        } = segs[i]
        {
            let Seg::C {
                c: nc, soft: true, ..
            } = next
            else {
                continue;
            };
            let vowel_after = matches!(segs.get(i + 2), Some(Seg::V { .. }));
            let hit = match (c, nc) {
                (Cons::S, Cons::T) if compat => vowel_after,
                (Cons::S | Cons::Z, Cons::D | Cons::T | Cons::N) => true,
                (Cons::T | Cons::D, Cons::T | Cons::D) => true,
                _ => false,
            };
            if hit {
                segs[i] = Seg::C {
                    c,
                    soft: true,
                    long,
                };
            }
        }
    }
}

/// How a word is printed: the improved style (plain IPA) or the symbol
/// habits of the espeak-ng voice (`compat`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// IPA of the phonological descriptions.
    Improved,
    /// The symbols of the espeak-ng voice.
    Compat,
}

fn cons_str(kind: Kind, c: Cons, soft: bool, style: Style) -> &'static str {
    let compat = style == Style::Compat;
    match (c, soft) {
        (Cons::P, false) => "p",
        (Cons::P, true) => "pʲ",
        (Cons::B, false) => "b",
        (Cons::B, true) => "bʲ",
        (Cons::T, false) => "t",
        (Cons::T, true) => "tʲ",
        (Cons::D, false) => "d",
        (Cons::D, true) => "dʲ",
        (Cons::K, false) => "k",
        (Cons::K, true) => "kʲ",
        (Cons::G, false) => "ɡ",
        (Cons::G, true) => "ɡʲ",
        (Cons::H, _) if compat => "h",
        (Cons::H, false) => "ɦ",
        (Cons::H, true) => "ɦʲ",
        (Cons::F, false) => "f",
        (Cons::F, true) => "fʲ",
        (Cons::V, false) if kind == Kind::Uk && !compat => "ʋ",
        (Cons::V, true) if kind == Kind::Uk && !compat => "ʋʲ",
        (Cons::V, false) => "v",
        (Cons::V, true) => "vʲ",
        (Cons::S, false) => "s",
        (Cons::S, true) => "sʲ",
        (Cons::Z, false) => "z",
        (Cons::Z, true) if compat && kind == Kind::Ru => "ʑ",
        (Cons::Z, true) => "zʲ",
        (Cons::Sh, _) if compat || kind == Kind::Uk => "ʃ",
        (Cons::Sh, _) => "ʂ",
        (Cons::Zh, _) if compat || kind == Kind::Uk => "ʒ",
        (Cons::Zh, _) => "ʐ",
        (Cons::Shch, _) if compat => "ɕ",
        (Cons::Shch, _) => "ɕː",
        (Cons::Zhzh, _) if compat => "ʑ",
        (Cons::Zhzh, _) => "ʑː",
        (Cons::Ch, _) if compat => "tʃʲ",
        (Cons::Ch, _) if kind == Kind::Ru => "tɕ",
        (Cons::Ch, _) => "tʃ",
        (Cons::Dzh, _) if kind == Kind::Ru && !compat => "dʑ",
        (Cons::Dzh, _) => "dʒ",
        (Cons::Ts, false) => "ts",
        (Cons::Ts, true) => "tsʲ",
        (Cons::Dz, false) => "dz",
        (Cons::Dz, true) => "dzʲ",
        (Cons::X, false) => "x",
        (Cons::X, true) => "xʲ",
        (Cons::Gh, false) => "ɣ",
        (Cons::Gh, true) => "ɣʲ",
        (Cons::M, false) => "m",
        (Cons::M, true) => "mʲ",
        (Cons::N, false) => "n",
        (Cons::N, true) => "nʲ",
        (Cons::L, false) if compat => "ɭ",
        (Cons::L, false) if kind == Kind::Ru => "ɫ",
        (Cons::L, false) => "l",
        (Cons::L, true) if compat => "ɭʲ",
        (Cons::L, true) => "lʲ",
        (Cons::R, false) => "r",
        (Cons::R, true) => "rʲ",
        (Cons::J, _) => "j",
        (Cons::Tt, _) => "t̪",
        (Cons::Dd, _) => "d̪",
    }
}

/// Read a word whose stress is marked (see [`mark`]). A word written with
/// `°` first is read without stress (a clitic).
pub fn read(kind: Kind, marked: &str, style: Style) -> String {
    let compat = style == Style::Compat;
    let (mut ls, clitic) = letters(kind, marked);
    // The reference voice says -ться with a secondary stress on its vowel.
    let tsya = compat && kind == Kind::Ru && word_of(&ls).ends_with("ться");
    match kind {
        Kind::Ru => ru_clusters(&mut ls, compat),
        Kind::Uk => uk_clusters(&mut ls, compat),
    }
    let mut segs = segments(kind, &ls);
    voicing(kind, &mut segs, compat);
    if kind == Kind::Ru {
        ru_soft_clusters(&mut segs, compat);
    }
    let out = render(kind, &segs, style, clitic);
    match out.strip_suffix("tsʌ") {
        Some(head) if tsya => format!("{head}tsˌʌ"),
        _ => out,
    }
}

/// True when the segment is a consonant other than j.
fn next_cons_now(next: Option<&Seg>) -> bool {
    matches!(next, Some(Seg::C { c, .. }) if *c != Cons::J)
}

/// Where a vowel stands in its word.
#[derive(Clone, Copy, Debug)]
struct Place {
    /// Right before the stressed vowel's syllable.
    pretonic: bool,
    /// The first sound of the word (or of a hyphenated part).
    word_initial: bool,
    /// The last sound of the word.
    final_open: bool,
    /// After ж ш ц.
    after_hard_sibilant: bool,
}

fn render(kind: Kind, segs: &[Seg], style: Style, clitic: bool) -> String {
    let compat = style == Style::Compat;
    let stress_at = segs
        .iter()
        .position(|s| matches!(s, Seg::V { stressed: true, .. }));
    let vowel_idx: Vec<usize> = (0..segs.len())
        .filter(|&i| matches!(segs[i], Seg::V { .. }))
        .collect();
    let mut out = String::with_capacity(segs.len() * 3);
    // The reference voice writes the stress mark before the j of a
    // stressed я ю at the start of a syllable.
    let mut stress_done = false;
    for (i, s) in segs.iter().enumerate() {
        match *s {
            Seg::Break => {}
            Seg::C { c, soft, long } => {
                let next = segs.get(i + 1);
                if c == Cons::J && compat && kind == Kind::Ru {
                    if let Some(Seg::V {
                        stressed: true,
                        iot: true,
                        letter: 'я' | 'ю',
                        ..
                    }) = next
                    {
                        out.push('ˈ');
                        stress_done = true;
                    }
                    // ь before я ю е: a doubled j (ночью, выпьем; not ё).
                    if let Some(Seg::V {
                        iot: true,
                        after_sign: true,
                        letter: 'я' | 'ю' | 'е' | 'и',
                        ..
                    }) = next
                    {
                        if i > 0 && matches!(segs[i - 1], Seg::C { .. }) {
                            out.push('j');
                        }
                    }
                }
                // Ukrainian в after a vowel and before a consonant or the
                // end: [u̯].
                if kind == Kind::Uk && c == Cons::V && !soft && !compat {
                    let next_vowel = matches!(next, Some(Seg::V { .. }));
                    if !next_vowel {
                        out.push_str("u̯");
                        continue;
                    }
                }
                if kind == Kind::Uk && compat {
                    out.push_str(&uk_compat_cons(segs, i, c, soft, long));
                    continue;
                }
                // The reference voice: н, л lose their softness before a
                // consonant, н also at the end of a word.
                let next_cons = matches!(next, Some(Seg::C { c: nc, .. }) if *nc != Cons::J);
                let before_sign_j = matches!(
                    (next, segs.get(i + 2)),
                    (
                        Some(Seg::C { c: Cons::J, .. }),
                        Some(Seg::V {
                            iot: true,
                            after_sign: true,
                            ..
                        })
                    )
                );
                let labial_or_l =
                    matches!(c, Cons::P | Cons::B | Cons::F | Cons::V | Cons::M | Cons::L);
                // The reference voice: н л lose their softness before a
                // consonant and at the end of a word, р before a consonant,
                // labials and л before ь + j (выпьем, бельё).
                let soft = if compat && kind == Kind::Ru && soft {
                    let lost = match c {
                        Cons::N | Cons::L => next_cons || next.is_none(),
                        Cons::R => next_cons_now(next),
                        _ => false,
                    };
                    !(lost || (before_sign_j && labial_or_l))
                } else {
                    soft
                };
                out.push_str(cons_str(kind, c, soft, style));
                if long {
                    out.push('ː');
                }
            }
            Seg::V {
                v,
                letter,
                stressed,
                after_soft,
                iot,
                after_vowel: _,
                after_sign: _,
            } => {
                let k = vowel_idx.iter().position(|&x| x == i).unwrap_or(0);
                let place = Place {
                    pretonic: stress_at.is_some_and(|s| vowel_idx.get(k + 1) == Some(&s)),
                    word_initial: (i == 0 || matches!(segs[i - 1], Seg::Break))
                        || (iot && (i == 1 || matches!(segs[i - 2], Seg::Break))),
                    final_open: i + 1 == segs.len() || matches!(segs[i + 1], Seg::Break),
                    after_hard_sibilant: i > 0
                        && matches!(
                            segs[i - 1],
                            Seg::C {
                                c: Cons::Sh | Cons::Zh | Cons::Ts,
                                ..
                            }
                        ),
                };
                if stressed && !std::mem::take(&mut stress_done) {
                    out.push('ˈ');
                }
                let after_j = iot || (i > 0 && matches!(segs[i - 1], Seg::C { c: Cons::J, .. }));
                // The reference voice: я ю є after a consonant other than
                // н л are j and the vowel (дядько djˈadko, м'ята).
                if kind == Kind::Uk
                    && compat
                    && matches!(letter, 'я' | 'ю' | 'є')
                    && !iot
                    && matches!(
                        segs.get(i.wrapping_sub(1)),
                        Some(Seg::C { c, .. }) if !matches!(c, Cons::N | Cons::L | Cons::J)
                    )
                    && i > 0
                {
                    // The stress mark stands before the j.
                    if out.ends_with('ˈ') {
                        out.pop();
                        out.push_str("jˈ");
                    } else {
                        out.push('j');
                    }
                }
                let q: &str = match (kind, compat) {
                    (Kind::Ru, false) => {
                        ru_improved(v, letter, stressed, after_soft, after_j, place)
                    }
                    (Kind::Ru, true) => {
                        ru_compat(letter, stressed, after_soft, after_j, clitic, place)
                    }
                    (Kind::Uk, _) => uk_vowel(v, stressed, place.pretonic, k == 0, style),
                };
                out.push_str(q);
            }
        }
    }
    out
}

/// A Russian vowel in IPA: аканье after hard consonants ([ɐ] right before
/// the stress and at the start of a word, [ə] elsewhere), иканье after soft
/// ones ([ɪ]; a final я [ə]).
fn ru_improved(
    v: Vow,
    letter: char,
    stressed: bool,
    after_soft: bool,
    after_j: bool,
    p: Place,
) -> &'static str {
    if stressed {
        return match v {
            Vow::A => "a",
            Vow::O => "o",
            Vow::U => "u",
            Vow::E if p.after_hard_sibilant => "ɛ",
            Vow::E => "e",
            Vow::I if p.after_hard_sibilant => "ɨ",
            Vow::I => "i",
            Vow::Y => "ɨ",
            Vow::Eh => "ɛ",
        };
    }
    match v {
        Vow::U => "ʊ",
        Vow::Y => "ɨ",
        Vow::I if p.after_hard_sibilant => "ɨ",
        Vow::I => "ɪ",
        Vow::Eh => "ɪ",
        Vow::E if p.after_hard_sibilant => "ɨ",
        Vow::A if after_soft && p.final_open => "ə",
        // A final е after j is [ə] (новое, здание), after a consonant [ɪ].
        Vow::E if after_j && p.final_open => "ə",
        Vow::E if after_soft && p.final_open && letter == 'е' => "ɪ",
        Vow::E | Vow::A | Vow::O if after_soft => "ɪ",
        Vow::E => "ɪ",
        Vow::A | Vow::O if p.pretonic || p.word_initial => "ɐ",
        Vow::A | Vow::O => "ə",
    }
}

/// A Russian vowel in the reference voice's symbols.
fn ru_compat(
    letter: char,
    stressed: bool,
    after_soft: bool,
    after_j: bool,
    clitic: bool,
    p: Place,
) -> &'static str {
    let initial = p.word_initial;
    match (letter, stressed) {
        // Clitics (не, и, ни): a final е и is [ɪ].
        ('и', false) | ('е', false) if clitic && p.final_open && !p.after_hard_sibilant => "ɪ",
        ('а', true) => "ɑ",
        ('я', true) if after_j => "a",
        ('я', true) => "ɑ",
        ('о', true) => "o",
        ('ё', true) if after_soft => "ɵ",
        ('ё', true) => "o",
        ('у', true) => "u",
        ('ю', true) if !after_j => "u\"",
        ('ю', true) => "u",
        ('е', true) if p.after_hard_sibilant => "ɛ",
        ('е', true) => "e",
        ('э', _) => "ɛ",
        ('ы', _) => "y",
        ('и', _) if p.word_initial && p.final_open => "i",
        ('и', true) if initial || p.final_open => "ɪ",
        ('и', true) if p.after_hard_sibilant => "y",
        ('и', true) => "i",
        ('и', false) if p.after_hard_sibilant => "y",
        ('и', false) if initial || p.final_open => "ɪ",
        ('и', false) if p.after_hard_sibilant => "y",
        ('и', false) => "i",
        ('а', false) if p.final_open || p.pretonic => "a",
        ('а', false) => "ʌ",
        ('о', false) | ('ё', false) => "ʌ",
        ('я', false) if after_j => "a",
        ('я', false) if p.pretonic => "a",
        ('я', false) => "ʌ",
        ('у', false) => "u",
        ('ю', false) if !after_j => "u\"",
        ('ю', false) => "u",
        ('е', false) if p.after_hard_sibilant => "y",
        ('е', false) if after_j && (initial || p.final_open) => "ɪ",
        ('е', false) => "i",
        _ => "",
    }
}

/// A Ukrainian consonant in the symbols of the reference voice (espeak-ng
/// 1.52 `uk`): т is dental t̪; only н л (ɲ ʎ), and с ц before ь and a vowel,
/// are written soft; в is β, f before a voiceless consonant; a long soft
/// consonant is the plain one and the soft one (зілля lʎ).
fn uk_compat_cons(segs: &[Seg], i: usize, c: Cons, soft: bool, long: bool) -> String {
    let next = segs.get(i + 1);
    let sign_vowel = matches!(
        next,
        Some(Seg::V {
            after_sign: true,
            ..
        })
    );
    let shown_soft = match c {
        Cons::N | Cons::L => soft,
        Cons::S | Cons::Ts => soft && sign_vowel,
        _ => false,
    };
    // Soft before a consonant or at the end: softened by ь (батько, мабуть).
    let soft_sign = soft && !matches!(next, Some(Seg::V { .. }));
    let one = |soft: bool| -> String {
        match (c, soft) {
            // т is dental unless ь softens it; a devoiced д is plain t.
            (Cons::Tt, _) if soft_sign => "t".to_string(),
            (Cons::Tt, _) => "t̪".to_string(),
            (Cons::T, _) => "t".to_string(),
            (Cons::Dd, _) => "d̪".to_string(),
            (Cons::V, _) => {
                let voiceless_next = matches!(
                    next,
                    Some(Seg::C { c: n, .. }) if n.obstruent() && !n.is_voiced() && *n != Cons::V
                );
                if voiceless_next { "f" } else { "β" }.to_string()
            }
            (Cons::H, _) => "h".to_string(),
            (Cons::Ch, _) => "tʃ".to_string(),
            (Cons::N, true) => "ɲ".to_string(),
            (Cons::L, true) => "ʎ".to_string(),
            (Cons::L, false) => "l".to_string(),
            (c, s) => cons_str(Kind::Uk, c, s, Style::Compat).to_string(),
        }
    };
    if long {
        format!("{}{}", one(false), one(shown_soft))
    } else {
        one(shown_soft)
    }
}

fn uk_vowel(v: Vow, stressed: bool, pretonic: bool, first: bool, style: Style) -> &'static str {
    if style == Style::Compat {
        // The reference voice: no reduction but е right before the stress
        // ([ɪ]), і long.
        return match v {
            Vow::A => "a",
            Vow::O => "o",
            Vow::U => "u",
            Vow::E if pretonic && !stressed && !first => "ɪ",
            Vow::E | Vow::Eh => "ɛ",
            Vow::I => "iː",
            Vow::Y => "ɪ",
        };
    }
    match v {
        Vow::A if stressed => "a",
        Vow::A => "ɐ",
        Vow::O => "ɔ",
        Vow::U => "u",
        Vow::E if stressed => "ɛ",
        Vow::E => "e",
        Vow::I => "i",
        Vow::Y => "ɪ",
        Vow::Eh => "ɛ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ru(w: &str) -> String {
        read(Kind::Ru, w, Style::Improved)
    }
    fn uk(w: &str) -> String {
        read(Kind::Uk, w, Style::Improved)
    }

    #[test]
    fn marked_words_keep_their_special_spelling() {
        let list = StressList::parse(
            &["что=што́ чтобы=што́бы конечно=коне́шно ничто=ништо́ все=всё за́мок".into()],
            &[],
            &[],
        );
        let r = |w: &str, compat| respell_marked(Kind::Ru, w, &list, compat);
        for (w, want) in [
            ("что́", "што́"),
            ("что́бы", "што́бы"),
            ("коне́чно", "коне́шно"),
            ("кое-что́", "кое-што́"),
            ("что-либо́", "што-либо́"),
            // Another vowel or another stress than the list's: as written.
            ("все́", "все́"),
            ("замо́к", "замо́к"),
            ("за́мок", "за́мок"),
            ("молоко́", "молоко́"),
        ] {
            assert_eq!(r(w, false), want, "{w}");
        }
        // The reference voice knows only что and чтобы when they are marked.
        assert_eq!(r("что́", true), "што́");
        assert_eq!(r("коне́чно", true), "коне́чно");
    }

    #[test]
    fn russian_reduction_and_consonants() {
        assert_eq!(ru("молоко́"), "məɫɐkˈo");
        assert_eq!(ru("хорошо́"), "xərɐʂˈo");
        assert_eq!(ru("его́"), "jɪvˈo");
        assert_eq!(ru("го́род"), "ɡˈorət");
        assert_eq!(ru("сде́лать"), "zʲdʲˈeɫətʲ");
        assert_eq!(ru("улыба́ется"), "ʊɫɨbˈajɪtsə");
        assert_eq!(ru("ещё"), "jɪɕːˈo");
        assert_eq!(ru("со́лнце"), "sˈontsɨ");
    }

    #[test]
    fn ukrainian_letters() {
        assert_eq!(uk("ха́та"), "xˈatɐ");
        assert_eq!(uk("ґа́нок"), "ɡˈanɔk");
        assert_eq!(uk("вовк"), "ʋˈɔu̯k");
        assert_eq!(uk("п'ять"), "pjˈatʲ");
        assert_eq!(uk("життя́"), "ʒɪtʲːˈa");
        assert_eq!(uk("голова́"), "ɦɔlɔʋˈa");
    }

    #[test]
    fn stress_codes() {
        assert_eq!(apply_code(Kind::Ru, "еще", 2, &[2]), "ещё");
        assert_eq!(apply_code(Kind::Ru, "молоко", 3, &[]), "молоко\u{301}");
    }
}
