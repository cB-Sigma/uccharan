//! Vietnamese tones as the numbers 1 to 6.
//!
//! Improved mode writes a tone as the pitch it has (`mˈaː˨˩ʔ`), which takes
//! up to three symbols. A voice is easier to train with one symbol per tone:
//! [`tone_numbers`] rewrites the output that way.

use crate::Lang;

/// Where [`tone_numbers`] writes the number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TonePlace {
    /// After the syllable, the stress mark kept: `mˈaː6`.
    #[default]
    End,
    /// Before the vowel, in place of the stress mark: `m6aː`.
    Vowel,
}

/// ngang 1, huyền 2, hỏi 3, ngã 4, sắc 5, nặng 6; longer marks first.
const NORTH: [(&str, char); 6] = [
    ("˧˩˨", '3'),
    ("˧ˀ˥", '4'),
    ("˨˩ʔ", '6'),
    ("˨˩", '2'),
    ("˨˦", '5'),
    ("˧", '1'),
];
/// Hỏi and ngã are one tone in the South, written 3.
const SOUTH: [(&str, char); 5] = [
    ("˨˩˦", '3'),
    ("˨˩˨", '6'),
    ("˨˩", '2'),
    ("˧˥", '5'),
    ("˧", '1'),
];

/// The improved-mode output of `vi` or `vi-vn-x-south` with its tones as
/// numbers. Everything else, including the output of other languages and of
/// compatible mode (which has its own tone signs), stays as it is.
///
/// ```
/// use uccharan::{vi::{tone_numbers, TonePlace}, Lang};
/// assert_eq!(tone_numbers("mˈaː˨˩ʔ", Lang::Vi, TonePlace::End), "mˈaː6");
/// assert_eq!(tone_numbers("mˈaː˨˩ʔ", Lang::Vi, TonePlace::Vowel), "m6aː");
/// ```
pub fn tone_numbers(ipa: &str, lang: Lang, place: TonePlace) -> String {
    let table: &[(&str, char)] = match lang {
        Lang::Vi => &NORTH,
        Lang::ViSouth => &SOUTH,
        _ => return ipa.to_string(),
    };
    let mut out = String::with_capacity(ipa.len());
    // The syllable being read starts here in `out`; its tone, once seen.
    let mut start = 0;
    let mut tone = None;
    let mut rest = ipa;
    while let Some(c) = rest.chars().next() {
        if let Some(&(mark, n)) = table.iter().find(|(m, _)| rest.starts_with(m)) {
            if tone.is_none() {
                tone = Some(n);
                rest = &rest[mark.len()..];
                continue;
            }
        }
        // A second stress mark or anything that is not a segment ends it.
        let ends =
            !(c.is_alphabetic() || matches!(c, 'ˈ' | 'ˌ' | 'ː' | 'ˀ' | '\u{300}'..='\u{36f}'));
        if ends {
            finish(&mut out, start, tone.take(), place);
        }
        out.push(c);
        if ends {
            start = out.len();
        }
        rest = &rest[c.len_utf8()..];
    }
    finish(&mut out, start, tone, place);
    out
}

/// Writes the tone of the syllable `out[start..]`.
fn finish(out: &mut String, start: usize, tone: Option<char>, place: TonePlace) {
    let Some(n) = tone else { return };
    match (place, out[start..].find(['ˈ', 'ˌ'])) {
        (TonePlace::Vowel, Some(at)) => {
            let at = start + at;
            out.replace_range(at..at + 'ˈ'.len_utf8(), n.encode_utf8(&mut [0; 4]));
        }
        _ => out.push(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tone_has_its_number() {
        let all = "mˈaː˧ mˈaː˨˦ mˌaː˨˩ mˈaː˧˩˨ mˈaː˧ˀ˥ mˈaː˨˩ʔ";
        let end = tone_numbers(all, Lang::Vi, TonePlace::End);
        assert_eq!(end, "mˈaː1 mˈaː5 mˌaː2 mˈaː3 mˈaː4 mˈaː6");
        let vowel = tone_numbers(all, Lang::Vi, TonePlace::Vowel);
        assert_eq!(vowel, "m1aː m5aː m2aː m3aː m4aː m6aː");
        let south = "mˈaː˧ mˈaː˧˥ mˌaː˨˩ mˈaː˨˩˦ mˈaː˨˩˨";
        let south = tone_numbers(south, Lang::ViSouth, TonePlace::Vowel);
        assert_eq!(south, "m1aː m5aː m2aː m3aː m6aː");
    }

    #[test]
    fn the_number_follows_the_final_and_punctuation_stays() {
        let t = tone_numbers("sˈi˧n cˈaː˨˩w, vˈiə˨˩ʔt nˈaː˧m!", Lang::Vi, TonePlace::End);
        assert_eq!(t, "sˈin1 cˈaːw2, vˈiət6 nˈaːm1!");
        let t = tone_numbers("cˈaː˨˩w.", Lang::Vi, TonePlace::Vowel);
        assert_eq!(t, "c2aːw.");
    }

    #[test]
    fn other_text_is_untouched() {
        assert_eq!(tone_numbers("ma˥", Lang::Cmn, TonePlace::End), "ma˥");
        assert_eq!(tone_numbers("həlˈoʊ", Lang::Vi, TonePlace::Vowel), "həlˈoʊ");
    }
}
