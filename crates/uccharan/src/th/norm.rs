//! Thai numbers, money, dates, clock times and abbreviations as words, for
//! the phonemiser and normalise-only mode.
//!
//! Digits are ASCII or Thai (๐–๙). A number is written as Thai writes number
//! words, with no space inside it: the places สิบ ร้อย พัน หมื่น แสน ล้าน,
//! ยี่ for a two in the tens, เอ็ด for a one in the units after a higher
//! digit (101 หนึ่งร้อยเอ็ด). Decimals with จุด and the digits one by one;
//! money in บาท and สตางค์ (฿12.50, 25 บาท); per cent with เปอร์เซ็นต์; clock
//! times in the formal 24-hour reading, นาฬิกา and นาที (14:30, 8.00 น.), not
//! the colloquial six-hour one (บ่ายสองโมงครึ่ง); dates day/month/year with
//! the month's name and the year as written (Buddhist years above 2400,
//! Gregorian ones below, read alike); telephone numbers digit by digit.
//! Number words: Royal Institute of Thailand dictionary conventions as
//! described in Wikipedia "Thai numerals"; month names from Unicode CLDR
//! `common/main/th.xml`.

const UNITS: [&str; 10] = [
    "ศูนย์",
    "หนึ่ง",
    "สอง",
    "สาม",
    "สี่",
    "ห้า",
    "หก",
    "เจ็ด",
    "แปด",
    "เก้า",
];
const PLACES: [&str; 6] = ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"];
/// Month names (CLDR `th`, format, wide).
pub const MONTHS: [&str; 12] = [
    "มกราคม",
    "กุมภาพันธ์",
    "มีนาคม",
    "เมษายน",
    "พฤษภาคม",
    "มิถุนายน",
    "กรกฎาคม",
    "สิงหาคม",
    "กันยายน",
    "ตุลาคม",
    "พฤศจิกายน",
    "ธันวาคม",
];

/// Written abbreviations and their words.
const ABBREVIATIONS: &[(&str, &str)] = &[
    ("พ.ศ.", "พุทธศักราช"),
    ("ค.ศ.", "คริสต์ศักราช"),
    ("ฯลฯ", "และอื่นๆ"),
    ("กม.", "กิโลเมตร"),
    ("กก.", "กิโลกรัม"),
    ("ซม.", "เซนติเมตร"),
    ("มม.", "มิลลิเมตร"),
    ("ดร.", "ดอกเตอร์"),
    ("นพ.", "นายแพทย์"),
    ("พญ.", "แพทย์หญิง"),
    ("ผศ.", "ผู้ช่วยศาสตราจารย์"),
    ("รศ.", "รองศาสตราจารย์"),
    ("ศ.", "ศาสตราจารย์"),
    ("จ.", "จังหวัด"),
    ("อ.", "อำเภอ"),
    ("ต.", "ตำบล"),
    ("ถ.", "ถนน"),
    ("โทร.", "โทรศัพท์"),
    ("รพ.", "โรงพยาบาล"),
    ("ร.ร.", "โรงเรียน"),
    ("กทม.", "กรุงเทพมหานคร"),
    ("ม.ค.", "มกราคม"),
    ("ก.พ.", "กุมภาพันธ์"),
    ("มี.ค.", "มีนาคม"),
    ("เม.ย.", "เมษายน"),
    ("พ.ค.", "พฤษภาคม"),
    ("มิ.ย.", "มิถุนายน"),
    ("ก.ค.", "กรกฎาคม"),
    ("ส.ค.", "สิงหาคม"),
    ("ก.ย.", "กันยายน"),
    ("ต.ค.", "ตุลาคม"),
    ("พ.ย.", "พฤศจิกายน"),
    ("ธ.ค.", "ธันวาคม"),
];

/// True when normalise-only mode rewrites the chunk: it has digits, a
/// currency or per cent sign, ๆ, or is an abbreviation.
pub fn wants(t: &str) -> bool {
    t.chars()
        .any(|c| c.is_numeric() || matches!(c, '฿' | '$' | '€' | '£' | '¥' | '₹' | '%' | 'ๆ'))
        || ABBREVIATIONS.iter().any(|(a, _)| {
            t == *a || (format!("{t}.") == *a && t.chars().count() >= 2 && t != "โทร")
        })
}

/// A number below a million; `more`: a higher digit stands before it (a
/// one in the units is then เอ็ด).
fn below_million(n: u64, more: bool) -> String {
    let mut out = String::new();
    let mut p = 100_000u64;
    let mut place = 5;
    while p > 0 {
        let d = ((n / p) % 10) as usize;
        if d != 0 {
            match place {
                1 if d == 1 => out.push_str("สิบ"),
                1 if d == 2 => out.push_str("ยี่สิบ"),
                0 if d == 1 && (more || n > 10) => out.push_str("เอ็ด"),
                _ => {
                    out.push_str(UNITS[d]);
                    out.push_str(PLACES[place]);
                }
            }
        }
        p /= 10;
        place = place.saturating_sub(1);
        if p == 0 {
            break;
        }
    }
    out
}

/// A whole number in Thai words.
pub fn cardinal(n: u64) -> String {
    if n == 0 {
        return UNITS[0].to_string();
    }
    let high = n / 1_000_000;
    let low = n % 1_000_000;
    let mut out = String::new();
    if high > 0 {
        out.push_str(&cardinal(high));
        out.push_str("ล้าน");
    }
    if low > 0 {
        out.push_str(&below_million(low, high > 0));
    }
    out
}

/// Digits one by one.
pub fn digits(s: &str) -> String {
    s.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| UNITS[d as usize])
        .collect()
}

/// ASCII digits for Thai ones.
pub fn ascii(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '๐'..='๙' => char::from(b'0' + (c as u32 - '๐' as u32) as u8),
            c => c,
        })
        .collect()
}

fn whole(s: &str) -> Option<u64> {
    if s.is_empty() || !s.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    if s.contains(',') {
        let g: Vec<&str> = s.split(',').collect();
        if g[0].len() > 3 || g[1..].iter().any(|x| x.len() != 3) {
            return None;
        }
        if !g.iter().all(|x| x.chars().all(|c| c.is_ascii_digit())) {
            return None;
        }
        return g.concat().parse().ok();
    }
    if s.len() > 15 || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// A number with an optional decimal part.
fn number(s: &str) -> Option<(u64, Option<&str>)> {
    match s.split_once('.') {
        Some((w, d)) if !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()) => {
            Some((whole(w)?, Some(d)))
        }
        Some(_) => None,
        None => Some((whole(s)?, None)),
    }
}

fn decimal(w: u64, d: Option<&str>) -> String {
    match d {
        Some(d) => format!("{}จุด{}", cardinal(w), digits(d)),
        None => cardinal(w),
    }
}

/// Baht and satang.
fn baht(amount: &str) -> Option<String> {
    let (w, d) = number(amount)?;
    let mut out = format!("{}บาท", cardinal(w));
    if let Some(d) = d {
        let s: u64 = match d.len() {
            1 => d.parse::<u64>().ok()? * 10,
            2 => d.parse().ok()?,
            _ => return None,
        };
        if s > 0 {
            out.push_str(&cardinal(s));
            out.push_str("สตางค์");
        }
    }
    Some(out)
}

/// A clock time "H:MM" or "H.MM": hours นาฬิกา and minutes นาที.
fn time(t: &str, dot: bool) -> Option<String> {
    let (h, m) = t.split_once(if dot { '.' } else { ':' })?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (u64, u64) = (h.parse().ok()?, m.parse().ok()?);
    if h > 24 || m > 59 {
        return None;
    }
    let mut out = format!("{}นาฬิกา", cardinal(h));
    if m > 0 {
        out.push_str(&cardinal(m));
        out.push_str("นาที");
    }
    Some(out)
}

/// A date of digits, day/month/year.
fn date(t: &str) -> Option<String> {
    let p: Vec<&str> = t.split('/').collect();
    if p.len() != 3
        || p.iter()
            .any(|x| x.is_empty() || !x.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let (d, m, y): (u64, u64, u64) = (p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?);
    if !(1..=31).contains(&d) || !(1..=12).contains(&m) || !(p[2].len() == 4 || p[2].len() == 2) {
        return None;
    }
    Some(format!(
        "{} {} {}",
        cardinal(d),
        MONTHS[m as usize - 1],
        cardinal(y)
    ))
}

/// The words of one run of digits and signs inside a chunk, with what
/// follows it (`after`: the rest of the chunk, or the next chunk when the
/// run ends the chunk). Returns the words and how many bytes of `after`
/// they used (a following บาท, น., %).
fn number_run(run: &str, before: &str, after: &str) -> Option<(String, usize)> {
    let after_t = after.trim_start();
    let skipped = after.len() - after_t.len();
    // Money.
    for (sign, word) in [
        ("฿", ""),
        ("$", "ดอลลาร์"),
        ("€", "ยูโร"),
        ("£", "ปอนด์"),
        ("¥", "เยน"),
        ("₹", "รูปี"),
    ] {
        if before.ends_with(sign) {
            let w = if word.is_empty() {
                baht(run)?
            } else {
                let (w, d) = number(run)?;
                format!("{}{word}", decimal(w, d))
            };
            let used = if word.is_empty() && after_t.starts_with("บาท") {
                skipped + "บาท".len()
            } else {
                0
            };
            return Some((w, used));
        }
    }
    if after_t.starts_with("บาท") {
        if let Some(w) = baht(run) {
            return Some((w, skipped + "บาท".len()));
        }
    }
    if let Some(rest) = after_t.strip_prefix('%') {
        let (w, d) = number(run)?;
        let _ = rest;
        return Some((format!("{}เปอร์เซ็นต์", decimal(w, d)), skipped + 1));
    }
    // Clock times: "14:30", "8.00 น.".
    let says_hour = after_t.starts_with("น.") || after_t == "น";
    if says_hour {
        let used = skipped
            + if after_t.starts_with("น.") {
                "น.".len()
            } else {
                "น".len()
            };
        if let Some(t) = time(run, true).or_else(|| time(run, false)) {
            return Some((t, used));
        }
    }
    if let Some(t) = time(run, false) {
        return Some((t, 0));
    }
    if let Some(d) = date(run) {
        let lead = if before.ends_with("วันที่") {
            ""
        } else {
            "วันที่"
        };
        return Some((format!("{lead}{d}"), 0));
    }
    // Telephone numbers and codes with a leading zero.
    if run.starts_with('0') && run.len() >= 2 && run.chars().all(|c| c.is_ascii_digit() || c == '-')
    {
        let groups: Vec<String> = run
            .split('-')
            .filter(|g| !g.is_empty())
            .map(digits)
            .collect();
        return Some((groups.join(" "), 0));
    }
    if let Some((a, b)) = run.split_once('-') {
        if let (Some(a), Some(b)) = (whole(a), whole(b)) {
            return Some((format!("{}ถึง{}", cardinal(a), cardinal(b)), 0));
        }
    }
    let (w, d) = number(run)?;
    Some((decimal(w, d), 0))
}

fn is_sign(s: &str) -> bool {
    matches!(s, "฿" | "$" | "€" | "£" | "¥" | "₹")
}

fn is_plain_amount(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_digit())
        && s.ends_with(|c: char| c.is_ascii_digit())
        && s.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
}

/// The text of chunk `texts[i]` with its numbers, money, dates, times and
/// abbreviations in words, and how many chunks that used.
pub fn read(texts: &[&str], i: usize) -> (String, usize) {
    let raw = ascii(texts[i]);
    // "5 €": the sign after its amount, read as "€5".
    if let Some(sign) = texts.get(i + 1).filter(|s| is_sign(s)) {
        if is_plain_amount(&raw) {
            return (read(&[&format!("{sign}{raw}")], 0).0, 2);
        }
    }
    if let Some((k, _)) = raw.char_indices().next_back() {
        if is_sign(&raw[k..]) && is_plain_amount(&raw[..k]) {
            return (read(&[&format!("{}{}", &raw[k..], &raw[..k])], 0).0, 1);
        }
    }
    let prev = i
        .checked_sub(1)
        .map_or(String::new(), |k| texts[k].to_string());
    let next = texts.get(i + 1).map_or(String::new(), |t| ascii(t));
    // A whole-chunk abbreviation; one of several letters also without the
    // full stop that ended the sentence (โทร, a word, only with it).
    if let Some((_, w)) = ABBREVIATIONS.iter().find(|(a, _)| {
        raw == *a || (format!("{raw}.") == *a && raw.chars().count() >= 2 && raw != "โทร")
    }) {
        return (w.to_string(), 1);
    }
    let mut out = String::new();
    let mut used = 1;
    let cs: Vec<(usize, char)> = raw.char_indices().collect();
    let mut k = 0;
    while k < cs.len() {
        let (at, c) = cs[k];
        if c.is_ascii_digit()
            || (c == '-'
                && cs.get(k + 1).is_some_and(|x| x.1.is_ascii_digit())
                && (k == 0 || !cs[k - 1].1.is_alphanumeric()))
        {
            // The run: digits and the signs between them.
            let mut e = k + 1;
            while e < cs.len() {
                let x = cs[e].1;
                let inner = matches!(x, ',' | '.' | ':' | '/' | '-')
                    && cs.get(e + 1).is_some_and(|y| y.1.is_ascii_digit());
                if x.is_ascii_digit() || inner {
                    e += 1;
                } else {
                    break;
                }
            }
            let end = cs.get(e).map_or(raw.len(), |x| x.0);
            let run = &raw[at..end];
            let in_chunk = &raw[end..];
            let (after, from_next) = if in_chunk.is_empty() {
                (next.as_str(), true)
            } else {
                (in_chunk, false)
            };
            let before_text = if at == 0 { prev.as_str() } else { &raw[..at] };
            let negative = run.starts_with('-') && run.len() > 1;
            let body = if negative { &run[1..] } else { run };
            match number_run(body, before_text, after) {
                Some((w, n)) => {
                    if negative {
                        out.push_str("ลบ");
                    }
                    out.push_str(&w);
                    if n > 0 {
                        if from_next {
                            used = 2;
                            // The rest of the next chunk after what was used.
                            let rest = &next[n.min(next.len())..];
                            if !rest.is_empty() {
                                out.push_str(rest);
                            }
                        } else {
                            // Skip the used bytes of this chunk.
                            let skip_to = end + n;
                            while k < cs.len() && cs[k].0 < skip_to {
                                k += 1;
                            }
                            continue;
                        }
                    }
                }
                None => out.push_str(&digits(body)),
            }
            k = e;
            continue;
        }
        // A currency sign is said with its amount.
        if matches!(c, '฿' | '$' | '€' | '£' | '¥' | '₹')
            && cs.get(k + 1).is_some_and(|x| x.1.is_ascii_digit())
        {
            k += 1;
            continue;
        }
        if c == '%' {
            out.push_str("เปอร์เซ็นต์");
            k += 1;
            continue;
        }
        out.push(c);
        k += 1;
    }
    (out, used)
}
