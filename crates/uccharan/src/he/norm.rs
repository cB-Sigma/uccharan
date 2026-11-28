//! Hebrew numbers, money, dates, clock times, units and abbreviations as
//! words, for the phonemiser and for normalise-only mode.
//!
//! The words are pointed ([`super::numbers`]): the phonemiser reads them as
//! written, normalise-only mode writes them without points, in full
//! spelling. The decimal sign is `.`; `,` groups thousands. A prefix glued
//! to a number with or without a hyphen (ב-200, ו־3, כ-30) is said before
//! its first word.

use super::numbers::{before_noun, cardinal, digits, ordinal, with_prefix, Gender};
use crate::normalize_api::SpanKind;

/// The reading of one or more chunks.
#[derive(Clone, Debug)]
pub struct Reading {
    /// How many chunks it covers.
    pub used: usize,
    /// The words, pointed.
    pub words: Vec<String>,
    /// What was read.
    pub kind: SpanKind,
    /// The number read (ASCII digits).
    pub value: Option<String>,
}

fn reading(
    used: usize,
    words: Vec<String>,
    kind: SpanKind,
    value: Option<String>,
) -> Option<Reading> {
    Some(Reading {
        used,
        words,
        kind,
        value,
    })
}

fn is_int(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A number as written: integer part and fraction digits.
fn parse_number(s: &str) -> Option<(u64, Option<String>)> {
    let s = s.trim();
    if s.is_empty() || !s.as_bytes()[0].is_ascii_digit() {
        return None;
    }
    let (int, frac) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    let digits: String = if int.contains(',') {
        let g: Vec<&str> = int.split(',').collect();
        if g[0].is_empty() || g[0].len() > 3 || g[1..].iter().any(|x| x.len() != 3) {
            return None;
        }
        g.concat()
    } else {
        int.to_string()
    };
    if !is_int(&digits) || digits.len() > 12 {
        return None;
    }
    if let Some(f) = frac {
        if !is_int(f) {
            return None;
        }
    }
    Some((digits.parse().ok()?, frac.map(String::from)))
}

/// Hebrew letters of a chunk with the gershayim and geresh signs written as
/// ASCII quotes, points and edge punctuation dropped.
fn letters(s: &str) -> String {
    super::strip_marks(s)
        .chars()
        .map(|c| match c {
            '״' | '“' | '”' | '„' => '"',
            '׳' | '’' | '`' | '´' => '\'',
            c => c,
        })
        .collect::<String>()
        .trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';' | ':' | '!' | '?' | '«' | '»'))
        .to_string()
}

const MONTHS: [&str; 12] = [
    "יָנוּאָר",
    "פֶבְּרוּאָר",
    "מֶרְץ",
    "אַפְּרִיל",
    "מַאי",
    "יוּנִי",
    "יוּלִי",
    "אוֹגוּסְט",
    "סֶפְּטֶמְבֶּר",
    "אוֹקְטוֹבֶּר",
    "נוֹבֶמְבֶּר",
    "דֶּצֶמְבֶּר",
];

/// Abbreviations written with gershayim or geresh, read in full.
const ABBREVIATIONS: &[(&str, &str)] = &[
    ("ד\"ר", "ˈדּוֹקְטוֹר"),
    ("עו\"ד", "עוֹרֵךְ דִּין"),
    ("עוה\"ד", "עוֹרֵךְ הַדִּין"),
    ("וכו'", "ˈוְכוּלֵי"),
    ("וכד'", "וְכַדּוֹמֶה"),
    ("ת\"א", "תֵּל אָבִיב"),
    ("ארה\"ב", "אַרְצוֹת הַבְּרִית"),
    ("בע\"מ", "בְּעֵירָבוֹן מוּגְבָּל"),
    ("יו\"ר", "יוֹשֵׁב רֹאשׁ"),
    ("ח\"כ", "חֲבֵר כְּנֶסֶת"),
    ("אח\"כ", "אַחַר כָּךְ"),
    ("בי\"ס", "בֵּית ˈסֵפֶר"),
    ("ביה\"ס", "בֵּית הַˈסֵּפֶר"),
    ("רח'", "רְחוֹב"),
    ("טל'", "טֶלֶˈפוֹן"),
    ("עמ'", "עַמּוּד"),
    ("פרופ'", "פְּרוֹˈפֶסוֹר"),
    ("גב'", "גְּבֶרֶת"),
    ("מס'", "מִסְפָּר"),
    ("ק\"מ", "קִילוֹˈמֶטֶר"),
    ("ס\"מ", "סֶנְטִיˈמֶטֶר"),
    ("מ\"מ", "מִילִּיˈמֶטֶר"),
    ("ק\"ג", "קִילוֹגְרָם"),
    ("ש\"ח", "שְׁקָלִים"),
    ("לפנה\"ס", "לִפְנֵי הַסְּפִירָה"),
    ("לסה\"נ", "לַסְּפִירַת הַנּוֹצְרִים"),
    ("ז\"ל", "זִכְרוֹנוֹ לִבְרָכָה"),
    ("בס\"ד", "בְּסִיַּעְתָּא דִּשְׁמַיָּא"),
];

/// Units after a number: the word, and the gender it counts as.
const UNITS: &[(&str, &str, Gender)] = &[
    ("ק\"מ", "קִילוֹˈמֶטֶר", Gender::M),
    ("ס\"מ", "סֶנְטִיˈמֶטֶר", Gender::M),
    ("מ\"מ", "מִילִּיˈמֶטֶר", Gender::M),
    ("מ'", "ˈמֶטֶר", Gender::M),
    ("ק\"ג", "קִילוֹגְרָם", Gender::M),
    ("ג'", "גְּרָם", Gender::M),
    ("%", "אָחוּז", Gender::M),
    ("°", "מַעֲלוֹת", Gender::F),
    ("km", "קִילוֹˈמֶטֶר", Gender::M),
    ("kg", "קִילוֹגְרָם", Gender::M),
];

/// A currency: signs and words, the gender of the unit, its singular and
/// plural, and the hundredth.
struct Currency {
    signs: &'static [&'static str],
    one: &'static str,
    many: &'static str,
    cent_one: &'static str,
    cent_many: &'static str,
}

const CURRENCIES: &[Currency] = &[
    Currency {
        signs: &["₪", "ש\"ח", "שח", "ש״ח", "NIS", "ILS"],
        one: "ˈשֶׁקֶל",
        many: "שְׁקָלִים",
        cent_one: "אֲגוֹרָה",
        cent_many: "אֲגוֹרוֹת",
    },
    Currency {
        signs: &["$", "USD"],
        one: "דּוֹלָר",
        many: "דּוֹלָר",
        cent_one: "סֶנְט",
        cent_many: "סֶנְט",
    },
    Currency {
        signs: &["€", "EUR"],
        one: "יוֹרוֹ",
        many: "יוֹרוֹ",
        cent_one: "סֶנְט",
        cent_many: "סֶנְט",
    },
    Currency {
        signs: &["₹", "INR"],
        one: "רוּפִּי",
        many: "רוּפִּי",
        cent_one: "ˈפַּיְסָה",
        cent_many: "ˈפַּיְסָה",
    },
    Currency {
        signs: &["£", "GBP"],
        one: "לִירָה ˈשְׁטֶרְלִינג",
        many: "לִירוֹת ˈשְׁטֶרְלִינג",
        cent_one: "ˈפֶּנִי",
        cent_many: "ˈפֶּנִי",
    },
];

fn currency(s: &str) -> Option<&'static Currency> {
    CURRENCIES.iter().find(|c| c.signs.contains(&s))
}

/// Money: masculine amount (shekel, dollar), feminine agorot.
fn money(n: u64, frac: Option<&str>, c: &Currency) -> Vec<String> {
    let mut w = Vec::new();
    if n == 1 {
        w.push(c.one.to_string());
        w.push("אֶחָד".to_string());
    } else if n > 0 || frac.is_none() {
        w.extend(before_noun(n, Gender::M));
        w.push(c.many.to_string());
    }
    let cents = frac.map(|f| {
        let f = format!("{f:0<2}");
        f[..2].parse::<u64>().unwrap_or(0)
    });
    if let Some(ct) = cents.filter(|&ct| ct > 0) {
        let mut cw = if ct == 1 {
            vec![c.cent_one.to_string(), "אַחַת".to_string()]
        } else {
            let mut v = before_noun(ct, Gender::F);
            v.push(c.cent_many.to_string());
            v
        };
        if !w.is_empty() {
            cw[0] = with_prefix('ו', &cw[0]);
        }
        w.extend(cw);
    }
    w
}

/// A number with its fraction: X נְקוּדָּה Y.
fn number(n: u64, frac: Option<&str>, g: Gender) -> Vec<String> {
    let mut w = cardinal(n, g);
    if let Some(f) = frac.filter(|f| !f.is_empty()) {
        w.push("נְקוּדָּה".to_string());
        let lead = f.len() - f.trim_start_matches('0').len();
        w.extend(std::iter::repeat_n("אֶפֶס".to_string(), lead));
        let rest = &f[lead..];
        if !rest.is_empty() {
            if rest.len() <= 3 {
                w.extend(cardinal(rest.parse().unwrap_or(0), Gender::F));
            } else {
                w.extend(digits(rest));
            }
        }
    }
    w
}

/// Masculine nouns ending in -ות and feminine nouns ending in -ים.
const MASC_OT: &[&str] = &[
    "לילות",
    "קולות",
    "מקומות",
    "חלומות",
    "שולחנות",
    "אבות",
    "רחובות",
    "דורות",
    "כוחות",
    "שמות",
    "חלונות",
    "ארונות",
    "קירות",
    "עורות",
    "מזלות",
    "זוגות",
];
const FEM_IM: &[&str] = &[
    "שנים",
    "פעמים",
    "ביצים",
    "ערים",
    "אבנים",
    "מילים",
    "נשים",
    "דרכים",
    "רגליים",
    "ידיים",
    "עיניים",
    "אוזניים",
    "שעתיים",
    "יונים",
    "כבשים",
    "עיזים",
    "שערים",
];
/// Singular nouns counted after numbers that are masculine (units, time).
const MASC_WORDS: &[&str] = &[
    "דולר",
    "שקל",
    "יורו",
    "אחוז",
    "יום",
    "חודש",
    "קילו",
    "מטר",
    "קילומטר",
    "אלף",
    "איש",
    "גרם",
    "ליטר",
    "סנט",
    "שקלים",
    "ימים",
    "חודשים",
    "אנשים",
    "ילדים",
    "דקות",
];

fn noun_gender(word: &str) -> Option<Gender> {
    let w = letters(word);
    let w = w.trim_end_matches(['.', ',']);
    if !super::has_hebrew(w) {
        return None;
    }
    if w == "דקות" {
        return Some(Gender::F);
    }
    if MASC_WORDS.contains(&w) || MASC_OT.contains(&w) {
        return Some(Gender::M);
    }
    if FEM_IM.contains(&w) {
        return Some(Gender::F);
    }
    if w.ends_with("ים") {
        return Some(Gender::M);
    }
    if w.ends_with('ה') || w.ends_with('ת') {
        return Some(Gender::F);
    }
    Some(Gender::M)
}

/// A month name after ב (במרץ) or alone: its number.
fn month_word(s: &str) -> Option<usize> {
    let l = letters(s);
    let l = l.strip_prefix('ב').unwrap_or(&l);
    MONTHS
        .iter()
        .position(|m| super::strip_marks(m) == l || (l == "פברואר" && *m == MONTHS[1]))
}

/// A date: day (masculine), ב and the month, the year (feminine).
fn date(day: u64, month: usize, year: Option<u64>) -> Vec<String> {
    let mut w = cardinal(day, Gender::M);
    w.push(with_prefix('ב', MONTHS[month]));
    if let Some(y) = year {
        w.extend(cardinal(y, Gender::F));
    }
    w
}

/// A date written with digits: 15/3/2024, 15.3.2024, 2024-03-15.
fn digit_date(s: &str) -> Option<(u64, usize, Option<u64>)> {
    for sep in ['/', '.', '-'] {
        let p: Vec<&str> = s.split(sep).collect();
        if p.len() == 3 && p.iter().all(|x| is_int(x)) {
            let (d, m, y) = if p[0].len() == 4 {
                (p[2], p[1], p[0])
            } else {
                (p[0], p[1], p[2])
            };
            let (d, m, y): (u64, u64, u64) = (d.parse().ok()?, m.parse().ok()?, y.parse().ok()?);
            if (1..=31).contains(&d)
                && (1..=12).contains(&m)
                && (y.to_string().len() == 4 || p[2].len() == 2)
            {
                let y = if y < 100 { 2000 + y } else { y };
                return Some((d, m as usize - 1, Some(y)));
            }
        }
        if p.len() == 2 && sep == '/' && p.iter().all(|x| is_int(x) && x.len() <= 2) {
            let (d, m): (u64, u64) = (p[0].parse().ok()?, p[1].parse().ok()?);
            if (1..=31).contains(&d) && (1..=12).contains(&m) {
                return Some((d, m as usize - 1, None));
            }
        }
    }
    None
}

/// A clock time: hours and minutes, feminine.
fn clock(h: u64, m: u64) -> Vec<String> {
    let mut w = cardinal(h, Gender::F);
    if m > 0 {
        let mut mw = cardinal(m, Gender::F);
        mw[0] = with_prefix('ו', &mw[0]);
        w.extend(mw);
    }
    w
}

/// Words before which a number is an ordinal (ה-3 after them).
const ORDINAL_NOUNS: &[(&str, Gender)] = &[
    ("המאה", Gender::F),
    ("הקומה", Gender::F),
    ("המקום", Gender::M),
    ("הפרק", Gender::M),
    ("הכיתה", Gender::F),
    ("הדור", Gender::M),
    ("הסיבוב", Gender::M),
    ("השלב", Gender::M),
];

/// Split a prefix (ו ה ב ל כ מ ש, up to three letters) glued to a number
/// or sign, with or without a hyphen or maqaf.
fn prefix_of(t: &str) -> Option<(String, &str)> {
    let mut pre = String::new();
    for (i, c) in t.char_indices() {
        if matches!(c, 'ו' | 'ה' | 'ב' | 'ל' | 'כ' | 'מ' | 'ש') && pre.chars().count() < 3 {
            pre.push(c);
            continue;
        }
        if pre.is_empty() {
            return None;
        }
        let rest = t[i..].trim_start_matches(['-', '־', '–']);
        if rest.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '₪' | '$' | '€' | '£'))
        {
            return Some((pre, rest));
        }
        return None;
    }
    None
}

/// Read chunk `i` of a clause (and the chunks after it that belong to it),
/// or `None` when it is not a number, a sign or an abbreviation.
pub fn read(texts: &[&str], i: usize, natural: bool) -> Option<Reading> {
    let raw = texts[i].trim_matches(|c: char| matches!(c, '(' | ')' | '"' | '«' | '»' | '“' | '”'));
    let raw = raw.trim_end_matches([',', ';', ':']);
    // A prefix glued to a number: read the rest and put the prefix before
    // its first word.
    if let Some((pre, rest)) = prefix_of(raw) {
        let mut sub: Vec<&str> = texts.to_vec();
        sub[i] = rest;
        let mut r = read(&sub, i, natural)?;
        if let Some(first) = r.words.first_mut() {
            let mut w = first.clone();
            for p in pre.chars().rev() {
                w = with_prefix(p, &w);
            }
            *first = w;
        }
        return Some(r);
    }
    let l = letters(raw);
    let next = texts.get(i + 1).copied();
    // Abbreviations.
    if let Some((_, w)) = ABBREVIATIONS.iter().find(|(a, _)| *a == l) {
        return reading(
            1,
            w.split(' ').map(String::from).collect(),
            SpanKind::Abbreviation,
            None,
        );
    }
    let t: String = raw
        .chars()
        .filter(|&c| c != '\u{200f}' && c != '\u{200e}')
        .collect();
    let t = t.as_str();
    // Currency sign before the amount: ₪50, $ 100.
    for c in CURRENCIES {
        for s in c.signs {
            if s.chars().all(|ch| !ch.is_alphabetic()) && !s.contains('"') {
                if let Some(rest) = t.strip_prefix(s) {
                    let (rest, used) = if rest.is_empty() {
                        (next.unwrap_or(""), 2)
                    } else {
                        (rest, 1)
                    };
                    if let Some((n, f)) = parse_number(rest) {
                        return reading(
                            used,
                            money(n, f.as_deref(), c),
                            SpanKind::Money,
                            Some(n.to_string()),
                        );
                    }
                }
            }
        }
    }
    // Negative numbers.
    if let Some(rest) = t.strip_prefix(['-', '−']) {
        if let Some((n, f)) = parse_number(rest) {
            let mut w = vec!["ˈמִינוּס".to_string()];
            w.extend(number(n, f.as_deref(), Gender::F));
            return reading(1, w, SpanKind::Number, Some(format!("-{n}")));
        }
    }
    if !t.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // Clock times.
    if let Some((h, m)) = t.split_once(':') {
        if is_int(h) && is_int(m) && h.len() <= 2 && m.len() == 2 {
            let (h, m): (u64, u64) = (h.parse().ok()?, m.parse().ok()?);
            if h <= 24 && m < 60 {
                return reading(1, clock(h, m), SpanKind::Time, None);
            }
        }
    }
    // Dates.
    if let Some((d, m, y)) = digit_date(t) {
        return reading(1, date(d, m, y), SpanKind::Date, None);
    }
    // Ranges: 10-20.
    if let Some((a, b)) = t.split_once(['-', '–']) {
        if let (Some((x, None)), Some((y, None))) = (parse_number(a), parse_number(b)) {
            let g = next.and_then(noun_gender).unwrap_or(Gender::F);
            let mut w = cardinal(x, g);
            w.push("עַד".to_string());
            w.extend(cardinal(y, g));
            return reading(1, w, SpanKind::Range, None);
        }
    }
    // A sign or unit glued after the number: 50%, 50₪, 5km.
    let split = t
        .char_indices()
        .find(|&(_, c)| !(c.is_ascii_digit() || c == '.' || c == ','))
        .map_or(t.len(), |(k, _)| k);
    let (num, tail) = t.split_at(split);
    let (num, tail) = if tail.is_empty() {
        (num.trim_end_matches(['.', ',']), "")
    } else {
        (num, tail)
    };
    let (n, frac) = parse_number(num)?;
    let value = Some(n.to_string());
    let tail = tail.trim();
    let tail_l = letters(tail);
    let next_l = next.map(letters).unwrap_or_default();
    // Money after the amount.
    for (sign, used) in [(tail, 1usize), (next.unwrap_or(""), 2)] {
        if used == 2 && !tail.is_empty() {
            continue;
        }
        let sl = letters(sign);
        if let Some(c) = currency(sign.trim()).or_else(|| currency(&sl)) {
            return reading(used, money(n, frac.as_deref(), c), SpanKind::Money, value);
        }
    }
    // Units after the number.
    for (u, w, g) in UNITS {
        if tail_l == *u || (tail.is_empty() && next_l == *u) {
            let used = if tail.is_empty() { 2 } else { 1 };
            let mut v = if frac.is_some() {
                number(n, frac.as_deref(), *g)
            } else {
                before_noun(n, *g)
            };
            v.extend(w.split(' ').map(String::from));
            return reading(used, v, SpanKind::Measure, value);
        }
    }
    if !tail.is_empty() {
        return None;
    }
    // A day before a month name: 15 במרץ 2024.
    if frac.is_none() && (1..=31).contains(&n) {
        if let Some(m) = next.and_then(month_word) {
            let year = texts
                .get(i + 2)
                .and_then(|y| parse_number(y))
                .filter(|(y, f)| f.is_none() && (1000..3000).contains(y));
            let used = if year.is_some() { 3 } else { 2 };
            return reading(used, date(n, m, year.map(|y| y.0)), SpanKind::Date, value);
        }
    }
    // An ordinal after one of the listed nouns (המאה ה-21) is read by the
    // prefix path; here the number itself after such a noun.
    if frac.is_none() {
        if let Some(prev) = i.checked_sub(1).map(|k| letters(texts[k])) {
            if let Some((_, g)) = ORDINAL_NOUNS.iter().find(|(w, _)| *w == prev) {
                return reading(1, ordinal(n, *g), SpanKind::Ordinal, value);
            }
        }
    }
    // Leading zeros and long strings: digit by digit.
    if frac.is_none() && (num.len() > 1 && num.starts_with('0') || num.len() > 12) {
        return reading(1, digits(num), SpanKind::Digits, value);
    }
    let g = if frac.is_some() {
        Gender::F
    } else {
        next.and_then(noun_gender).unwrap_or(Gender::F)
    };
    let words = if frac.is_some() {
        number(n, frac.as_deref(), g)
    } else if next.and_then(noun_gender).is_some() {
        before_noun(n, g)
    } else {
        cardinal(n, g)
    };
    let kind = if frac.is_some() {
        SpanKind::Decimal
    } else if (1900..2100).contains(&n) && num.len() == 4 && !natural {
        SpanKind::Year
    } else {
        SpanKind::Number
    };
    reading(1, words, kind, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(texts: &[&str]) -> String {
        let r = read(texts, 0, true).expect("a reading");
        super::super::strip_marks(&r.words.join(" ")).replace('ˈ', "")
    }

    #[test]
    fn readings() {
        assert_eq!(plain(&["5"]), "חמש");
        assert_eq!(plain(&["5", "ספרים"]), "חמישה");
        assert_eq!(plain(&["2", "ספרים"]), "שני");
        assert_eq!(plain(&["3.5"]), "שלוש נקודה חמש");
        assert_eq!(plain(&["₪12.50"]), "שנים עשר שקלים וחמישים אגורות");
        assert_eq!(plain(&["50", "ש\"ח"]), "חמישים שקלים");
        assert_eq!(plain(&["10:30"]), "עשר ושלושים");
        assert_eq!(plain(&["15/3/2024"]), "חמישה עשר במרץ אלפיים עשרים וארבע");
        assert_eq!(plain(&["ב-200"]), "במאתיים");
        assert_eq!(plain(&["50%"]), "חמישים אחוז");
        assert_eq!(plain(&["ד\"ר"]), "דוקטור");
    }
}
