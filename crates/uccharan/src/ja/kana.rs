//! Kana to phonemes.
//!
//! A pronunciation in katakana (the dictionary's, with ー for long vowels
//! and ワ エ オ for the particles は へ を) is split into morae, then written
//! in one of three phone sets:
//!
//! * [`compat`]: the espeak-ng `ja` voice's symbols and its stress marks (on
//!   the second-last syllable, and on every other syllable from the first
//!   that is not next to it), found by running espeak-ng as a black box on
//!   kana;
//! * [`improved`]: broad IPA after the standard descriptions (Vance 2008,
//!   *The Sounds of Japanese*; Labrune 2012, *The Phonology of Japanese*;
//!   Wikipedia, Help:IPA/Japanese): moraic nasal by place, geminates,
//!   devoiced high vowels, and the accent nucleus written ꜜ after the
//!   accented mora;
//! * [`kokoro`]: the symbols of misaki's Japanese front end (Apache-2.0),
//!   which Kokoro's Japanese voices were trained on.

/// What a mora is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Consonant (possibly none) and vowel.
    Syl,
    /// The moraic nasal ン.
    N,
    /// The first half of a geminate ッ.
    Q,
    /// ー: the vowel before, held.
    Long,
}

/// One mora.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mora {
    /// Onset: "", k, g, s, sh, z, j, t, ch, ts, d, n, ny, h, hy, f, b, p, m,
    /// y, r, w, ky, gy, by, py, my, ry, v, kw, gw, fy, vy.
    pub cons: &'static str,
    /// a i u e o (0 for N, Q).
    pub vowel: u8,
    /// Kind of mora.
    pub kind: Kind,
    /// The dictionary marks the vowel as devoiced (’).
    pub devoiced: bool,
    /// The vowel came from a small ャ ュ ョ written after リ (the reference
    /// voice says the a of ャ before it).
    pub split: bool,
    /// Written ヲ (never read as the length of the vowel before it).
    pub wo: bool,
    /// The first mora of a word (a `|` before it in the pronunciation).
    pub start: bool,
}

/// Onset and vowel of each katakana letter U+30A0..U+30FF (small letters
/// included: ァ is a, ャ is ya).
const ONSETS: [&str; 21] = [
    "", "k", "g", "s", "z", "sh", "j", "t", "d", "ch", "ts", "n", "h", "b", "p", "f", "m", "y",
    "r", "w", "v",
];
/// (onset index + 1) * 8 + vowel index + 1, 0 for none.
const KATA: [u8; 96] = [
    0, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13, 17, 25, 18, 26, 19, 27, 20, 28, 21, 29, 33, 41, 50,
    58, 35, 43, 36, 44, 37, 45, 65, 73, 82, 58, 0, 91, 43, 68, 76, 69, 77, 97, 98, 99, 100, 101,
    105, 113, 121, 106, 114, 122, 131, 115, 123, 108, 116, 124, 109, 117, 125, 137, 138, 139, 140,
    141, 145, 145, 147, 147, 149, 149, 153, 154, 155, 156, 157, 0, 161, 10, 12, 13, 0, 171, 17, 20,
    0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// Onset and vowel of a katakana letter.
fn base(c: char) -> Option<(&'static str, u8)> {
    let i = (c as u32).checked_sub(0x30a0)? as usize;
    let k = *KATA.get(i).filter(|&&k| k != 0)? as usize;
    Some((ONSETS[k / 8 - 1], b"aiueo"[k % 8 - 1]))
}

fn palatal(cons: &'static str) -> &'static str {
    match cons {
        "k" => "ky",
        "g" => "gy",
        "s" | "sh" => "sh",
        "z" | "j" => "j",
        "t" | "ch" => "ch",
        "n" => "ny",
        "h" => "hy",
        "b" => "by",
        "p" => "py",
        "m" => "my",
        "r" => "ry",
        "f" => "fy",
        "v" => "vy",
        "" => "y",
        c => c,
    }
}

/// The morae of a katakana (or hiragana) pronunciation. Other letters are
/// skipped; ’ marks the vowel before it as devoiced.
pub fn moras(pron: &str) -> Vec<Mora> {
    let cs: Vec<char> = pron.chars().map(super::dict::kata).collect();
    let mut out: Vec<Mora> = Vec::new();
    let mut i = 0;
    let mut start_next = false;
    while i < cs.len() {
        let before = out.len();
        let c = cs[i];
        i += 1;
        let m = |cons, vowel, kind| Mora {
            cons,
            vowel,
            kind,
            devoiced: false,
            split: false,
            wo: false,
            start: false,
        };
        match c {
            'ン' => out.push(m("", 0, Kind::N)),
            'ッ' => out.push(m("", 0, Kind::Q)),
            'ー' | '〜' => {
                if let Some(v) = out.iter().rev().find(|x| x.vowel != 0).map(|x| x.vowel) {
                    out.push(m("", v, Kind::Long));
                }
            }
            '|' => {
                start_next = true;
                continue;
            }
            '’' | '\'' => {
                if let Some(l) = out.last_mut() {
                    l.devoiced = true;
                }
            }
            'ヮ' => out.push(m("w", b'a', Kind::Syl)),
            _ => {
                let Some((cons, v)) = base(c) else {
                    continue;
                };
                let small = cs.get(i).copied();
                let full = !matches!(c, 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ャ' | 'ュ' | 'ョ');
                match small.and_then(|s| base(s).map(|b| (s, b))) {
                    Some((s, (_, sv))) if full && matches!(s, 'ャ' | 'ュ' | 'ョ') => {
                        i += 1;
                        let mut x = m(palatal(cons), sv, Kind::Syl);
                        x.split = cons == "r";
                        out.push(x);
                    }
                    Some((s, (_, sv))) if full && matches!(s, 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ') =>
                    {
                        i += 1;
                        let cons = match (cons, v) {
                            (c, b'i') if !c.is_empty() => palatal(c),
                            ("", b'i') => "y",
                            ("", b'u') => "w",
                            ("k", b'u') => "kw",
                            ("g", b'u') => "gw",
                            (c, _) => c,
                        };
                        out.push(m(cons, sv, Kind::Syl));
                    }
                    _ => {
                        let mut x = m(cons, v, Kind::Syl);
                        x.wo = c == 'ヲ';
                        out.push(x);
                    }
                }
            }
        }
        if out.len() > before {
            out[before].start = std::mem::take(&mut start_next);
        }
    }
    out
}

fn is_vowel_only(m: &Mora) -> bool {
    m.kind == Kind::Syl && m.cons.is_empty()
}

/// True when mora `k` lengthens the vowel before it (ー, or the same vowel
/// written again).
fn merges(ms: &[Mora], k: usize) -> bool {
    if k == 0 {
        return false;
    }
    let (p, m) = (&ms[k - 1], &ms[k]);
    m.kind == Kind::Long
        || (is_vowel_only(m)
            && !m.wo
            && p.vowel == m.vowel
            && p.kind != Kind::N
            && !p.cons.starts_with('y')
            && !(p.cons.len() > 1 && p.cons.ends_with('y')))
}

/// Onset of the reference voice.
fn compat_onset(cons: &str, v: u8) -> &'static str {
    match cons {
        "k" => "k",
        "g" => "ɡ",
        "s" => "s",
        "sh" => "ɕ",
        "z" => "z",
        "j" => "dʑ",
        "t" => "t",
        "ch" => "tɕ",
        "ts" => "ts",
        "d" => "d",
        "n" => "n",
        "ny" => "nʲ",
        "h" if v == b'i' => "ç",
        "h" => "h",
        "hy" => "ç",
        "f" | "fy" => "ɸ",
        "b" => "b",
        "p" => "p",
        "m" => "m",
        "y" => "j",
        "r" => "ɽ",
        "w" => "w",
        "ky" => "kʲ",
        "gy" => "ɡʲ",
        "by" => "bʲ",
        "py" => "pʲ",
        "my" => "mʲ",
        "ry" => "ɽʲ",
        "v" | "vy" => "v",
        "kw" => "k",
        "gw" => "ɡ",
        _ => "",
    }
}

fn compat_vowel(v: u8) -> &'static str {
    match v {
        b'a' => "ä",
        b'i' => "i",
        b'u' => "ɯᵝ",
        b'e' => "e̞",
        b'o' => "o̞",
        _ => "",
    }
}

/// The class of the onset of the next mora, for ン and ッ.
fn next_onset(ms: &[Mora], k: usize) -> Option<&'static str> {
    ms.get(k + 1)
        .filter(|m| m.kind == Kind::Syl)
        .map(|m| m.cons)
}

/// One word in the reference voice's symbols, with its stress marks.
pub fn compat(ms: &[Mora]) -> String {
    // Pieces: (text, is a syllable nucleus start).
    let mut pieces: Vec<(String, bool)> = Vec::new();
    for (k, m) in ms.iter().enumerate() {
        match m.kind {
            Kind::N => {
                let s = match next_onset(ms, k) {
                    None if k + 1 == ms.len() => "ɴ",
                    Some("k" | "g" | "ky" | "gy" | "kw" | "gw") => "ŋ",
                    Some("t" | "d" | "ts" | "ch" | "r" | "ry" | "n" | "ny") => "n",
                    Some("m" | "my") => "m",
                    _ if ms.get(k + 1).is_some_and(|x| x.kind == Kind::N) => "ɴ",
                    _ => "ũ",
                };
                pieces.push((s.to_string(), s == "ũ"));
            }
            Kind::Q => {
                let s = match next_onset(ms, k) {
                    Some("k" | "ky" | "kw") => "k",
                    Some("g" | "gy" | "gw") => "ɡ",
                    Some("s" | "z") => "s",
                    Some("sh" | "j") => "ɕ",
                    Some("t" | "ch" | "ts") => "t",
                    Some("d") => "d",
                    Some("n" | "ny") => "n",
                    Some("h" | "hy") => "h",
                    Some("f" | "fy") => "p",
                    Some("p") if ms[k + 1].vowel == b'u' => "p",
                    Some("p" | "py") => "h",
                    Some("b" | "by") => "b",
                    Some("m" | "my") => "m",
                    Some("r" | "ry") => "r",
                    _ => "ʔ",
                };
                pieces.push((s.to_string(), false));
            }
            Kind::Long | Kind::Syl if merges(ms, k) => {
                let s = if m.vowel == b'i' {
                    "ː"
                } else {
                    compat_vowel(m.vowel)
                };
                pieces.push((s.to_string(), false));
            }
            _ => {
                let on = compat_onset(m.cons, m.vowel);
                if m.split {
                    pieces.push((on.to_string(), false));
                    pieces.push(("ä".to_string(), true));
                    let v = if m.vowel == b'a' {
                        "ä"
                    } else {
                        compat_vowel(m.vowel)
                    };
                    pieces.push((v.to_string(), m.vowel != b'a'));
                } else {
                    pieces.push((on.to_string(), false));
                    pieces.push((compat_vowel(m.vowel).to_string(), true));
                }
            }
        }
    }
    let nuclei: Vec<usize> = (0..pieces.len()).filter(|&i| pieces[i].1).collect();
    let mut marks = vec![None; pieces.len()];
    if let Some(&primary) = nuclei
        .len()
        .checked_sub(2)
        .map_or(nuclei.first(), |i| nuclei.get(i))
    {
        let p = nuclei.iter().position(|&x| x == primary).unwrap_or(0);
        marks[primary] = Some('ˈ');
        for (k, &n) in nuclei.iter().enumerate().take(p) {
            if k % 2 == 0 && k + 1 != p {
                marks[n] = Some('ˌ');
            }
        }
    }
    let mut out = String::new();
    for (i, (s, _)) in pieces.iter().enumerate() {
        if let Some(c) = marks[i] {
            out.push(c);
        }
        out.push_str(s);
    }
    out
}

fn voiceless(cons: &str) -> bool {
    matches!(
        cons,
        "k" | "s" | "sh" | "t" | "ch" | "ts" | "h" | "hy" | "f" | "fy" | "p" | "ky" | "py" | "kw"
    )
}

/// Onset in broad IPA. `strong`: after ン or ッ or at the start of a
/// phrase, where ざ じ are affricates.
fn ipa_onset(cons: &str, v: u8, strong: bool) -> &'static str {
    match cons {
        "k" => "k",
        "g" => "ɡ",
        "s" => "s",
        "sh" => "ɕ",
        "z" if strong => "dz",
        "z" => "z",
        "j" if strong => "dʑ",
        "j" => "ʑ",
        "t" => "t",
        "ch" => "tɕ",
        "ts" => "ts",
        "d" => "d",
        "n" if v == b'i' => "ɲ",
        "n" => "n",
        "ny" => "ɲ",
        "h" if v == b'i' => "ç",
        "h" => "h",
        "hy" => "ç",
        "f" => "ɸ",
        "fy" => "ɸʲ",
        "b" => "b",
        "p" => "p",
        "m" => "m",
        "y" => "j",
        "r" => "ɾ",
        "w" => "ɰ",
        "ky" => "kʲ",
        "gy" => "ɡʲ",
        "by" => "bʲ",
        "py" => "pʲ",
        "my" => "mʲ",
        "ry" => "ɾʲ",
        "v" => "v",
        "vy" => "vʲ",
        "kw" => "kʷ",
        "gw" => "ɡʷ",
        _ => "",
    }
}

fn ipa_vowel(v: u8) -> &'static str {
    match v {
        b'a' => "a",
        b'i' => "i",
        b'u' => "ɯ",
        b'e' => "e",
        b'o' => "o",
        _ => "",
    }
}

/// One accent phrase in broad IPA. `accent`: the mora after which the
/// pitch falls (1-based; 0 or `None`: no fall in the phrase); `last`: the
/// phrase ends a clause (a devoiced す of です, ます is said so there).
pub fn improved(ms: &[Mora], accent: Option<usize>, last: bool) -> String {
    let mut out = String::new();
    let mut devoiced_prev = false;
    for (k, m) in ms.iter().enumerate() {
        let strong = k == 0 || matches!(ms[k - 1].kind, Kind::N | Kind::Q);
        match m.kind {
            Kind::N => {
                out.push_str(match next_onset(ms, k) {
                    None if k + 1 == ms.len() => "ɴ",
                    Some("p" | "b" | "m" | "py" | "by" | "my") => "m",
                    Some("k" | "g" | "ky" | "gy" | "kw" | "gw") => "ŋ",
                    Some("ny" | "ch" | "j") => "ɲ",
                    Some("n") if ms[k + 1].vowel == b'i' => "ɲ",
                    Some("t" | "d" | "ts" | "n" | "r" | "ry" | "z") => "n",
                    _ => "ɰ̃",
                });
                devoiced_prev = false;
            }
            Kind::Q => {
                let next = ms.get(k + 1).filter(|x| x.kind == Kind::Syl);
                match next {
                    Some(n) if !n.cons.is_empty() && !matches!(n.cons, "y" | "w") => {
                        let on = ipa_onset(n.cons, n.vowel, true);
                        // The closure of an affricate or palatalised stop.
                        let first: String = match on {
                            "ts" | "tɕ" => "t".to_string(),
                            "dz" | "dʑ" => "d".to_string(),
                            o => o.chars().next().map(String::from).unwrap_or_default(),
                        };
                        out.push_str(&first);
                    }
                    _ => out.push('ʔ'),
                }
                devoiced_prev = false;
            }
            Kind::Long => out.push('ː'),
            Kind::Syl => {
                if merges(ms, k) && !m.start {
                    out.push('ː');
                } else {
                    out.push_str(ipa_onset(m.cons, m.vowel, strong));
                    out.push_str(ipa_vowel(m.vowel));
                    // High vowels between voiceless consonants, or after one
                    // at the end of a clause (です, ます), lose their voice.
                    let high = matches!(m.vowel, b'i' | b'u');
                    let next = ms.get(k + 1);
                    let before_voiceless = match next {
                        Some(n) if n.kind == Kind::Syl && !(merges(ms, k + 1) && !n.start) => {
                            voiceless(n.cons)
                        }
                        Some(n) if n.kind == Kind::Q => true,
                        None => last && m.devoiced,
                        _ => false,
                    };
                    let accented = accent.is_some_and(|a| a == k + 1);
                    if high && voiceless(m.cons) && before_voiceless && !devoiced_prev && !accented
                    {
                        out.push('\u{325}');
                        devoiced_prev = true;
                    } else {
                        devoiced_prev = false;
                    }
                }
            }
        }
        if accent.is_some_and(|a| a > 0 && a == k + 1) && k + 1 < ms.len() {
            out.push('ꜜ');
        }
    }
    out
}

/// misaki's symbols for a mora's onset and vowel.
fn kokoro_syl(cons: &str, v: u8, out: &mut String) {
    let i = v == b'i';
    // (onset, u is said ɨ after it)
    let (on, central) = match cons {
        "k" if i => ("kʲ", false),
        "g" if i => ("ɡʲ", false),
        "k" => ("k", false),
        "g" => ("ɡ", false),
        "s" => ("s", true),
        "z" if v == b'u' => ("z", true),
        "z" => ("ʣ", false),
        "sh" => ("ɕ", true),
        "j" => ("ʥ", true),
        "ch" => ("ʨ", true),
        "ts" if i => ("ʦʲ", false),
        "ts" => ("ʦ", true),
        "t" if i => ("tʲ", false),
        "d" if i => ("dʲ", false),
        "t" => ("t", false),
        "d" => ("d", false),
        "n" if i => ("ɲ", false),
        "n" => ("n", false),
        "ny" => ("ɲ", true),
        "h" if i => ("ç", false),
        "h" => ("h", false),
        "hy" => ("ç", true),
        "f" if i => ("ɸʲ", false),
        "f" => ("ɸ", false),
        "fy" => ("ɸʲ", true),
        "b" if i => ("bʲ", false),
        "p" if i => ("pʲ", false),
        "m" if i => ("mʲ", false),
        "r" if i => ("ɾʲ", false),
        "v" if i => ("vʲ", false),
        "b" => ("b", false),
        "p" => ("p", false),
        "m" => ("m", false),
        "r" => ("ɾ", false),
        "v" => ("v", false),
        "y" => ("j", false),
        "w" => ("β", false),
        "ky" => ("kʲ", true),
        "gy" => ("ɡʲ", true),
        "by" | "vy" => ("bʲ", true),
        "py" => ("pʲ", true),
        "my" => ("mʲ", true),
        "ry" => ("ɾʲ", true),
        "kw" => ("kᵝ", false),
        "gw" => ("ɡᵝ", false),
        _ => ("", false),
    };
    out.push_str(on);
    out.push_str(match v {
        b'a' => "a",
        b'i' => "i",
        b'u' if central => "ɨ",
        b'u' => "ɯ",
        b'e' => "e",
        b'o' => "o",
        _ => "",
    });
}

/// One word in misaki's symbols (its Japanese front end, `cutlet` mode).
pub fn kokoro(ms: &[Mora]) -> String {
    let mut out = String::new();
    for (k, m) in ms.iter().enumerate() {
        match m.kind {
            Kind::Q => out.push('ʔ'),
            Kind::Long => out.push('ː'),
            Kind::N => {
                let mut next = String::new();
                if let Some(x) = ms.get(k + 1).filter(|x| x.kind == Kind::Syl) {
                    kokoro_syl(x.cons, x.vowel, &mut next);
                }
                let first = next.chars().next();
                out.push(match first {
                    Some('m' | 'p' | 'b') => 'm',
                    Some('k' | 'ɡ') => 'ŋ',
                    Some('ɲ' | 'ʨ' | 'ʥ') => 'ɲ',
                    Some('n' | 't' | 'd' | 'ɾ' | 'z') => 'n',
                    _ => 'ɴ',
                });
            }
            Kind::Syl => kokoro_syl(m.cons, m.vowel, &mut out),
        }
    }
    out
}

/// Number of morae (for the accent).
pub fn count(ms: &[Mora]) -> usize {
    ms.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_voice_shapes() {
        for (k, want) in [
            ("トーキョー", "tˈo̞o̞kʲo̞o̞"),
            ("ガッコー", "ɡˈäkko̞o̞"),
            ("センセー", "se̞ˈũse̞e̞"),
            ("シンブン", "ɕiˈũbɯᵝɴ"),
            ("テンキ", "tˈe̞ŋki"),
            ("アリガトーゴザイマス", "ˌäɽiɡˌäto̞o̞ɡˌo̞zäimˈäsɯᵝ"),
            ("コンニチワ", "kˌo̞nnitɕˈiwä"),
            ("サンカクケーサン", "sˌäŋkäkɯᵝkˈe̞e̞säɴ"),
            ("チーサイ", "tɕiːsˈäi"),
            ("オカーサン", "o̞kˈääsäɴ"),
            ("アッパ", "ˈähpä"),
            ("キョ", "kʲˈo̞"),
        ] {
            assert_eq!(compat(&moras(k)), want, "{k}");
        }
    }

    #[test]
    fn broad_ipa() {
        assert_eq!(improved(&moras("シンブン"), None, false), "ɕimbɯɴ");
        assert_eq!(improved(&moras("デス’"), None, true), "desɯ̥");
        assert_eq!(improved(&moras("キシャ"), None, false), "ki̥ɕa");
        assert_eq!(improved(&moras("ガッコー"), None, false), "ɡakkoː");
        assert_eq!(improved(&moras("ハシ"), Some(1), false), "haꜜɕi");
        assert_eq!(improved(&moras("ホンヤ"), None, false), "hoɰ̃ja");
    }

    #[test]
    fn misaki_symbols() {
        assert_eq!(kokoro(&moras("キョー")), "kʲoː");
        assert_eq!(kokoro(&moras("シンブン")), "ɕimbɯɴ");
        assert_eq!(kokoro(&moras("ザッシ")), "ʣaʔɕi");
        assert_eq!(kokoro(&moras("ワタシ")), "βataɕi");
    }
}
