//! Pinyin syllables to IPA.
//!
//! Improved mode: initials and finals as in the descriptions of Standard
//! Mandarin phonology (Duanmu, *The Phonology of Standard Chinese*, 2007;
//! Lin, *The Sounds of Chinese*, 2007; Wikipedia's Help:IPA/Mandarin),
//! glides written j w ɥ, the apical vowels ɹ̩ (after z c s) and ɻ̩ (after zh
//! ch sh r), and the tone after each syllable in Chao tone letters: ˥ (55),
//! ˧˥ (35), ˨˩˦ (214; ˨˩ before another syllable of the phrase), ˥˩ (51);
//! the neutral tone has none.
//!
//! Compatible mode reads characters with the pack's table of the reference
//! voice's readings; the rendering here is only for what that table lacks,
//! in the same symbols (written from comparing outputs, not from the
//! reference's rules).

const INITIALS: [&str; 23] = [
    "zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r",
    "z", "c", "s", "y", "w",
];

/// Split a syllable into initial and final (`y` and `w` spellings and ü
/// after j q x are written out: `yue` → ("", "üe"), `ju` → ("j", "ü")).
pub fn split(syl: &str) -> (&str, String) {
    let ini = INITIALS
        .iter()
        .find(|i| syl.starts_with(**i))
        .copied()
        .unwrap_or("");
    let fin = &syl[ini.len()..];
    let fin = match ini {
        "y" => match fin {
            "i" | "in" | "ing" => fin.to_string(),
            "u" | "ue" | "uan" | "un" => format!("ü{}", &fin[1..]),
            "ou" => "iu".to_string(),
            _ => format!("i{fin}"),
        },
        "w" => match fin {
            "u" => "u".to_string(),
            "ei" => "ui".to_string(),
            "en" => "un".to_string(),
            _ => format!("u{fin}"),
        },
        "j" | "q" | "x" if fin.starts_with('u') => format!("ü{}", &fin[1..]),
        _ => fin.replace('v', "ü"),
    };
    let ini = if matches!(ini, "y" | "w") { "" } else { ini };
    (ini, fin)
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
        "h" => "x",
        "j" => "tɕ",
        "q" => "tɕʰ",
        "x" => "ɕ",
        "zh" => "ʈʂ",
        "ch" => "ʈʂʰ",
        "sh" => "ʂ",
        "r" => "ʐ",
        "z" => "ts",
        "c" => "tsʰ",
        "s" => "s",
        _ => "",
    }
}

fn final_ipa(ini: &str, fin: &str) -> &'static str {
    match fin {
        "a" => "a",
        "o" if matches!(ini, "b" | "p" | "m" | "f") => "wo",
        "o" => "o",
        "e" => "ɤ",
        "ê" => "ɛ",
        "ai" => "ai",
        "ei" => "ei",
        "ao" => "au",
        "ou" => "ou",
        "an" => "an",
        "en" => "ən",
        "ang" => "aŋ",
        "eng" => "əŋ",
        "ong" => "ʊŋ",
        "er" => "ɚ",
        "i" if matches!(ini, "z" | "c" | "s") => "ɹ̩",
        "i" if matches!(ini, "zh" | "ch" | "sh" | "r") => "ɻ̩",
        "i" => "i",
        "ia" => "ja",
        "ie" => "jɛ",
        "iao" => "jau",
        "iu" | "iou" => "jou",
        "ian" => "jɛn",
        "in" => "in",
        "iang" => "jaŋ",
        "ing" => "iŋ",
        "iong" => "jʊŋ",
        "u" => "u",
        "ua" => "wa",
        "uo" => "wo",
        "uai" => "wai",
        "ui" | "uei" => "wei",
        "uan" => "wan",
        "un" | "uen" => "wən",
        "uang" => "waŋ",
        "ueng" => "wəŋ",
        "ü" => "y",
        "üe" => "ɥɛ",
        "üan" => "ɥɛn",
        "ün" => "yn",
        "m" => "m̩",
        "n" => "n̩",
        "ng" => "ŋ̍",
        _ => "",
    }
}

/// The final of an erhua syllable (the final r-coloured).
fn erhua_final(ini: &str, fin: &str) -> String {
    let f = match fin {
        "ai" | "an" => "ɐɚ",
        "ian" => "jɐɚ",
        "uai" | "uan" => "wɐɚ",
        "üan" => "ɥɐɚ",
        "ei" | "en" => "əɚ",
        "ui" | "un" => "wəɚ",
        "in" => "jəɚ",
        "ün" => "ɥəɚ",
        "i" if matches!(ini, "z" | "c" | "s" | "zh" | "ch" | "sh" | "r") => "əɚ",
        "i" => "jəɚ",
        "ü" => "ɥəɚ",
        "ang" => "ɑ̃ɚ",
        "iang" => "jɑ̃ɚ",
        "uang" => "wɑ̃ɚ",
        "eng" => "ɤ̃ɚ",
        "ing" => "jɤ̃ɚ",
        "ong" => "ʊ̃ɚ",
        "iong" => "jʊ̃ɚ",
        "er" => "ɚ",
        _ => return format!("{}ɚ", final_ipa(ini, fin)),
    };
    f.to_string()
}

/// Chao tone letters of a tone; `half` gives the half third tone.
pub fn tone_letters(tone: u8, half: bool) -> &'static str {
    match tone {
        1 => "˥",
        2 => "˧˥",
        3 if half => "˨˩",
        3 => "˨˩˦",
        4 => "˥˩",
        _ => "",
    }
}

/// One syllable in improved-mode IPA, with its tone letters.
pub fn ipa(syl: &str, tone: u8, erhua: bool, half: bool, out: &mut String) {
    let (ini, fin) = split(syl);
    out.push_str(initial_ipa(ini));
    if erhua {
        out.push_str(&erhua_final(ini, &fin));
    } else {
        out.push_str(final_ipa(ini, &fin));
    }
    out.push_str(tone_letters(tone, half));
}

/// The reference voice's tone symbols (tones 1 and 4 alike).
pub fn espeak_tone(tone: u8) -> char {
    match tone {
        1 | 4 => '5',
        2 => 'ɜ',
        3 => '2',
        _ => '1',
    }
}

/// One syllable in the reference voice's symbols, stressed: initial, `ˈ`,
/// the vowels, the tone symbol, the nasal coda.
pub fn espeak(syl: &str, tone: u8) -> String {
    let (ini, fin) = split(syl);
    let i = match ini {
        "b" => "p",
        "p" => "ph",
        "d" => "t",
        "t" => "th",
        "g" => "k",
        "k" => "kh",
        "h" => "χ",
        "j" => "tɕ",
        "q" => "tɕh",
        "x" => "ɕ",
        "zh" => "ts.",
        "ch" => "ts.h",
        "sh" => "s.",
        "r" => "ʐ",
        "z" => "ts",
        "c" => "tsh",
        x => x,
    };
    let y = syl.starts_with('y');
    let w = syl.starts_with('w');
    // (glide before the stress mark, vowels, coda)
    let (g, v, c): (&str, &str, &str) = match fin.as_str() {
        "a" => ("", "ɑ", ""),
        "o" => ("", "o", ""),
        "e" => ("", "o-", ""),
        "ai" => ("", "ai", ""),
        "ei" => ("", "ei", ""),
        "ao" => ("", "ɑu", ""),
        "ou" => ("", "ou", ""),
        "an" => ("", "a", "n"),
        "en" => ("", "ə", "n"),
        "ang" => ("", "ɑ", "ŋ"),
        "eng" => ("", "ə", "ŋ"),
        "ong" => ("", "onɡ", ""),
        "er" => ("", "ər", ""),
        "i" if matches!(ini, "z" | "c" | "s") => ("", "i̪", ""),
        "i" if matches!(ini, "zh" | "ch" | "sh" | "r") => ("", "i.", ""),
        "i" => ("", "i", ""),
        "ia" => ("", "iɑ", ""),
        "ie" => ("", "iɛ", ""),
        "iao" => ("j", "ɑu", ""),
        "iu" => ("", "iou", ""),
        "ian" => ("", "iɛ", "n"),
        "in" => ("", "i", "n"),
        "iang" => ("", "iɑ", "ŋ"),
        "ing" => ("", "i", "ŋ"),
        "iong" => ("", "onɡ", ""),
        "u" => ("", "u", ""),
        "ua" => ("w", "ɑ", ""),
        "uo" if ini == "sh" || w => ("w", "o", ""),
        "uo" => ("", "uo", ""),
        "uai" => ("", "uai", ""),
        "ui" if ini == "sh" || w => ("w", "ei", ""),
        "ui" => ("", "uei", ""),
        "uan" if matches!(ini, "g" | "k") => ("w", "a", "n"),
        "uan" if w => ("w", "ɑ", "n"),
        "uan" => ("", "ua", "n"),
        "un" if matches!(ini, "h" | "k" | "t") || w => ("w", "uə", "n"),
        "un" => ("", "uə", "n"),
        "uang" => ("w", "ɑ", "ŋ"),
        "ueng" => ("w", "uə", "ŋ"),
        "ü" => ("", "y", ""),
        "üe" => ("", "yɛ", ""),
        "üan" => ("", "yæ", "n"),
        "ün" => ("", "yə", "n"),
        _ => ("", "ə", ""),
    };
    let lead = if y && !matches!(fin.as_str(), "iao") {
        "j"
    } else {
        ""
    };
    let g = if w && g.is_empty() { "w" } else { g };
    let mut s = String::new();
    s.push_str(i);
    s.push_str(lead);
    s.push_str(g);
    s.push('ˈ');
    s.push_str(v);
    s.push(espeak_tone(tone));
    s.push_str(c);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(s: &str, t: u8) -> String {
        let mut o = String::new();
        ipa(s, t, false, false, &mut o);
        o
    }

    #[test]
    fn finals() {
        assert_eq!(one("zhang", 3), "ʈʂaŋ˨˩˦");
        assert_eq!(one("xue", 2), "ɕɥɛ˧˥");
        assert_eq!(one("yuan", 2), "ɥɛn˧˥");
        assert_eq!(one("shi", 4), "ʂɻ̩˥˩");
        assert_eq!(one("si", 1), "sɹ̩˥");
        assert_eq!(one("wen", 4), "wən˥˩");
        assert_eq!(one("you", 3), "jou˨˩˦");
        assert_eq!(one("de", 5), "tɤ");
        assert_eq!(espeak("zhong", 1), "ts.ˈonɡ5");
        assert_eq!(espeak("xian", 1), "ɕˈiɛ5n");
        assert_eq!(espeak("biao", 3), "pjˈɑu2");
        assert_eq!(espeak("yan", 1), "jˈiɛ5n");
        assert_eq!(espeak("guan", 1), "kwˈa5n");
    }
}
