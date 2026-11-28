//! Jyutping syllables to IPA (Cantonese).
//!
//! Improved mode: initials and finals as in the descriptions of Hong Kong
//! Cantonese phonology (Matthews and Yip, *Cantonese: A Comprehensive
//! Grammar*, 2nd ed. 2011; Bauer and Benedict, *Modern Cantonese Phonology*,
//! 1997; the Linguistic Society of Hong Kong's Jyutping scheme; Wikipedia's
//! Help:IPA/Cantonese and "Cantonese phonology"): long aː against short ɐ,
//! the allophones ɪŋ ɪk̚ and ʊŋ ʊk̚, unreleased final stops p̚ t̚ k̚, the
//! syllabic nasals m̩ ŋ̍, and the tone after each syllable in Chao tone
//! letters: ˥ (55), ˧˥ (35), ˧ (33), ˨˩ (21), ˩˧ (13), ˨ (22). The nine
//! traditional tones are these six: a checked syllable (final -p -t -k)
//! carries the upper, middle or lower entering tone as tone 1, 3 or 6.
//!
//! Compatible mode reads characters with the pack's table of the reference
//! voice's readings; the rendering here is only for what that table lacks,
//! in the same symbols (found by comparing outputs, not from the
//! reference's rules or data).

const INITIALS: [&str; 19] = [
    "ng", "gw", "kw", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "w", "z", "c", "s",
    "j",
];

/// Split a syllable (without tone) into initial and final.
pub fn split(syl: &str) -> (&str, &str) {
    if matches!(syl, "m" | "ng") {
        return ("", syl);
    }
    let ini = INITIALS
        .iter()
        .find(|i| syl.starts_with(**i) && syl.len() > i.len())
        .copied()
        .unwrap_or("");
    (ini, &syl[ini.len()..])
}

fn initial_ipa(ini: &str) -> &'static str {
    match ini {
        "b" => "p",
        "p" => "pʰ",
        "m" => "m",
        "f" => "f",
        "d" => "t",
        "t" => "tʰ",
        "n" => "n",
        "l" => "l",
        "g" => "k",
        "k" => "kʰ",
        "ng" => "ŋ",
        "h" => "h",
        "gw" => "kʷ",
        "kw" => "kʷʰ",
        "w" => "w",
        "z" => "ts",
        "c" => "tsʰ",
        "s" => "s",
        "j" => "j",
        _ => "",
    }
}

/// The final in IPA: nucleus, then coda.
fn final_ipa(fin: &str, out: &mut String) {
    let (nuc, coda) = match fin {
        "m" => return out.push_str("m̩"),
        "ng" => return out.push_str("ŋ̍"),
        "ing" => return out.push_str("ɪŋ"),
        "ik" => return out.push_str("ɪk̚"),
        "ung" => return out.push_str("ʊŋ"),
        "uk" => return out.push_str("ʊk̚"),
        "oi" => return out.push_str("ɔːy"),
        "ui" => return out.push_str("uːy"),
        "eoi" => return out.push_str("ɵy"),
        "ou" => return out.push_str("ou"),
        "ei" => return out.push_str("ei"),
        _ => {
            let k = ["aa", "oe", "eo", "yu", "a", "e", "i", "o", "u"]
                .iter()
                .find(|v| fin.starts_with(**v))
                .map_or(0, |v| v.len());
            (&fin[..k], &fin[k..])
        }
    };
    out.push_str(match nuc {
        "aa" => "aː",
        "a" => "ɐ",
        "e" => "ɛː",
        "i" => "iː",
        "o" => "ɔː",
        "u" => "uː",
        "oe" => "œː",
        "eo" => "ɵ",
        "yu" => "yː",
        _ => "",
    });
    out.push_str(match coda {
        "i" => "i",
        "u" => "u",
        "m" => "m",
        "n" => "n",
        "ng" => "ŋ",
        "p" => "p̚",
        "t" => "t̚",
        "k" => "k̚",
        _ => "",
    });
}

/// Chao tone letters of a tone (a checked syllable's entering tone is the
/// level tone of its register).
pub fn tone_letters(tone: u8) -> &'static str {
    match tone {
        1 => "˥",
        2 => "˧˥",
        3 => "˧",
        4 => "˨˩",
        5 => "˩˧",
        6 => "˨",
        _ => "",
    }
}

/// One syllable in improved-mode IPA, with its tone letters.
pub fn ipa(syl: &str, tone: u8, out: &mut String) {
    let (ini, fin) = split(syl);
    out.push_str(initial_ipa(ini));
    final_ipa(fin, out);
    out.push_str(tone_letters(tone));
}

/// The reference voice's tone symbol.
pub fn espeak_tone(tone: u8) -> char {
    match tone {
        3 => 'ɜ',
        1..=6 => (b'0' + tone) as char,
        _ => '1',
    }
}

/// One syllable in the reference voice's symbols, stressed: initial, `ˈ`,
/// the vowels (with a final ng or glide), the tone symbol, a final m n p t k.
pub fn espeak(syl: &str, tone: u8) -> String {
    let (ini, fin) = split(syl);
    let mut s = String::new();
    s.push_str(match ini {
        "g" => "ɡ",
        "gw" => "ɡw",
        "ng" => "ŋ",
        x => x,
    });
    s.push('ˈ');
    let (body, coda) = match fin.as_bytes().last() {
        Some(b'm' | b'n' | b'p' | b't' | b'k') if fin.len() > 1 && !fin.ends_with("ng") => {
            fin.split_at(fin.len() - 1)
        }
        _ => (fin, ""),
    };
    s.push_str(&body.replace("ng", "nɡ").replace('g', "ɡ"));
    s.push(espeak_tone(tone));
    s.push_str(coda);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(s: &str, t: u8) -> String {
        let mut o = String::new();
        ipa(s, t, &mut o);
        o
    }

    #[test]
    fn finals() {
        assert_eq!(one("gwong", 2), "kʷɔːŋ˧˥");
        assert_eq!(one("dung", 1), "tʊŋ˥");
        assert_eq!(one("jat", 1), "jɐt̚˥");
        assert_eq!(one("baat", 3), "paːt̚˧");
        assert_eq!(one("sik", 6), "sɪk̚˨");
        assert_eq!(one("heoi", 3), "hɵy˧");
        assert_eq!(one("hoeng", 1), "hœːŋ˥");
        assert_eq!(one("jyun", 4), "jyːn˨˩");
        assert_eq!(one("m", 4), "m̩˨˩");
        assert_eq!(one("ng", 5), "ŋ̍˩˧");
        assert_eq!(one("ngo", 5), "ŋɔː˩˧");
        assert_eq!(one("seon", 3), "sɵn˧");
        assert_eq!(one("zi", 2), "tsiː˧˥");
        assert_eq!(one("kwai", 4), "kʷʰɐi˨˩");
        assert_eq!(espeak("jat", 1), "jˈa1t");
        assert_eq!(espeak("hoeng", 1), "hˈoenɡ1");
        assert_eq!(espeak("gwo", 3), "ɡwˈoɜ");
        assert_eq!(espeak("saam", 1), "sˈaa1m");
        assert_eq!(espeak("ngo", 5), "ŋˈo5");
    }
}
