//! Korean in Hangul: the reference voice's readings (compatible mode), the
//! standard pronunciation (improved mode), and numbers with both counting
//! systems.
//!
//! A Hangul syllable block (U+AC00–U+D7A3) is an initial consonant (19), a
//! vowel (21) and an optional final consonant (27), composed by the formula
//! of the Unicode Standard (ch. 3.12, "Conjoining Jamo Behavior"); [`Syl`]
//! takes it apart.
//!
//! **Compatible mode** reproduces espeak-ng's voice `ko`, which the Piper
//! voice `ko_KR-kss-medium` and Kitten TTS's Korean voices were trained
//! with. Its readings were measured by running espeak-ng 1.52.0 as a black
//! box on syllables and syllable pairs, and on the words of the development
//! sentences (nothing of espeak-ng's rule or dictionary files is used): a
//! word is read syllable by syllable, the final consonant of one syllable
//! and the initial of the next as one cluster (`cluster`); stress falls on
//! the first syllable when it is heavy, else on the second when that one is,
//! else on the first, with secondary stress on every second syllable after
//! it; a syllable that begins with ㅉ takes the main stress. A word written
//! with ㄴ or ㅁ first is joined to the word before it, and the words at the
//! start of a clause that begin so are joined to the word after them, as
//! the reference prints them.
//!
//! **Improved mode** follows the standard pronunciation (표준 발음법, the
//! National Institute of Korean Language's rules of 1988, a public notice
//! of the Ministry of Culture) as described in Wikipedia, "Korean
//! phonology" and "Help:IPA/Korean" (CC BY-SA 4.0), and I. Lee and S. R.
//! Ramsey, "The Korean Language" (2000), ch. 3: final consonants neutralised
//! and clusters simplified, liaison, nasalisation, liquidisation,
//! tensification after obstruents, after the clusters of verb stems, after
//! ㄹ in Sino-Korean words and after the future modifier ㄹ, aspiration and
//! deletion of ㅎ, palatalisation, ㅢ and ㅖ as spoken, and a word list of
//! the tensification and ㄴ insertion the spelling does not show
//! (`LEXICON`, written for uccharan from the standard pronunciation).
//! Words written in Chinese characters are read in Hangul from the Unihan
//! database (`kHangul`, Unicode License v3) with the initial-sound rule
//! (두음법칙).
//!
//! Numbers ([`expand`]) are read with the Sino-Korean numerals (일 이 삼),
//! or with the native ones (하나 둘 셋, 한 두 세 네 스무 before a counter)
//! when a counter that takes them follows (개 명 살 시 마리 권 …).

use crate::norm::Item;
use crate::{Lang, WordOut};

/// One Hangul syllable: initial (0–18), vowel (0–20), final (0 = none, 1–27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Syl {
    /// Initial consonant, in the order ㄱ ㄲ ㄴ ㄷ ㄸ ㄹ ㅁ ㅂ ㅃ ㅅ ㅆ ㅇ ㅈ ㅉ ㅊ ㅋ ㅌ ㅍ ㅎ.
    pub l: u8,
    /// Vowel, in the order ㅏ ㅐ ㅑ ㅒ ㅓ ㅔ ㅕ ㅖ ㅗ ㅘ ㅙ ㅚ ㅛ ㅜ ㅝ ㅞ ㅟ ㅠ ㅡ ㅢ ㅣ.
    pub v: u8,
    /// Final consonant, 0 for none, then ㄱ ㄲ ㄳ ㄴ ㄵ ㄶ ㄷ ㄹ ㄺ ㄻ ㄼ ㄽ ㄾ ㄿ ㅀ ㅁ ㅂ ㅄ ㅅ ㅆ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ.
    pub t: u8,
}

const S_BASE: u32 = 0xac00;
const S_LAST: u32 = 0xd7a3;

impl Syl {
    /// The parts of a precomposed syllable.
    pub fn of(c: char) -> Option<Syl> {
        let u = c as u32;
        if !(S_BASE..=S_LAST).contains(&u) {
            return None;
        }
        let s = u - S_BASE;
        Some(Syl {
            l: (s / 588) as u8,
            v: ((s % 588) / 28) as u8,
            t: (s % 28) as u8,
        })
    }

    /// The precomposed syllable.
    pub fn char(self) -> char {
        char::from_u32(S_BASE + (self.l as u32 * 21 + self.v as u32) * 28 + self.t as u32)
            .unwrap_or('\u{fffd}')
    }
}

/// True for a precomposed Hangul syllable.
pub fn is_syllable(c: char) -> bool {
    (S_BASE..=S_LAST).contains(&(c as u32))
}

/// True for the letters of the Hangul script: syllables, conjoining jamo
/// and compatibility jamo.
pub fn is_hangul(c: char) -> bool {
    matches!(c as u32,
        0xac00..=0xd7a3 | 0x1100..=0x11ff | 0x3131..=0x318e | 0xa960..=0xa97f | 0xd7b0..=0xd7ff)
}

/// True for a CJK ideograph (hanja in Korean text).
pub fn is_hanja(c: char) -> bool {
    matches!(c as u32, 0x4e00..=0x9fff | 0x3400..=0x4dbf | 0xf900..=0xfaff)
}

/// The syllables of a word written in Hangul syllables only.
fn syllables(w: &str) -> Option<Vec<Syl>> {
    let v: Vec<Syl> = w.chars().map(Syl::of).collect::<Option<_>>()?;
    (!v.is_empty()).then_some(v)
}

// Jamo indices used by the rules.
const L_G: u8 = 0; // ㄱ
const L_GG: u8 = 1; // ㄲ
const L_N: u8 = 2; // ㄴ
const L_D: u8 = 3; // ㄷ
const L_DD: u8 = 4; // ㄸ
const L_R: u8 = 5; // ㄹ
const L_M: u8 = 6; // ㅁ
const L_B: u8 = 7; // ㅂ
const L_BB: u8 = 8; // ㅃ
const L_S: u8 = 9; // ㅅ
const L_SS: u8 = 10; // ㅆ
const L_O: u8 = 11; // ㅇ
const L_J: u8 = 12; // ㅈ
const L_JJ: u8 = 13; // ㅉ
const L_CH: u8 = 14; // ㅊ
const L_K: u8 = 15; // ㅋ
const L_T: u8 = 16; // ㅌ
const L_P: u8 = 17; // ㅍ
const L_H: u8 = 18; // ㅎ

const V_A: u8 = 0; // ㅏ
const V_YEO: u8 = 6; // ㅕ
const V_YE: u8 = 7; // ㅖ
const V_UI: u8 = 19; // ㅢ
const V_I: u8 = 20; // ㅣ

const T_NONE: u8 = 0;
const T_G: u8 = 1; // ㄱ
const T_GG: u8 = 2; // ㄲ
const T_GS: u8 = 3; // ㄳ
const T_N: u8 = 4; // ㄴ
const T_NJ: u8 = 5; // ㄵ
const T_NH: u8 = 6; // ㄶ
const T_D: u8 = 7; // ㄷ
const T_L: u8 = 8; // ㄹ
const T_LG: u8 = 9; // ㄺ
const T_LM: u8 = 10; // ㄻ
const T_LB: u8 = 11; // ㄼ
const T_LS: u8 = 12; // ㄽ
const T_LT: u8 = 13; // ㄾ
const T_LP: u8 = 14; // ㄿ
const T_LH: u8 = 15; // ㅀ
const T_M: u8 = 16; // ㅁ
const T_B: u8 = 17; // ㅂ
const T_BS: u8 = 18; // ㅄ
const T_S: u8 = 19; // ㅅ
const T_SS: u8 = 20; // ㅆ
const T_NG: u8 = 21; // ㅇ
const T_J: u8 = 22; // ㅈ
const T_CH: u8 = 23; // ㅊ
const T_K: u8 = 24; // ㅋ
const T_T: u8 = 25; // ㅌ
const T_P: u8 = 26; // ㅍ
const T_H: u8 = 27; // ㅎ

// ---------------------------------------------------------------------------
// Compatible mode
// ---------------------------------------------------------------------------

/// The reference's reading of an initial consonant at the start of a word.
const INITIAL: [&str; 19] = [
    "ɡ", "q-", "n", "d", "t-", "ɾ", "m", "p", "p-", "s", "s-", "", "tɕ", "tɕ", "tʃh", "kh", "th",
    "ph", "h",
];

/// The reference's reading of the vowels.
const VOWEL: [&str; 21] = [
    "ɐ", "ɛ", "jɐ", "jɛ", "ʌ", "e", "jʌ", "je", "o", "wɐ", "wɛ", "we", "jo", "u", "wʌ", "we", "wi",
    "ju", "ɯ", "ɯj", "i",
];

/// The reference's reading of a final consonant at the end of a word.
const FINAL: [&str; 28] = [
    "", "q", "k", "k", "n", "n", "n", "d-", "ɫ", "k", "m", "p", "l", "l", "p", "l", "m", "p", "p",
    "t-", "t-", "ŋ", "t", "t", "k", "t-", "p", "t-",
];

/// Rows of [`cluster`]: a final consonant, then the cluster before each
/// initial ("0": nothing is said).
const CLUSTER_ROWS: [&str; 28] = [
    // no final
    "q q- n d t- ɾ m b p- s s- 0 dʑ tɕ tʃh kh th ph h",
    // ㄱ
    "qk- qq- qn qt- qt- qɾ qm qp- qp- qs- qs- q qtɕ qtɕ qtʃh qkh qth qph kh",
    // ㄲ
    "kk- kq- kn kt- kt- kɾ km kp- kp- ks- ks- k- ktɕ ktɕ ktʃh kkh kth kph kh",
    // ㄳ
    "kk- kq- kn kt- kt- kɾ km kp- kp- ks- ks- ks ktɕ ktɕ ktʃh kkh kth kph kh",
    // ㄴ
    "nq nq- nn nd nt- nɾ nm nb np- ns ns- n ndʑ ntɕ ntʃh nkh nth nph nh",
    // ㄵ
    "nk- nq- nn nt- nt- nɾ nm np- np- ns- ns- ndʑ ntɕ ntɕ ntʃh nkh nth nph nh",
    // ㄶ
    "nkh nq- nn nth nt- nɾ nm nph np- ns ns- n ntʃhʲ ntɕ ntʃh nkh nth nph nh",
    // ㄷ
    "d-k- d-q- nn d-t- d-t- d-ɾ mm d-p- d-p- d-s- d-s- d- d-tɕ d-tɕ d-tʃh d-kh d-th d-ph th",
    // ㄹ
    "ɫq ɫq- ɫn ɫd ɫt- l ɫm ɫb ɫp- ɫs ɫs- ɾ ɫdʑ ɫtɕ ɫtʃh ɫkh ɫth ɫph ɫh",
    // ㄺ
    "kk- kq- kn kt- kt- kɾ km kp- kp- ks- ks- lɡ ktɕ ktɕ ktʃh kkh kth kph kh",
    // ㄻ
    "mk- mq- mn mt- mt- mɾ mm mp- mp- ms- ms- lm mtɕ mtɕ mtʃh mkh mth mph mh",
    // ㄼ
    "pk- pq- pn pt- pt- pɾ pm pp- pp- ps- ps- lb ptɕ ptɕ ptʃh pkh pth pph ph",
    // ㄽ
    "lk- lq- ln lt- lt- lɾ lm lp- lp- ls- ls- ls ltɕ ltɕ ltʃh lkh lth lph lh",
    // ㄾ
    "lk- lq- ln lt- lt- lɾ lm lp- lp- ls- ls- lth ltɕ ltɕ ltʃh lkh lth lph lh",
    // ㄿ
    "pk- pq- pn pt- pt- pɾ pm pp- pp- ps- ps- lph ptɕ ptɕ ptʃh pkh pth pph ph",
    // ㅀ
    "lkh lq- ln lth lt- lɾ lm lph lp- ls ls- ɾ ltʃhʲ ltɕ ltʃh lkh lth lph lh",
    // ㅁ
    "mq mq- mn md mt- mɾ mm mb mp- ms ms- m mdʑ mtɕ mtʃh mkh mth mph mh",
    // ㅂ
    "pk- pq- pn pt- pt- pɾ pm pp- pp- ps- ps- p ptɕ ptɕ ptʃh pkh pth pph ph",
    // ㅄ
    "pk- pq- pn pt- pt- pɾ pm pp- pp- ps- ps- ps- ptɕ ptɕ ptʃh pkh pth pph ps-",
    // ㅅ
    "t-k- t-q- nn t-t- t-t- t-ɾ mm t-p- t-p- t-s- t-s- s t-tɕ t-tɕ t-tʃh t-kh t-th t-ph s-",
    // ㅆ
    "t-k- t-q- nn t-t- t-t- t-ɾ mm t-p- t-p- t-s- t-s- s- t-tɕ t-tɕ t-tʃh t-kh t-th t-ph t-h",
    // ㅇ
    "ŋq ŋq- ŋn ŋd ŋt- ŋɾ ŋm ŋb ŋp- ŋs ŋs- ŋ ŋdʑ ŋtɕ ŋtʃh ŋkh ŋth ŋph ŋh",
    // ㅈ
    "tk- tq- nn tt- tt- tɾ mm tp- tp- ts- ts- tɕ ttɕ ttɕ ttʃh tkh tth tph th",
    // ㅊ
    "tk- tq- nn tt- tt- tɾ mm tp- tp- ts- ts- tɕh ttɕ ttɕ ttʃh tkh tth tph th",
    // ㅋ
    "kk- kq- kn kt- kt- kɾ km kp- kp- ks- ks- kh ktɕ ktɕ ktʃh kkh kth kph kh",
    // ㅌ
    "t-k- t-q- nn t-t- t-t- t-ɾ mm t-p- t-p- t-s- t-s- th t-tɕ t-tɕ t-tʃh t-kh t-th t-ph t-h",
    // ㅍ
    "pk- pq- pn pt- pt- pɾ pm pp- pp- ps- ps- ph ptɕ ptɕ ptʃh pkh pth pph ph",
    // ㅎ
    "t-kh t-q- t-n t-th t-t- t-ɾ t-m t-ph t-p- t-s t-s- 0 t-tʃhʲ t-tɕ t-tʃh t-kh t-th t-ph t-h",
];

/// The reference's reading of a final consonant and the initial of the
/// next syllable inside a word.
fn cluster(t: usize, l: usize) -> &'static str {
    match CLUSTER_ROWS[t].split(' ').nth(l) {
        Some("0") | None => "",
        Some(c) => c,
    }
}

/// Vowels that begin with i or y (ㅣ ㅕ ㅑ ㅛ ㅠ ㅖ ㅒ), before which the
/// reference reads ㄷ and ㅌ followed by ㅇ as dʑ and tɕh.
fn i_like(v: u8) -> bool {
    matches!(v, 20 | 6 | 2 | 12 | 17 | 7 | 3)
}

/// The reference's reading of the compatibility jamo (a letter written on
/// its own): the consonant's sound at the start of a word, or the vowel.
fn compat_jamo(c: char) -> Option<&'static str> {
    // ㄱ ㄲ ㄳ ㄴ ㄵ ㄶ ㄷ ㄸ ㄹ ㄺ … ㅎ (U+3131–U+314E) and ㅏ … ㅣ (U+314F–U+3163).
    const CONS: [Option<u8>; 30] = [
        Some(0),
        Some(1),
        None,
        Some(2),
        None,
        None,
        Some(3),
        Some(4),
        Some(5),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(6),
        Some(7),
        Some(8),
        None,
        Some(9),
        Some(10),
        Some(11),
        Some(12),
        Some(13),
        Some(14),
        Some(15),
        Some(16),
        Some(17),
        Some(18),
    ];
    let u = c as u32;
    if (0x3131..=0x314e).contains(&u) {
        return CONS[(u - 0x3131) as usize].map(|l| INITIAL[l as usize]);
    }
    if (0x314f..=0x3163).contains(&u) {
        return Some(VOWEL[(u - 0x314f) as usize]);
    }
    None
}

/// The pieces of the compatible reading of a word: for each syllable its
/// initial (only the first syllable has one of its own), vowel, and the
/// cluster that follows the vowel (the final consonant with the next
/// initial, or the final consonant at the end of the word).
struct CompatParts {
    onset: String,
    vowels: Vec<&'static str>,
    after: Vec<String>,
}

fn compat_parts(s: &[Syl], breaks: &[bool]) -> CompatParts {
    let n = s.len();
    let mut after = Vec::with_capacity(n);
    for i in 0..n {
        let t = s[i].t as usize;
        if let Some(next) = s.get(i + 1) {
            // An apostrophe inside the word: the end of one word and the
            // start of another, read as one for stress.
            if breaks.get(i + 1) == Some(&true) {
                after.push(cat(FINAL[t], INITIAL[next.l as usize]));
                continue;
            }
            let mut c = cluster(t, next.l as usize).to_string();
            if next.l == L_O && i_like(next.v) {
                if t == T_D as usize {
                    c = "dʑ".into();
                } else if t == T_T as usize {
                    c = "tɕh".into();
                }
            }
            // The palatal mark is not written before a y glide.
            if c.ends_with('ʲ') && VOWEL[next.v as usize].starts_with('j') {
                c.pop();
            }
            after.push(c);
        } else {
            after.push(FINAL[t].to_string());
        }
    }
    CompatParts {
        onset: INITIAL[s[0].l as usize].to_string(),
        vowels: s.iter().map(|x| VOWEL[x.v as usize]).collect(),
        after,
    }
}

/// Consonants after a vowel as the reference's stress rule counts them.
fn consonant_count(c: &str) -> usize {
    let mut n = 0;
    let b: Vec<char> = c.chars().collect();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '-' => {}
            't' if b.get(i + 1) == Some(&'ɕ') || b.get(i + 1) == Some(&'ʃ') => {
                n += 1;
                i += 1;
                if b.get(i + 1) == Some(&'h') {
                    i += 1;
                }
            }
            'd' if b.get(i + 1) == Some(&'ʑ') => {
                n += 1;
                i += 1;
            }
            't' | 'k' | 'p' if b.get(i + 1) == Some(&'h') => {
                n += 1;
                i += 1;
            }
            _ => n += 1,
        }
        i += 1;
    }
    n
}

/// The stress level of each syllable of a compatible reading: 1 primary,
/// 2 secondary, 0 none.
fn compat_stress(s: &[Syl], p: &CompatParts) -> Vec<u8> {
    let n = s.len();
    let heavy = |i: usize| -> bool {
        let c = p.after[i].as_str();
        if i + 1 == n {
            return !c.is_empty() || p.vowels[i] == "ɯj";
        }
        let glide = p.vowels[i + 1].starts_with(['j', 'w']) as usize;
        let j = (p.vowels[i] == "ɯj") as usize;
        consonant_count(c) + glide + j >= 2
            || matches!(c, "th" | "tʃh" | "tɕh")
            || (s[i].t == T_NONE && matches!(c, "n" | "m"))
            || (s[i].t == T_LG && s[i + 1].l == L_H)
    };
    let mut lv = vec![0u8; n];
    // Syllables that begin with ㅉ take the main stress.
    let attract: Vec<usize> = (0..n).filter(|&i| s[i].l == L_JJ).collect();
    let (first, last) = if let (Some(&a), Some(&b)) = (attract.first(), attract.last()) {
        for &i in &attract {
            lv[i] = 1;
        }
        (a, b)
    } else {
        let p0 = if n == 1 || heavy(0) || !heavy(1) {
            0
        } else {
            1
        };
        lv[p0] = 1;
        (p0, p0)
    };
    let mut k = last + 2;
    while k < n {
        lv[k] = 2;
        k += 2;
    }
    let mut k = first as isize - 2;
    while k >= 0 {
        lv[k as usize] = 2;
        k -= 2;
    }
    lv
}

/// The compatible reading of a word written in Hangul syllables (`breaks`:
/// an apostrophe before the syllable).
#[inline(never)]
fn compat_syllables(s: &[Syl], breaks: &[bool]) -> String {
    let p = compat_parts(s, breaks);
    let lv = compat_stress(s, &p);
    let mut out = String::new();
    out.push_str(&p.onset);
    for (i, &level) in lv.iter().enumerate() {
        let v = p.vowels[i];
        // The stress mark goes before the vowel, after a glide.
        let (glide, nucleus) = match v.chars().next() {
            Some(g @ ('j' | 'w')) => (g.to_string(), &v[g.len_utf8()..]),
            _ => (String::new(), v),
        };
        out.push_str(&glide);
        match level {
            1 => out.push('ˈ'),
            2 => out.push('ˌ'),
            _ => {}
        }
        out.push_str(nucleus);
        out.push_str(&p.after[i]);
    }
    out
}

/// Words the reference reads otherwise than its rules would.
fn compat_exception(w: &str) -> Option<&'static str> {
    Some(match w {
        "숫자" => "sud-tɕˈɐ",
        _ => return None,
    })
}

/// True for an apostrophe, which the reference reads inside a Hangul word.
fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’')
}

/// The compatible reading of a word: runs of Hangul syllables, and letters
/// written on their own.
pub fn compat_word(w: &str) -> String {
    if let Some(e) = compat_exception(w) {
        return e.to_string();
    }
    let mut out = String::new();
    let mut run: Vec<Syl> = Vec::new();
    let mut breaks: Vec<bool> = Vec::new();
    let mut broken = false;
    for c in w.chars() {
        if let Some(s) = Syl::of(c) {
            breaks.push(broken && !run.is_empty());
            broken = false;
            run.push(s);
        } else if is_apostrophe(c) {
            broken = true;
        } else {
            compat_flush(&mut run, &mut breaks, &mut out);
            broken = false;
            if let Some(j) = compat_jamo(c) {
                out.push_str(j);
            }
        }
    }
    compat_flush(&mut run, &mut breaks, &mut out);
    out
}

fn compat_flush(run: &mut Vec<Syl>, breaks: &mut Vec<bool>, out: &mut String) {
    if !run.is_empty() {
        out.push_str(&compat_syllables(run, breaks));
    }
    run.clear();
    breaks.clear();
}

/// True when the reference joins this word to the one before it: a word
/// read from its Hangul letters that begins with ㄴ or ㅁ.
fn nasal_start(w: &str) -> bool {
    w.chars()
        .next()
        .and_then(Syl::of)
        .is_some_and(|s| s.l == L_N || s.l == L_M)
}

/// The reference's readings of its number words (the items [`expand`]
/// writes in compatible mode), stress included.
#[inline(never)]
fn compat_number_word(w: &str) -> Option<&'static str> {
    Some(match w {
        "영" => "jˈʌŋ",
        "일" => "ˈir",
        "이" => "ˈi",
        "삼" => "sˈɐm",
        "사" => "sˈɐ",
        "오" => "ˈo",
        "육" => "jˈuq",
        "칠" => "tʃhˈir",
        "팔" => "phˈɐr",
        "구" => "ɡˈu",
        "십" => "sˈip",
        "백" => "pˈɛq",
        "천" => "tʃhˈʌn",
        "만" => "mˈɐn",
        "억" => "ˈʌq",
        "조" => "tɕˈo",
        "경" => "ɡjˈʌŋ",
        // "Chinese letter": the second word, in the Korean voice.
        "레터" => "lˈetʌ",
        // Signs, said in English.
        "퍼센트" => "pəsˈɛnt",
        "틸드" => "tˈɪldə",
        "슬래시" => "slˈaʃ",
        "플러스" => "plˈʌs",
        "마이너스" => "mˈaɪnəs",
        "원화" => "wˈɒn",
        "해시" => "hˈaʃ",
        "앰퍼샌드" => "ˈampəsˌand",
        "앳사인" => "ˈatsaɪn",
        "애스터리스크" => "ˈastəɹˌɪsk",
        "이퀄스" => "ˈiːkwəlz",
        "차이니즈" => "tʃˈaɪniːz",
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Reading a span of words
// ---------------------------------------------------------------------------

/// Read the Korean words of a clause. `clause_start` is true when the span
/// begins the clause (the reference joins the words that begin a clause
/// with ㄴ or ㅁ to the word after them).
pub fn span(items: &[Item], clause_start: bool, compat: bool) -> Vec<WordOut> {
    let mut out: Vec<WordOut> = Vec::with_capacity(items.len());
    if compat {
        // Every word of the clause so far began with ㄴ or ㅁ.
        let mut opening = clause_start;
        for (i, it) in items.iter().enumerate() {
            let w = it.text.as_str();
            let number = if it.generated {
                compat_number_word(w)
            } else {
                None
            };
            let ipa = match number {
                Some(n) => n.to_string(),
                None => compat_word(w),
            };
            let nasal = number.is_none() && nasal_start(w);
            let first = clause_start && i == 0;
            let glue = it.glue || (nasal && !first) || (i > 0 && opening);
            opening &= nasal;
            out.push(WordOut::new(w, ipa, Lang::Ko, glue));
        }
        return out;
    }
    let readings = improved_span(items);
    for (it, ipa) in items.iter().zip(readings) {
        out.push(WordOut::new(&it.text, ipa, Lang::Ko, it.glue));
    }
    out
}

// ---------------------------------------------------------------------------
// Numbers
// ---------------------------------------------------------------------------

const SINO: [&str; 10] = ["영", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"];
const SCALE4: [&str; 5] = ["", "만", "억", "조", "경"];

/// Two strings joined.
#[inline(never)]
fn cat(a: &str, b: &str) -> String {
    let mut s = String::with_capacity(a.len() + b.len());
    s.push_str(a);
    s.push_str(b);
    s
}

/// A number word, glued to the word before it or not.
#[inline(never)]
fn piece(w: &str, glue: bool) -> Item {
    let mut it = Item::word(w);
    it.glue = glue;
    it
}

/// The reference's words for a group of up to four digits.
#[inline(never)]
fn compat_group(g: u32, out: &mut Vec<Item>) {
    let (d3, d2, d1, d0) = (g / 1000, g / 100 % 10, g / 10 % 10, g % 10);
    if d3 == 1 {
        out.push(piece("천", false));
    } else if d3 > 1 {
        out.push(piece(SINO[d3 as usize], false));
        out.push(piece("천", false));
    }
    if d2 == 1 {
        out.push(piece("백", false));
    } else if d2 > 1 {
        out.push(piece(SINO[d2 as usize], false));
        out.push(piece("백", true));
    }
    if d1 > 0 {
        if d1 > 1 {
            out.push(piece(SINO[d1 as usize], false));
        }
        // Seventy is one word, the other tens two.
        out.push(piece("십", d1 == 7));
        if d0 > 0 {
            out.push(piece(SINO[d0 as usize], true));
        }
    } else if d0 > 0 {
        out.push(piece(SINO[d0 as usize], false));
    }
}

/// The reference's reading of a string of ASCII digits: zeros written
/// first are said (four digits or more with a zero first: every digit, as
/// one word), then the number in groups of four digits.
#[inline(never)]
fn compat_number(digits: &str, out: &mut Vec<Item>) {
    let rest = digits.trim_start_matches('0');
    let zeros = digits.len() - rest.len();
    if zeros > 0 && digits.len() >= 4 {
        for (k, c) in digits.bytes().enumerate() {
            out.push(piece(SINO[(c - b'0') as usize], k > 0));
        }
        return;
    }
    if rest.is_empty() {
        // 00 jʌŋ jʌŋ, 000 jʌŋjʌŋ jʌŋ.
        for k in 0..zeros {
            out.push(piece("영", k > 0 && k + 1 < zeros));
        }
        return;
    }
    for k in 0..zeros {
        out.push(piece("영", k > 0));
    }
    if rest.len() > 20 {
        for c in rest.bytes() {
            out.push(piece(SINO[(c - b'0') as usize], false));
        }
        return;
    }
    let v: u128 = rest.parse().unwrap_or(0);
    let mut groups = Vec::new();
    let mut x = v;
    while x > 0 {
        groups.push((x % 10000) as u32);
        x /= 10000;
    }
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        if k == 0 {
            compat_group(g, out);
        } else if k < SCALE4.len() {
            if g != 1 {
                compat_group(g, out);
            }
            out.push(piece(SCALE4[k], false));
        } else {
            compat_group(g, out);
        }
    }
}

/// Sino-Korean words for a number below 10^20, as written: the groups of
/// four digits joined, a space after 만, 억, 조 and 경 (만 이천삼백사십오).
#[inline(never)]
pub fn sino(v: u128) -> String {
    if v == 0 {
        return "영".into();
    }
    let mut groups = Vec::new();
    let mut x = v;
    while x > 0 {
        groups.push((x % 10000) as u32);
        x /= 10000;
    }
    let mut parts: Vec<String> = Vec::new();
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        let mut s = String::new();
        // 만 alone for 10 000; 일억, 일조 with their one.
        if !(g == 1 && k == 1) {
            s.push_str(&sino_group(g));
        }
        if k > 0 {
            s.push_str(SCALE4.get(k).copied().unwrap_or("경"));
        }
        parts.push(s);
    }
    parts.join(" ")
}

#[inline(never)]
fn sino_group(g: u32) -> String {
    let mut s = String::new();
    for (d, unit) in [(g / 1000, "천"), (g / 100 % 10, "백"), (g / 10 % 10, "십")] {
        if d > 1 {
            s.push_str(SINO[d as usize]);
        }
        if d > 0 {
            s.push_str(unit);
        }
    }
    if g % 10 > 0 {
        s.push_str(SINO[(g % 10) as usize]);
    }
    s
}

const NATIVE_ONES: [&str; 10] = [
    "", "하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉",
];
const NATIVE_ONES_ATTR: [&str; 10] = [
    "", "한", "두", "세", "네", "다섯", "여섯", "일곱", "여덟", "아홉",
];
const NATIVE_TENS: [&str; 10] = [
    "", "열", "스물", "서른", "마흔", "쉰", "예순", "일흔", "여든", "아흔",
];

/// Native Korean words for 1–99; `attr`: the forms said before a counter
/// (한 두 세 네, 스무).
#[inline(never)]
pub fn native(v: u32, attr: bool) -> Option<String> {
    if v == 0 || v > 99 {
        return None;
    }
    let (t, o) = ((v / 10) as usize, (v % 10) as usize);
    let mut s = String::new();
    if t == 2 && o == 0 && attr {
        s.push_str("스무");
    } else {
        s.push_str(NATIVE_TENS[t]);
    }
    s.push_str(if attr {
        NATIVE_ONES_ATTR[o]
    } else {
        NATIVE_ONES[o]
    });
    Some(s)
}

/// Counters read with the native numbers below 100.
const NATIVE_COUNTERS: &[&str] = &[
    "개",
    "명",
    "살",
    "시",
    "마리",
    "권",
    "잔",
    "병",
    "대",
    "장",
    "벌",
    "켤레",
    "그루",
    "송이",
    "채",
    "척",
    "곳",
    "군데",
    "가지",
    "시간",
    "달",
    "사람",
    "통",
    "자루",
    "접시",
    "봉지",
    "상자",
    "쌍",
    "번째",
    "째",
    "개월째",
    "명씩",
    "개씩",
    "마디",
    "알",
    "모금",
    "조각",
    "칸",
    "판",
    "바퀴",
    "걸음",
    "그릇",
    "숟가락",
    "줄",
    "쪽지",
    "분들",
];

/// Counters read with the Sino-Korean numbers (also the default).
const SINO_COUNTERS: &[&str] = &[
    "원",
    "분",
    "년",
    "월",
    "일",
    "층",
    "번",
    "초",
    "회",
    "호",
    "도",
    "등",
    "위",
    "세",
    "학년",
    "주",
    "주일",
    "개월",
    "퍼센트",
    "프로",
    "점",
    "차",
    "권째",
    "킬로",
    "미터",
    "인분",
    "명분",
    "년대",
    "세기",
    "부",
    "편",
    "장째",
    "호선",
    "번지",
    "동",
    "리",
    "평",
    "배",
    "원짜리",
    "달러",
    "엔",
    "유로",
];

/// A number before a counter in natural reading: native below 100 for
/// the native counters, Sino-Korean otherwise. `month`: 6 and 10 as 유 and 시.
#[inline(never)]
fn counted(v: u128, counter: &str) -> String {
    if counter.starts_with("월") && !counter.starts_with("월요") {
        if v == 6 {
            return "유".into();
        }
        if v == 10 {
            return "시".into();
        }
    }
    if (counter.starts_with("째") || counter.starts_with("번째")) && v == 1 {
        return "첫".into();
    }
    if counter_of(counter).is_some_and(|c| c.1) && v < 100 {
        if let Some(n) = native(v as u32, true) {
            return n;
        }
    }
    sino(v)
}

/// Endings and particles that may follow a counter in the same word.
const PARTICLES: &[&str] = &[
    "",
    "은",
    "는",
    "이",
    "가",
    "을",
    "를",
    "의",
    "에",
    "에서",
    "에게",
    "도",
    "만",
    "씩",
    "쯤",
    "부터",
    "까지",
    "으로",
    "로",
    "이나",
    "나",
    "짜리",
    "간",
    "째",
    "이다",
    "입니다",
    "이에요",
    "예요",
    "이고",
    "이며",
    "과",
    "와",
    "인",
    "이상",
    "이하",
    "동안",
    "전",
    "후",
    "께",
    "경",
];

/// The counter a word is (a listed counter, then a particle), and whether
/// it takes the native numbers.
#[inline(never)]
fn counter_of(w: &str) -> Option<(&'static str, bool)> {
    let mut best: Option<(&'static str, bool)> = None;
    for (list, nat) in [(NATIVE_COUNTERS, true), (SINO_COUNTERS, false)] {
        for &c in list.iter() {
            if let Some(rest) = w.strip_prefix(c) {
                if PARTICLES.contains(&rest) && best.is_none_or(|(b, _)| c.len() > b.len()) {
                    best = Some((c, nat));
                }
            }
        }
    }
    best
}

/// True for a word that is a counter (개, 명, 원 …), with a particle or not.
pub fn is_counter(w: &str) -> bool {
    counter_of(w).is_some()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Run {
    Digits,
    Hangul,
    Latin,
    Hanja,
    Sign,
}

/// The chunk cut into runs of digits (with the signs between them),
/// Hangul, Latin letters, Chinese characters and other signs.
fn runs(text: &str) -> Vec<(Run, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<(Run, String)> = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        let digit_between = |c: char| {
            matches!(c, ',' | '.' | ':')
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())
        };
        let inside_hangul = is_apostrophe(c)
            && i > 0
            && is_hangul(chars[i - 1])
            && chars.get(i + 1).is_some_and(|&d| is_hangul(d));
        let kind = if c.is_ascii_digit() || digit_between(c) {
            Run::Digits
        } else if is_hangul(c) || inside_hangul {
            Run::Hangul
        } else if c.is_alphabetic()
            && !is_hanja(c)
            && (c.is_ascii() || crate::text::script_of(c) == crate::text::Script::Latin)
        {
            Run::Latin
        } else if is_hanja(c) {
            Run::Hanja
        } else {
            Run::Sign
        };
        match out.last_mut() {
            Some((k, s)) if *k == kind && kind != Run::Sign => s.push(c),
            _ => out.push((kind, c.to_string())),
        }
    }
    out
}

#[inline(never)]
fn raw(t: &str, glue: bool) -> Item {
    let mut it = Item::word(t);
    it.generated = false;
    it.glue = glue;
    it
}

/// The words the reference says (in English) for signs inside Korean
/// text: a Hangul key for [`compat_number_word`].
#[inline(never)]
fn compat_sign(c: &str) -> Option<&'static str> {
    Some(match c {
        "%" | "％" => "퍼센트",
        "~" | "～" => "틸드",
        "/" => "슬래시",
        "+" => "플러스",
        "−" => "마이너스",
        "₩" | "￦" => "원화",
        "#" => "해시",
        "&" => "앰퍼샌드",
        "@" => "앳사인",
        "*" => "애스터리스크",
        "=" => "이퀄스",
        _ => return None,
    })
}

/// Latin letters inside Korean text, read as English (acronyms spelled).
#[inline(never)]
fn latin_items(s: &str, style: crate::Normalize, compat: bool) -> Vec<Item> {
    // A letter on its own is said by its name (A4, B형).
    if s.chars().count() == 1 {
        return vec![Item {
            text: s.to_string(),
            spell: true,
            glue: false,
            generated: false,
            hyphen: false,
            number_tail: false,
        }];
    }
    let c = crate::text::Chunk {
        text: s.to_string(),
        dot: false,
        tight: false,
    };
    crate::norm::expand_with(&c, Lang::EnGb, style, !compat)
}

/// The reference's reading of a chunk (compatible mode).
fn compat_expand(text: &str, style: crate::Normalize) -> Vec<Item> {
    let mut out = Vec::new();
    let rs = runs(text);
    let mut prev: Option<Run> = None;
    // A hyphen joins the words on either side (사과-배 one word).
    let mut hyphen = false;
    for (k, s) in &rs {
        match k {
            Run::Digits => {
                // Groups: commas group thousands, a full stop starts digits
                // said one by one, a colon starts a new number whose zeros
                // are not said.
                let mut after_dot = false;
                let mut after_colon = false;
                let mut cur = String::new();
                let flush = |cur: &mut String, out: &mut Vec<Item>, dot: bool, colon: bool| {
                    if cur.is_empty() {
                        return;
                    }
                    if dot {
                        for c in cur.bytes() {
                            out.push(piece(SINO[(c - b'0') as usize], false));
                        }
                    } else if colon && cur.bytes().any(|b| b != b'0') {
                        compat_number(cur.trim_start_matches('0'), out);
                    } else {
                        compat_number(cur, out);
                    }
                    cur.clear();
                };
                for c in s.chars() {
                    match c {
                        ',' => {}
                        '.' => {
                            flush(&mut cur, &mut out, after_dot, after_colon);
                            after_dot = true;
                        }
                        ':' => {
                            flush(&mut cur, &mut out, after_dot, after_colon);
                            after_dot = false;
                            after_colon = true;
                        }
                        _ => cur.push(c),
                    }
                }
                flush(&mut cur, &mut out, after_dot, after_colon);
            }
            Run::Hangul => out.push(raw(s, prev == Some(Run::Latin) || hyphen)),
            Run::Latin => {
                let start = out.len();
                out.extend(latin_items(s, style, true));
                if hyphen {
                    if let Some(it) = out.get_mut(start) {
                        it.glue = true;
                    }
                }
            }
            // The reference says "Chinese letter" for each character.
            Run::Hanja => {
                for _ in s.chars() {
                    out.push(piece("차이니즈", false));
                    out.push(piece("레터", true));
                }
            }
            Run::Sign => {
                if let Some(w) = compat_sign(s) {
                    out.push(piece(w, false));
                }
            }
        }
        hyphen = *k == Run::Sign && s == "-" && matches!(prev, Some(Run::Hangul | Run::Latin));
        if *k != Run::Sign || !hyphen {
            prev = Some(*k);
        }
    }
    out
}

/// Korean words for signs in improved and normalise-only mode.
#[inline(never)]
fn natural_sign(c: &str) -> Option<&'static str> {
    Some(match c {
        "%" | "％" => "퍼센트",
        "+" => "플러스",
        "−" => "마이너스",
        "&" => "앤드",
        "@" => "골뱅이",
        "℃" | "°C" => "도",
        "°" => "도",
        _ => return None,
    })
}

/// Units written after a number, as said.
#[inline(never)]
fn unit_word(u: &str) -> Option<&'static str> {
    Some(match u {
        "km" => "킬로미터",
        "m" => "미터",
        "cm" => "센티미터",
        "mm" => "밀리미터",
        "kg" => "킬로그램",
        "g" => "그램",
        "mg" => "밀리그램",
        "t" => "톤",
        "l" | "L" | "ℓ" => "리터",
        "ml" | "mL" => "밀리리터",
        "km/h" => "킬로미터",
        "GB" => "기가바이트",
        "MB" => "메가바이트",
        "TB" => "테라바이트",
        "kB" | "KB" => "킬로바이트",
        "Hz" => "헤르츠",
        "kW" => "킬로와트",
        "W" => "와트",
        "V" => "볼트",
        "h" => "시간",
        "s" => "초",
        "km²" => "제곱킬로미터",
        "m²" => "제곱미터",
        _ => return None,
    })
}

fn digits_ok(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

#[inline(never)]
fn int(s: &str) -> Option<u128> {
    let t = s.replace(',', "");
    if !digits_ok(&t) || t.len() > 20 {
        return None;
    }
    t.parse().ok()
}

/// A number with an optional decimal part, as words (삼 점 일사). What is
/// neither (1.2.3, 10.0.0.1) is read part by part (일 점 이 점 삼).
#[inline(never)]
fn decimal_words(s: &str) -> Option<Vec<String>> {
    let turned = crate::gnorm::turned_marks(s);
    if let Some(w) = one_decimal(turned.as_deref().unwrap_or(s)) {
        return Some(w);
    }
    if !s
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ':'))
    {
        return None;
    }
    let mut w = Vec::new();
    for part in s.split_inclusive(['.', ',', ':']) {
        let digits = part.trim_end_matches(['.', ',', ':']);
        if !digits.is_empty() {
            w.push(match int(digits) {
                Some(n) => sino(n),
                None => digits.bytes().map(|c| SINO[(c - b'0') as usize]).collect(),
            });
        }
        if part.ends_with('.') {
            w.push("점".into());
        }
    }
    (!w.is_empty()).then_some(w)
}

fn one_decimal(s: &str) -> Option<Vec<String>> {
    let (a, b) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    let mut w = vec![sino(int(a)?)];
    if let Some(b) = b {
        if !digits_ok(b) {
            return None;
        }
        w.push("점".into());
        w.push(b.bytes().map(|c| SINO[(c - b'0') as usize]).collect());
    }
    Some(w)
}

#[inline(never)]
fn words_items(ws: &[String]) -> Vec<Item> {
    ws.iter()
        .flat_map(|w| w.split(' '))
        .filter(|w| !w.is_empty())
        .map(|w| piece(w, false))
        .collect()
}

/// Improved and normalise-only reading of a chunk with digits, or `None`
/// for a chunk with none.
fn natural_expand(text: &str, next: Option<&str>) -> Option<Vec<Item>> {
    let t: String = text
        .chars()
        .map(|c| match c {
            '０'..='９' => char::from_u32(c as u32 - 0xff10 + 0x30).unwrap_or(c),
            '，' => ',',
            '．' => '.',
            '：' => ':',
            '～' | '〜' => '~',
            '￦' => '₩',
            _ => c,
        })
        .collect();
    if !t.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let t = t.trim_end_matches('.');
    // The Hangul written after the digits (a counter, a particle).
    // 제 before the digits makes an ordinal (제3장 제삼 장).
    let (pre, t) = match t.strip_prefix('제') {
        Some(rest) if rest.starts_with(|c: char| c.is_ascii_digit()) => ("제", rest),
        _ => ("", t),
    };
    let split_at = t
        .char_indices()
        .find(|&(_, c)| is_hangul(c))
        .map_or(t.len(), |(i, _)| i);
    let (head, tail) = t.split_at(split_at);
    if head.is_empty() {
        return None;
    }
    // A counter in the next word counts too, but not 대 there (7 대 2 is a
    // score).
    let counter_word = if tail.is_empty() {
        next.filter(|n| counter_of(n).is_some_and(|c| c.0 != "대"))
            .unwrap_or("")
    } else {
        tail
    };
    let mut words: Vec<String> = Vec::new();
    // Hangul written straight after the digits is said with the number as
    // one word (삼월 사뭘, 천원 처눤, 세명이).
    let push_tail = |words: &mut Vec<String>| {
        if tail.is_empty() {
            return;
        }
        match words.last_mut() {
            Some(last) => last.push_str(tail),
            None => words.push(tail.to_string()),
        }
    };
    // A unit of one syllable is said with the number (오천원, 삼십도).
    let push_unit = |words: &mut Vec<String>, u: &str| match words.last_mut() {
        Some(last) if u.chars().count() == 1 => last.push_str(u),
        _ => words.push(u.to_string()),
    };
    // Dates: 2024.3.1, 2024-03-01, 2024/03/01.
    for sep in ['.', '-', '/'] {
        let p: Vec<&str> = head.split(sep).collect();
        if p.len() == 3 && p[0].len() == 4 && p.iter().all(|x| digits_ok(x)) {
            let (y, m, d) = (int(p[0])?, int(p[1])?, int(p[2])?);
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                words.push(cat(&sino(y), "년"));
                words.push(cat(&counted(m, "월"), "월"));
                words.push(cat(&sino(d), "일"));
                push_tail(&mut words);
                return Some(words_items(&words));
            }
        }
    }
    // Telephone numbers: 010-1234-5678, 02-123-4567.
    {
        let p: Vec<&str> = head.split('-').collect();
        if p.len() == 3
            && p[0].starts_with('0')
            && p.iter().all(|x| digits_ok(x))
            && p[2].len() == 4
        {
            for g in p {
                words.push(
                    g.bytes()
                        .map(|c| {
                            if c == b'0' {
                                "공"
                            } else {
                                SINO[(c - b'0') as usize]
                            }
                        })
                        .collect(),
                );
            }
            push_tail(&mut words);
            return Some(words_items(&words));
        }
    }
    // Clock times: 10:30, 10:30:15.
    {
        let p: Vec<&str> = head.split(':').collect();
        if (2..=3).contains(&p.len())
            && p.iter().all(|x| digits_ok(x))
            && p[1..].iter().all(|x| x.len() == 2)
        {
            let v: Vec<u128> = p.iter().map(|x| x.parse().unwrap_or(99)).collect();
            if v[0] <= 24 && v[1] < 60 && v.get(2).is_none_or(|&s| s < 60) {
                let h = if v[0] == 0 {
                    "영".to_string()
                } else {
                    native(v[0] as u32, true).unwrap_or_default()
                };
                words.push(cat(&h, "시"));
                if v[1] > 0 {
                    words.push(cat(&sino(v[1]), "분"));
                }
                if let Some(&s) = v.get(2) {
                    if s > 0 {
                        words.push(cat(&sino(s), "초"));
                    }
                }
                push_tail(&mut words);
                return Some(words_items(&words));
            }
        }
    }
    // Money and per cent around the amount.
    let mut body = head;
    let mut sign_before: Option<&str> = None;
    for (s, w) in [
        ("₩", "원"),
        ("$", "달러"),
        ("US$", "달러"),
        ("€", "유로"),
        ("£", "파운드"),
        ("¥", "엔"),
    ] {
        if let Some(b) = body.strip_prefix(s) {
            sign_before = Some(w);
            body = b.trim_start();
            break;
        }
    }
    let mut minus = false;
    if let Some(b) = body.strip_prefix(['-', '−']) {
        minus = true;
        body = b;
    } else if let Some(b) = body.strip_prefix('+') {
        words.push("플러스".into());
        body = b;
    }
    let mut sign_after: Option<&str> = None;
    for (s, w) in [
        ("%", "퍼센트"),
        ("％", "퍼센트"),
        ("$", "달러"),
        ("€", "유로"),
        ("£", "파운드"),
        ("¥", "엔"),
        ("₩", "원"),
        ("℃", "도"),
        ("°C", "도"),
        ("°", "도"),
    ] {
        if let Some(b) = body.strip_suffix(s) {
            sign_after = Some(w);
            body = b;
            break;
        }
    }
    // A unit written with letters (5kg, 100km).
    let mut unit: Option<&str> = None;
    if sign_after.is_none() {
        let k = body.find(|c: char| c.is_alphabetic()).unwrap_or(body.len());
        if k > 0 && k < body.len() {
            if let Some(u) = unit_word(&body[k..]) {
                unit = Some(u);
                body = &body[..k];
            }
        }
    }
    if minus {
        words.push("마이너스".into());
    }
    // Ranges: 3~5, 10-20.
    for sep in ['~', '-'] {
        if let Some((a, b)) = body.split_once(sep) {
            if let (Some(x), Some(y)) = (int(a), int(b)) {
                let c = if sign_before.or(sign_after).or(unit).is_some() {
                    ""
                } else {
                    counter_word
                };
                let read = |v: u128| if c.is_empty() { sino(v) } else { counted(v, c) };
                words.push(cat(&read(x), "에서"));
                words.push(read(y));
                if let Some(w) = sign_before.or(sign_after).or(unit) {
                    push_unit(&mut words, w);
                }
                push_tail(&mut words);
                return Some(words_items(&words));
            }
        }
    }
    // Fractions: 1/2 이분의 일.
    if let Some((a, b)) = body.split_once('/') {
        if let (Some(x), Some(y)) = (int(a), int(b)) {
            if y > 0 {
                words.push(cat(&sino(y), "분의"));
                words.push(sino(x));
                push_tail(&mut words);
                return Some(words_items(&words));
            }
        }
    }
    let digits_only = body.replace(',', "");
    // Digits written with a zero first are said one by one (0230 공이삼공).
    if digits_ok(&digits_only)
        && digits_only.len() > 1
        && digits_only.starts_with('0')
        && !body.contains(',')
    {
        words.push(
            digits_only
                .bytes()
                .map(|c| {
                    if c == b'0' {
                        "공"
                    } else {
                        SINO[(c - b'0') as usize]
                    }
                })
                .collect(),
        );
        push_tail(&mut words);
        return Some(words_items(&words));
    }
    if digits_ok(&digits_only) && !body.contains('.') {
        let v = int(&digits_only)?;
        let n = if !pre.is_empty() || sign_before.or(sign_after).or(unit).is_some() {
            sino(v)
        } else {
            counted(v, counter_word)
        };
        words.push(cat(pre, &n));
    } else {
        let mut ws = decimal_words(body)?;
        if !pre.is_empty() {
            ws[0] = cat(pre, &ws[0]);
        }
        words.extend(ws);
    }
    if let Some(w) = sign_before.or(sign_after).or(unit) {
        push_unit(&mut words, w);
    }
    push_tail(&mut words);
    Some(words_items(&words))
}

/// The words of a chunk of Korean text: Hangul words, numbers (in
/// compatible mode as the reference says them, else in Sino-Korean or
/// native words by the counter that follows, also in `next`), Latin words
/// (read as English), signs.
pub fn expand(text: &str, compat: bool, next: Option<&str>, style: crate::Normalize) -> Vec<Item> {
    if compat {
        return compat_expand(text, style);
    }
    // Brackets, quotes and other signs inside the chunk part it (30분(0230).
    let pieces: Vec<&str> = text
        .split(|c: char| "()[]{}\"“”«»「」『』<>〈〉《》;·".contains(c))
        .filter(|p| !p.is_empty())
        .collect();
    let last = pieces.len().saturating_sub(1);
    let mut out = Vec::new();
    for (k, p) in pieces.iter().enumerate() {
        let nx = if k == last { next } else { None };
        match natural_expand(p, nx) {
            Some(items) => out.extend(items),
            None => natural_runs(p, style, &mut out),
        }
    }
    out
}

/// A piece of a chunk read run by run: Hangul, Latin (as English), numbers,
/// signs.
fn natural_runs(text: &str, style: crate::Normalize, out: &mut Vec<Item>) {
    let mut prev: Option<Run> = None;
    let rs = runs(text);
    let mut skip = false;
    for (i, (k, s)) in rs.iter().enumerate() {
        if std::mem::take(&mut skip) {
            continue;
        }
        match k {
            Run::Digits => {
                // Hangul straight after the digits goes with them (19에).
                let joined = match rs.get(i + 1) {
                    Some((Run::Hangul, h)) => {
                        skip = true;
                        cat(s, h)
                    }
                    _ => s.clone(),
                };
                match natural_expand(&joined, None) {
                    Some(items) => out.extend(items),
                    None => {
                        skip = false;
                        for w in decimal_words(s).unwrap_or_default() {
                            out.push(piece(&w, false));
                        }
                    }
                }
            }
            Run::Hangul => out.push(raw(s, prev == Some(Run::Latin))),
            Run::Latin => out.extend(latin_items(s, style, false)),
            Run::Hanja => out.push(raw(&hanja_to_hangul(s), false)),
            Run::Sign => {
                if let Some(w) = natural_sign(s) {
                    out.push(piece(w, false));
                }
            }
        }
        prev = Some(*k);
    }
}

// ---------------------------------------------------------------------------
// Improved mode: the standard pronunciation
// ---------------------------------------------------------------------------

/// A final consonant as pronounced: one of the seven that can end a
/// syllable (표준 발음법 제8항).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Coda {
    K,
    N,
    T,
    L,
    M,
    P,
    Ng,
}

/// A syllable as pronounced: initial (an index as in [`Syl::l`]), vowel,
/// final.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pron {
    l: u8,
    v: u8,
    coda: Option<Coda>,
}

/// The final consonant said for a written one when no vowel follows
/// (제9항–제11항: neutralisation and cluster simplification).
#[inline(never)]
fn neutral(t: u8) -> Option<Coda> {
    Some(match t {
        T_NONE => return None,
        T_G | T_GG | T_GS | T_LG | T_K => Coda::K,
        T_N | T_NJ | T_NH => Coda::N,
        T_D | T_S | T_SS | T_J | T_CH | T_T | T_H => Coda::T,
        T_L | T_LB | T_LS | T_LT | T_LH => Coda::L,
        T_M | T_LM => Coda::M,
        T_B | T_P | T_BS | T_LP => Coda::P,
        _ => Coda::Ng,
    })
}

/// The initial a final consonant becomes when a vowel follows (liaison,
/// 제13항): its index as an initial.
#[inline(never)]
fn as_initial(t: u8) -> u8 {
    match t {
        T_G => L_G,
        T_GG => L_GG,
        T_N => L_N,
        T_D => L_D,
        T_L => L_R,
        T_M => L_M,
        T_B => L_B,
        T_S => L_S,
        T_SS => L_SS,
        T_J => L_J,
        T_CH => L_CH,
        T_K => L_K,
        T_T => L_T,
        T_P => L_P,
        _ => L_O,
    }
}

/// The tense initial of a plain one (ㄱ ㄷ ㅂ ㅅ ㅈ), else itself.
fn tense(l: u8) -> u8 {
    match l {
        L_G => L_GG,
        L_D => L_DD,
        L_B => L_BB,
        L_S => L_SS,
        L_J => L_JJ,
        x => x,
    }
}

/// The aspirated initial of a plain stop or affricate, else itself.
fn aspirate(l: u8) -> u8 {
    match l {
        L_G => L_K,
        L_D => L_T,
        L_B => L_P,
        L_J => L_CH,
        x => x,
    }
}

/// Syllables that begin a verb ending or particle: ㄹ before them in a
/// native word does not tense them.
const ENDING_AFTER_L: &[char] = &[
    '다', '지', '자', '도', '던', '든', '더', '데', '대', '세', '소', '죠', '서', '시', '수',
];

/// Sino-Korean suffixes before which a final ㄴ stays ㄴ and makes the ㄹ
/// an ㄴ (생산량 생산냥, 결단력 결딴녁; 제20항 다만).
const N_BEFORE_R: &[char] = &['량', '력', '론', '료', '령', '란', '례', '류', '로'];

/// The pronounced syllables of a word (after the word list's respelling).
fn pronounce(s: &[Syl]) -> Vec<Pron> {
    let n = s.len();
    let mut p: Vec<Pron> = s
        .iter()
        .map(|x| Pron {
            l: x.l,
            v: x.v,
            coda: None,
        })
        .collect();
    for i in 0..n {
        let t = s[i].t;
        let Some(next) = s.get(i + 1) else {
            // 밟다 and its forms keep ㅂ (제10항 다만).
            p[i].coda = if t == T_LB && s[i].l == L_B && s[i].v == V_A {
                Some(Coda::P)
            } else {
                neutral(t)
            };
            break;
        };
        let (l, v) = (next.l, next.v);
        let palatal = v == V_I;
        let (coda, onset) = match (t, l) {
            (T_NONE, _) => (None, l),
            // Liaison (제13항, 제14항), with ㅎ silent before a vowel
            // (제12항 4) and palatalisation before 이 (제17항).
            (_, L_O) => match t {
                T_NG => (Some(Coda::Ng), L_O),
                T_H => (None, L_O),
                T_NH => (None, L_N),
                T_LH => (None, L_R),
                T_D if palatal => (None, L_J),
                T_T if palatal => (None, L_CH),
                T_GS => (Some(Coda::K), L_SS),
                T_NJ => (Some(Coda::N), L_J),
                T_LG => (Some(Coda::L), L_G),
                T_LM => (Some(Coda::L), L_M),
                T_LB => (Some(Coda::L), L_B),
                T_LS => (Some(Coda::L), L_SS),
                T_LT if palatal => (Some(Coda::L), L_CH),
                T_LT => (Some(Coda::L), L_T),
                T_LP => (Some(Coda::L), L_P),
                T_BS => (Some(Coda::P), L_SS),
                _ => (None, as_initial(t)),
            },
            // ㅎ after a final: aspiration (제12항 1 붙임).
            (_, L_H) => match t {
                T_G | T_GG | T_K | T_GS => (None, L_K),
                T_LG => (Some(Coda::L), L_K),
                T_D | T_S | T_SS | T_J | T_CH | T_T => {
                    if v == V_I || v == V_YEO {
                        (None, L_CH)
                    } else {
                        (None, L_T)
                    }
                }
                T_B | T_P => (None, L_P),
                T_LB => (Some(Coda::L), L_P),
                T_NJ => (Some(Coda::N), L_CH),
                T_H => (None, L_H),
                _ => (neutral(t), L_H),
            },
            // A final ㅎ before ㄱ ㄷ ㅈ ㅅ ㄴ (제12항 1–3).
            (T_H | T_NH | T_LH, _) => {
                let rest = match t {
                    T_NH => Some(Coda::N),
                    T_LH => Some(Coda::L),
                    _ => None,
                };
                match l {
                    L_G | L_D | L_J => (rest, aspirate(l)),
                    L_S => (rest, L_SS),
                    L_N if t == T_LH => (Some(Coda::L), L_R),
                    L_N => (Some(Coda::N), L_N),
                    L_M if t == T_H => (Some(Coda::N), L_M),
                    _ => (rest.or(Some(Coda::T)), l),
                }
            }
            _ => {
                let mut r = neutral(t).unwrap_or(Coda::Ng);
                // ㄺ is ㄹ before ㄱ (맑게 말께, 제11항 다만); 밟 keeps ㅂ.
                if t == T_LG && l == L_G {
                    r = Coda::L;
                }
                if t == T_LB && s[i].l == L_B && s[i].v == V_A {
                    r = Coda::P;
                }
                match l {
                    L_R => match r {
                        Coda::N if i + 1 >= 2 && N_BEFORE_R.contains(&next.char()) => {
                            (Some(Coda::N), L_N)
                        }
                        // Liquidisation (제20항).
                        Coda::N | Coda::L => (Some(Coda::L), L_R),
                        // ㄹ after ㅁ ㅇ is ㄴ, after ㄱ ㅂ too and they
                        // become nasals (제19항).
                        Coda::M | Coda::Ng => (Some(r), L_N),
                        Coda::K => (Some(Coda::Ng), L_N),
                        Coda::P => (Some(Coda::M), L_N),
                        Coda::T => (Some(Coda::N), L_N),
                    },
                    // Nasalisation (제18항), ㄹ before ㄴ (제20항).
                    L_N | L_M => match r {
                        Coda::K => (Some(Coda::Ng), l),
                        Coda::T => (Some(Coda::N), l),
                        Coda::P => (Some(Coda::M), l),
                        Coda::L if l == L_N => (Some(Coda::L), L_R),
                        _ => (Some(r), l),
                    },
                    // Tensification (제23항–제26항).
                    L_G | L_D | L_B | L_S | L_J => {
                        let obstruent = matches!(r, Coda::K | Coda::T | Coda::P);
                        let stem_cluster = matches!(t, T_NJ | T_LM | T_LB | T_LT | T_LG);
                        let sino_l = t == T_L
                            && matches!(l, L_D | L_S | L_J)
                            && !ENDING_AFTER_L.contains(&next.char());
                        if obstruent || stem_cluster || sino_l {
                            (Some(r), tense(l))
                        } else {
                            (Some(r), l)
                        }
                    }
                    _ => (Some(r), l),
                }
            }
        };
        p[i].coda = coda;
        p[i + 1].l = onset;
    }
    p
}

/// Endings after a final ㄹ that are said tense (-ㄹ게, -ㄹ걸, -ㄹ수록;
/// 제27항 붙임).
fn tense_endings(s: &[Syl], p: &mut [Pron]) {
    let n = s.len();
    for i in 1..n {
        if s[i - 1].t != T_L {
            continue;
        }
        let c = s[i].char();
        let rest: String = s[i..].iter().map(|x| x.char()).collect();
        if (i + 1 == n && matches!(c, '게' | '걸')) || rest == "수록" {
            p[i].l = tense(p[i].l);
        }
    }
}

/// Words ending in 의 that are Sino-Korean nouns, not a noun with the
/// possessive particle (their 의 is said 이, not 에).
const UI_NOUNS: &[&str] = &[
    "회의",
    "주의",
    "정의",
    "동의",
    "협의",
    "결의",
    "합의",
    "논의",
    "강의",
    "의의",
    "민주주의",
    "자본주의",
    "사회주의",
    "공산주의",
    "제국주의",
    "개인주의",
    "자유주의",
    "모의",
    "건의",
    "제의",
    "문의",
    "예의",
    "편의",
    "성의",
    "호의",
    "적의",
    "본의",
    "고의",
    "결의",
    "심의",
    "의논",
    "주의",
    "창의",
    "어의",
    "수의",
    "한의",
    "양의",
];

/// The IPA of a pronounced word. `possessive`: a final 의 is the particle.
fn ipa_of(p: &[Pron], possessive: bool) -> String {
    let mut out = String::new();
    let n = p.len();
    for (i, x) in p.iter().enumerate() {
        let prev_voiced = i > 0 && !matches!(p[i - 1].coda, Some(Coda::K | Coda::T | Coda::P));
        let after_l = i > 0 && p[i - 1].coda == Some(Coda::L);
        let v = x.v;
        // The vowel as said.
        let vowel: &str = match v {
            V_UI => {
                if x.l != L_O {
                    "i"
                } else if i == 0 {
                    "ɰi"
                } else if i + 1 == n && possessive {
                    "e"
                } else {
                    "i"
                }
            }
            V_YE if !matches!(x.l, L_O | L_R) => "e",
            V_YEO if matches!(x.l, L_J | L_JJ | L_CH) => "ʌ",
            _ => IMPROVED_VOWEL[v as usize],
        };
        let front = vowel.starts_with(['i', 'j']) || vowel == "wi";
        let onset: &str = match x.l {
            L_G => {
                if prev_voiced {
                    "ɡ"
                } else {
                    "k"
                }
            }
            L_GG => "k͈",
            L_K => "kʰ",
            L_D => {
                if prev_voiced {
                    "d"
                } else {
                    "t"
                }
            }
            L_DD => "t͈",
            L_T => "tʰ",
            L_B => {
                if prev_voiced {
                    "b"
                } else {
                    "p"
                }
            }
            L_BB => "p͈",
            L_P => "pʰ",
            L_J => {
                if prev_voiced {
                    "dʑ"
                } else {
                    "tɕ"
                }
            }
            L_JJ => "t͈ɕ",
            L_CH => "tɕʰ",
            L_S => {
                if front {
                    "ɕ"
                } else {
                    "s"
                }
            }
            L_SS => {
                if front {
                    "ɕ͈"
                } else {
                    "s͈"
                }
            }
            L_H => "h",
            L_N => "n",
            L_M => "m",
            L_R => {
                if after_l {
                    "l"
                } else {
                    "ɾ"
                }
            }
            _ => "",
        };
        out.push_str(onset);
        // A palatal onset swallows the y glide (져 is 저 already; 셔 ɕʌ).
        let vowel = if matches!(x.l, L_J | L_JJ | L_CH | L_S | L_SS) && vowel.starts_with('j') {
            &vowel[1..]
        } else {
            vowel
        };
        out.push_str(vowel);
        out.push_str(match x.coda {
            None => "",
            Some(Coda::K) => "k",
            Some(Coda::N) => "n",
            Some(Coda::T) => "t",
            Some(Coda::L) => "l",
            Some(Coda::M) => "m",
            Some(Coda::P) => "p",
            Some(Coda::Ng) => "ŋ",
        });
    }
    out
}

/// The vowels in improved mode (Help:IPA/Korean).
const IMPROVED_VOWEL: [&str; 21] = [
    "a", "ɛ", "ja", "jɛ", "ʌ", "e", "jʌ", "je", "o", "wa", "wɛ", "we", "jo", "u", "wʌ", "we", "wi",
    "ju", "ɯ", "ɰi", "i",
];

/// A word respelled as said where the spelling does not show it (the word
/// list), with the particle or ending written after it.
#[inline(never)]
fn respell(w: &str) -> std::borrow::Cow<'_, str> {
    let mut best: Option<(&str, &str)> = None;
    for line in LEXICON.lines() {
        let Some((k, v)) = line.split_once(' ') else {
            continue;
        };
        if let Some(rest) = w.strip_prefix(k) {
            if (rest.is_empty() || LEX_ENDINGS.contains(&rest))
                && best.is_none_or(|(b, _)| k.len() > b.len())
            {
                best = Some((k, v));
            }
        }
    }
    match best {
        Some((k, v)) => std::borrow::Cow::Owned(cat(v, &w[k.len()..])),
        None => std::borrow::Cow::Borrowed(w),
    }
}

/// Particles and endings after a listed word.
const LEX_ENDINGS: &[&str] = &[
    "은",
    "는",
    "이",
    "가",
    "을",
    "를",
    "의",
    "에",
    "에서",
    "에게",
    "도",
    "만",
    "과",
    "와",
    "으로",
    "로",
    "이다",
    "이고",
    "이며",
    "이나",
    "나",
    "까지",
    "부터",
    "보다",
    "처럼",
    "하다",
    "했다",
    "하고",
    "하는",
    "한",
    "해",
    "해서",
    "하면",
    "적",
    "적인",
    "적으로",
    "들",
    "들이",
    "들은",
    "들을",
    "들의",
    "이에요",
    "예요",
    "입니다",
    "이라고",
    "라고",
    "에는",
    "에도",
    "으로는",
    "로는",
    "다",
    "고",
    "지",
    "은",
    "어",
    "었다",
];

/// The improved readings of the Korean words of a span (one per item).
fn improved_span(items: &[Item]) -> Vec<String> {
    let mut words: Vec<Option<(Vec<Syl>, Vec<Pron>)>> = Vec::with_capacity(items.len());
    for it in items {
        let w = respell(&it.text);
        words.push(syllables(&w).map(|s| {
            let mut p = pronounce(&s);
            tense_endings(&s, &mut p);
            (s, p)
        }));
    }
    // Across words: a final stop before ㄴ or ㅁ is a nasal (밥 먹어 밤
    // 머거), and the future modifier ㄹ tenses the bound noun after it
    // (할 수 할 쑤, 갈 것 갈 껏; 제27항).
    for i in 0..words.len().saturating_sub(1) {
        let (a, b) = words.split_at_mut(i + 1);
        let (Some((sa, pa)), Some((sb, pb))) = (a[i].as_mut(), b[0].as_mut()) else {
            continue;
        };
        if items[i + 1].glue {
            continue;
        }
        let last = pa.len() - 1;
        if matches!(sb[0].l, L_N | L_M) {
            pa[last].coda = match pa[last].coda {
                Some(Coda::K) => Some(Coda::Ng),
                Some(Coda::T) => Some(Coda::N),
                Some(Coda::P) => Some(Coda::M),
                c => c,
            };
        }
        let bound: String = sb.iter().take(1).map(|x| x.char()).collect();
        if sa[last].t == T_L
            && matches!(
                bound.as_str(),
                "수" | "것" | "거" | "걸" | "게" | "줄" | "데" | "바" | "적" | "지" | "듯" | "뻔"
            )
        {
            pb[0].l = tense(pb[0].l);
        }
    }
    words
        .iter()
        .zip(items)
        .map(|(w, it)| match w {
            Some((s, p)) => {
                let possessive = s.len() > 1
                    && s[s.len() - 1].char() == '의'
                    && !UI_NOUNS.contains(&it.text.as_str());
                ipa_of(p, possessive)
            }
            None => improved_other(&it.text),
        })
        .collect()
}

/// A word that is not all Hangul syllables: letters written on their own
/// and syllables, read piece by piece.
fn improved_other(w: &str) -> String {
    let mut out = String::new();
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        if let Some(s) = syllables(run) {
            out.push_str(&ipa_of(&pronounce(&s), false));
        }
        run.clear();
    };
    for c in w.chars() {
        if is_syllable(c) {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            if let Some(j) = compat_jamo(c) {
                out.push_str(&improved_jamo(j));
            }
        }
    }
    flush(&mut run, &mut out);
    out
}

fn improved_jamo(j: &str) -> String {
    j.replace("ɐ", "a")
        .replace("tʃh", "tɕʰ")
        .replace("q-", "k͈")
        .replace("t-", "t͈")
        .replace("p-", "p͈")
        .replace("s-", "s͈")
        .replace("kh", "kʰ")
        .replace("th", "tʰ")
        .replace("ph", "pʰ")
        .replace('ɡ', "k")
        .replace('d', "t")
}

// ---------------------------------------------------------------------------
// Chinese characters
// ---------------------------------------------------------------------------

/// The hanja table: pairs of a character and its Hangul reading.
fn hanja_table() -> &'static [(char, char)] {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<(char, char)>> = OnceLock::new();
    T.get_or_init(|| {
        let mut v = Vec::new();
        for line in include_str!("../lang/ko-hanja.txt").lines() {
            if line.starts_with('#') {
                continue;
            }
            let cs: Vec<char> = line.chars().collect();
            for p in cs.chunks_exact(2) {
                v.push((p[0], p[1]));
            }
        }
        v.sort_unstable();
        v
    })
}

/// The Hangul reading of one Chinese character, if listed.
pub fn hanja_reading(c: char) -> Option<char> {
    let t = hanja_table();
    t.binary_search_by_key(&c, |p| p.0).ok().map(|i| t[i].1)
}

/// The initial-sound rule (두음법칙): ㄹ and ㄴ before i or y at the start
/// of a word are not said (리 이, 녀 여), other ㄹ is ㄴ (로 노).
fn initial_rule(c: char) -> char {
    let Some(mut s) = Syl::of(c) else { return c };
    let iy = matches!(s.v, 2 | 3 | 6 | 7 | 12 | 17 | 20);
    if s.l == L_R {
        s.l = if iy { L_O } else { L_N };
    } else if s.l == L_N && iy {
        s.l = L_O;
    }
    s.char()
}

/// Chinese characters written in Hangul; the initial-sound rule at the
/// start of a run, 不 as 부 before ㄷ and ㅈ, and 렬 률 as 열 율 after a
/// vowel or ㄴ. Characters without a reading are kept.
#[inline(never)]
pub fn hanja_to_hangul(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(cs.len());
    for (i, &c) in cs.iter().enumerate() {
        let Some(mut h) = hanja_reading(c) else {
            out.push(c);
            continue;
        };
        let start = i == 0 || !is_hanja(cs[i - 1]);
        if start {
            h = initial_rule(h);
        } else if matches!(h, '렬' | '률') {
            let prev = out.last().copied().and_then(Syl::of);
            if prev.is_some_and(|p| p.t == T_NONE || p.t == T_N) {
                h = if h == '렬' { '열' } else { '율' };
            }
        }
        out.push(h);
    }
    // 不 is 부 before ㄷ and ㅈ.
    for i in 0..cs.len().saturating_sub(1) {
        if cs[i] == '不' && out[i] == '불' {
            if let Some(n) = Syl::of(out[i + 1]) {
                if n.l == L_D || n.l == L_J {
                    out[i] = '부';
                }
            }
        }
    }
    out.into_iter().collect()
}

/// Korean text with its Chinese characters written in Hangul (improved
/// mode), or `None` when it has none.
pub fn prepare(text: &str, compat: bool) -> Option<String> {
    if compat || !text.chars().any(is_hanja) {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    for c in text.chars() {
        if is_hanja(c) {
            run.push(c);
        } else {
            if !run.is_empty() {
                out.push_str(&hanja_to_hangul(&run));
                run.clear();
            }
            out.push(c);
        }
    }
    if !run.is_empty() {
        out.push_str(&hanja_to_hangul(&run));
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// The word list
// ---------------------------------------------------------------------------

/// Words whose pronunciation the spelling does not show, respelled as said
/// before the rules apply: tensification without a written ㅅ (제28항) or
/// in Sino-Korean words, and ㄴ insertion (제29항). Written for uccharan
/// from the standard pronunciation (표준 발음법); the forms follow the
/// pronunciations it prescribes. One entry per line: the spelling, a space,
/// the respelling.
const LEXICON: &str = "\
솜이불 솜니불
홑이불 혼니불
막일 막닐
맨입 맨닙
꽃잎 꼳닙
나뭇잎 나문닙
깻잎 깬닙
가랑잎 가랑닙
내복약 내복냑
한여름 한녀름
신여성 신녀성
색연필 색년필
직행열차 직행녈차
늑막염 늑막념
콩엿 콩녓
담요 담뇨
눈요기 눈뇨기
영업용 영업뇽
식용유 식용뉴
백분율 백분뉼
밤윷 밤뉻
뒷일 뒨닐
앞일 압닐
집안일 지반닐
부엌일 부억닐
들일 들닐
솔잎 솔닙
설익 설닉
물약 물냑
불여우 불녀우
서울역 서울녁
물엿 물녓
휘발유 휘발뉴
유들유들 유들뉴들
일일이 일닐이
열여섯 열녀섯
열여덟 열녀덟
스물여섯 스물녀섯
스물여덟 스물녀덟
서른여섯 서른녀섯
서른여덟 서른녀덟
마흔여섯 마흔녀섯
마흔여덟 마흔녀덟
쉰여섯 쉰녀섯
쉰여덟 쉰녀덟
예순여섯 예순녀섯
예순여덟 예순녀덟
일흔여섯 일흔녀섯
일흔여덟 일흔녀덟
여든여섯 여든녀섯
여든여덟 여든녀덟
아흔여섯 아흔녀섯
아흔여덟 아흔녀덟
한일 한닐
남존여비 남존녀비
강남역 강남녁
부산역 부산녁
용산역 용산녁
대전역 대전녁
시청역 시청녁
문법 문뻡
헌법 헌뻡
인기 인끼
사건 사껀
조건 조껀
여건 여껀
용건 용껀
요건 요껀
여권 여꿘
인권 인꿘
주권 주꿘
정권 정꿘
입장권 입장꿘
승차권 승차꿘
내과 내꽈
외과 외꽈
안과 안꽈
치과 치꽈
성과 성꽈
문자 문짜
한자 한짜
장점 장쩜
단점 단쩜
초점 초쩜
이점 이쩜
점수 점쑤
개수 개쑤
물가 물까
평가 평까
대가 대까
정가 정까
고가 고까
가능성 가능썽
필요성 필요썽
중요성 중요썽
정체성 정체썽
안정성 안정썽
위험성 위험썽
효율성 효율썽
다양성 다양썽
신뢰성 신뢰썽
생산성 생산썽
인간성 인간썽
성격 성껵
인격 인껵
영장 영짱
통증 통쯩
염증 염쯩
문고리 문꼬리
눈동자 눈똥자
신바람 신빠람
산새 산쌔
손재주 손째주
길가 길까
물동이 물똥이
발바닥 발빠닥
손바닥 손빠닥
굴속 굴쏙
술잔 술짠
바람결 바람껼
그믐달 그믐딸
초승달 초승딸
아침밥 아침빱
저녁밥 저녁빱
강가 강까
등불 등뿔
창살 창쌀
강줄기 강쭐기
손가락 손까락
발가락 발까락
물고기 물꼬기
산길 산낄
눈길 눈낄
밤길 밤낄
봄비 봄삐
비빔밥 비빔빱
물방울 물빵울
물병 물뼝
술집 술찝
술병 술뼝
빵집 빵찝
안방 안빵
사랑방 사랑빵
잠결 잠껼
발전 발쩐
갈등 갈뜽
일시 일씨
실시 실씨
별도 별또
결석 결썩
출석 출썩
발달 발딸
일주일 일쭈일
일등 일뜽
일단 일딴
절대 절때
실제 실쩨
열심히 열씸히
물질 물찔
";
