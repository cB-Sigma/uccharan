//! Amounts of money before a scale word: "₹5 करोड़", "$2 million", "R$ 2
//! milhões", "2 Millionen €". The sign belongs to the whole amount, so its
//! word is said after the scale word (पाँच करोड़ रुपये, "two million dollars"),
//! not between the number and the scale. Used by the phonemiser and by
//! `normalize`, so that both read an amount the same way.

use crate::langdef::Numbers;
use crate::norm::{self, Item};
use crate::Lang;

/// Scale words by language tag: the words (lower case, without nukta) of
/// each value.
const SCALES: &[(&str, &[(u64, &str)])] = &[
    (
        "en",
        &[
            (1_000, "thousand k"),
            (100_000, "lakh lakhs lac lacs"),
            (1_000_000, "million mn mln"),
            (10_000_000, "crore crores cr"),
            (1_000_000_000, "billion bn bln"),
            (1_000_000_000_000, "trillion tn trn"),
        ],
    ),
    (
        "hi",
        &[
            (1_000, "हजार"),
            (100_000, "लाख"),
            (1_000_000, "मिलियन"),
            (10_000_000, "करोड"),
            (1_000_000_000, "अरब बिलियन"),
            (100_000_000_000, "खरब"),
            (1_000_000_000_000, "ट्रिलियन"),
        ],
    ),
    (
        "mr",
        &[
            (1_000_000, "दशलक्ष मिलियन"),
            (1_000_000_000, "बिलियन"),
            (1_000, "हजार"),
            (100_000, "लाख"),
            (10_000_000, "कोटी"),
            (1_000_000_000, "अब्ज"),
        ],
    ),
    (
        "kok",
        &[(1_000, "हजार"), (100_000, "लाख"), (10_000_000, "कोटी")],
    ),
    (
        "ne",
        &[
            (1_000_000, "मिलियन"),
            (1_000, "हजार"),
            (100_000, "लाख"),
            (10_000_000, "करोड"),
            (1_000_000_000, "अर्ब"),
        ],
    ),
    (
        "bn",
        &[
            (1_000_000, "মিলিয়ন"),
            (1_000_000_000, "বিলিয়ন"),
            (1_000, "হাজার"),
            (100_000, "লাখ লক্ষ"),
            (10_000_000, "কোটি"),
        ],
    ),
    (
        "as",
        &[(1_000, "হাজাৰ"), (100_000, "লাখ লক্ষ"), (10_000_000, "কোটি")],
    ),
    (
        "gu",
        &[
            (1_000_000, "મિલિયન"),
            (1_000_000_000, "બિલિયન"),
            (1_000, "હજાર"),
            (100_000, "લાખ"),
            (10_000_000, "કરોડ"),
            (1_000_000_000, "અબજ"),
        ],
    ),
    (
        "pa",
        &[
            (1_000_000, "ਮਿਲੀਅਨ"),
            (1_000, "ਹਜਾਰ"),
            (100_000, "ਲੱਖ"),
            (10_000_000, "ਕਰੋੜ"),
            (1_000_000_000, "ਅਰਬ"),
        ],
    ),
    (
        "or",
        &[(1_000, "ହଜାର"), (100_000, "ଲକ୍ଷ"), (10_000_000, "କୋଟି")],
    ),
    (
        "te",
        &[
            (1_000_000, "మిలియన్"),
            (1_000_000_000, "బిలియన్"),
            (1_000, "వేలు వేల"),
            (100_000, "లక్ష లక్షలు లక్షల"),
            (10_000_000, "కోటి కోట్లు కోట్ల"),
        ],
    ),
    (
        "kn",
        &[
            (1_000_000, "ಮಿಲಿಯನ್"),
            (1_000_000_000, "ಬಿಲಿಯನ್"),
            (1_000, "ಸಾವಿರ"),
            (100_000, "ಲಕ್ಷ"),
            (10_000_000, "ಕೋಟಿ"),
        ],
    ),
    (
        "ta",
        &[
            (1_000_000, "மில்லியன்"),
            (1_000_000_000, "பில்லியன்"),
            (1_000, "ஆயிரம்"),
            (100_000, "லட்சம் இலட்சம்"),
            (10_000_000, "கோடி"),
        ],
    ),
    (
        "ml",
        &[
            (1_000_000, "ദശലക്ഷം മില്യൺ"),
            (1_000_000_000, "ബില്യൺ"),
            (1_000, "ആയിരം"),
            (100_000, "ലക്ഷം"),
            (10_000_000, "കോടി"),
        ],
    ),
    (
        "ur",
        &[
            (1_000_000, "ملین"),
            (1_000_000_000, "بلین"),
            (1_000, "ہزار"),
            (100_000, "لاکھ"),
            (10_000_000, "کروڑ"),
            (1_000_000_000, "ارب"),
        ],
    ),
    (
        "es",
        &[
            (1_000, "mil"),
            (1_000_000, "millón millones"),
            (1_000_000_000_000, "billón billones"),
        ],
    ),
    (
        "ca",
        &[
            (1_000, "mil"),
            (1_000_000, "milió milions"),
            (1_000_000_000_000, "bilió bilions"),
        ],
    ),
    (
        "pt",
        &[
            (1_000, "mil"),
            (1_000_000, "milhão milhões"),
            (1_000_000_000, "bilhão bilhões"),
            (1_000_000_000_000, "trilhão trilhões bilião biliões"),
        ],
    ),
    (
        "fr",
        &[
            (1_000, "mille"),
            (1_000_000, "million millions"),
            (1_000_000_000, "milliard milliards"),
        ],
    ),
    (
        "it",
        &[
            (1_000, "mila"),
            (1_000_000, "milione milioni"),
            (1_000_000_000, "miliardo miliardi"),
        ],
    ),
    (
        "ro",
        &[
            (1_000, "mii"),
            (1_000_000, "milion milioane"),
            (1_000_000_000, "miliard miliarde"),
        ],
    ),
    (
        "de",
        &[
            (1_000, "tausend"),
            (1_000_000, "million millionen"),
            (1_000_000_000, "milliarde milliarden"),
        ],
    ),
    (
        "nl",
        &[
            (1_000, "duizend"),
            (1_000_000, "miljoen"),
            (1_000_000_000, "miljard"),
        ],
    ),
    (
        "sv",
        &[
            (1_000, "tusen"),
            (1_000_000, "miljon miljoner"),
            (1_000_000_000, "miljard miljarder"),
        ],
    ),
    (
        "da",
        &[
            (1_000, "tusind"),
            (1_000_000, "million millioner"),
            (1_000_000_000, "milliard milliarder"),
        ],
    ),
    (
        "nb",
        &[
            (1_000, "tusen"),
            (1_000_000, "million millioner"),
            (1_000_000_000, "milliard milliarder"),
        ],
    ),
    (
        "pl",
        &[
            (1_000, "tysiąc tysiące tysięcy"),
            (1_000_000, "milion miliony milionów"),
            (1_000_000_000, "miliard miliardy miliardów"),
        ],
    ),
    (
        "cs",
        &[
            (1_000, "tisíc tisíce"),
            (1_000_000, "milion miliony milionů"),
            (1_000_000_000, "miliarda miliardy miliard"),
        ],
    ),
    (
        "hu",
        &[
            (1_000, "ezer"),
            (1_000_000, "millió"),
            (1_000_000_000, "milliárd"),
        ],
    ),
    (
        "fi",
        &[
            (1_000, "tuhat tuhatta"),
            (1_000_000, "miljoona miljoonaa"),
            (1_000_000_000, "miljardi miljardia"),
        ],
    ),
    (
        "tr",
        &[
            (1_000, "bin"),
            (1_000_000, "milyon"),
            (1_000_000_000, "milyar"),
        ],
    ),
    (
        "id",
        &[
            (1_000, "ribu"),
            (1_000_000, "juta"),
            (1_000_000_000, "miliar"),
            (1_000_000_000_000, "triliun"),
        ],
    ),
    (
        "ms",
        &[
            (1_000, "ribu"),
            (1_000_000, "juta"),
            (1_000_000_000, "bilion"),
        ],
    ),
];

/// The word between a million and the currency ("millones de dólares").
/// Romanian has its own rule (`currency-of`).
fn of_word(tag: &str) -> Option<&'static str> {
    match tag {
        "es" | "pt" | "fr" | "ca" => Some("de"),
        "it" => Some("di"),
        _ => None,
    }
}

fn key(lang: Lang) -> &'static str {
    match lang {
        l if l.is_english() => "en",
        l if l.hindi_like() => "hi",
        Lang::PtBr => "pt",
        l => l.tag(),
    }
}

/// The value of a scale word of the language.
pub(crate) fn value(word: &str, lang: Lang) -> Option<u64> {
    let k = key(lang);
    let scales = SCALES.iter().find(|s| s.0 == k)?.1;
    // हज़ार and करोड़ are written with and without the dot below, in two
    // encodings.
    let w: String = word
        .trim_end_matches('.')
        .to_lowercase()
        .chars()
        .filter(|&c| !matches!(c, '\u{93c}' | '\u{a3c}'))
        .map(|c| match c {
            '\u{95b}' => 'ज',
            '\u{95c}' => 'ड',
            '\u{a5b}' => 'ਜ',
            c => c,
        })
        .collect();
    scales
        .iter()
        .find(|s| s.1.split(' ').any(|x| x == w))
        .map(|s| s.0)
}

/// A currency before or after an amount.
#[derive(Clone, Copy)]
enum Sign {
    /// `₹`, `$`, or the private-use sign of a `currency-code`.
    Plain(char),
    /// `US$` and its like in English and Hindi (see [`norm::dollar_letters`]).
    Letters(usize),
}

fn is_amount(s: &str) -> bool {
    s.starts_with(char::is_numeric)
        && s.ends_with(char::is_numeric)
        && s.chars().all(|c| c.is_numeric() || matches!(c, ',' | '.'))
}

/// A sign at the start of `t` and what follows it.
fn sign_of<'a>(t: &'a str, lang: Lang, nums: Option<&Numbers>) -> Option<(Sign, &'a str)> {
    if let Some(n) = nums {
        for (code, c) in &n.codes {
            if let Some(rest) = t.strip_prefix(code.as_str()) {
                let rest = rest.strip_prefix('.').unwrap_or(rest);
                if rest.is_empty() || rest.starts_with(char::is_numeric) {
                    return Some((Sign::Plain(*c), rest));
                }
            }
        }
    } else if let Some((k, rest)) = norm::dollar_letters(t) {
        return Some((Sign::Letters(k), &rest[1..]));
    }
    let c = t.chars().next()?;
    let known = match nums {
        Some(n) => n.currency.iter().any(|x| x.0 == c),
        None => matches!(c, '$' | '£' | '€' | '₹' | '¥'),
    };
    if known {
        return Some((Sign::Plain(c), &t[c.len_utf8()..]));
    }
    let indian = lang.is_english() || lang.hindi_like();
    let word = t.trim_end_matches('.').to_lowercase();
    (indian && matches!(word.as_str(), "rs" | "inr" | "रु" | "रू")).then_some((Sign::Plain('₹'), ""))
}

/// The value of an amount as written, for the agreement of the currency word.
fn units(amount: &str, scale: u64, decimal_comma: bool) -> u64 {
    let mut s: String = amount
        .chars()
        .map(|c| {
            c.to_digit(10).map_or_else(
                || crate::text::indic_digit(c).map_or(c, |d| char::from(b'0' + d)),
                |d| char::from(b'0' + d as u8),
            )
        })
        .collect();
    if decimal_comma {
        s = s.replace('.', "").replace(',', ".");
    } else {
        s = s.replace(',', "");
    }
    (s.parse::<f64>().unwrap_or(0.0) * scale as f64).round() as u64
}

/// An amount of money with a scale word at the start of `texts` (chunk texts
/// with "a full stop follows"), or `None`. Returns how many chunks it takes
/// and its words. `read` expands one number as the caller does; `numbers`:
/// the number words of a Latin-script language.
pub(crate) fn money(
    texts: &[(&str, bool)],
    lang: Lang,
    numbers: Option<&Numbers>,
    read: &dyn Fn(&str) -> Vec<Item>,
) -> Option<(usize, Vec<Item>)> {
    let own = |c: char| crate::normalize_api::money_word(lang, c);
    let indian = numbers.is_none() && !lang.is_english() && !lang.hindi_like();
    if (indian && own('₹').is_none()) || numbers.is_some_and(|n| n.currency_before) {
        return None;
    }
    let first = texts.first()?;
    let second = texts.get(1)?;
    let third = texts.get(2);
    let (used, sign, amount, scale) = match sign_of(first.0, lang, numbers) {
        // "₹5 करोड़"
        Some((s, rest)) if is_amount(rest) && !first.1 => (2, s, rest, second.0),
        // "₹ 5 करोड़", "Rs. 5 crore"
        Some((s, "")) if is_amount(second.0) && !second.1 => (3, s, second.0, third?.0),
        // "2 Millionen €"
        _ if is_amount(first.0) && !first.1 && !second.1 => {
            match sign_of(third?.0, lang, numbers) {
                Some((s, "")) => (3, s, first.0, second.0),
                _ => return None,
            }
        }
        _ => return None,
    };
    let scale_value = value(scale, lang)?;
    let mut out = match crate::normalize_api::hindi_fraction(&norm::to_ascii_digits(amount)) {
        Some(w) if lang.hindi_like() => w.split(' ').map(Item::word).collect(),
        _ => read(amount),
    };
    if out.is_empty() {
        return None;
    }
    // English writes some scales short; the word is said.
    let said = match scale.trim_end_matches('.').to_lowercase().as_str() {
        "k" if lang.is_english() => "thousand",
        "mn" | "mln" if lang.is_english() => "million",
        "bn" | "bln" if lang.is_english() => "billion",
        "tn" | "trn" if lang.is_english() => "trillion",
        "cr" if lang.is_english() => "crore",
        _ => scale.trim_end_matches('.'),
    };
    let word = |w: &str| {
        let mut it = Item::word(w);
        it.generated = false;
        it
    };
    out.push(word(said));
    if let Some(n) = numbers {
        let Sign::Plain(c) = sign else { return None };
        let words = &n.currency.iter().find(|x| x.0 == c)?.1;
        let of = of_word(key(lang)).filter(|_| scale_value >= 1_000_000);
        let mut money = crate::gnorm::currency_words(
            n,
            c,
            words,
            Some(units(amount, scale_value, n.decimal_comma)),
        );
        if let Some(of) = of {
            // "millions d'euros": one word in writing where a vowel follows.
            let vowel = money.first().is_some_and(|i| {
                i.text
                    .trim_start_matches('¤')
                    .starts_with(['e', 'a', 'i', 'o', 'u', 'é'])
            });
            if vowel && matches!(key(lang), "fr" | "ca") && !money[0].generated {
                money[0] = word(&format!("d'{}", money[0].text));
            } else {
                out.push(word(of));
            }
        }
        out.extend(money);
        return Some((used, out));
    }
    if indian {
        let Sign::Plain(c) = sign else { return None };
        out.push(word(own(c)?));
        return Some((used, out));
    }
    let hindi = lang.hindi_like();
    let name = |c: char| match (c, hindi) {
        ('£', false) => "pounds",
        ('€', false) => "euros",
        ('₹', false) => "rupees",
        ('¥', false) => "yen",
        (_, false) => "dollars",
        ('£', true) => "पाउंड",
        ('€', true) => "यूरो",
        ('₹', true) => "रुपये",
        ('¥', true) => "येन",
        (_, true) => "डॉलर",
    };
    match sign {
        Sign::Plain(c) => out.push(Item::word(name(c))),
        Sign::Letters(k) => {
            let mut money = vec![Item::word(name('$'))];
            norm::name_dollars(&mut money, k, hindi);
            out.extend(money);
        }
    }
    Some((used, out))
}

/// English text for Kokoro with what misaki's reader does not know written
/// out: amounts ([`english_amounts`]) and times ([`english_times`]).
pub(crate) fn english_text(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return text.into();
    }
    match english_times(&english_amounts(text)) {
        Some(t) => t.into(),
        None => english_amounts(text),
    }
}

/// Clock times and lengths of time written out, when there are any: "3:00 PM"
/// is 3 PM, "3:00" 3 o'clock, "10:05" 10 oh 5, "9am" 9 A.M (misaki says
/// "three zero zero", "ten zero five" and the word "am"), "5h 20m" 5 hours 20
/// minutes, "10 kg" 10 kilograms, "1/2" one half, "#1" number 1.
fn english_times(text: &str) -> Option<String> {
    let mut clocks = String::with_capacity(text.len() + 16);
    let (mut at, mut prev) = (0, ' ');
    while let Some(c) = text[at..].chars().next() {
        let starts = c.is_ascii_digit() && !prev.is_alphanumeric() && !".:,/$£€#-".contains(prev);
        match starts.then(|| clock(&text[at..])).flatten() {
            Some((said, used)) => {
                clocks.push_str(&said);
                at += used;
                // "9:00-17:00"
                let dash = text[at..].chars().next().filter(|d| "-–".contains(*d));
                if let Some(d) = dash.filter(|d| clock(&text[at + d.len_utf8()..]).is_some()) {
                    clocks.push_str(" to ");
                    at += d.len_utf8();
                }
                prev = ' ';
            }
            None => {
                clocks.push(c);
                at += c.len_utf8();
                prev = c;
            }
        }
    }
    // Marks around a token; signs that belong to what follows them stay.
    let edge = |c: char| !c.is_alphanumeric();
    let front = |c: char| edge(c) && !"#°$£€₹¥-".contains(c);
    let tokens: Vec<&str> = clocks.split(' ').collect();
    let said: Vec<String> = (0..tokens.len())
        .map(|k| {
            let core = tokens[k].trim_start_matches(front).trim_end_matches(edge);
            // The neighbours, with no comma or other mark between.
            let prev = k.checked_sub(1).map(|i| tokens[i]);
            let prev = prev.map(|t| t.trim_start_matches(front));
            let next = tokens.get(k + 1).filter(|_| tokens[k].ends_with(core));
            let next = next.map(|t| t.trim_end_matches(edge));
            let items = norm::english_chunk(prev, core, next, &|n| vec![Item::word(n)]);
            let words = match items {
                Some(items) => items
                    .into_iter()
                    .map(|i| i.text)
                    .collect::<Vec<_>>()
                    .join(" "),
                None => match span(core) {
                    Some((a, b)) => format!("{a} to {b}"),
                    None => return tokens[k].to_string(),
                },
            };
            tokens[k].replacen(core, &words, 1)
        })
        .collect();
    let out = said.join(" ");
    (out != text).then_some(out)
}

/// "3-5" in "3-5 days": two numbers, the smaller first.
fn span(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once(['-', '–'])?;
    let number = |s: &str| {
        let plain = (1..=3).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
        s.parse::<u32>()
            .ok()
            .filter(|_| plain && !s.starts_with('0'))
    };
    Some((number(a)?, number(b)?)).filter(|(a, b)| a < b)
}

/// The clock time at the start of `s` as misaki should read it, and its
/// length in `s`; none for a time that misaki reads well ("3:30").
fn clock(s: &str) -> Option<(String, usize)> {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let h = digits(s);
    let hour: u32 = s[..h].parse().ok().filter(|_| h <= 2)?;
    let mut used = h;
    let mut minutes = None;
    if let Some(m) = s[h..].strip_prefix(':') {
        if digits(m) != 2 || m[2..].starts_with(':') || hour > 24 {
            return None;
        }
        minutes = m[..2].parse::<u32>().ok().filter(|&m| m < 60);
        minutes?;
        used += 3;
    }
    // "am", "pm" after it; the dotted forms misaki reads itself.
    let rest = &s[used..];
    let word = rest
        .strip_prefix([' ', '\u{a0}', '\u{202f}'])
        .unwrap_or(rest);
    let letters = word.bytes().take_while(u8::is_ascii_alphabetic).count();
    let half = match &word[..letters] {
        "am" | "AM" | "Am" => Some("A.M"),
        "pm" | "PM" | "Pm" => Some("PM"),
        "a" | "p" | "A" | "P" if word[1..].to_ascii_lowercase().starts_with(".m") => Some(""),
        _ => None,
    }
    .filter(|_| (1..=12).contains(&hour));
    if half.is_none() && word.starts_with("o'clock") {
        return (minutes == Some(0)).then(|| (hour.to_string(), used));
    }
    let time = match (minutes, half) {
        (None, Some(x)) if !x.is_empty() => hour.to_string(),
        (Some(0), Some(_)) => hour.to_string(),
        (Some(0), None) if (1..=12).contains(&hour) => format!("{hour} o'clock"),
        (Some(0), None) if hour > 12 => format!("{hour} hundred"),
        (Some(m @ 1..=9), _) if hour > 0 => format!("{hour} oh {m}"),
        (Some(m), Some(x)) if !x.is_empty() => format!("{hour} {m}"),
        _ => return None,
    };
    Some(match half {
        Some(x) if !x.is_empty() => (format!("{time} {x}"), s.len() - word.len() + letters),
        _ => (time, used),
    })
}

/// English text for Kokoro with the amounts that misaki's reader does not know
/// written out: a scale word after the amount ("$2 million": 2 million
/// dollars), rupees, and the dollars of [`norm::dollar_letters`]. misaki says
/// "two dollars million", "rupee five hundred" and "U S dollar fifty". Plain
/// amounts in $, £ and € are left to it.
pub(crate) fn english_amounts(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(['$', '£', '€', '₹', '¥']) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while !rest.is_empty() {
        let gap = rest.len() - rest.trim_start().len();
        out.push_str(&rest[..gap]);
        rest = &rest[gap..];
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        match english_amount(rest) {
            Some((said, used)) => {
                out.push_str(&said);
                rest = &rest[used..];
            }
            None => {
                out.push_str(&rest[..end]);
                rest = &rest[end..];
            }
        }
    }
    out.into()
}

/// The amount at the start of `s` written out, and its length in `s`.
fn english_amount(s: &str) -> Option<(String, usize)> {
    let open = s.len() - s.trim_start_matches(['(', '"', '“', '\'']).len();
    let (sign, rest) = sign_of(&s[open..], Lang::EnUs, None)?;
    // "₹ 500", "US$ 50"
    let rest = rest.strip_prefix(' ').unwrap_or(rest);
    let len = rest
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, ',' | '.')))
        .unwrap_or(rest.len());
    let amount = rest[..len].trim_end_matches([',', '.']);
    if !is_amount(amount) {
        return None;
    }
    let after = &rest[amount.len()..];
    let (space, tail) = match after.strip_prefix(' ') {
        Some(t) => (1, t),
        None => (0, after),
    };
    let word = &tail[..tail
        .find(|c: char| !c.is_alphabetic())
        .unwrap_or(tail.len())];
    let scale = match (value(word, Lang::EnUs), space, word) {
        // "$5m", but not "$5 m"
        (None, 0, "m" | "M") => Some("million"),
        (None, 0, "b" | "B") => Some("billion"),
        (Some(_), 1, "k" | "K") => None,
        (Some(1_000), ..) => Some("thousand"),
        (Some(1_000_000), ..) => Some("million"),
        (Some(1_000_000_000), ..) => Some("billion"),
        (Some(1_000_000_000_000), ..) => Some("trillion"),
        (Some(100_000), ..) => Some("lakh"),
        (Some(10_000_000), ..) => Some("crore"),
        _ => None,
    };
    if scale.is_none() && !after.is_empty() && after.starts_with(char::is_alphanumeric) {
        return None;
    }
    let (country, unit, cents) = match sign {
        Sign::Letters(k) => {
            let mut v = vec![Item::word("dollars")];
            norm::name_dollars(&mut v, k, false);
            let words: Vec<String> = v.into_iter().map(|i| i.text).collect();
            let name = words.join(" ").replace("U S ", "U.S. ");
            let (country, unit) = name.rsplit_once(' ')?;
            (format!("{country} "), unit.to_string(), "cents")
        }
        Sign::Plain('₹') => (String::new(), "rupees".into(), "paise"),
        Sign::Plain('¥') => (String::new(), "yen".into(), "sen"),
        // Read by misaki, but for a scale word.
        Sign::Plain(_) if scale.is_none() => return None,
        Sign::Plain('£') => (String::new(), "pounds".into(), ""),
        Sign::Plain('€') => (String::new(), "euros".into(), ""),
        Sign::Plain(_) => (String::new(), "dollars".into(), ""),
    };
    let mut said = s[..open].to_string();
    let mut used = s.len() - after.len();
    match scale {
        Some(w) => {
            said.push_str(&format!("{amount} {w} {country}{unit}"));
            used += space + word.len();
        }
        None => {
            let (whole, part) = match amount.split_once('.') {
                Some((a, b)) if b.len() == 2 => (a, Some(b)),
                _ => (amount, None),
            };
            let one = if whole == "1" {
                unit.trim_end_matches('s')
            } else {
                &unit
            };
            said.push_str(&format!("{whole} {country}{one}"));
            if let Some(p) = part.filter(|p| *p != "00") {
                said.push_str(&format!(" and {} {cents}", p.trim_start_matches('0')));
            }
        }
    }
    Some((said, used))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_words_and_values() {
        assert_eq!(value("करोड\u{93c}", Lang::Hi), Some(10_000_000));
        assert_eq!(value("करो\u{95c}", Lang::Hi), Some(10_000_000));
        assert_eq!(value("Millionen", Lang::De), Some(1_000_000));
        assert_eq!(value("Million", Lang::EnUs), Some(1_000_000));
        assert_eq!(value("house", Lang::EnUs), None);
        assert_eq!(units("2,5", 1_000_000, true), 2_500_000);
        assert_eq!(units("1,250.5", 1_000, false), 1_250_500);
        assert_eq!(units("५", 100_000, false), 500_000);
    }

    #[test]
    fn english_times_for_kokoro() {
        for (text, want) in [
            ("at 3:00 PM.", "at 3 PM."),
            ("from 9:00 to 17:00", "from 9 o'clock to 17 hundred"),
            ("10:05am, 09:00 AM", "10 oh 5 A.M, 9 A.M"),
            (
                "3pm-5pm or 9:00 AM–5:30 PM",
                "3 PM to 5 PM or 9 A.M to 5 30 PM",
            ),
            ("3:00 o'clock", "3 o'clock"),
            ("took 5h 20m.", "took 5 hours 20 minutes."),
            (
                "(1h) 2h30 and 45 min",
                "(1 hour) 2 hours 30 minutes and 45 minutes",
            ),
            // Read by misaki, or not a time.
            ("at 3:30, 9 a.m. or 10:05:30", "at 3:30, 9 a.m. or 10:05:30"),
            ("3:1, 3:000, 30s, $5 am", "3:1, 3:000, 30s, $5 am"),
            (
                "10 kg, 60 km/h and 2.5GB",
                "10 kilograms, 60 kilometers per hour and 2.5 gigabytes",
            ),
            (
                "1 1/2 cups, 1/2 and 24/7",
                "1 and a half cups, one half and 24 7",
            ),
            ("(#1) in 3-5 days", "(number 1) in 3 to 5 days"),
            ("$20 m, 555-1234, 2-1, C#", "$20 m, 555-1234, 2-1, C#"),
            ("I am 9", "I am 9"),
        ] {
            assert_eq!(english_text(text), want, "{text}");
        }
    }

    #[test]
    fn english_amounts_for_kokoro() {
        for (text, want) in [
            (
                "It cost US$50, not $2 million.",
                "It cost 50 U.S. dollars, not 2 million dollars.",
            ),
            ("₹500 and ₹5 crore!", "500 rupees and 5 crore rupees!"),
            ("(£3.5bn)", "(3.5 billion pounds)"),
            (
                "A$1,250.50 for $5m",
                "1,250 Australian dollars and 50 cents for 5 million dollars",
            ),
            ("₹99.05 or ₹1", "99 rupees and 5 paise or 1 rupee"),
            // misaki reads these itself.
            ("$50, £2.99 and €7", "$50, £2.99 and €7"),
            ("a $ sign, $5 meals, BUS$5", "a $ sign, $5 meals, BUS$5"),
        ] {
            assert_eq!(english_amounts(text), want, "{text}");
        }
    }
}
