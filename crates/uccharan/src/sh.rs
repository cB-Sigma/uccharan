//! Serbian, Croatian and Bosnian: the two alphabets.
//!
//! Serbian (and Bosnian) is written in Cyrillic or in Gaj's Latin
//! alphabet, letter for letter: љ lj, њ nj, џ dž, ђ đ, ћ ć, ј j. The
//! language files (`lang/sh.lang` and the files of each language) read the
//! Latin spelling, so Cyrillic text is read as the Latin text it
//! transliterates to, and normalise-only mode writes the words it makes
//! (numbers, dates, abbreviations) back in Cyrillic for a Cyrillic text.
//! The correspondence is the standard one (Pravopis srpskoga jezika,
//! Matica srpska 2010; Unicode CLDR's Serbian-Latin transform).

/// The Latin spelling of one Cyrillic letter (lower case), or `None` for
/// a character that is not a Serbian Cyrillic letter. A few Russian and
/// Ukrainian letters are written as their usual Serbian transcription.
fn latin_of(c: char) -> Option<&'static str> {
    Some(match c {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' => "d",
        'ђ' => "đ",
        'е' => "e",
        'ж' => "ž",
        'з' => "z",
        'и' => "i",
        'ј' => "j",
        'к' => "k",
        'л' => "l",
        'љ' => "lj",
        'м' => "m",
        'н' => "n",
        'њ' => "nj",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'ћ' => "ć",
        'у' => "u",
        'ф' => "f",
        'х' => "h",
        'ц' => "c",
        'ч' => "č",
        'џ' => "dž",
        'ш' => "š",
        // Macedonian, Russian and Ukrainian letters in names.
        'ѓ' => "đ",
        'ќ' => "ć",
        'ѕ' => "dz",
        'й' => "j",
        'я' => "ja",
        'ю' => "ju",
        'ё' => "jo",
        'є' => "je",
        'ї' => "ji",
        'ы' => "i",
        'і' => "i",
        'э' => "e",
        'щ' => "šč",
        'ґ' => "g",
        'ь' | 'ъ' => "",
        _ => return None,
    })
}

/// True when the text has a Cyrillic letter.
pub fn has_cyrillic(text: &str) -> bool {
    text.chars().any(|c| ('\u{0400}'..='\u{04ff}').contains(&c))
}

/// True when the text is mostly written in Cyrillic (more Cyrillic letters
/// than Latin ones).
pub fn writes_cyrillic(text: &str) -> bool {
    let mut cyr = 0usize;
    let mut lat = 0usize;
    for c in text.chars() {
        if ('\u{0400}'..='\u{04ff}').contains(&c) {
            cyr += 1;
        } else if c.is_alphabetic() && (c.is_ascii() || ('\u{00c0}'..='\u{024f}').contains(&c)) {
            lat += 1;
        }
    }
    cyr > lat
}

/// The text with its Cyrillic letters in Latin script, and for every byte
/// boundary of the result the byte offset in `text` it comes from (one
/// more entry than the result has bytes). `None` when the text has no
/// Cyrillic letter.
pub fn to_latin_mapped(text: &str) -> Option<(String, Vec<usize>)> {
    if !has_cyrillic(text) {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut map = Vec::with_capacity(text.len() + 1);
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (k, &(i, c)) in chars.iter().enumerate() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        let Some(l) = latin_of(lower) else {
            let start = out.len();
            out.push(c);
            map.extend(std::iter::repeat_n(i, out.len() - start));
            continue;
        };
        let start = out.len();
        if lower == c {
            out.push_str(l);
        } else {
            // Љ is Lj in a capitalised word, LJ in a word in capitals.
            let next_upper = chars.get(k + 1).is_some_and(|&(_, n)| n.is_uppercase())
                || (k > 0
                    && chars[k - 1].1.is_uppercase()
                    && chars.get(k + 1).is_none_or(|&(_, n)| !n.is_alphabetic()));
            let mut first = true;
            for ch in l.chars() {
                if first || next_upper {
                    out.extend(ch.to_uppercase());
                } else {
                    out.push(ch);
                }
                first = false;
            }
        }
        map.extend(std::iter::repeat_n(i, out.len() - start));
    }
    map.push(text.len());
    Some((out, map))
}

/// The text with its Cyrillic letters in Latin script (`None` when it has
/// none).
pub fn to_latin(text: &str) -> Option<String> {
    to_latin_mapped(text).map(|(t, _)| t)
}

/// Gaj's Latin spelling in Serbian Cyrillic (lj љ, nj њ, dž џ); other
/// characters are kept.
pub fn to_cyrillic(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let lower = c.to_lowercase().next().unwrap_or(c);
        let next = cs.get(i + 1).map(|n| n.to_lowercase().next().unwrap_or(*n));
        let (cy, len) = match (lower, next) {
            ('l', Some('j')) => ('љ', 2),
            ('n', Some('j')) => ('њ', 2),
            ('d', Some('ž')) => ('џ', 2),
            _ => (
                match lower {
                    'a' => 'а',
                    'b' => 'б',
                    'v' => 'в',
                    'g' => 'г',
                    'd' => 'д',
                    'đ' => 'ђ',
                    'e' => 'е',
                    'ž' => 'ж',
                    'z' => 'з',
                    'i' => 'и',
                    'j' => 'ј',
                    'k' => 'к',
                    'l' => 'л',
                    'm' => 'м',
                    'n' => 'н',
                    'o' => 'о',
                    'p' => 'п',
                    'r' => 'р',
                    's' => 'с',
                    't' => 'т',
                    'ć' => 'ћ',
                    'u' => 'у',
                    'f' => 'ф',
                    'h' => 'х',
                    'c' => 'ц',
                    'č' => 'ч',
                    'š' => 'ш',
                    _ => {
                        out.push(c);
                        i += 1;
                        continue;
                    }
                },
                1,
            ),
        };
        if c.is_uppercase() {
            out.extend(cy.to_uppercase());
        } else {
            out.push(cy);
        }
        i += len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways() {
        assert_eq!(
            to_latin("Љубав и њива, џем, Ђорђе, ћуприја").unwrap(),
            "Ljubav i njiva, džem, Đorđe, ćuprija"
        );
        assert_eq!(to_latin("ЉУБАВ").unwrap(), "LJUBAV");
        assert_eq!(
            to_cyrillic("Ljubav i njiva, džem, Đorđe, hiljadu"),
            "Љубав и њива, џем, Ђорђе, хиљаду"
        );
        assert!(to_latin("ljubav").is_none());
        let (t, map) = to_latin_mapped("ab љ").unwrap();
        assert_eq!(t, "ab lj");
        assert_eq!(map.len(), t.len() + 1);
        assert_eq!(map[3], 3);
        assert_eq!(map[4], 3);
        assert_eq!(map[5], 5);
    }
}
