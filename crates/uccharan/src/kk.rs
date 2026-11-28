//! Kazakh in Cyrillic script: what the language file cannot say.
//!
//! * Latin letters typed among Cyrillic ones in a word (тiлiн with a Latin
//!   i, мəтiн with the Latin schwa) are read as the Cyrillic letters they
//!   stand for in improved and normalise-only mode ([`fold_latin`]).
//! * Russian loanwords, written with letters Kazakh words do not use (ё ц
//!   щ ъ ь э ф в ч), are read by the Russian rules in improved mode
//!   ([`russian`]), as Kazakh speakers say them.
//! * A case or plural ending written after digits (5-ке, 10-нан, 2024-тен)
//!   is joined to the number word in the form vowel harmony and the last
//!   sound of that word ask for ([`harmonise`]): беске, оннан, төрттен.
//!
//! Written for uccharan from Muhamedowa, "Kazakh: A Comprehensive Grammar"
//! (2016), ch. 1 (vowel harmony, consonant assimilation of suffixes) and
//! ch. 2 (case and plural endings), and the Wikipedia page "Kazakh grammar".

/// Latin letters that look like (or are typed for) Cyrillic Kazakh ones.
fn cyrillic_for(c: char) -> Option<char> {
    Some(match c {
        'i' => 'і',
        'I' => 'І',
        'ə' => 'ә',
        'Ə' => 'Ә',
        'a' => 'а',
        'A' => 'А',
        'e' => 'е',
        'E' => 'Е',
        'o' => 'о',
        'O' => 'О',
        'p' => 'р',
        'P' => 'Р',
        'c' => 'с',
        'C' => 'С',
        'x' => 'х',
        'X' => 'Х',
        'y' => 'у',
        'k' => 'к',
        'K' => 'К',
        'h' => 'һ',
        'H' => 'Н',
        'M' => 'М',
        'T' => 'Т',
        'B' => 'В',
        _ => return None,
    })
}

fn cyrillic(c: char) -> bool {
    matches!(c, '\u{0400}'..='\u{04ff}')
}

/// The text with the Latin letters of words that also have Cyrillic
/// letters written as Cyrillic; `None` when there are none.
pub fn fold_latin(text: &str) -> Option<String> {
    if text.is_ascii() || !text.chars().any(|c| cyrillic_for(c).is_some()) {
        return None;
    }
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut i = 0;
    while i < cs.len() {
        if !cs[i].is_alphabetic() {
            out.push(cs[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < cs.len() && cs[i].is_alphabetic() {
            i += 1;
        }
        let word = &cs[start..i];
        let mixed = word.iter().any(|&c| cyrillic(c))
            && word
                .iter()
                .all(|&c| cyrillic(c) || cyrillic_for(c).is_some());
        for &c in word {
            match cyrillic_for(c).filter(|_| mixed) {
                Some(k) => {
                    out.push(k);
                    changed = true;
                }
                None => out.push(c),
            }
        }
    }
    changed.then_some(out)
}

/// True for a word written with letters that only Russian loanwords use.
pub fn russian(word: &str) -> bool {
    word.chars().any(|c| {
        matches!(
            c.to_lowercase().next().unwrap_or(c),
            'ё' | 'ц' | 'щ' | 'ъ' | 'ь' | 'э' | 'ф' | 'в' | 'ч'
        )
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Dative,
    Locative,
    Ablative,
    Genitive,
    Accusative,
    Instrumental,
    Plural,
}

/// The ending a written suffix is a form of.
fn case_of(suffix: &str) -> Option<Case> {
    Some(match suffix {
        "ға" | "ге" | "қа" | "ке" => Case::Dative,
        "да" | "де" | "та" | "те" => Case::Locative,
        "дан" | "ден" | "тан" | "тен" | "нан" | "нен" => Case::Ablative,
        "ның" | "нің" | "дың" | "дің" | "тың" | "тің" => Case::Genitive,
        "ны" | "ні" | "ды" | "ді" | "ты" | "ті" => Case::Accusative,
        "мен" | "бен" | "пен" => Case::Instrumental,
        "лар" | "лер" | "дар" | "дер" | "тар" | "тер" => Case::Plural,
        _ => return None,
    })
}

/// The form of a case or plural ending after the word `stem` (its last
/// vowel sets back or front, its last sound the first consonant), or
/// `None` when `suffix` is not one of the endings this knows.
pub fn harmonise(stem: &str, suffix: &str) -> Option<String> {
    let case = case_of(&suffix.to_lowercase())?;
    let lower = stem.to_lowercase();
    let back = lower
        .chars()
        .rev()
        .find_map(|c| match c {
            'а' | 'о' | 'ұ' | 'ы' | 'я' | 'ё' => Some(true),
            'ә' | 'е' | 'ө' | 'ү' | 'і' | 'э' | 'и' => Some(false),
            _ => None,
        })
        .unwrap_or(true);
    let last = lower.chars().last()?;
    let vowel = matches!(
        last,
        'а' | 'ә' | 'е' | 'ы' | 'і' | 'о' | 'ө' | 'ұ' | 'ү' | 'и' | 'э' | 'ю' | 'я'
    );
    let voiceless = matches!(
        last,
        'к' | 'қ' | 'п' | 'с' | 'т' | 'ф' | 'х' | 'ц' | 'ч' | 'ш' | 'щ'
    );
    let nasal = matches!(last, 'м' | 'н' | 'ң');
    let sonorant = matches!(last, 'л' | 'р' | 'й' | 'у');
    let (b, f) = match case {
        Case::Dative if voiceless => ("қа", "ке"),
        Case::Dative => ("ға", "ге"),
        Case::Locative if voiceless => ("та", "те"),
        Case::Locative => ("да", "де"),
        Case::Ablative if voiceless => ("тан", "тен"),
        Case::Ablative if nasal => ("нан", "нен"),
        Case::Ablative => ("дан", "ден"),
        Case::Genitive if vowel || nasal => ("ның", "нің"),
        Case::Genitive if voiceless => ("тың", "тің"),
        Case::Genitive => ("дың", "дің"),
        Case::Accusative if vowel => ("ны", "ні"),
        Case::Accusative if voiceless => ("ты", "ті"),
        Case::Accusative => ("ды", "ді"),
        Case::Instrumental if vowel || sonorant || nasal => ("мен", "мен"),
        Case::Instrumental if voiceless => ("пен", "пен"),
        Case::Instrumental => ("бен", "бен"),
        Case::Plural if vowel || matches!(last, 'р' | 'й' | 'у') => ("лар", "лер"),
        Case::Plural if voiceless => ("тар", "тер"),
        Case::Plural => ("дар", "дер"),
    };
    Some(format!("{stem}{}", if back { b } else { f }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin_letters_in_cyrillic_words() {
        assert_eq!(fold_latin("немiс тiлiн").as_deref(), Some("неміс тілін"));
        assert_eq!(fold_latin("мəтiн").as_deref(), Some("мәтін"));
        // Latin words stay Latin.
        assert_eq!(fold_latin("Tak Group компаниясы"), None);
    }

    #[test]
    fn endings_after_numbers() {
        assert_eq!(harmonise("бес", "ке").as_deref(), Some("беске"));
        assert_eq!(harmonise("бес", "ка").as_deref(), None);
        assert_eq!(harmonise("он", "дан").as_deref(), Some("оннан"));
        assert_eq!(harmonise("төрт", "ден").as_deref(), Some("төрттен"));
        assert_eq!(harmonise("екі", "ге").as_deref(), Some("екіге"));
        assert_eq!(harmonise("алты", "ге").as_deref(), Some("алтыға"));
        assert_eq!(harmonise("жиырма", "ның").as_deref(), Some("жиырманың"));
        assert_eq!(harmonise("жүз", "мен").as_deref(), Some("жүзбен"));
        assert_eq!(harmonise("мың", "да").as_deref(), Some("мыңда"));
        assert_eq!(harmonise("он", "дың").as_deref(), Some("онның"));
        assert_eq!(harmonise("он", "бен").as_deref(), Some("онмен"));
        assert_eq!(harmonise("сегіз", "ты").as_deref(), Some("сегізді"));
    }
}
