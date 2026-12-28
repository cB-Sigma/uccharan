//! Bengali and Nepali as they are spoken (improved mode).
//!
//! The spelling of these languages does not say whether a consonant's
//! inherent vowel is read, or (in Bengali) which vowel it is: আপনি *apni*,
//! চলবে *cholbe*, नमस्ते *namaste*. Compatible mode guesses like the reference
//! voice. Improved mode asks a small letter-to-sound model with a list of
//! the words it misses, both made from Google's pronunciation dictionaries
//! (CC BY 4.0; `tools/lexgen/src/spoken.rs`, `bn.ucd` and `ne.ucd` here).
//!
//! The model does not read the letters as written but the units of
//! [`Reader::units`]: conjuncts are resolved, and a consonant without a vowel
//! sign is followed by a unit for its inherent vowel, whose reading is the
//! question.

use crate::data::Data;
use std::sync::OnceLock;

/// The inherent vowel of the consonant before it.
pub const INHERENT: char = 'A';
/// A written virama that joins nothing: no vowel here.
pub const SILENT: char = '_';

/// A language read this way.
pub struct Reader {
    /// Language tag.
    pub tag: &'static str,
    /// First code point of the script's block. The Indic blocks put the
    /// same letter at the same place.
    block: u32,
    /// Every unit; its place in the list gives the model's code for it.
    units: &'static str,
    /// Letters that have a unit of their own as the second member of a
    /// conjunct (Bengali ya-phala, ba-phala, ma-phala).
    second: &'static [(char, char)],
    /// Endings that are written onto a word and leave its reading as it is.
    endings: &'static [(&'static str, &'static str)],
    /// The vowels of the readings.
    vowels: &'static [char],
    file: &'static [u8],
    data: OnceLock<Option<Data>>,
}

/// Bengali. Y, B and M are য, ব and ম after a hasanta.
pub static BENGALI: Reader = Reader {
    tag: "bn",
    block: 0x980,
    units: "A_YBMকখগঘঙচছজঝঞটঠডঢণতথদধনপফবভমযরলশষসহ\u{9dc}\u{9dd}\u{9df}\u{9ce}\
অআইঈউঊঋএঐওঔ\u{9be}\u{9bf}\u{9c0}\u{9c1}\u{9c2}\u{9c3}\u{9c7}\u{9c8}\u{9cb}\u{9cc}\u{982}\u{983}\u{981}",
    second: &[('য', 'Y'), ('ব', 'B'), ('ম', 'M')],
    endings: &[
        ("গুলোর", "ɡuloɾ"),
        ("গুলোকে", "ɡuloke"),
        ("গুলো", "ɡulo"),
        ("গুলি", "ɡuli"),
        ("দেরকে", "deɾke"),
        ("দের", "deɾ"),
        ("টির", "ʈiɾ"),
        ("টিকে", "ʈike"),
        ("টিতে", "ʈite"),
        ("টার", "ʈaɾ"),
        ("টাকে", "ʈake"),
        ("টি", "ʈi"),
        ("টা", "ʈa"),
        ("কে", "ke"),
        ("তে", "te"),
        ("রা", "ɾa"),
    ],
    vowels: &['a', 'e', 'i', 'o', 'u', 'ɔ', 'æ'],
    file: include_bytes!("bn.ucd"),
    data: OnceLock::new(),
};

/// Nepali.
pub static NEPALI: Reader = Reader {
    tag: "ne",
    block: 0x900,
    units: "A_कखगघङचछजझञटठडढणतथदधनपफबभमयरलवशषसहळ\u{95c}\u{95d}\
अआइईउऊऋएऐओऔऍऑ\u{93e}\u{93f}\u{940}\u{941}\u{942}\u{943}\u{947}\u{948}\u{94b}\u{94c}\u{945}\u{949}\u{902}\u{903}\u{901}",
    second: &[],
    endings: &[
        ("हरूको", "hʌɾuko"),
        ("हरुको", "hʌɾuko"),
        ("हरूले", "hʌɾule"),
        ("हरुले", "hʌɾule"),
        ("हरूलाई", "hʌɾulaːj"),
        ("हरुलाई", "hʌɾulaːj"),
        ("हरूमा", "hʌɾumaː"),
        ("हरुमा", "hʌɾumaː"),
        ("हरू", "hʌɾu"),
        ("हरु", "hʌɾu"),
        ("लाई", "laːj"),
        ("बाट", "baːʈʌ"),
        ("सँग", "sʌ\u{303}ɡʌ"),
        ("को", "ko"),
        ("का", "kaː"),
        ("की", "ki"),
        ("ले", "le"),
        ("मा", "maː"),
    ],
    vowels: &['a', 'e', 'i', 'o', 'u', 'ʌ'],
    file: include_bytes!("ne.ucd"),
    data: OnceLock::new(),
};

impl std::fmt::Debug for Reader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Reader({})", self.tag)
    }
}

/// The reader of a language, by its tag.
pub fn reader(tag: &str) -> Option<&'static Reader> {
    [&BENGALI, &NEPALI].into_iter().find(|r| r.tag == tag)
}

impl Reader {
    /// The place of a letter in its block (the Devanagari one).
    fn place(&self, c: char) -> u32 {
        (c as u32).wrapping_sub(self.block)
    }

    /// True for the consonant letters.
    pub fn is_consonant(&self, c: char) -> bool {
        matches!(self.place(c), 0x15..=0x39 | 0x58..=0x5f)
    }

    /// True for the vowel signs.
    pub fn is_sign(&self, c: char) -> bool {
        matches!(self.place(c), 0x3e..=0x4c)
    }

    /// True for the sign that nasalises the vowel before it (chandrabindu).
    pub fn is_nasal_sign(&self, c: char) -> bool {
        self.place(c) == 1
    }

    fn is_virama(&self, c: char) -> bool {
        self.place(c) == 0x4d
    }

    /// The units of a word, or `None` when it has a sign this reader does
    /// not know.
    pub fn units(&self, word: &str) -> Option<Vec<char>> {
        // One code point per letter: ড়, ঢ়, য় and the two-part vowel signs.
        let mut cs: Vec<char> = Vec::with_capacity(word.len() / 3);
        for c in word.chars() {
            let before = cs.last().map(|&p| self.place(p));
            let joined = match (before, self.place(c)) {
                (Some(0x21), 0x3c) => 0x5c,
                (Some(0x22), 0x3c) => 0x5d,
                (Some(0x2f), 0x3c) => 0x5f,
                (Some(0x47), 0x3e) if self.block == 0x980 => 0x4b,
                (Some(0x47), 0x57) if self.block == 0x980 => 0x4c,
                _ => {
                    cs.push(c);
                    continue;
                }
            };
            cs.pop();
            cs.extend(char::from_u32(self.block + joined));
        }
        let mut out = Vec::with_capacity(cs.len() * 2);
        let mut conjunct = false;
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            i += 1;
            if matches!(c, '\u{200c}' | '\u{200d}') {
                continue;
            }
            let own = self.second.iter().find(|x| conjunct && x.0 == c);
            let unit = own.map_or(c, |x| x.1);
            if c.is_ascii() || !self.units.contains(unit) {
                return None;
            }
            out.push(unit);
            conjunct = false;
            if !self.is_consonant(c) {
                continue;
            }
            match cs.get(i) {
                Some(&v) if self.is_virama(v) => {
                    i += 1;
                    if cs.get(i).is_some_and(|&n| self.is_consonant(n)) {
                        conjunct = true;
                    } else {
                        out.push(SILENT);
                    }
                }
                Some(&n) if self.is_sign(n) => {}
                // ৎ is a consonant letter without a vowel.
                _ if self.place(c) == 0x4e => {}
                _ => out.push(INHERENT),
            }
        }
        Some(out)
    }

    /// The model's code for a unit.
    pub fn code(&self, unit: char) -> Option<u8> {
        self.units
            .chars()
            .position(|u| u == unit)
            .map(|p| 0x80 + p as u8)
    }

    /// The segments of a word as `data` has them, without stress. The key of
    /// a listed word is its units, so that every way of encoding ড় finds it.
    pub fn segments(&self, word: &str, data: &Data) -> Option<String> {
        let units = self.units(word)?;
        let mut out = String::new();
        if data.lookup(&units.iter().collect::<String>(), &mut out) {
            return Some(out);
        }
        // A word with an ending: the word is read by itself, so that its last
        // consonant is the end of a word (असोज + मा *asojma*).
        for (ending, said) in self.endings {
            let tail = self.units(ending)?;
            let Some(stem) = units.strip_suffix(&tail[..]) else {
                continue;
            };
            let whole = stem.iter().filter(|u| self.is_vowel(**u)).count() > 1;
            if whole && stem.last() == Some(&INHERENT) {
                if let Some(mut s) = self.unit_segments(stem, data) {
                    s.push_str(said);
                    return Some(s);
                }
            }
        }
        self.unit_segments(&units, data)
    }

    /// True for the units that are vowels.
    fn is_vowel(&self, u: char) -> bool {
        u == INHERENT || self.is_sign(u) || matches!(self.place(u), 0x05..=0x14)
    }

    /// The segments of units by the list and the model.
    fn unit_segments(&self, units: &[char], data: &Data) -> Option<String> {
        let mut out = String::new();
        if data.lookup(&units.iter().collect::<String>(), &mut out) {
            return Some(out);
        }
        out.clear();
        let codes: Vec<u8> = units.iter().map(|&u| self.code(u)).collect::<Option<_>>()?;
        (data.lts(&codes, &mut out) && !out.is_empty()).then_some(out)
    }

    /// Improved mode's reading of a word, with the stress on its first
    /// syllable. `None` leaves the word to the letter rules.
    pub fn read(&self, word: &str) -> Option<String> {
        let data = self
            .data
            .get_or_init(|| Data::from_static(self.file).ok())
            .as_ref()?;
        let s = self.segments(word, data)?;
        // The nasal sign is written after the vowel's length and glide.
        let s = s
            .replace("ː\u{303}", "\u{303}ː")
            .replace("ːj\u{303}", "\u{303}ːj")
            .replace("ːw\u{303}", "\u{303}ːw")
            .replace("j\u{303}", "\u{303}j")
            .replace("w\u{303}", "\u{303}w");
        let first = s.find(self.vowels)?;
        Some(format!("{}ˈ{}", &s[..first], &s[first..]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(r: &Reader, w: &str) -> String {
        r.units(w).unwrap().into_iter().collect()
    }

    #[test]
    fn units_show_the_inherent_vowel_and_resolve_conjuncts() {
        assert_eq!(u(&BENGALI, "আপনি"), "আপAনি");
        assert_eq!(u(&BENGALI, "বিশ্ব"), "বিশBA");
        assert_eq!(u(&BENGALI, "আত্মা"), "আতMা");
        assert_eq!(u(&BENGALI, "কল্যাণ"), "কAলYাণA");
        // The hasanta of a loanword's end, and a letter that is joined.
        assert_eq!(u(&BENGALI, "বাক্"), "বাক_");
        assert_eq!(u(&BENGALI, "কষ্ট"), "কAষটA");
        assert_eq!(u(&NEPALI, "नमस्ते"), "नAमAसते");
        assert_eq!(u(&NEPALI, "गर्छन्"), "गAरछAन_");
    }

    #[test]
    fn both_encodings_of_a_letter_give_the_same_units() {
        assert_eq!(u(&BENGALI, "বড\u{9bc}"), u(&BENGALI, "ব\u{9dc}"));
        assert_eq!(u(&BENGALI, "হয\u{9bc}ে"), u(&BENGALI, "হ\u{9df}ে"));
        assert_eq!(u(&BENGALI, "ক\u{9c7}\u{9be}"), u(&BENGALI, "ক\u{9cb}"));
        assert_eq!(BENGALI.units("ক৫"), None);
        assert_eq!(BENGALI.units("কA"), None);
    }

    #[test]
    fn codes_are_unique_and_not_the_edge_sign() {
        for r in [&BENGALI, &NEPALI] {
            let n = r.units.chars().count();
            let mut seen: Vec<u8> = r.units.chars().map(|c| r.code(c).unwrap()).collect();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), n);
            assert!(seen.iter().all(|&c| c >= 0x80));
        }
    }
}
