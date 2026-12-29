//! Tagalog (Filipino): numbers, money, clock times, dates and ordinals as
//! words, for the phonemiser and for normalise-only mode, and the test for
//! English words inside Tagalog text (Taglish).
//!
//! Filipinos count in two systems. The Tagalog numbers (isa, dalawa, …,
//! dalawampu't isa, isang daan) are the written standard and are used here
//! for counting, ordinals (ika-), percentages, decimals, years and dates.
//! Amounts of money and clock times are said in the numbers that came from
//! Spanish (uno, dos, …, beinte, singkuwenta, siyento), as most speakers say
//! them: ₱50 singkuwenta pesos, 3:30 alas tres y medya. Amounts of a thousand
//! pesos and more are said in Tagalog (isang libo at limang daang piso). A
//! number written before a word takes the linker -ng / na (3 aso: tatlong
//! aso). Dates written with digits are month/day/year, as in the
//! Philippines (a first part above 12 is the day). Number words: Schachter
//! and Otanes, Tagalog Reference Grammar (1972), §9; Komisyon sa Wikang
//! Filipino, Ortograpiyang Pambansa (2013) for the spelling of the Spanish
//! forms; month names from Unicode CLDR `common/main/fil.xml`.

use crate::normalize_api::SpanKind;

/// The reading of one or more chunks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// How many chunks it covers.
    pub used: usize,
    /// The words, separated by spaces.
    pub words: String,
    /// What was read.
    pub kind: SpanKind,
    /// The number read (ASCII digits).
    pub value: Option<String>,
}

const ONES: [&str; 10] = [
    "sero", "isa", "dalawa", "tatlo", "apat", "lima", "anim", "pito", "walo", "siyam",
];
const TEENS: [&str; 10] = [
    "sampu",
    "labing-isa",
    "labindalawa",
    "labintatlo",
    "labing-apat",
    "labinlima",
    "labing-anim",
    "labimpito",
    "labingwalo",
    "labinsiyam",
];
const TENS: [&str; 10] = [
    "",
    "sampu",
    "dalawampu",
    "tatlumpu",
    "apatnapu",
    "limampu",
    "animnapu",
    "pitumpu",
    "walumpu",
    "siyamnapu",
];
const ES_ONES: [&str; 10] = [
    "sero", "uno", "dos", "tres", "kuwatro", "singko", "sais", "siyete", "otso", "nuwebe",
];
const ES_TEENS: [&str; 10] = [
    "diyes",
    "onse",
    "dose",
    "trese",
    "katorse",
    "kinse",
    "disisais",
    "disisiyete",
    "disiotso",
    "disinuwebe",
];
const ES_TENS: [&str; 10] = [
    "",
    "diyes",
    "beinte",
    "treinta",
    "kuwarenta",
    "singkuwenta",
    "sesenta",
    "setenta",
    "otsenta",
    "nobenta",
];
const ES_HUNDREDS: [&str; 10] = [
    "",
    "siyento",
    "dos siyentos",
    "tres siyentos",
    "kuwatro siyentos",
    "kinyentos",
    "sais siyentos",
    "siyete siyentos",
    "otso siyentos",
    "nuwebe siyentos",
];
/// Month names (CLDR `fil`, format, wide).
pub const MONTHS: [&str; 12] = [
    "Enero",
    "Pebrero",
    "Marso",
    "Abril",
    "Mayo",
    "Hunyo",
    "Hulyo",
    "Agosto",
    "Setyembre",
    "Oktubre",
    "Nobyembre",
    "Disyembre",
];

/// Words after which a number takes no linker: particles, pronouns and
/// conjunctions that cannot be what the number counts.
const NO_LINK: &[&str] = &[
    "ang", "ng", "sa", "si", "ni", "kay", "ay", "at", "o", "na", "nang", "pa", "ba", "po", "ho",
    "din", "rin", "lang", "lamang", "naman", "ko", "mo", "niya", "namin", "natin", "ninyo", "nila",
    "kami", "tayo", "kayo", "sila", "ako", "ka", "siya", "para", "mula", "hanggang", "noong",
    "kung", "kapag", "dahil", "pero", "ngunit", "upang", "mga", "ito", "iyan", "iyon", "hindi",
    "daw", "raw", "nga", "pala", "kasi", "yata", "sana", "muna", "man", "may", "beses", "y",
    "pesos", "piso", "ngayon", "noon", "dito", "doon", "diyan", "roon", "rito", "riyan", "lahat",
    "pati", "saka", "tapos", "nito", "niyan", "niyon", "kahit", "bago", "habang",
];

/// Words after which a number from 1000 to 2100 is a year (no linker).
const YEAR_BEFORE: &[&str] = &[
    "noong",
    "ng",
    "sa",
    "taong",
    "nang",
    "mula",
    "hanggang",
    "ngayong",
    "simula",
    "bago",
    "pagkatapos",
    "hulyo",
    "taon",
];

/// `word` with the linker of a modifier: -ng after a vowel, -g after n,
/// a separate na after another consonant.
pub fn link(word: &str) -> String {
    match word.chars().last() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => format!("{word}ng"),
        Some('n') => format!("{word}g"),
        _ => format!("{word} na"),
    }
}

/// A Tagalog count below a hundred.
fn below_hundred(n: u64) -> String {
    match n {
        0..=9 => ONES[n as usize].to_string(),
        10..=19 => TEENS[(n - 10) as usize].to_string(),
        _ => {
            let (t, u) = ((n / 10) as usize, (n % 10) as usize);
            if u == 0 {
                TENS[t].to_string()
            } else {
                format!("{}'t {}", TENS[t], ONES[u])
            }
        }
    }
}

/// `count` (1–999) linked to the word `of` (daan, libo, milyon): isang daan,
/// apat na raan (d after a vowel is r).
fn counted(count: u64, of: &str) -> String {
    let c = link(&below_thousand(count).join(" "));
    if c.ends_with(" na") && of.starts_with('d') {
        format!("{c} r{}", &of[1..])
    } else {
        format!("{c} {of}")
    }
}

/// The parts of a Tagalog count below a thousand (the hundreds, the rest).
fn below_thousand(n: u64) -> Vec<String> {
    let mut parts = Vec::new();
    if n >= 100 {
        parts.push(counted(n / 100, "daan"));
    }
    if n % 100 != 0 || n == 0 {
        parts.push(below_hundred(n % 100));
    }
    parts
}

/// A number in Tagalog words, with "at" before the last part (1,525: isang
/// libo limang daan at dalawampu't lima).
pub fn cardinal(n: u64) -> String {
    if n == 0 {
        return ONES[0].to_string();
    }
    if n >= 1_000_000_000_000 {
        return digits(&n.to_string());
    }
    let mut parts: Vec<String> = Vec::new();
    let mut rest = n;
    for (scale, word) in [
        (1_000_000_000u64, "bilyon"),
        (1_000_000, "milyon"),
        (1_000, "libo"),
    ] {
        if rest >= scale {
            parts.push(counted(rest / scale, word));
            rest %= scale;
        }
    }
    if rest > 0 {
        parts.extend(below_thousand(rest));
    }
    if parts.len() > 1 {
        let last = parts.len() - 1;
        parts[last] = format!("at {}", parts[last]);
    }
    parts.join(" ")
}

/// An ordinal: una, ikalawa, ikatlo, ikaapat, then ika + the number.
pub fn ordinal(n: u64) -> String {
    match n {
        1 => "una".to_string(),
        2 => "ikalawa".to_string(),
        3 => "ikatlo".to_string(),
        _ => format!("ika{}", cardinal(n)),
    }
}

/// A number below a million in the Spanish-derived words (money, time).
pub fn spanish(n: u64) -> String {
    if n >= 1_000_000 {
        return cardinal(n);
    }
    let mut parts: Vec<String> = Vec::new();
    let thousands = n / 1000;
    if thousands == 1 {
        parts.push("mil".to_string());
    } else if thousands > 1 {
        parts.push(format!("{} mil", spanish(thousands)));
    }
    let h = (n % 1000) / 100;
    let r = n % 100;
    if h == 1 && r == 0 {
        parts.push("siyen".to_string());
    } else if h > 0 {
        parts.push(ES_HUNDREDS[h as usize].to_string());
    }
    if r > 0 || n == 0 {
        parts.push(match r {
            0..=9 => ES_ONES[r as usize].to_string(),
            10..=19 => ES_TEENS[(r - 10) as usize].to_string(),
            20..=29 if r % 10 != 0 => format!("beinte {}", ES_ONES[(r % 10) as usize]),
            _ if r % 10 == 0 => ES_TENS[(r / 10) as usize].to_string(),
            _ => format!(
                "{}'y {}",
                ES_TENS[(r / 10) as usize],
                ES_ONES[(r % 10) as usize]
            ),
        });
    }
    parts.join(" ")
}

/// Digits read one by one in Tagalog.
pub fn digits(s: &str) -> String {
    s.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| ONES[d as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

/// A whole number written with digits and commas between groups of three.
fn whole(s: &str) -> Option<u64> {
    if s.is_empty() || !s.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    if s.contains(',') {
        let groups: Vec<&str> = s.split(',').collect();
        if groups[0].is_empty()
            || groups[0].len() > 3
            || groups[1..].iter().any(|g| g.len() != 3)
            || !groups.iter().all(|g| g.chars().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        return groups.concat().parse().ok();
    }
    if !s.chars().all(|c| c.is_ascii_digit()) || s.len() > 15 {
        return None;
    }
    s.parse().ok()
}

/// A number with an optional decimal part: (whole, decimals as written).
fn number(s: &str) -> Option<(u64, Option<&str>)> {
    match s.split_once('.') {
        Some((w, d)) if !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()) => {
            Some((whole(w)?, Some(d)))
        }
        Some(_) => None,
        None => Some((whole(s)?, None)),
    }
}

/// A number with its decimals in Tagalog (3.5: tatlo punto lima).
fn decimal(w: u64, d: Option<&str>) -> String {
    match d {
        Some(d) => format!("{} punto {}", cardinal(w), digits(d)),
        None => cardinal(w),
    }
}

/// The time of day said after an hour of the 24-hour clock.
fn period(h24: u64) -> &'static str {
    match h24 {
        0 => "ng hatinggabi",
        1..=5 => "ng madaling-araw",
        6..=11 => "ng umaga",
        12 => "ng tanghali",
        13..=17 => "ng hapon",
        _ => "ng gabi",
    }
}

/// The hour and minutes in the Spanish-derived words (alas tres y medya).
fn clock(h12: u64, m: u64) -> String {
    let hour = if h12 == 1 {
        "ala una".to_string()
    } else {
        format!("alas {}", spanish(h12))
    };
    match m {
        0 => hour,
        30 => format!("{hour} y medya"),
        1..=9 => format!("{hour} y {}", spanish(m)),
        _ => format!("{hour} {}", spanish(m)),
    }
}

/// "AM", "p.m." and the like: Some(true) for after noon.
fn am_pm(s: &str) -> Option<bool> {
    let t: String = s
        .chars()
        .filter(|c| *c != '.')
        .collect::<String>()
        .to_lowercase();
    match t.as_str() {
        "am" => Some(false),
        "pm" => Some(true),
        _ => None,
    }
}

fn month_index(word: &str) -> Option<usize> {
    let w = word.trim_end_matches([',', '.']).to_lowercase();
    MONTHS.iter().position(|m| m.to_lowercase() == w)
}

/// True when a number before `next` takes the linker: a lower-case word
/// that the number can count.
fn links_to(next: Option<&str>) -> bool {
    let Some(n) = next else {
        return false;
    };
    let lower = n.to_lowercase();
    n.starts_with(|c: char| c.is_lowercase())
        && n.chars().all(|c| c.is_alphabetic() || c == '-')
        && !NO_LINK.contains(&lower.as_str())
        && month_index(n).is_none()
}

fn reading(used: usize, words: String, kind: SpanKind, value: &str) -> Option<Reading> {
    Some(Reading {
        used,
        words,
        kind,
        value: Some(
            value
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '.')
                .collect(),
        ),
    })
}

/// The word for the sign of a foreign currency (Unicode CLDR `fil.xml`).
fn foreign(sign: &str) -> Option<&'static str> {
    Some(match sign {
        "$" | "US$" => "dolyar",
        "€" => "euro",
        "£" => "pound",
        "¥" => "yen",
        "₹" => "rupee",
        _ => return None,
    })
}

/// Money: ₱, P and PHP before the amount; Spanish-derived words below a
/// thousand pesos, Tagalog from a thousand on; centavos in Spanish.
fn money(amount: &str, unit: Option<&str>) -> Option<String> {
    let (w, d) = number(amount)?;
    if let Some(unit) = unit {
        return Some(match d {
            Some(_) => format!("{} {unit}", decimal(w, d)),
            None => format!("{} {unit}", link(&cardinal(w))),
        });
    }
    let cents = match d {
        Some(d) if d.len() <= 2 => {
            let c: u64 = d.parse().ok()?;
            if d.len() == 1 {
                c * 10
            } else {
                c
            }
        }
        Some(_) => return None,
        None => 0,
    };
    let mut out = String::new();
    if w > 0 || cents == 0 {
        out.push_str(&match w {
            1 => "isang piso".to_string(),
            0..=999 => format!("{} pesos", spanish(w)),
            _ => format!("{} piso", link(&cardinal(w))),
        });
    }
    if cents > 0 {
        if !out.is_empty() {
            out.push_str(" at ");
        }
        out.push_str(&if cents == 1 {
            "isang sentimo".to_string()
        } else {
            format!("{} sentimos", spanish(cents))
        });
    }
    Some(out)
}

/// A clock time "H:MM" (with the AM/PM after it): (words, chunks used).
fn time(t: &str, next: Option<&str>) -> Option<(String, usize)> {
    let (h, m) = t.split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (u64, u64) = (h.parse().ok()?, m.parse().ok()?);
    if h > 24 || m > 59 {
        return None;
    }
    let pm = next.and_then(am_pm);
    let (h12, when) = match pm {
        Some(after) if (1..=12).contains(&h) => {
            let h24 = match (after, h) {
                (false, 12) => 0,
                (true, 12) => 12,
                (true, _) => h + 12,
                (false, _) => h,
            };
            (h, Some(period(h24)))
        }
        _ if h == 0 || h == 24 => (12, Some(period(0))),
        _ if h > 12 => (h - 12, Some(period(h))),
        _ => (h, None),
    };
    let mut out = clock(h12, m);
    // The time of day is said only when the text does not say it.
    let says = next.is_some_and(|n| {
        matches!(
            n.to_lowercase().as_str(),
            "ng" | "n.u." | "n.h." | "n.g." | "n.t."
        )
    });
    if let Some(w) = when.filter(|_| !says) {
        out.push(' ');
        out.push_str(w);
    }
    Some((out, 1 + usize::from(pm.is_some())))
}

/// A date of digits: month/day/year (day/month/year when the first part is
/// above 12) or year-month-day.
fn date(t: &str) -> Option<String> {
    let parts: Vec<&str> = t.split(['/', '-', '.']).collect();
    if parts.len() != 3
        || !parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let n: Vec<u64> = parts
        .iter()
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    let (m, d, y) = if parts[0].len() == 4 {
        (n[1], n[2], n[0])
    } else if parts[2].len() == 4 || parts[2].len() == 2 {
        let y = if parts[2].len() == 2 {
            2000 + n[2]
        } else {
            n[2]
        };
        if n[0] > 12 {
            (n[1], n[0], y)
        } else {
            (n[0], n[1], y)
        }
    } else {
        return None;
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(format!(
        "{} ng {} {}",
        ordinal(d),
        MONTHS[m as usize - 1],
        cardinal(y)
    ))
}

/// Fractions said with words of their own; others as "X sa Y".
fn fraction(a: u64, b: u64) -> String {
    match (a, b) {
        (1, 2) => "kalahati".to_string(),
        (1, 3) => "isang-katlo".to_string(),
        (2, 3) => "dalawang-katlo".to_string(),
        (1, 4) => "isang-kapat".to_string(),
        (3, 4) => "tatlong-kapat".to_string(),
        _ => format!("{} sa {}", cardinal(a), cardinal(b)),
    }
}

/// The reading of the chunk `texts[i]` (with the chunks after it it uses),
/// or None when it has no digits that this reader knows.
pub fn read(texts: &[&str], i: usize) -> Option<Reading> {
    let raw = texts[i].trim_matches(|c: char| matches!(c, '(' | ')' | '"' | '“' | '”' | '«' | '»'));
    if !raw.chars().any(|c| c.is_ascii_digit()) {
        // "PHP 300", "₱ 50": the currency written apart from the amount.
        let cur = raw.to_uppercase();
        if matches!(cur.as_str(), "PHP" | "₱" | "PHP." | "P") || raw == "Php" {
            let amount = texts.get(i + 1)?;
            if cur == "P" && !amount.starts_with(|c: char| c.is_ascii_digit()) {
                return None;
            }
            let w = money(amount, None)?;
            return reading(2, w, SpanKind::Money, amount);
        }
        if let Some(unit) = foreign(raw) {
            let amount = texts.get(i + 1)?;
            let w = money(amount, Some(unit))?;
            return reading(2, w, SpanKind::Money, amount);
        }
        return None;
    }
    let next = texts.get(i + 1).copied();
    let prev = i.checked_sub(1).map(|k| texts[k]);
    // Money.
    for (sign, unit) in [
        ("₱", None),
        ("PHP", None),
        ("Php", None),
        ("P", None),
        ("US$", Some("dolyar")),
        ("$", Some("dolyar")),
        ("€", Some("euro")),
        ("£", Some("pound")),
        ("¥", Some("yen")),
        ("₹", Some("rupee")),
    ] {
        if let Some(amount) = raw.strip_prefix(sign) {
            let amount = amount.trim_end_matches(".00").trim_end_matches(".-");
            if amount.starts_with(|c: char| c.is_ascii_digit()) {
                if let Some(w) = money(amount, unit) {
                    return reading(1, w, SpanKind::Money, amount);
                }
            }
        }
    }
    // "5 €", "5€": the sign after the amount.
    if let Some(unit) = next.and_then(foreign) {
        if let Some(w) = money(raw, Some(unit)) {
            return reading(2, w, SpanKind::Money, raw);
        }
    }
    if let Some((k, _)) = raw.char_indices().next_back() {
        if let Some(w) = foreign(&raw[k..]).and_then(|u| money(&raw[..k], Some(u))) {
            return reading(1, w, SpanKind::Money, &raw[..k]);
        }
    }
    // "ika-3": an ordinal, linked to the word it counts.
    let lower = raw.to_lowercase();
    if let Some(n) = lower
        .strip_prefix("ika-")
        .or_else(|| lower.strip_prefix("ika"))
    {
        if let Some(v) = whole(n) {
            let o = ordinal(v);
            let w = if links_to(next) { link(&o) } else { o };
            return reading(1, w, SpanKind::Ordinal, n);
        }
    }
    // "alas-3", "alas 3", "ala-1": the hour in the Spanish-derived words.
    let hour_word = |h: u64| {
        if h == 1 {
            "ala una".to_string()
        } else {
            format!("alas {}", spanish(h))
        }
    };
    for p in ["alas-", "ala-"] {
        if let Some(h) = lower
            .strip_prefix(p)
            .and_then(whole)
            .filter(|h| (1..=12).contains(h))
        {
            return reading(1, hour_word(h), SpanKind::Time, raw);
        }
    }
    if prev.is_some_and(|p| matches!(p.to_lowercase().as_str(), "alas" | "ala")) {
        if let Some(h) = whole(raw).filter(|h| (1..=12).contains(h)) {
            return reading(1, spanish(h), SpanKind::Time, raw);
        }
    }
    // Clock times.
    if let Some((w, used)) = time(raw, next) {
        return reading(used, w, SpanKind::Time, raw);
    }
    // "3 PM".
    if let (Some(h), Some(after)) = (
        whole(raw).filter(|h| (1..=12).contains(h)),
        next.and_then(am_pm),
    ) {
        let h24 = match (after, h) {
            (false, 12) => 0,
            (true, 12) => 12,
            (true, _) => h + 12,
            (false, _) => h,
        };
        return reading(
            2,
            format!("{} {}", clock(h, 0), period(h24)),
            SpanKind::Time,
            raw,
        );
    }
    if let Some(w) = date(raw) {
        return reading(1, w, SpanKind::Date, raw);
    }
    // Percentages ("10%", and "10 %" with the sign written apart).
    let (p, used) = match raw.strip_suffix('%') {
        Some(p) => (Some(p), 1),
        None if next == Some("%") && number(raw).is_some() => (Some(raw), 2),
        None => (None, 1),
    };
    if let Some(p) = p {
        let (w, d) = number(p)?;
        let words = match d {
            Some(_) => format!("{} porsiyento", link(&decimal(w, d))),
            None => format!("{} porsiyento", link(&cardinal(w))),
        };
        return reading(used, words, SpanKind::Percent, p);
    }
    // "50 pesos": Spanish-derived words, as with the sign.
    if let Some((w, None)) = number(raw) {
        if next.is_some_and(|n| n.eq_ignore_ascii_case("pesos")) && w < 1000 {
            return reading(1, spanish(w), SpanKind::Money, raw);
        }
    }
    // "14 Hulyo": the day of a date, an ordinal.
    if let Some(d) = whole(raw).filter(|d| (1..=31).contains(d)) {
        if next.and_then(month_index).is_some() {
            return reading(1, format!("{} ng", ordinal(d)), SpanKind::Date, raw);
        }
    }
    // Telephone numbers and codes written with a leading zero.
    if raw.len() >= 2 && raw.starts_with('0') && raw.chars().all(|c| c.is_ascii_digit()) {
        return reading(1, digits(raw), SpanKind::Digits, raw);
    }
    // Ranges and fractions.
    if let Some((a, b)) = raw.split_once(['-', '–']) {
        if let (Some(a), Some(b)) = (whole(a), whole(b)) {
            return reading(
                1,
                format!("{} hanggang {}", cardinal(a), cardinal(b)),
                SpanKind::Range,
                raw,
            );
        }
    }
    if let Some((a, b)) = raw.split_once('/') {
        if let (Some(a), Some(b)) = (whole(a), whole(b).filter(|b| *b > 0)) {
            return reading(1, fraction(a, b), SpanKind::Fraction, raw);
        }
    }
    // Negative numbers.
    if let Some(n) = raw.strip_prefix(['-', '−']) {
        if let Some((w, d)) = number(n) {
            return reading(1, format!("minus {}", decimal(w, d)), SpanKind::Number, n);
        }
    }
    // Plain numbers, linked to the word they count.
    if let Some((w, d)) = number(raw) {
        let words = decimal(w, d);
        let after_month = prev.and_then(month_index).is_some();
        let year = (1000..=2100).contains(&w)
            && d.is_none()
            && prev.is_some_and(|p| YEAR_BEFORE.contains(&p.to_lowercase().as_str()));
        // "Type 1 diabetes", "Kabanata 3": a number after a capitalised word
        // is a name's or a title's, not a count.
        // (A capital on the first word of the clause is the sentence's.)
        let after_name = i >= 2 && prev.is_some_and(|p| p.starts_with(|c: char| c.is_uppercase()));
        let words = if links_to(next) && !after_month && !year && !after_name {
            link(&words)
        } else {
            words
        };
        let kind = if d.is_some() {
            SpanKind::Decimal
        } else if (1000..=2100).contains(&w) && !raw.contains(',') {
            SpanKind::Year
        } else {
            SpanKind::Number
        };
        return reading(1, words, kind, raw);
    }
    // Anything else with digits (COVID-19, 3G, 1990s): the runs of digits
    // as numbers, the letters as they are.
    let mut words: Vec<String> = Vec::new();
    let mut run = String::new();
    let mut letters = String::new();
    let flush = |run: &mut String, letters: &mut String, words: &mut Vec<String>| {
        if !letters.is_empty() {
            words.push(std::mem::take(letters));
        }
        if !run.is_empty() {
            let r = std::mem::take(run);
            words.push(match whole(&r) {
                Some(v) if !r.starts_with('0') || r == "0" => cardinal(v),
                _ => digits(&r),
            });
        }
    };
    for c in raw.chars() {
        if c.is_ascii_digit() {
            if !letters.is_empty() {
                words.push(std::mem::take(&mut letters));
            }
            run.push(c);
        } else if c.is_alphabetic() {
            if !run.is_empty() {
                flush(&mut run, &mut String::new(), &mut words);
            }
            letters.push(c);
        } else {
            flush(&mut run, &mut letters, &mut words);
        }
    }
    flush(&mut run, &mut letters, &mut words);
    if words.is_empty() {
        return None;
    }
    reading(1, words.join(" "), SpanKind::Number, raw)
}

/// True when `word`, in Tagalog text, is an English word: the English
/// lexicon knows it (`in_english`), the Tagalog lists do not
/// (`tagalog_listed`), and its spelling has something Tagalog spelling does
/// not write (th, sh, ph, ck, ee, ea, ou, a doubled consonant, y after a
/// consonant, c f j q v x z outside a word of Spanish shape).
pub fn is_english(
    word: &str,
    tagalog_listed: impl Fn(&str) -> bool,
    in_english: impl Fn(&str) -> bool,
) -> bool {
    if word.chars().count() < 3 || !word.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    // Capitals of up to four letters are abbreviations, spelled.
    if word.chars().count() <= 4 && word.chars().all(|c| c.is_ascii_uppercase()) {
        return false;
    }
    let lower = word.to_ascii_lowercase();
    if tagalog_listed(&lower) {
        return false;
    }
    let b = lower.as_bytes();
    let vowel = |c: u8| matches!(c, b'a' | b'e' | b'i' | b'o' | b'u');
    let last = b[b.len() - 1];
    let english_only = ["th", "sh", "ph", "ck", "wh", "gh", "ee", "ou", "oa", "tch", "ght"]
        .iter()
        .any(|d| lower.contains(d))
        // ea, but not in Spanish-shaped words (teatro, idea).
        || (lower.contains("ea") && !vowel(last))
        || b.windows(2).any(|w| w[0] == w[1] && !vowel(w[0]) && !matches!(w[0], b'l' | b'r'))
        // y after a consonant and not before a vowel (Kimberly, Taryn; not Tokyo).
        || b.windows(3).any(|w| !vowel(w[0]) && w[0] != b'n' && w[1] == b'y' && !vowel(w[2]))
        || (b.len() >= 2 && !vowel(b[b.len() - 2]) && b[b.len() - 2] != b'n' && last == b'y')
        || lower.ends_with('h');
    let foreign_letters = b
        .iter()
        .any(|c| matches!(c, b'c' | b'f' | b'j' | b'q' | b'v' | b'x' | b'z'))
        || lower.contains("ll");
    // Spanish shape: ending in a vowel or in s, z, n, l, d, r (not -er).
    let spanish_shape = (vowel(last) || matches!(last, b's' | b'z' | b'n' | b'l' | b'd' | b'r'))
        && !lower.ends_with("er");
    (english_only || (foreign_letters && !spanish_shape)) && in_english(&lower)
}
