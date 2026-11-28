//! Hebrew number words: cardinals in both genders with their construct
//! forms, ordinals, and the conjunction ו before the last part.
//!
//! The words are pointed and written in full spelling (ktiv male), so that
//! the reader says them as written and normalise-only mode writes them as
//! they are usually written once the points are taken away. A letter
//! written without its shva begins a cluster (שׁתַּיִים *ʃtajim*, as it is
//! said); `ˈ` marks a stress the rules would not find (ˈשֶׁבַע). Counting
//! and bare numbers are feminine; a number before a masculine noun is
//! masculine (Coffin and Bolozky 2005, ch. 10; Glinert 2005, ch. 17; the
//! Academy of the Hebrew Language's rules for numerals).

use super::{parse, V};

/// Grammatical gender of what is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    /// Masculine.
    M,
    /// Feminine (also counting and numbers on their own).
    F,
}

const UNITS_F: [&str; 10] = [
    "אֶפֶס",
    "אַˈחַת",
    "שׁתַּיִים",
    "שָׁלוֹשׁ",
    "ˈאַרְבַּע",
    "חָמֵשׁ",
    "שֵׁשׁ",
    "ˈשֶׁבַע",
    "שׁמוֹנֶה",
    "ˈתֵּשַׁע",
];
const UNITS_M: [&str; 10] = [
    "אֶפֶס",
    "אֶחָד",
    "שׁנַיִים",
    "שׁלוֹשָׁה",
    "אַרְבָּעָה",
    "חֲמִישָּׁה",
    "שִׁישָּׁה",
    "שִׁבְעָה",
    "שׁמוֹנָה",
    "תִּשְׁעָה",
];
/// 11–19: the unit part, then עֶשְׂרֵה (feminine) or עָשָׂר (masculine).
const TEEN_F: [&str; 9] = [
    "אַחַת",
    "שׁתֵּים",
    "שׁלוֹשׁ",
    "ˈאַרְבַּע",
    "חֲמֵשׁ",
    "שֵׁשׁ",
    "שׁבַע",
    "שׁמוֹנֶה",
    "תּשַׁע",
];
const TEEN_M: [&str; 9] = [
    "אַחַד",
    "שׁנֵים",
    "שׁלוֹשָׁה",
    "אַרְבָּעָה",
    "חֲמִישָּׁה",
    "שִׁישָּׁה",
    "שִׁבְעָה",
    "שׁמוֹנָה",
    "תִּשְׁעָה",
];
const TENS: [&str; 8] = [
    "עֶשְׂרִים",
    "שׁלוֹשִׁים",
    "אַרְבָּעִים",
    "חֲמִישִּׁים",
    "שִׁישִּׁים",
    "שִׁבְעִים",
    "שׁמוֹנִים",
    "תִּשְׁעִים",
];
/// The count before מֵאוֹת (300–900).
const HUNDREDS: [&str; 7] = ["שׁלוֹשׁ", "ˈאַרְבַּע", "חֲמֵשׁ", "שֵׁשׁ", "שׁבַע", "שׁמוֹנֶה", "תּשַׁע"];
/// The count before אֲלָפִים (3000–10000): construct forms.
const THOUSANDS: [&str; 8] = [
    "שׁלוֹˈשֶׁת",
    "אַרְבַּעַת",
    "חֲמֵˈשֶׁת",
    "שֵׁˈשֶׁת",
    "שִׁבְעַת",
    "שׁמוֹנַת",
    "תִּשְׁעַת",
    "עֲˈשֶׂרֶת",
];
const ORD_M: [&str; 10] = [
    "רִאשׁוֹן",
    "שֵׁנִי",
    "שׁלִישִׁי",
    "רְבִיעִי",
    "חֲמִישִּׁי",
    "שִׁישִּׁי",
    "שׁבִיעִי",
    "שׁמִינִי",
    "תּשִׁיעִי",
    "עֲשִׂירִי",
];
const ORD_F: [&str; 10] = [
    "רִאשׁוֹנָה",
    "שׁנִיָּיה",
    "שׁלִישִׁית",
    "רְבִיעִית",
    "חֲמִישִּׁית",
    "שִׁישִּׁית",
    "שׁבִיעִית",
    "שׁמִינִית",
    "תּשִׁיעִית",
    "עֲשִׂירִית",
];

/// A word with a one-letter prefix (ו ב ל כ מ ה ש) glued to it, the prefix
/// pointed for the word (וּ before a cluster, ב מ פ; בִּ before a cluster;
/// וַ before hataf patah).
pub fn with_prefix(prefix: char, word: &str) -> String {
    let first = parse(word).first().copied();
    let (fv, fl) = first.map_or((V::Patah, ' '), |u| (u.v, u.l));
    let cluster = matches!(fv, V::None | V::Shva);
    let p = match prefix {
        'ו' if cluster || matches!(fl, 'ב' | 'מ' | 'פ') => "וּ".to_string(),
        'ו' if fv == V::HatafA => "וַ".to_string(),
        'ו' => "וְ".to_string(),
        'ה' => "הַ".to_string(),
        'ש' => "שֶׁ".to_string(),
        'מ' if matches!(fl, 'א' | 'ה' | 'ח' | 'ע' | 'ר') => "מֵ".to_string(),
        'מ' => "מִ".to_string(),
        'ב' | 'ל' | 'כ' => {
            let dag = if prefix == 'ל' { "" } else { "\u{05bc}" };
            if cluster {
                format!("{prefix}{dag}\u{05b4}")
            } else if fv == V::HatafA {
                format!("{prefix}{dag}\u{05b7}")
            } else {
                format!("{prefix}{dag}\u{05b0}")
            }
        }
        _ => prefix.to_string(),
    };
    format!("{p}{word}")
}

fn below_hundred(n: u64, g: Gender) -> Vec<Vec<String>> {
    let n = n as usize;
    match n {
        0..=9 => vec![vec![
            (if g == Gender::F { UNITS_F } else { UNITS_M })[n].to_string()
        ]],
        10 => vec![vec![if g == Gender::F {
            "עֶשֶׂר"
        } else {
            "עֲשָׂרָה"
        }
        .to_string()]],
        11..=19 => {
            let (u, ten) = if g == Gender::F {
                (TEEN_F[n - 11], "עֶשְׂרֵה")
            } else {
                (TEEN_M[n - 11], "עָשָׂר")
            };
            vec![vec![u.to_string(), ten.to_string()]]
        }
        _ => {
            let mut parts = vec![vec![TENS[n / 10 - 2].to_string()]];
            if n % 10 != 0 {
                parts.extend(below_hundred((n % 10) as u64, g));
            }
            parts
        }
    }
}

/// The parts of a number below 1000 (hundreds, tens, units).
fn below_thousand(n: u64, g: Gender) -> Vec<Vec<String>> {
    let h = n / 100;
    let mut parts = match h {
        0 => Vec::new(),
        1 => vec![vec!["מֵאָה".to_string()]],
        2 => vec![vec!["מָאתַיִים".to_string()]],
        _ => vec![vec![
            HUNDREDS[h as usize - 3].to_string(),
            "מֵאוֹת".to_string(),
        ]],
    };
    if n % 100 != 0 {
        parts.extend(below_hundred(n % 100, g));
    }
    parts
}

/// Join the parts of a number with ו before the last one.
fn join(mut parts: Vec<Vec<String>>) -> Vec<String> {
    if parts.len() > 1 {
        let last = parts.last_mut().expect("parts");
        last[0] = with_prefix('ו', &last[0]);
    }
    parts.into_iter().flatten().collect()
}

/// A count of a scale word: one, two, a construct form or a cardinal.
fn scaled(count: u64, one: &str, two: &[&str], few: Option<(&[&str; 8], &str)>) -> Vec<String> {
    match count {
        1 => vec![one.to_string()],
        2 => two.iter().map(|s| s.to_string()).collect(),
        3..=10 if few.is_some() => {
            let (forms, plural) = few.expect("few");
            vec![forms[count as usize - 3].to_string(), plural.to_string()]
        }
        _ => {
            let mut w = cardinal(count, Gender::M);
            w.push(one.to_string());
            w
        }
    }
}

/// A cardinal number.
pub fn cardinal(n: u64, g: Gender) -> Vec<String> {
    if n == 0 {
        return vec![UNITS_F[0].to_string()];
    }
    let mut parts: Vec<Vec<String>> = Vec::new();
    let scales: [(u64, &str, &[&str]); 3] = [
        (1_000_000_000, "מִילְיַארְד", &["שׁנֵי", "מִילְיַארְד"]),
        (1_000_000, "מִילְיוֹן", &["שׁנֵי", "מִילְיוֹן"]),
        (1000, "אֶלֶף", &["אַלְפַּיִים"]),
    ];
    let mut rest = n;
    for (value, one, two) in scales {
        let count = rest / value;
        rest %= value;
        if count == 0 {
            continue;
        }
        let few = (value == 1000).then_some((&THOUSANDS, "אֲלָפִים"));
        parts.push(scaled(count, one, two, few));
    }
    if rest > 0 {
        parts.extend(below_thousand(rest, g));
    }
    join(parts)
}

/// A cardinal number before a noun: the construct forms of two (שְׁנֵי,
/// שְׁתֵּי).
pub fn before_noun(n: u64, g: Gender) -> Vec<String> {
    if n == 2 {
        return vec![if g == Gender::F {
            "שׁתֵּי"
        } else {
            "שׁנֵי"
        }
        .to_string()];
    }
    cardinal(n, g)
}

/// An ordinal (first to tenth as words, above that the cardinal).
pub fn ordinal(n: u64, g: Gender) -> Vec<String> {
    if (1..=10).contains(&n) {
        let t = if g == Gender::F { ORD_F } else { ORD_M };
        return vec![t[n as usize - 1].to_string()];
    }
    cardinal(n, g)
}

/// The digits of a number said one by one (feminine, as in counting).
pub fn digits(s: &str) -> Vec<String> {
    s.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| UNITS_F[d as usize].to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(v: Vec<String>) -> String {
        super::super::strip_marks(&v.join(" ")).replace('ˈ', "")
    }

    #[test]
    fn cardinals() {
        assert_eq!(plain(cardinal(5, Gender::F)), "חמש");
        assert_eq!(plain(cardinal(5, Gender::M)), "חמישה");
        assert_eq!(plain(cardinal(12, Gender::F)), "שתים עשרה");
        assert_eq!(plain(cardinal(12, Gender::M)), "שנים עשר");
        assert_eq!(plain(cardinal(21, Gender::F)), "עשרים ואחת");
        assert_eq!(plain(cardinal(125, Gender::F)), "מאה עשרים וחמש");
        assert_eq!(plain(cardinal(120, Gender::F)), "מאה ועשרים");
        assert_eq!(plain(cardinal(1100, Gender::F)), "אלף ומאה");
        assert_eq!(plain(cardinal(2024, Gender::F)), "אלפיים עשרים וארבע");
        assert_eq!(plain(cardinal(5000, Gender::F)), "חמשת אלפים");
        assert_eq!(
            plain(cardinal(25300, Gender::F)),
            "עשרים וחמישה אלף ושלוש מאות"
        );
        assert_eq!(plain(cardinal(2_000_000, Gender::F)), "שני מיליון");
        assert_eq!(plain(before_noun(2, Gender::M)), "שני");
        assert_eq!(plain(ordinal(3, Gender::F)), "שלישית");
    }
}
