//! Arabic numbers, money, dates, clock times, units and abbreviations as
//! words, for the phonemiser and for normalise-only mode.
//!
//! The words are written with their marks ([`super::numbers`]): the
//! phonemiser reads them as written, normalise-only mode writes them
//! without marks (as Arabic is usually written). Digits are ASCII, Arabic-
//! Indic (٠–٩) or Extended Arabic-Indic (۰–۹); the decimal sign is `.`, `٫`
//! or a comma not followed by a group of three digits; `,` and `٬` group
//! thousands.

use super::numbers::{
    cardinal, construct, counted, form_after, ordinal, pausal, Case, Gender, Noun,
};
use crate::normalize_api::SpanKind;

/// How numbers are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Full readings with case endings and agreement (improved mode,
    /// normalise-only mode).
    Full,
    /// The same readings in pausal spelling, no case endings (compatible
    /// mode, natural normalisation).
    Pausal,
    /// Every number as a plain masculine cardinal in pausal spelling, as the
    /// reference reads digits (compatible mode, `Normalize::EspeakLike`).
    Plain,
}

/// The reading of one or more chunks.
#[derive(Clone, Debug)]
pub struct Reading {
    /// How many chunks it covers.
    pub used: usize,
    /// The words, with marks.
    pub words: Vec<String>,
    /// What was read.
    pub kind: SpanKind,
    /// The number read (ASCII digits).
    pub value: Option<String>,
}

fn ascii(s: &str) -> String {
    s.chars()
        .map(|c| match crate::text::indic_digit(c) {
            Some(d) if !c.is_ascii_digit() => char::from(b'0' + d),
            _ => c,
        })
        .collect()
}

/// The ASCII form of a chunk with Arabic digit and separator signs.
fn normal(s: &str) -> String {
    ascii(s)
        .chars()
        .map(|c| match c {
            '٫' => '.',
            '٬' => ',',
            '٪' => '%',
            '−' => '-',
            c => c,
        })
        .collect()
}

fn is_int(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A number as written (digits, grouping, one decimal sign): its integer
/// part and fraction digits.
fn parse_number(s: &str) -> Option<(u64, Option<String>)> {
    let s = s.trim();
    if s.is_empty() || !s.as_bytes()[0].is_ascii_digit() {
        return None;
    }
    let (int, frac) = match s.find('.') {
        Some(k) => (&s[..k], Some(&s[k + 1..])),
        None => {
            // A comma not followed by exactly three digits is a decimal comma.
            let groups: Vec<&str> = s.split(',').collect();
            if groups.len() == 2 && groups[1].len() != 3 && is_int(groups[1]) {
                (groups[0], Some(groups[1]))
            } else {
                (s, None)
            }
        }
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
    if !is_int(&digits) || digits.len() > 15 {
        return None;
    }
    if let Some(f) = frac {
        if !is_int(f) {
            return None;
        }
    }
    Some((digits.parse().ok()?, frac.map(String::from)))
}

fn finish(words: Vec<String>, style: Style) -> Vec<String> {
    if style == Style::Full {
        words
    } else {
        words.iter().map(|w| pausal(w)).collect()
    }
}

/// A number with an optional fraction: صِفْرٌ فَاصِلَةٌ خَمْسَةٌ وَعِشْرُونَ.
fn number(n: u64, frac: Option<&str>, g: Gender, c: Case) -> Vec<String> {
    let mut w = cardinal(n, g, c);
    if let Some(f) = frac.filter(|f| !f.is_empty()) {
        w.push("فَاصِلَةٌ".into());
        let zeros = f.len() - f.trim_start_matches('0').len();
        for _ in 0..zeros {
            w.push("صِفْرٌ".into());
        }
        let rest = f.trim_start_matches('0');
        if !rest.is_empty() {
            if rest.len() > 6 {
                for d in rest.bytes() {
                    w.extend(cardinal(u64::from(d - b'0'), Gender::M, c));
                }
            } else if let Ok(v) = rest.parse::<u64>() {
                w.extend(cardinal(v, Gender::M, c));
            }
        }
    }
    w
}

const fn noun(
    one: &'static str,
    two: &'static str,
    plural: &'static str,
    acc: &'static str,
    gen: &'static str,
    gender: Gender,
) -> Noun {
    Noun {
        one,
        two,
        plural,
        acc,
        gen,
        gender,
    }
}

/// Currencies: the signs and abbreviations that name them, the unit and the
/// hundredth.
const CURRENCIES: &[(&[&str], Noun, Noun)] = &[
    (
        &["ر.س", "ر.س.", "ريال", "SAR"],
        noun(
            "رِيَالٌ سُعُودِيٌّ",
            "رِيَالَانِ سُعُودِيَّانِ",
            "رِيَالَاتٍ سُعُودِيَّةٍ",
            "رِيَالًا سُعُودِيًّا",
            "رِيَالٍ سُعُودِيٍّ",
            Gender::M,
        ),
        noun("هَلَلَةٌ", "هَلَلَتَانِ", "هَلَلَاتٍ", "هَلَلَةً", "هَلَلَةٍ", Gender::F),
    ),
    (
        &["د.إ", "د.إ.", "درهم", "AED"],
        noun(
            "دِرْهَمٌ إِمَارَاتِيٌّ",
            "دِرْهَمَانِ إِمَارَاتِيَّانِ",
            "دَرَاهِمَ إِمَارَاتِيَّةٍ",
            "دِرْهَمًا إِمَارَاتِيًّا",
            "دِرْهَمٍ إِمَارَاتِيٍّ",
            Gender::M,
        ),
        noun("فِلْسٌ", "فِلْسَانِ", "فُلُوسٍ", "فِلْسًا", "فِلْسٍ", Gender::M),
    ),
    (
        &["ج.م", "ج.م.", "جنيه", "EGP"],
        noun(
            "جُنَيْهٌ مِصْرِيٌّ",
            "جُنَيْهَانِ مِصْرِيَّانِ",
            "جُنَيْهَاتٍ مِصْرِيَّةٍ",
            "جُنَيْهًا مِصْرِيًّا",
            "جُنَيْهٍ مِصْرِيٍّ",
            Gender::M,
        ),
        noun("قِرْشٌ", "قِرْشَانِ", "قُرُوشٍ", "قِرْشًا", "قِرْشٍ", Gender::M),
    ),
    (
        &["$", "US$", "USD", "دولار"],
        noun("دُولَارٌ", "دُولَارَانِ", "دُولَارَاتٍ", "دُولَارًا", "دُولَارٍ", Gender::M),
        noun("سِنْتٌ", "سِنْتَانِ", "سِنْتَاتٍ", "سِنْتًا", "سِنْتٍ", Gender::M),
    ),
    (
        &["£", "GBP", "إسترليني"],
        noun(
            "جُنَيْهٌ إِسْتِرْلِينِيٌّ",
            "جُنَيْهَانِ إِسْتِرْلِينِيَّانِ",
            "جُنَيْهَاتٍ إِسْتِرْلِينِيَّةٍ",
            "جُنَيْهًا إِسْتِرْلِينِيًّا",
            "جُنَيْهٍ إِسْتِرْلِينِيٍّ",
            Gender::M,
        ),
        noun("بِنْسٌ", "بِنْسَانِ", "بِنْسَاتٍ", "بِنْسًا", "بِنْسٍ", Gender::M),
    ),
    (
        &["₹", "INR", "روبية"],
        noun("رُوبِيَّةٌ", "رُوبِيَّتَانِ", "رُوبِيَّاتٍ", "رُوبِيَّةً", "رُوبِيَّةٍ", Gender::F),
        noun("بَيْسَةٌ", "بَيْسَتَانِ", "بَيْسَاتٍ", "بَيْسَةً", "بَيْسَةٍ", Gender::F),
    ),
    (
        &["€", "EUR", "يورو"],
        noun("يُورُو", "يُورُو", "يُورُو", "يُورُو", "يُورُو", Gender::M),
        noun("سِنْتٌ", "سِنْتَانِ", "سِنْتَاتٍ", "سِنْتًا", "سِنْتٍ", Gender::M),
    ),
];

/// Units after a number.
const UNITS: &[(&[&str], Noun)] = &[
    (
        &["كم"],
        noun(
            "كِيلُومِتْرٌ",
            "كِيلُومِتْرَانِ",
            "كِيلُومِتْرَاتٍ",
            "كِيلُومِتْرًا",
            "كِيلُومِتْرٍ",
            Gender::M,
        ),
    ),
    (
        &["م"],
        noun("مِتْرٌ", "مِتْرَانِ", "أَمْتَارٍ", "مِتْرًا", "مِتْرٍ", Gender::M),
    ),
    (
        &["سم"],
        noun(
            "سَنْتِيمِتْرٌ",
            "سَنْتِيمِتْرَانِ",
            "سَنْتِيمِتْرَاتٍ",
            "سَنْتِيمِتْرًا",
            "سَنْتِيمِتْرٍ",
            Gender::M,
        ),
    ),
    (
        &["مم", "ملم"],
        noun(
            "مِلِّيمِتْرٌ",
            "مِلِّيمِتْرَانِ",
            "مِلِّيمِتْرَاتٍ",
            "مِلِّيمِتْرًا",
            "مِلِّيمِتْرٍ",
            Gender::M,
        ),
    ),
    (
        &["كغ", "كجم", "كلغ"],
        noun(
            "كِيلُوغْرَامٌ",
            "كِيلُوغْرَامَانِ",
            "كِيلُوغْرَامَاتٍ",
            "كِيلُوغْرَامًا",
            "كِيلُوغْرَامٍ",
            Gender::M,
        ),
    ),
    (
        &["غ", "جم", "غرام"],
        noun("غْرَامٌ", "غْرَامَانِ", "غْرَامَاتٍ", "غْرَامًا", "غْرَامٍ", Gender::M),
    ),
    (
        &["ل"],
        noun("لِتْرٌ", "لِتْرَانِ", "لِتْرَاتٍ", "لِتْرًا", "لِتْرٍ", Gender::M),
    ),
    (
        &["كم/س", "كم/ساعة"],
        noun(
            "كِيلُومِتْرٌ فِي السَّاعَةِ",
            "كِيلُومِتْرَانِ فِي السَّاعَةِ",
            "كِيلُومِتْرَاتٍ فِي السَّاعَةِ",
            "كِيلُومِتْرًا فِي السَّاعَةِ",
            "كِيلُومِتْرٍ فِي السَّاعَةِ",
            Gender::M,
        ),
    ),
];

const MINUTE: Noun = noun("دَقِيقَةٌ", "دَقِيقَتَانِ", "دَقَائِقَ", "دَقِيقَةً", "دَقِيقَةٍ", Gender::F);

/// Gregorian month names (Egypt and the Gulf) and their Levantine and Iraqi
/// names, then the Hijri months; CLDR (`ar`, format, wide) and Wikipedia
/// "Arabic names of calendar months".
const MONTHS: [&str; 12] = [
    "يَنَايِرَ",
    "فِبْرَايِرَ",
    "مَارِسَ",
    "أَبْرِيلَ",
    "مَايُو",
    "يُونْيُو",
    "يُولْيُو",
    "أُغُسْطُسَ",
    "سِبْتَمْبِرَ",
    "أُكْتُوبَرَ",
    "نُوفَمْبِرَ",
    "دِيسَمْبِرَ",
];
const MONTH_SPELLINGS: [&[&str]; 12] = [
    &["يناير", "كانون الثاني"],
    &["فبراير", "شباط"],
    &["مارس", "آذار"],
    &["أبريل", "ابريل", "إبريل", "نيسان"],
    &["مايو", "أيار"],
    &["يونيو", "يونية", "حزيران"],
    &["يوليو", "يولية", "تموز"],
    &["أغسطس", "اغسطس", "آب"],
    &["سبتمبر", "أيلول"],
    &["أكتوبر", "اكتوبر", "تشرين الأول"],
    &["نوفمبر", "تشرين الثاني"],
    &["ديسمبر", "كانون الأول"],
];
const HIJRI: [&str; 12] = [
    "مُحَرَّمٍ",
    "صَفَرٍ",
    "رَبِيعٍ الْأَوَّلِ",
    "رَبِيعٍ الْآخِرِ",
    "جُمَادَى الْأُولَى",
    "جُمَادَى الْآخِرَةِ",
    "رَجَبٍ",
    "شَعْبَانَ",
    "رَمَضَانَ",
    "شَوَّالٍ",
    "ذِي الْقَعْدَةِ",
    "ذِي الْحِجَّةِ",
];
const HIJRI_SPELLINGS: [&[&str]; 12] = [
    &["محرم"],
    &["صفر"],
    &["ربيع الأول"],
    &["ربيع الآخر", "ربيع الثاني"],
    &["جمادى الأولى", "جمادى الأول"],
    &["جمادى الآخرة", "جمادى الثانية"],
    &["رجب"],
    &["شعبان"],
    &["رمضان"],
    &["شوال"],
    &["ذو القعدة"],
    &["ذو الحجة"],
];

/// Abbreviations read alone.
const ABBREVIATIONS: &[(&str, &str)] = &[
    ("د", "الدُّكْتُورُ"),
    ("أ", "الْأُسْتَاذُ"),
    ("ق.م", "قَبْلَ الْمِيلَادِ"),
    ("ص.ب", "صُنْدُوقُ بَرِيدٍ"),
    ("إلخ", "إِلَى آخِرِهِ"),
    ("الخ", "إِلَى آخِرِهِ"),
    ("ش", "شَارِعُ"),
    ("ت", "هَاتِفٌ"),
];

/// The plain letters of a word (marks and tatweel dropped).
fn letters(s: &str) -> String {
    super::strip_marks(s)
}

fn month_of(texts: &[&str], i: usize) -> Option<(usize, usize, bool)> {
    // (month 0-11, chunks used, Hijri)
    let one = letters(texts.get(i)?);
    let two = texts.get(i + 1).map(|t| format!("{one} {}", letters(t)));
    for (k, names) in HIJRI_SPELLINGS.iter().enumerate() {
        if two.as_deref().is_some_and(|t| names.contains(&t)) {
            return Some((k, 2, true));
        }
        if names.contains(&one.as_str()) {
            return Some((k, 1, true));
        }
    }
    for (k, names) in MONTH_SPELLINGS.iter().enumerate() {
        if two.as_deref().is_some_and(|t| names.contains(&t)) {
            return Some((k, 2, false));
        }
        if names.contains(&one.as_str()) {
            return Some((k, 1, false));
        }
    }
    None
}

fn hijri_mark(s: Option<&&str>) -> bool {
    s.is_some_and(|s| matches!(letters(s).as_str(), "هـ" | "ه" | "هجري" | "هجرية"))
}

/// The day, month and year of a date: الْخَامِسَ عَشَرَ مِنْ مَارِسَ عَامَ
/// أَلْفَيْنِ وَأَرْبَعَةٍ وَعِشْرِينَ.
fn date(day: u64, month: usize, year: Option<u64>, hijri: bool, style: Style) -> Vec<String> {
    let mut w = ordinal(day, Gender::M, Case::Nom);
    w.push("مِنْ".into());
    let m = if hijri { HIJRI[month] } else { MONTHS[month] };
    w.extend(m.split(' ').map(String::from));
    if let Some(y) = year {
        w.push("عَامَ".into());
        w.extend(cardinal(y, Gender::M, Case::Gen));
        if hijri {
            w.push("لِلْهِجْرَةِ".into());
        }
    }
    finish(w, style)
}

/// A clock time: السَّاعَةُ الْعَاشِرَةُ وَالنِّصْفُ.
fn clock(h: u64, m: u64, with_hour_word: bool, style: Style) -> Vec<String> {
    let mut w = Vec::new();
    if with_hour_word {
        w.push("السَّاعَةُ".to_string());
    }
    let hour = |h: u64| {
        let h = if h == 0 { 12 } else { h };
        ordinal(h, Gender::F, Case::Nom)
    };
    match m {
        0 => w.extend(hour(h)),
        15 => {
            w.extend(hour(h));
            w.push("وَالرُّبْعُ".into());
        }
        20 => {
            w.extend(hour(h));
            w.push("وَالثُّلْثُ".into());
        }
        30 => {
            w.extend(hour(h));
            w.push("وَالنِّصْفُ".into());
        }
        40 if h < 24 => {
            w.extend(hour((h + 1) % 24));
            w.push("إِلَّا".into());
            w.push("ثُلْثًا".into());
        }
        45 if h < 24 => {
            w.extend(hour((h + 1) % 24));
            w.push("إِلَّا".into());
            w.push("رُبْعًا".into());
        }
        _ => {
            w.extend(hour(h));
            let mut mm = counted(m, &MINUTE);
            mm[0] = format!("وَ{}", mm[0]);
            w.extend(mm);
        }
    }
    finish(w, style)
}

/// A date written with digits: D/M/Y, D-M-Y, D.M.Y or Y-M-D.
fn digit_date(s: &str) -> Option<(u64, usize, u64)> {
    let sep = ['/', '-', '.']
        .into_iter()
        .find(|&c| s.matches(c).count() == 2)?;
    let p: Vec<&str> = s.split(sep).collect();
    if !p.iter().all(|x| is_int(x)) {
        return None;
    }
    let v: Vec<u64> = p.iter().map(|x| x.parse().unwrap_or(0)).collect();
    let (d, m, y) = if p[0].len() == 4 {
        (v[2], v[1], v[0])
    } else if p[2].len() == 4 || p[2].len() == 2 {
        (v[0], v[1], v[2])
    } else {
        return None;
    };
    if (1..=31).contains(&d) && (1..=12).contains(&m) {
        Some((d, (m - 1) as usize, y))
    } else {
        None
    }
}

/// The gender of the noun after a number: feminine for -ة and -ات.
fn gender_of(next: Option<&&str>) -> Gender {
    let Some(n) = next else {
        return Gender::M;
    };
    let l = letters(n);
    if l.ends_with('ة') || l.ends_with("ات") && l.chars().count() > 3 {
        Gender::F
    } else {
        Gender::M
    }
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

/// Read chunk `i` of a clause (and the chunks after it that belong to it),
/// or `None` when it is not a number, a sign or an abbreviation.
pub fn read(texts: &[&str], i: usize, style: Style) -> Option<Reading> {
    let raw = texts[i].trim_matches(|c: char| matches!(c, '(' | ')' | '"' | '«' | '»'));
    // A proclitic glued to a number (و50%, بـ20): read the rest and put the
    // proclitic before its first word.
    for (p, w) in [("و", "وَ"), ("ف", "فَ"), ("ب", "بِ"), ("ل", "لِ"), ("ك", "كَ")] {
        if let Some(rest) = raw.strip_prefix(p) {
            let rest = rest.trim_start_matches('ـ');
            if rest.starts_with(|c: char| c.is_numeric() || matches!(c, '$' | '€' | '%' | '-')) {
                let mut sub: Vec<&str> = texts.to_vec();
                sub[i] = rest;
                let mut r = read(&sub, i, style)?;
                if let Some(first) = r.words.first_mut() {
                    *first = format!("{w}{first}");
                }
                return Some(r);
            }
        }
    }
    let t = normal(raw);
    let next = texts.get(i + 1).map(|s| normal(s));
    let prev = i.checked_sub(1).map(|k| letters(texts[k]));
    let plain = style == Style::Plain;
    let full = style == Style::Full;
    // Abbreviations.
    let l = letters(raw);
    if !t.chars().any(|c| c.is_ascii_digit()) {
        if let Some((_, w)) = ABBREVIATIONS.iter().find(|(a, _)| *a == l) {
            // م and هـ after a year: ميلادي, هجري; the others always.
            return reading(
                1,
                finish(w.split(' ').map(String::from).collect(), style),
                SpanKind::Abbreviation,
                None,
            );
        }
        // م and هـ after a year: مِيلَادِيًّا, هِجْرِيًّا.
        if prev.as_deref().is_some_and(|p| is_int(&normal(p))) {
            let w = match l.as_str() {
                "م" => "مِيلَادِيًّا",
                "هـ" | "ه" => "هِجْرِيًّا",
                _ => "",
            };
            if !w.is_empty() {
                return reading(
                    1,
                    finish(vec![w.into()], style),
                    SpanKind::Abbreviation,
                    None,
                );
            }
        }
        return None;
    }
    // "الـ5", "ال5": an ordinal with the article.
    for p in ["الـ", "ال"] {
        if let Some(n) = t.strip_prefix(p).filter(|n| is_int(n)) {
            let v: u64 = n.parse().ok()?;
            let words = if plain {
                cardinal(v, Gender::M, Case::Nom)
            } else {
                ordinal(v, gender_of(texts.get(i + 1)), Case::Nom)
            };
            return reading(1, finish(words, style), SpanKind::Ordinal, Some(n.into()));
        }
    }
    // Currency sign before or after the amount: $5, 5$, €10.
    for (signs, unit, cent) in CURRENCIES {
        for s in signs.iter().filter(|s| s.chars().count() == 1) {
            let amount = t.strip_prefix(s).or_else(|| t.strip_suffix(s));
            if let Some(a) = amount.and_then(parse_number) {
                let v = a.0.to_string();
                return reading(1, money(a, unit, cent, style), SpanKind::Money, Some(v));
            }
        }
    }
    // Percent.
    if let Some(a) = t
        .strip_suffix('%')
        .or_else(|| t.strip_prefix('%'))
        .and_then(parse_number)
    {
        let mut w = number(a.0, a.1.as_deref(), Gender::M, Case::Nom);
        if !plain {
            w.push("بِالْمِئَةِ".into());
        }
        return reading(
            1,
            finish(w, style),
            SpanKind::Percent,
            Some(a.0.to_string()),
        );
    }
    // Clock times: 10:30, optionally with صباحا / مساء after them.
    if let Some((h, m)) = t.split_once(':') {
        if is_int(h) && is_int(m) && m.len() == 2 && !plain {
            let (h, m): (u64, u64) = (h.parse().ok()?, m.parse().ok()?);
            if h <= 24 && m < 60 {
                let hour_word = prev.as_deref() != Some("الساعة");
                let mut w = clock(h, m, hour_word, style);
                let mut used = 1;
                match next.as_deref().map(letters).as_deref() {
                    Some("ص" | "صباحا" | "صباحاً") => {
                        w.extend(finish(vec!["صَبَاحًا".into()], style));
                        used = 2;
                    }
                    Some("م" | "مساء" | "مساءً") => {
                        w.extend(finish(vec!["مَسَاءً".into()], style));
                        used = 2;
                    }
                    _ => {}
                }
                return reading(used, w, SpanKind::Time, None);
            }
        }
    }
    // Compatible mode with the reference's digit reading: a time, a date or
    // a range is read as its numbers one after the other.
    if plain && t.contains([':', '/', '-']) && !t.starts_with('-') {
        let groups: Vec<&str> = t.split([':', '/', '-']).collect();
        if groups.len() > 1 && groups.iter().all(|g| is_int(g) && g.len() <= 6) {
            let words = groups
                .iter()
                .flat_map(|g| cardinal(g.parse().unwrap_or(0), Gender::M, Case::Nom))
                .collect();
            return reading(1, finish(words, style), SpanKind::Number, None);
        }
    }
    // Dates with digits; a Hijri date has هـ after it.
    if let Some((d, m, y)) = digit_date(&t).filter(|_| !plain) {
        let hijri = hijri_mark(texts.get(i + 1)) || t.ends_with("هـ");
        let used = if hijri_mark(texts.get(i + 1)) { 2 } else { 1 };
        let y = if y < 100 { 2000 + y } else { y };
        return reading(
            used,
            date(d, m, Some(y), hijri, style),
            SpanKind::Date,
            None,
        );
    }
    // Ranges: 10-20.
    if let Some((a, b)) = t.split_once('-').filter(|(a, b)| is_int(a) && is_int(b)) {
        let (a, b): (u64, u64) = (a.parse().ok()?, b.parse().ok()?);
        if !plain && a < b {
            let mut w = cardinal(a, Gender::M, Case::Nom);
            w.push("إِلَى".into());
            w.extend(cardinal(b, Gender::M, Case::Gen));
            return reading(1, finish(w, style), SpanKind::Range, None);
        }
    }
    // A sign or letter glued to the number (5كم, -7).
    let (neg, body) = match t.strip_prefix('-') {
        Some(b) if b.starts_with(|c: char| c.is_ascii_digit()) => (true, b.to_string()),
        _ => (false, t.clone()),
    };
    let numeric_end = body
        .char_indices()
        .find(|&(_, c)| !(c.is_ascii_digit() || c == '.' || c == ','))
        .map_or(body.len(), |(k, _)| k);
    let (numpart, glued) = body.split_at(numeric_end);
    let numpart = numpart.trim_end_matches(['.', ',']);
    let (n, frac) = parse_number(numpart)?;
    let glued = glued.trim_start_matches(['ـ', ' ']);
    // Telephone numbers and long digit strings: digit by digit.
    if numpart.len() >= 7 && (numpart.starts_with('0') || numpart.len() > 12) && frac.is_none() {
        let words = numpart
            .bytes()
            .flat_map(|d| cardinal(u64::from(d - b'0'), Gender::M, Case::Nom))
            .collect();
        return reading(1, finish(words, style), SpanKind::Phone, None);
    }
    let mut used = 1;
    // A unit or currency after the number (glued or as the next chunk).
    let after = if glued.is_empty() {
        next.clone()
    } else {
        Some(glued.to_string())
    };
    let after_l = after.as_deref().map(letters);
    // A year: عام 2024, 2024م, 1445هـ.
    let year_word = prev
        .as_deref()
        .is_some_and(|p| matches!(p, "عام" | "العام" | "سنة" | "لعام"));
    let era = match after_l.as_deref() {
        Some("م") => Some("مِيلَادِيًّا"),
        Some("هـ" | "ه") => Some("هِجْرِيًّا"),
        _ => None,
    };
    if !plain && frac.is_none() && (year_word || era.is_some()) && (300..=2200).contains(&n) {
        let c = if year_word { Case::Gen } else { Case::Nom };
        let mut w = cardinal(n, Gender::M, c);
        if let Some(e) = era {
            w.push(e.into());
            used += usize::from(glued.is_empty());
        }
        return reading(used, finish(w, style), SpanKind::Year, Some(n.to_string()));
    }
    if !plain {
        if let Some(a) = after_l.as_deref() {
            let one_more = usize::from(glued.is_empty());
            for (signs, unit, cent) in CURRENCIES {
                if signs.contains(&a) {
                    return reading(
                        used + one_more,
                        money((n, frac), unit, cent, style),
                        SpanKind::Money,
                        Some(n.to_string()),
                    );
                }
            }
            if frac.is_none() {
                for (signs, unit) in UNITS {
                    if signs.contains(&a) {
                        let mut w = counted(n, unit);
                        if neg {
                            w.insert(0, "سَالِبُ".into());
                        }
                        return reading(
                            used + one_more,
                            finish(w, style),
                            SpanKind::Measure,
                            Some(n.to_string()),
                        );
                    }
                }
            }
            // A date with the month in words: 15 مارس 2024.
            if glued.is_empty() && (1..=31).contains(&n) && frac.is_none() {
                if let Some((m, k, hijri)) = month_of(texts, i + 1) {
                    let ys = texts.get(i + 1 + k).map(|s| normal(s));
                    let year = ys
                        .as_deref()
                        .filter(|y| is_int(y) && y.len() <= 4)
                        .and_then(|y| y.parse().ok());
                    used += k + usize::from(year.is_some());
                    let hijri = hijri || hijri_mark(texts.get(i + used));
                    if hijri && hijri_mark(texts.get(i + used)) {
                        used += 1;
                    }
                    return reading(used, date(n, m, year, hijri, style), SpanKind::Date, None);
                }
            }
        }
        if !glued.is_empty() {
            return None;
        }
    } else if !glued.is_empty() {
        // Compatible mode: the number, then the letters read as a word.
        used = 1;
    }
    let g = if plain || frac.is_some() {
        Gender::M
    } else {
        gender_of(texts.get(i + 1))
    };
    let mut w = Vec::new();
    if neg {
        w.push(
            if full {
                "سَالِبُ"
            } else {
                "سَالِب"
            }
            .to_string(),
        );
    }
    // Before the noun it counts, 3–10 and the hundreds are in construct
    // (ثَلَاثُ سَيَّارَاتٍ).
    let noun_next = texts.get(i + 1).is_some_and(|x| super::has_arabic(x))
        && !plain
        && frac.is_none()
        && n >= 3
        && form_after(n) != 1;
    if noun_next {
        w.extend(construct(n, g, Case::Nom));
    } else {
        w.extend(number(n, frac.as_deref(), g, Case::Nom));
    }
    if plain && !glued.is_empty() {
        w.push(glued.to_string());
    }
    let kind = if frac.is_some() {
        SpanKind::Decimal
    } else {
        SpanKind::Number
    };
    reading(used, finish(w, style), kind, Some(n.to_string()))
}

/// An amount of money: the unit counted, then wa- and the hundredths.
fn money(a: (u64, Option<String>), unit: &Noun, cent: &Noun, style: Style) -> Vec<String> {
    let (n, frac) = a;
    let mut w = counted(n, unit);
    if let Some(f) = frac.filter(|f| !f.is_empty() && f.len() <= 2) {
        let c: u64 = format!("{f:0<2}").parse().unwrap_or(0);
        if c > 0 {
            let mut cw = counted(c, cent);
            cw[0] = format!("وَ{}", cw[0]);
            w.extend(cw);
        }
    }
    finish(w, style)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(t: &str) -> String {
        let texts: Vec<&str> = t.split(' ').collect();
        read(&texts, 0, Style::Full)
            .map(|r| r.words.join(" "))
            .unwrap_or_default()
    }

    #[test]
    fn readings() {
        assert_eq!(r("٢٥"), "خَمْسَةٌ وَعِشْرُونَ");
        assert_eq!(r("3 سيارات"), "ثَلَاثُ");
        assert_eq!(r("عام 2024"), "");
        assert_eq!(r("3.5"), "ثَلَاثَةٌ فَاصِلَةٌ خَمْسَةٌ");
        assert_eq!(r("50 ر.س"), "خَمْسُونَ رِيَالًا سُعُودِيًّا");
        assert_eq!(r("$5"), "خَمْسَةُ دُولَارَاتٍ");
        assert_eq!(r("50%"), "خَمْسُونَ بِالْمِئَةِ");
        assert_eq!(r("10:30"), "السَّاعَةُ الْعَاشِرَةُ وَالنِّصْفُ");
        assert_eq!(r("15/3/2024"), "الْخَامِسَ عَشَرَ مِنْ مَارِسَ عَامَ أَلْفَيْنِ وَأَرْبَعَةٍ وَعِشْرِينَ");
        assert_eq!(r("الـ5"), "الْخَامِسُ");
        assert_eq!(r("5 كم"), "خَمْسَةُ كِيلُومِتْرَاتٍ");
    }
}
