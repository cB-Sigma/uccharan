//! Thai: word segmentation, the reading of Thai spelling, and numbers,
//! money, dates and clock times as words.
//!
//! Thai is written without spaces between words. With the `th` pack loaded,
//! a run of Thai letters is cut into words along the cheapest path through
//! the pack's dictionary (PyThaiNLP's word list with Thai National Corpus
//! frequencies, both CC0); without it, every syllable is read as a word.
//!
//! A word is then cut into syllables, choosing among the possible readings
//! of its letters the one with the fewest unwritten vowels. Each syllable is
//! read by the rules of Thai spelling, written for uccharan from the
//! descriptions named in `docs/languages.md` (never from espeak-ng): the
//! consonant's class (middle, high, low), the tone mark, whether the
//! syllable is live (a long vowel or a sonorant at its end) or dead (a short
//! vowel or a stop), and the vowel's length give its tone; ห before a low
//! sonorant (หมา) and อ before ย (อยู่) lend their class; an unwritten a
//! before a low sonorant lends the class of its consonant to the next
//! syllable (ขนม); final consonants fall into the classes k t p m n ŋ j w;
//! letters under ์ are silent; true clusters (กร คล ปร …) and false ones
//! (ทร as s, จร สร ศร without r); an unwritten o between two consonants,
//! ɔːn for a final ร, an unwritten a in an open syllable; ฤ as rɯ or ri;
//! ๆ repeats the word before it. Words whose reading the rules cannot give
//! (ราชการ, มหาวิทยาลัย) are respelled in the pack.
//!
//! The output is IPA with vowel length, the tone as Chao letters at the end
//! of each syllable (mid ˧, low ˨˩, falling ˥˩, high ˦˥, rising ˩˩˦) and
//! the main stress on the last syllable of each word.

pub mod dict;
pub mod norm;

use crate::norm::Item;
use crate::{Lang, WordOut};

/// Consonant class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Mid,
    High,
    Low,
}

/// (initial, class, final) of a consonant letter.
fn consonant(c: char) -> Option<(&'static str, Class, Option<&'static str>)> {
    use Class::*;
    Some(match c {
        'ก' => ("k", Mid, Some("k")),
        'ข' | 'ฃ' => ("kʰ", High, Some("k")),
        'ค' | 'ฅ' | 'ฆ' => ("kʰ", Low, Some("k")),
        'ง' => ("ŋ", Low, Some("ŋ")),
        'จ' => ("tɕ", Mid, Some("t")),
        'ฉ' => ("tɕʰ", High, Some("t")),
        'ช' | 'ฌ' => ("tɕʰ", Low, Some("t")),
        'ซ' => ("s", Low, Some("t")),
        'ญ' => ("j", Low, Some("n")),
        'ฎ' | 'ด' => ("d", Mid, Some("t")),
        'ฏ' | 'ต' => ("t", Mid, Some("t")),
        'ฐ' | 'ถ' => ("tʰ", High, Some("t")),
        'ฑ' | 'ฒ' | 'ท' | 'ธ' => ("tʰ", Low, Some("t")),
        'ณ' | 'น' => ("n", Low, Some("n")),
        'บ' => ("b", Mid, Some("p")),
        'ป' => ("p", Mid, Some("p")),
        'ผ' => ("pʰ", High, Some("p")),
        'ฝ' => ("f", High, Some("p")),
        'พ' | 'ภ' => ("pʰ", Low, Some("p")),
        'ฟ' => ("f", Low, Some("p")),
        'ม' => ("m", Low, Some("m")),
        'ย' => ("j", Low, Some("j")),
        'ร' => ("r", Low, Some("n")),
        'ล' | 'ฬ' => ("l", Low, Some("n")),
        'ว' => ("w", Low, Some("w")),
        'ศ' | 'ษ' | 'ส' => ("s", High, Some("t")),
        'ห' => ("h", High, None),
        'อ' => ("ʔ", Mid, None),
        'ฮ' => ("h", Low, None),
        _ => return None,
    })
}

fn is_consonant(c: char) -> bool {
    consonant(c).is_some()
}

/// The low consonants without a high partner, which take the class of a
/// leading ห, or of a leading consonant with an unwritten a.
fn low_sonorant(c: char) -> bool {
    matches!(c, 'ง' | 'ญ' | 'ณ' | 'น' | 'ม' | 'ย' | 'ร' | 'ล' | 'ว' | 'ฬ')
}

/// True clusters (initial, second letter).
fn true_cluster(a: char, b: char) -> bool {
    matches!(
        (a, b),
        ('ก' | 'ข' | 'ค', 'ร' | 'ล' | 'ว')
            | ('ต', 'ร')
            | ('ป' | 'พ', 'ร' | 'ล')
            | ('บ' | 'ด' | 'ฟ', 'ร')
    )
}

const MAI_EK: char = '\u{0e48}';
const MAI_THO: char = '\u{0e49}';
const MAI_TRI: char = '\u{0e4a}';
const MAI_CHATTAWA: char = '\u{0e4b}';
const THANTHAKHAT: char = '\u{0e4c}';
const MAITAIKHU: char = '\u{0e47}';
const SARA_A: char = 'ะ';
const MAI_HAN_AKAT: char = '\u{0e31}';
const SARA_AA: char = 'า';
const SARA_AM: char = 'ำ';
const SARA_I: char = '\u{0e34}';
const SARA_II: char = '\u{0e35}';
const SARA_UE: char = '\u{0e36}';
const SARA_UEE: char = '\u{0e37}';
const SARA_U: char = '\u{0e38}';
const SARA_UU: char = '\u{0e39}';
const MAI_YAMOK: char = 'ๆ';

fn is_tone_mark(c: char) -> bool {
    matches!(c, MAI_EK | MAI_THO | MAI_TRI | MAI_CHATTAWA)
}

/// Tones, in the order of their Chao letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Mid,
    Low,
    Falling,
    High,
    Rising,
}

impl Tone {
    fn letters(self) -> &'static str {
        match self {
            Tone::Mid => "˧",
            Tone::Low => "˨˩",
            Tone::Falling => "˥˩",
            Tone::High => "˦˥",
            Tone::Rising => "˩˩˦",
        }
    }
}

/// One syllable as read from the spelling.
#[derive(Clone, Debug)]
struct Syl {
    onset: String,
    class: Class,
    /// The first consonant's class was lent by a leading ห or อ.
    led: bool,
    /// A single low sonorant onset (may borrow a class from the syllable
    /// before).
    sonorant: bool,
    vowel: &'static str,
    long: bool,
    coda: &'static str,
    mark: Option<char>,
    /// A short vowel written with ะ (a glottal stop at the end of a word).
    glottal: bool,
    /// An unwritten a in an open syllable.
    implicit_a: bool,
}

impl Syl {
    fn live(&self) -> bool {
        match self.coda {
            "" => self.long,
            "k" | "t" | "p" => false,
            _ => true,
        }
    }

    fn tone(&self, class: Class) -> Tone {
        match (self.mark, class) {
            (Some(MAI_EK), Class::Low) => Tone::Falling,
            (Some(MAI_EK), _) => Tone::Low,
            (Some(MAI_THO), Class::Low) => Tone::High,
            (Some(MAI_THO), _) => Tone::Falling,
            (Some(MAI_TRI), _) => Tone::High,
            (Some(MAI_CHATTAWA), _) => Tone::Rising,
            (_, Class::Mid) if self.live() => Tone::Mid,
            (_, Class::High) if self.live() => Tone::Rising,
            (_, Class::Low) if self.live() => Tone::Mid,
            (_, Class::Low) if self.long => Tone::Falling,
            (_, Class::Low) => Tone::High,
            _ => Tone::Low,
        }
    }
}

/// A syllable read from `w[i..]`: the syllable, where it ends, its cost.
type Cand = (Syl, usize, u32);

/// The onsets that may start at `w[i]`: (IPA, class, led, sonorant, end).
fn onsets(w: &[char], i: usize) -> Vec<(String, Class, bool, bool, usize)> {
    let mut out = Vec::new();
    let Some(&c) = w.get(i) else {
        return out;
    };
    let Some((ini, class, _)) = consonant(c) else {
        return out;
    };
    let next = w.get(i + 1).copied();
    // ห before a low sonorant, อ before ย.
    if let Some(n) = next {
        if c == 'ห' && low_sonorant(n) {
            let (s, _, _) = consonant(n).unwrap_or(("", Class::Low, None));
            out.push((s.to_string(), Class::High, true, false, i + 2));
        }
        if c == 'อ' && n == 'ย' {
            out.push(("j".to_string(), Class::Mid, true, false, i + 2));
        }
        if true_cluster(c, n) {
            let (s, _, _) = consonant(n).unwrap_or(("", Class::Low, None));
            out.push((format!("{ini}{s}"), class, false, false, i + 2));
        }
        // False clusters: ทร as s, จร ซร ศร สร without the r.
        if n == 'ร' {
            match c {
                'ท' => out.push(("s".to_string(), Class::Low, false, false, i + 2)),
                'จ' | 'ซ' | 'ศ' | 'ส' => {
                    out.push((ini.to_string(), class, false, false, i + 2))
                }
                _ => {}
            }
        }
    }
    out.push((ini.to_string(), class, false, low_sonorant(c), i + 1));
    out
}

/// Silent letters after a syllable: consonants (and a vowel sign) under ์,
/// and ร after a final stop at the end of the word (บุตร, เพชร).
fn silent_after(w: &[char], mut j: usize, coda: &str, written_vowel: bool) -> usize {
    loop {
        // Up to three letters, the last one under ์ (จันทร์, ศาสตร์, สิทธิ์).
        let mut k = j;
        let mut found = None;
        while k < w.len() && k < j + 4 {
            if w[k] == THANTHAKHAT {
                found = Some(k + 1);
                break;
            }
            if !(is_consonant(w[k]) || matches!(w[k], SARA_I | SARA_U)) {
                break;
            }
            k += 1;
        }
        match found {
            Some(e) if e > j + 1 => j = e,
            _ => break,
        }
    }
    if written_vowel
        && matches!(coda, "k" | "t" | "p")
        && w.get(j) == Some(&'ร')
        && j + 1 == w.len()
    {
        j += 1;
    }
    j
}

/// True when `w[j]` can end a syllable as its final consonant: a consonant
/// with a final sound that is not the onset of a vowel sign after it.
fn final_at(w: &[char], j: usize) -> Option<&'static str> {
    let c = *w.get(j)?;
    let (_, _, fin) = consonant(c)?;
    let fin = fin?;
    match w.get(j + 1) {
        Some(&n) if dict::joins_previous(n) && n != THANTHAKHAT => None,
        _ => Some(fin),
    }
}

/// What a syllable's onset gives every reading of it.
struct Base<'a> {
    onset: &'a str,
    class: Class,
    led: bool,
    son: bool,
    mark: Option<char>,
}

/// One vowel reading of a syllable.
struct Vowel {
    vowel: &'static str,
    long: bool,
    end: usize,
    coda_ok: bool,
    glottal: bool,
    cost: u32,
    implicit: bool,
    fixed: &'static str,
}

/// The readings of a syllable with this onset and vowel ending at `end`:
/// with the final consonant `fixed` when the spelling fixes one, else (when
/// `coda_ok`) both closed by the letter after it and open. Kept out of line:
/// it is called from every vowel pattern.
#[inline(never)]
fn emit(out: &mut Vec<Cand>, w: &[char], b: &Base, v: Vowel) {
    let s = Syl {
        onset: b.onset.to_string(),
        class: b.class,
        led: b.led,
        sonorant: b.son,
        vowel: v.vowel,
        long: v.long,
        coda: v.fixed,
        mark: b.mark,
        glottal: v.glottal,
        implicit_a: v.implicit,
    };
    let written = v.cost < 16;
    if v.coda_ok && v.fixed.is_empty() {
        if let Some(f) = final_at(w, v.end) {
            let mut closed = s.clone();
            closed.coda = f;
            closed.glottal = false;
            out.push((closed, silent_after(w, v.end + 1, f, written), v.cost));
        }
    }
    let e = silent_after(w, v.end, v.fixed, written);
    out.push((s, e, v.cost + u32::from(v.coda_ok)));
}

/// Every reading of a syllable starting at `w[i]`.
fn candidates(w: &[char], i: usize, out: &mut Vec<Cand>) {
    out.clear();
    let n = w.len();
    let Some(&first) = w.get(i) else {
        return;
    };
    // ฤ ฦ by themselves.
    if matches!(first, 'ฤ' | 'ฦ') {
        let long = w.get(i + 1) == Some(&'ๅ');
        let onset = if first == 'ฤ' { "r" } else { "l" };
        let e = i + 1 + usize::from(long);
        out.push((syl(onset, Class::Low, "ɯ", long, "", e == n), e, 10));
        return;
    }
    let pre = dict::preposed(first).then_some(first);
    let o = i + usize::from(pre.is_some());
    for (onset, class, led, son, after) in onsets(w, o) {
        // C + ฤ: kri, phrɯ.
        if pre.is_none() && w.get(after) == Some(&'ฤ') && after == o + 1 {
            let vowel_ri = matches!(w[o], 'ก' | 'ต' | 'ท' | 'ป' | 'ศ' | 'ส');
            let mut s = syl(
                &format!("{onset}r"),
                class,
                if vowel_ri { "i" } else { "ɯ" },
                false,
                "",
                false,
            );
            let mut e = after + 1;
            if let Some(f) = final_at(w, e) {
                s.coda = f;
                e += 1;
            }
            let e = silent_after(w, e, s.coda, true);
            out.push((s, e, 10));
            continue;
        }
        // Marks above and below the onset, in any order.
        let mut k = after;
        let mut mark = None;
        let mut sign = None;
        while let Some(&c) = w.get(k) {
            if is_tone_mark(c) {
                mark = Some(c);
            } else if matches!(
                c,
                MAI_HAN_AKAT | SARA_I | SARA_II | SARA_UE | SARA_UEE | SARA_U | SARA_UU | MAITAIKHU
            ) && sign.is_none()
            {
                sign = Some(c);
            } else {
                break;
            }
            k += 1;
        }
        let base = Base {
            onset: &onset,
            class,
            led,
            son,
            mark,
        };
        // A reading with this vowel ending at `end` (see `emit`).
        let mut push = |vowel: &'static str,
                        long: bool,
                        end: usize,
                        coda_ok: bool,
                        glottal: bool,
                        cost: u32,
                        implicit: bool,
                        fixed: &'static str| {
            emit(
                out,
                w,
                &base,
                Vowel {
                    vowel,
                    long,
                    end,
                    coda_ok,
                    glottal,
                    cost,
                    implicit,
                    fixed,
                },
            )
        };
        let at = |j: usize| w.get(j).copied();
        match (pre, sign) {
            (None, Some(MAI_HAN_AKAT)) => {
                if at(k) == Some('ว') {
                    if at(k + 1) == Some(SARA_A) {
                        push("ua", false, k + 2, false, true, 10, false, "");
                    } else {
                        push("ua", true, k + 1, true, false, 10, false, "");
                    }
                } else if let Some(f) = final_at(w, k) {
                    push("a", false, k + 1, false, false, 10, false, f);
                }
            }
            (None, Some(SARA_I)) => push("i", false, k, true, false, 10, false, ""),
            (None, Some(SARA_II)) => push("i", true, k, true, false, 10, false, ""),
            (None, Some(SARA_UE)) => push("ɯ", false, k, true, false, 10, false, ""),
            (None, Some(SARA_UEE)) => {
                if at(k) == Some('อ') {
                    push("ɯ", true, k + 1, true, false, 10, false, "");
                } else {
                    push("ɯ", true, k, true, false, 10, false, "");
                }
            }
            (None, Some(SARA_U)) => push("u", false, k, true, false, 10, false, ""),
            (None, Some(SARA_UU)) => push("u", true, k, true, false, 10, false, ""),
            (None, Some(MAITAIKHU)) => {
                // ก็ (short ɔ), ล็อก.
                if at(k) == Some('อ') {
                    push("ɔ", false, k + 1, true, false, 10, false, "");
                } else {
                    push("ɔ", false, k, true, false, 12, false, "");
                }
            }
            (None, None) => match at(k) {
                Some(SARA_A) => push("a", false, k + 1, false, true, 10, false, ""),
                Some(SARA_AA) => push("a", true, k + 1, true, false, 10, false, ""),
                Some(SARA_AM) => push("a", false, k + 1, false, false, 10, false, "m"),
                Some('อ') => push("ɔ", true, k + 1, true, false, 10, false, ""),
                Some('ร') if at(k + 1) == Some('ร') => {
                    if final_at(w, k + 2).is_some() {
                        let f = final_at(w, k + 2).unwrap_or("");
                        push("a", false, k + 3, false, false, 10, false, f);
                    } else {
                        push("a", false, k + 2, false, false, 10, false, "n");
                    }
                }
                Some('ว') if final_at(w, k + 1).is_some() => {
                    let f = final_at(w, k + 1).unwrap_or("");
                    push("ua", true, k + 2, false, false, 11, false, f);
                }
                _ => {
                    if let Some(f) = final_at(w, k) {
                        if w[k] == 'ร' {
                            push("ɔ", true, k + 1, false, false, 16, false, "n");
                        } else {
                            push("o", false, k + 1, false, false, 16, false, f);
                        }
                    }
                    // An unwritten a; dearer at the end of the word.
                    let last = k >= n;
                    push(
                        "a",
                        false,
                        k,
                        false,
                        false,
                        if last { 40 } else { 22 },
                        true,
                        "",
                    );
                }
            },
            (Some('เ'), Some(MAITAIKHU)) => {
                if let Some(f) = final_at(w, k) {
                    push("e", false, k + 1, false, false, 10, false, f);
                }
            }
            (Some('แ'), Some(MAITAIKHU)) => {
                if let Some(f) = final_at(w, k) {
                    push("ɛ", false, k + 1, false, false, 10, false, f);
                }
            }
            (Some('เ'), Some(SARA_I)) => {
                if let Some(f) = final_at(w, k) {
                    push("ə", true, k + 1, false, false, 10, false, f);
                }
            }
            (Some('เ'), Some(SARA_II)) if at(k) == Some('ย') => {
                if at(k + 1) == Some(SARA_A) {
                    push("ia", false, k + 2, false, true, 10, false, "");
                } else {
                    push("ia", true, k + 1, true, false, 10, false, "");
                }
            }
            (Some('เ'), Some(SARA_UEE)) if at(k) == Some('อ') => {
                if at(k + 1) == Some(SARA_A) {
                    push("ɯa", false, k + 2, false, true, 10, false, "");
                } else {
                    push("ɯa", true, k + 1, true, false, 10, false, "");
                }
            }
            (Some('เ'), None) => match at(k) {
                Some(SARA_AA) if at(k + 1) == Some(SARA_A) => {
                    push("ɔ", false, k + 2, false, true, 10, false, "")
                }
                Some(SARA_AA) => push("a", false, k + 1, false, false, 10, false, "w"),
                Some('อ') if at(k + 1) == Some(SARA_A) => {
                    push("ə", false, k + 2, false, true, 10, false, "")
                }
                Some('อ') => push("ə", true, k + 1, true, false, 10, false, ""),
                Some('ย') if final_at(w, k + 1).is_none() => {
                    push("ə", true, k + 1, false, false, 10, false, "j")
                }
                Some(SARA_A) => push("e", false, k + 1, false, true, 10, false, ""),
                _ => push("e", true, k, true, false, 10, false, ""),
            },
            (Some('แ'), None) => match at(k) {
                Some(SARA_A) => push("ɛ", false, k + 1, false, true, 10, false, ""),
                _ => push("ɛ", true, k, true, false, 10, false, ""),
            },
            (Some('โ'), None) => match at(k) {
                Some(SARA_A) => push("o", false, k + 1, false, true, 10, false, ""),
                _ => push("o", true, k, true, false, 10, false, ""),
            },
            (Some('ใ' | 'ไ'), None) => {
                // ไทย: a silent ย at the end of the word.
                let e = if at(k) == Some('ย') && k + 1 == n {
                    k + 1
                } else {
                    k
                };
                push("a", false, e, false, false, 10, false, "j");
            }
            _ => {}
        }
    }
}

fn syl(
    onset: &str,
    class: Class,
    vowel: &'static str,
    long: bool,
    coda: &'static str,
    glottal: bool,
) -> Syl {
    Syl {
        onset: onset.to_string(),
        class,
        led: false,
        sonorant: false,
        vowel,
        long,
        coda,
        mark: None,
        glottal,
        implicit_a: false,
    }
}

/// The syllables of a word (its letters) and where each one ends, along
/// the cheapest reading; `None` when no reading covers it.
fn parse(w: &[char]) -> Option<Vec<(Syl, usize)>> {
    let n = w.len();
    let mut best: Vec<Option<(usize, Syl)>> = vec![None; n + 1];
    let mut cost = vec![u32::MAX; n + 1];
    cost[n] = 0;
    let mut cands = Vec::new();
    for i in (0..n).rev() {
        candidates(w, i, &mut cands);
        for (s, e, c) in cands.drain(..) {
            if e <= i || e > n || cost[e] == u32::MAX {
                continue;
            }
            if cost[e] + c < cost[i] {
                cost[i] = cost[e] + c;
                best[i] = Some((e, s));
            }
        }
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let (e, s) = best[i].clone()?;
        out.push((s, e));
        i = e;
    }
    Some(out)
}

fn syllables(w: &[char]) -> Option<Vec<Syl>> {
    parse(w).map(|v| v.into_iter().map(|(s, _)| s).collect())
}

/// IPA of one syllable (`prev`: the syllable before it in the word).
fn render_one(s: &Syl, prev: Option<&Syl>, stressed: bool, last: bool) -> String {
    // An unwritten a before a low sonorant lends its class (ขนม, ตลาด).
    let mut class = s.class;
    if let Some(p) = prev.filter(|_| s.sonorant && !s.led) {
        if p.implicit_a && p.class != Class::Low {
            class = p.class;
        }
    }
    let mut out = s.onset.clone();
    if stressed {
        out.push('ˈ');
    }
    out.push_str(s.vowel);
    if s.long && !matches!(s.vowel, "ia" | "ɯa" | "ua") {
        out.push('ː');
    }
    out.push_str(s.coda);
    if s.glottal && last {
        out.push('ʔ');
    }
    out.push_str(s.tone(class).letters());
    out
}

/// IPA of a word's syllables, with the main stress on the last one.
fn render(syls: &[Syl]) -> String {
    let last = syls.len().saturating_sub(1);
    syls.iter()
        .enumerate()
        .map(|(k, s)| render_one(s, k.checked_sub(1).map(|p| &syls[p]), k == last, k == last))
        .collect()
}

/// Without the dictionary: the syllables of a run of letters read together,
/// each said as a word of its own (text, IPA).
fn by_syllable(cs: &[char]) -> Vec<(String, String)> {
    let Some(v) = parse(cs) else {
        return vec![(cs.iter().collect(), word(cs, None))];
    };
    let mut out = Vec::new();
    let mut start = 0;
    for (k, (s, e)) in v.iter().enumerate() {
        let prev = k.checked_sub(1).map(|p| &v[p].0);
        out.push((
            cs[start..*e].iter().collect(),
            render_one(s, prev, true, true),
        ));
        start = *e;
    }
    out
}

/// The reading of one word of Thai letters (`table`: the pack's tables, for
/// respelled words).
pub fn word(w: &[char], table: Option<&dict::Tables>) -> String {
    if let Some(t) = table {
        let bytes: Option<Vec<u8>> = w.iter().map(|&c| dict::byte(c)).collect();
        if let Some(r) = bytes.as_deref().and_then(|b| t.reading(b)) {
            // The respelling's syllables, the stress on the last.
            let parts: Vec<Syl> = r
                .split('-')
                .flat_map(|p| {
                    let cs: Vec<char> = p.chars().collect();
                    syllables(&cs).unwrap_or_default()
                })
                .collect();
            let last = parts.len().saturating_sub(1);
            return parts
                .iter()
                .enumerate()
                .map(|(k, s)| render_one(s, None, k == last, k == last))
                .collect();
        }
    }
    match syllables(w) {
        Some(s) => render(&s),
        None => {
            // Letters no reading covers (a stray mark): read what can be.
            let cs: Vec<char> = w
                .iter()
                .copied()
                .filter(|&c| {
                    is_consonant(c) || dict::preposed(c) || matches!(c, SARA_AA | SARA_A | SARA_AM)
                })
                .collect();
            syllables(&cs).map(|s| render(&s)).unwrap_or_default()
        }
    }
}

/// The words of a run of Thai letters without ๆ: by the pack's dictionary
/// when it is loaded, else syllable by syllable.
pub fn words(text: &str, table: Option<&dict::Tables>) -> Vec<String> {
    let cs: Vec<char> = text
        .chars()
        .filter(|&c| dict::byte(c).is_some() && c != 'ฯ' && c != 'ฺ')
        .collect();
    if cs.is_empty() {
        return Vec::new();
    }
    let spans = match table {
        Some(t) => dict::segment(&cs, t),
        None => {
            let mut start = 0;
            let mut v = Vec::new();
            for (_, e) in parse(&cs).unwrap_or_default() {
                v.push((start, e));
                start = e;
            }
            if start < cs.len() {
                v.push((start, cs.len()));
            }
            v
        }
    };
    spans
        .into_iter()
        .map(|(a, b)| cs[a..b].iter().collect())
        .collect()
}

/// The words (with ๆ written out) of a run of Thai letters.
pub fn split_words(text: &str, table: Option<&dict::Tables>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (piece, more) = match rest.find(MAI_YAMOK) {
            Some(k) => (&rest[..k], Some(&rest[k + MAI_YAMOK.len_utf8()..])),
            None => (rest, None),
        };
        out.extend(words(piece, table));
        if more.is_some() {
            if let Some(w) = out.last().cloned() {
                out.push(w);
            }
        }
        rest = more.unwrap_or("");
    }
    out
}

/// `text` with each ๆ written out as the word before it (normalise-only
/// mode); the rest as it is.
pub fn write_repeats(text: &str, table: Option<&dict::Tables>) -> String {
    if !text.contains(MAI_YAMOK) {
        return text.to_string();
    }
    let mut out = String::new();
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        if !run.is_empty() {
            out.push_str(&split_words(run, table).concat());
            run.clear();
        }
    };
    for c in text.chars() {
        if is_thai(c) {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// True for a character of the Thai block that is part of a word.
pub fn is_thai(c: char) -> bool {
    ('\u{0e01}'..='\u{0e4e}').contains(&c)
}

/// Thai text with the spellings that look alike made one: ำ typed as ํ and
/// า, แ typed as two เ.
pub fn prepare(text: &str) -> Option<String> {
    (text.contains("\u{0e4d}\u{0e32}") || text.contains("เเ"))
        .then(|| text.replace("\u{0e4d}\u{0e32}", "ำ").replace("เเ", "แ"))
}

/// The items of a chunk: Thai runs (numbers, money, dates and times written
/// as Thai words first), and runs of other scripts as their own items.
pub fn expand(texts: &[&str], i: usize, normalize: crate::Normalize) -> (Vec<Item>, usize) {
    let (text, used) = if normalize == crate::Normalize::Off {
        (
            texts[i]
                .chars()
                .filter(|c| !c.is_numeric())
                .collect::<String>(),
            1,
        )
    } else {
        norm::read(texts, i)
    };
    let mut items = Vec::new();
    let mut run = String::new();
    let mut thai = None;
    for c in text.chars() {
        let t = is_thai(c);
        if c.is_whitespace() {
            if !run.is_empty() {
                items.push(Item::word(&std::mem::take(&mut run)));
            }
            thai = None;
            continue;
        }
        if thai.is_some_and(|x| x != t) && !run.is_empty() {
            items.push(Item::word(&std::mem::take(&mut run)));
        }
        thai = Some(t);
        run.push(c);
    }
    if !run.is_empty() {
        items.push(Item::word(&run));
    }
    (items, used)
}

/// Phonemes for a run of Thai items inside one clause.
pub fn span(items: &[Item], data: Option<&crate::data::Data>) -> Vec<WordOut> {
    let table = data.and_then(dict::Tables::new);
    let mut out = Vec::new();
    for it in items {
        if table.is_none() {
            let mut last: Vec<(String, String)> = Vec::new();
            for (k, piece) in it.text.split(MAI_YAMOK).enumerate() {
                if k > 0 {
                    // ๆ: the syllable before it again.
                    if let Some((t, ipa)) = last.last().cloned() {
                        out.push(WordOut::new(&t, ipa, Lang::Th, false));
                    }
                }
                let cs: Vec<char> = piece
                    .chars()
                    .filter(|&c| dict::byte(c).is_some() && c != 'ฯ' && c != 'ฺ')
                    .collect();
                last = by_syllable(&cs);
                for (t, ipa) in &last {
                    if !ipa.is_empty() {
                        out.push(WordOut::new(t, ipa.clone(), Lang::Th, false));
                    }
                }
            }
            continue;
        }
        for w in split_words(&it.text, table.as_ref()) {
            // Running text repeats its words: remember recent readings.
            let space = 0x7468 ^ data.map_or(0, crate::data::Data::id);
            let ipa = crate::data::memo(space, &w, || {
                let cs: Vec<char> = w.chars().collect();
                Some(word(&cs, table.as_ref()))
            })
            .unwrap_or_default();
            if !ipa.is_empty() {
                out.push(WordOut::new(&w, ipa, Lang::Th, false));
            }
        }
    }
    out
}
