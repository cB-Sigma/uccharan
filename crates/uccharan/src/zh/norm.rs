//! Mandarin and Cantonese numbers, dates, clock times, money, percentages
//! and telephone numbers in Chinese characters, for the phonemiser and for
//! normalise-only mode.
//!
//! Mandarin, written from descriptions of the Chinese number system (Chao,
//! *A Grammar of Spoken Chinese*, 1968; Li and Thompson, *Mandarin Chinese*,
//! 1981): groups of four digits with 万 and 亿, one 零 for a gap of zeros,
//! 十 rather than 一十 at the start of a number, 两 before 千, 万 and 亿 and
//! before a measure word, years read digit by digit, 点 for the decimal
//! point and for the hour, 分 for minutes, 百分之 for per cent, 元 角 分 for
//! amounts of money, telephone numbers digit by digit (with 幺 for 1 in
//! improved mode, as numbers are said on the telephone).
//!
//! Cantonese, written from Matthews and Yip, *Cantonese: A Comprehensive
//! Grammar* (2nd ed. 2011), chapters on numerals, classifiers, time and
//! money: the same system in traditional characters (萬 億 兩 點 負 號),
//! 兩 before a classifier and before 百 千 萬 億, 廿 for twenty in 21–29
//! (二十 for twenty itself; 三十 for the thirties, the colloquial 卅 is not
//! written), 第 for ordinals, 點 for the decimal point and the hour, 半 for
//! half past in speech; money in speech as 蚊 (dollars), 毫 (ten cents) and
//! 仙 (cents), 美金 and 歐羅 for US dollars and euros, in writing as 元 角
//! 港元 美元 歐元; the day of a date as 號 in speech and 日 in writing;
//! ranges with 到 in speech and 至 in writing. Telephone numbers are read
//! digit by digit, 1 as 一.
//!
//! The reference voices (`Style::Espeak`, `Style::YueEspeak`) read digits
//! their own way, reproduced from their output for compatible mode with
//! espeak-like normalisation. Mandarin: groups of three with 千 for
//! thousands and 万 for millions, every group a word of its own, no 零,
//! the per-cent sign in English and currency signs not at all. Cantonese:
//! numbers below ten thousand as one stretch (二 千 二十 四), larger ones in
//! stretches cut after the ten-thousands (written 萬 here, said as the
//! voice's word for it) and after 零 X 千; decimals digit by digit with no
//! word for the point; groups written with a leading zero digit by digit.

use crate::normalize_api::SpanKind;
use std::ops::Range;

/// How numbers are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Mandarin, natural readings; `yao` reads 1 in telephone numbers as 幺.
    Natural {
        /// 幺 for the digit 1 in telephone numbers.
        yao: bool,
    },
    /// Chotu training-label numbers: digit 2 reads 二 (not 两) as in the
    /// official Python frontend's deterministic number normaliser.
    Chotu,
    /// The Mandarin reference voice's readings, a word per group
    /// (space-separated).
    Espeak,
    /// Cantonese, natural readings: `spoken` for the phonemiser (蚊 毫 仙,
    /// 號, 半), else the written forms of normalise-only mode (元 角, 日).
    Yue {
        /// Speech rather than writing.
        spoken: bool,
    },
    /// The Cantonese reference voice's readings: stretches separated by
    /// spaces, the words of a stretch joined by [`JOIN`].
    YueEspeak,
}

/// Joins the words of one stretch of the Cantonese reference voice's
/// number readings (an invisible plus).
pub const JOIN: char = '\u{2064}';

impl Style {
    fn espeak(self) -> bool {
        matches!(self, Style::Espeak | Style::YueEspeak)
    }
    fn yue(self) -> bool {
        matches!(self, Style::Yue { .. } | Style::YueEspeak)
    }
    fn spoken(self) -> bool {
        matches!(self, Style::Yue { spoken: true })
    }
    fn v(self) -> &'static Var {
        if self.yue() {
            &YUE
        } else if matches!(self, Style::Chotu) {
            &CHOTU
        } else {
            &CMN
        }
    }
}

/// A stretch of text and what it is read as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Byte range in the input.
    pub range: Range<usize>,
    /// The words (Chinese characters; Latin letters for an English word).
    pub words: String,
    /// What the stretch is.
    pub kind: SpanKind,
}

/// The characters a variety writes numbers with.
struct Var {
    liang: char,
    scales: [&'static str; 5],
    dian: char,
    fu: char,
    hao: char,
    /// Characters read as a measure word: a lone 2 before them is 两 / 兩.
    measures: &'static str,
}

const CMN: Var = Var {
    liang: '两',
    scales: ["", "万", "亿", "万亿", "亿亿"],
    dian: '点',
    fu: '负',
    hao: '号',
    measures: "个只本张次位条件天点岁种斤米块元分辆把份家台双对头匹口所间座栋层道门节句篇首部棵朵片颗粒杯瓶碗盘箱包袋套项批群支枝根架艘封场届周年月小号",
};

/// Chotu's training labels use 二 for numeric 2 (二百/二千/二万) rather than
/// the natural-Mandarin 两 used by `CMN`.
const CHOTU: Var = Var {
    liang: '二',
    scales: ["", "万", "亿", "万亿", "亿亿"],
    dian: '点',
    fu: '负',
    hao: '号',
    measures: "个只本张次位条件天点岁种斤米块元分辆把份家台双对头匹口所间座栋层道门节句篇首部棵朵片颗粒杯瓶碗盘箱包袋套项批群支枝根架艘封场届周年月小号",
};

const YUE: Var = Var {
    liang: '兩',
    scales: ["", "萬", "億", "萬億", "億億"],
    dian: '點',
    fu: '負',
    hao: '號',
    measures: "個隻只本張次位條件日天點粒歲種斤米蚊毫元分輛架部把份家間對雙頭匹口所座棟層道門節句篇首棵朵片顆杯樽碗碟盒箱包袋套項批羣群支枝根隻艘封場屆週年月小號啲樣餐份",
};

const DIGITS: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];

fn digit_words(ds: &str, yao: bool) -> String {
    ds.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| {
            if d == 1 && yao {
                '幺'
            } else {
                DIGITS[d as usize]
            }
        })
        .collect()
}

/// 0–9999 with 千 百 十; `lead`: the number starts here (十五, not 一十五).
fn group4(v: &Var, n: u64, lead: bool, liang_first: bool, out: &mut String) {
    let yue = v.liang == '兩';
    let ds = [n / 1000, n / 100 % 10, n / 10 % 10, n % 10];
    let units = ["千", "百", "十", ""];
    let mut started = false;
    let mut zero = false;
    for (k, &d) in ds.iter().enumerate() {
        if d == 0 {
            if started {
                zero = true;
            }
            continue;
        }
        if zero {
            out.push('零');
            zero = false;
        }
        let first = !started;
        if k == 2 && d == 2 && yue && ds[3] > 0 {
            // Cantonese 廿 for twenty in 21–29.
            out.push('廿');
            started = true;
            continue;
        } else if k == 2 && d == 1 && first && lead {
            // 十五, not 一十五
        } else if d == 2 && first && (k == 0 || (k == 1 && (liang_first || yue))) {
            out.push(v.liang);
        } else {
            out.push(DIGITS[d as usize]);
        }
        out.push_str(units[k]);
        started = true;
    }
}

fn cardinal_v(v: &Var, n: u64) -> String {
    if n == 0 {
        return "零".to_string();
    }
    let mut groups = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push(m % 10000);
        m /= 10000;
    }
    let mut out = String::new();
    let mut gap = false;
    for k in (0..groups.len()).rev() {
        let g = groups[k];
        if g == 0 {
            gap = true;
            continue;
        }
        let lead = out.is_empty();
        if !lead && (gap || g < 1000) {
            out.push('零');
        }
        gap = false;
        if g == 2 && k > 0 {
            out.push(v.liang);
        } else {
            group4(v, g, lead, lead, &mut out);
        }
        out.push_str(v.scales[k.min(4)]);
    }
    out
}

/// A whole number in natural Mandarin (万 and 亿 grouping).
pub fn cardinal(n: u64) -> String {
    cardinal_v(&CMN, n)
}

/// A whole number in natural Cantonese (萬 and 億 grouping, 廿).
pub fn cardinal_yue(n: u64) -> String {
    cardinal_v(&YUE, n)
}

/// The Mandarin reference voice's reading of a whole number: words
/// separated by spaces.
pub fn espeak_cardinal(n: u64) -> String {
    if n == 0 {
        return "零".to_string();
    }
    fn group3(g: u64, out: &mut Vec<String>) {
        let (h, t, u) = (g / 100, g / 10 % 10, g % 10);
        if h > 0 {
            out.push(format!("{}百", DIGITS[h as usize]));
        }
        let mut w = String::new();
        if t > 0 {
            if t > 1 {
                w.push(DIGITS[t as usize]);
            }
            w.push('十');
        }
        if u > 0 {
            w.push(DIGITS[u as usize]);
        }
        if !w.is_empty() {
            out.push(w);
        }
    }
    let mut groups = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    let scales = ["", "千", "万", "亿", "兆"];
    let mut out: Vec<String> = Vec::new();
    for k in (0..groups.len()).rev() {
        let g = groups[k];
        if g == 0 {
            continue;
        }
        if k > 0 && g == 1 {
            out.push("一".to_string());
        } else {
            group3(g, &mut out);
        }
        if k > 0 {
            out.push(scales[k.min(4)].to_string());
        }
    }
    out.join(" ")
}

/// The Cantonese reference voice's words for 0–99999 (`thousand`: its word
/// for thousands); `after`: a higher part was read (a rest below ten takes
/// 零).
fn yue_espeak_small(n: u64, thousand: char, after: bool, out: &mut Vec<String>) {
    let d = |k: u64| DIGITS[k as usize].to_string();
    let (th, h, t, u) = (n / 1000, n / 100 % 10, n / 10 % 10, n % 10);
    if th > 0 {
        yue_espeak_small(th, '千', false, out);
        out.push(thousand.to_string());
    }
    let rest = n % 1000;
    if h > 0 {
        out.push(d(h));
        out.push("百".into());
    } else if (th > 0 || after) && rest > 0 && rest < 10 {
        out.push("零".into());
    }
    if t > 0 {
        out.push(if t > 1 {
            format!("{}十", d(t))
        } else {
            "十".into()
        });
    } else if h > 0 && u > 0 {
        out.push("零".into());
    }
    if u > 0 || n == 0 {
        out.push(d(u));
    }
}

/// The Cantonese reference voice's reading of a whole number: stretches
/// separated by spaces, words joined by [`JOIN`].
pub fn yue_espeak_cardinal(n: u64) -> String {
    let join = |ws: &[String]| ws.join(&JOIN.to_string());
    if n < 10000 {
        let mut w = Vec::new();
        yue_espeak_small(n, '千', false, &mut w);
        return join(&w);
    }
    let (hi, lo) = (n / 10000, n % 10000);
    let mut units = Vec::new();
    let mut w = Vec::new();
    yue_espeak_small(hi, '億', false, &mut w);
    w.push("萬".into());
    units.push(join(&w));
    let mut rest = lo;
    if lo >= 1000 {
        let w = [
            "零".to_string(),
            DIGITS[(lo / 1000) as usize].to_string(),
            "千".into(),
        ];
        units.push(join(&w));
        rest = lo % 1000;
    }
    if rest > 0 {
        let mut w = Vec::new();
        yue_espeak_small(rest, '千', true, &mut w);
        units.push(join(&w));
    }
    units.join(" ")
}

fn parse(ds: &str) -> Option<u64> {
    let clean: String = ds.chars().filter(|c| c.is_ascii_digit()).collect();
    if clean.is_empty() || clean.len() > 16 {
        return None;
    }
    clean.parse().ok()
}

/// A run of ASCII digits starting at byte `i`, with `,` groups when `groups`.
fn digits_at(b: &[u8], i: usize, groups: bool) -> usize {
    let mut j = i;
    while j < b.len() {
        if b[j].is_ascii_digit() {
            j += 1;
        } else if groups
            && b[j] == b','
            && j > i
            && j + 3 < b.len() + 1
            && b.get(j + 1..j + 4)
                .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
            && !b.get(j + 4).is_some_and(u8::is_ascii_digit)
        {
            j += 4;
        } else {
            break;
        }
    }
    j
}

fn number_words(ds: &str, style: Style) -> String {
    match parse(ds) {
        Some(_) if style == Style::YueEspeak && ds.len() > 1 && ds.starts_with('0') => {
            let w: Vec<String> = digit_words(ds, false).chars().map(String::from).collect();
            w.join(&JOIN.to_string())
        }
        Some(n) if style == Style::YueEspeak => yue_espeak_cardinal(n),
        Some(n) if style == Style::Espeak => espeak_cardinal(n),
        Some(n) => cardinal_v(style.v(), n),
        None => digit_words(ds, false),
    }
}

fn join(style: Style, parts: &[&str]) -> String {
    let sep = if style == Style::Espeak { " " } else { "" };
    parts
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(sep)
}

fn decimal_words(int: &str, frac: &str, style: Style) -> String {
    let i = number_words(int, style);
    if style == Style::YueEspeak {
        // No word for the point; the digits after it end the last stretch
        // (a stretch of their own after an exact ten-thousands).
        let mut s = i;
        let own = parse(int).is_some_and(|n| n >= 10000 && n % 10000 == 0);
        for c in frac.chars() {
            s.push(if own { ' ' } else { JOIN });
            s.push(DIGITS[c.to_digit(10).unwrap_or(0) as usize]);
        }
        return s;
    }
    let f: String = if style == Style::Espeak {
        frac.chars()
            .map(|c| DIGITS[c.to_digit(10).unwrap_or(0) as usize].to_string())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        digit_words(frac, false)
    };
    let dian = style.v().dian.to_string();
    join(style, &[&i, &dian, &f])
}

fn starts_char(s: &str, cs: &str) -> Option<char> {
    s.chars().next().filter(|c| cs.contains(*c))
}

/// The pieces of `text` read as numbers.
pub fn pieces(text: &str, style: Style) -> Vec<Piece> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let espeak = style.espeak();
    let yue = style.yue();
    let v = style.v();
    let yao = matches!(style, Style::Natural { yao: true });
    while i < b.len() {
        let c = b[i];
        // Currency signs before an amount.
        let sign = ["HK$", "US$", "¥", "￥", "$", "€", "£", "₹"]
            .iter()
            .find(|s| {
                text[i..].starts_with(**s)
                    && (**s != "HK$" || yue)
                    && !(style == Style::YueEspeak && s.len() > 2 && s.is_ascii())
            })
            .copied();
        if let Some(s) = sign {
            let k = i + s.len();
            if b.get(k).is_some_and(u8::is_ascii_digit) {
                let e = digits_at(b, k, true);
                let (end, frac) =
                    if b.get(e) == Some(&b'.') && b.get(e + 1).is_some_and(u8::is_ascii_digit) {
                        let f = digits_at(b, e + 1, false);
                        (f, &text[e + 1..f])
                    } else {
                        (e, "")
                    };
                let int = &text[k..e];
                let words = if espeak {
                    if frac.is_empty() {
                        number_words(int, style)
                    } else {
                        decimal_words(int, frac, style)
                    }
                } else {
                    let (spoken, written) = match s {
                        "$" | "HK$" if yue => ("蚊", if s == "$" { "元" } else { "港元" }),
                        "US$" if yue => ("美金", "美元"),
                        "€" if yue => ("歐羅", "歐元"),
                        "£" if yue => ("英鎊", "英鎊"),
                        "₹" if yue => ("盧比", "盧比"),
                        _ if yue => ("元", "元"),
                        "$" | "US$" => ("美元", "美元"),
                        "€" => ("欧元", "欧元"),
                        "£" => ("英镑", "英镑"),
                        "₹" => ("卢比", "卢比"),
                        _ => ("元", "元"),
                    };
                    let unit = if style.spoken() { spoken } else { written };
                    // 元 written right after the amount is said once.
                    let after = ["元", "块", "蚊", "塊"]
                        .iter()
                        .any(|u| text[end..].starts_with(u));
                    money(int, frac, unit, after, style)
                };
                out.push(Piece {
                    range: i..end,
                    words,
                    kind: SpanKind::Money,
                });
                i = end;
                continue;
            }
        }
        if c == b'-' && b.get(i + 1).is_some_and(u8::is_ascii_digit) && !espeak {
            // A minus sign: not after a digit or a letter.
            let prev = text[..i].chars().next_back();
            // Chotu dates written with a double dash (1882--1944) are ranges,
            // not a minus sign on the second number.
            let double_dash = style == Style::Chotu && prev == Some('-');
            if !prev.is_some_and(|p| p.is_ascii_alphanumeric()) && !double_dash {
                let e = digits_at(b, i + 1, true);
                if !(b.get(e) == Some(&b'-') || b.get(e) == Some(&b'.')) {
                    out.push(Piece {
                        range: i..e,
                        words: format!("{}{}", v.fu, number_words(&text[i + 1..e], style)),
                        kind: SpanKind::Number,
                    });
                    i = e;
                    continue;
                }
            }
        }
        // A telephone number written with a country code: +852 2345 6789.
        let plus = c == b'+' && b.get(i + 1).is_some_and(u8::is_ascii_digit) && !espeak;
        if !c.is_ascii_digit() && !plus {
            i += text[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let start = i;
        if plus {
            i += 1;
        }
        // A number right after a Latin letter or digit is part of a name.
        let e = digits_at(b, i, false);
        let ds = &text[i..e];
        let rest = &text[e..];
        let prev = text[..start].chars().next_back();
        let latin_before = prev.is_some_and(|p| p.is_ascii_alphabetic());
        // Dates: 2024-03-05, 2024/3/5, 2024.3.5, 2024年3月5日, 3月5日.
        if let Some((end, words)) = date(text, i, e, style).filter(|_| !plus) {
            out.push(Piece {
                range: i..end,
                words,
                kind: SpanKind::Date,
            });
            i = end;
            continue;
        }
        // Clock times: 9:05, 15:30:20.
        if b.get(e) == Some(&b':')
            && !plus
            && (1..=2).contains(&ds.len())
            && b.get(e + 1..e + 3)
                .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
            && !b.get(e + 3).is_some_and(u8::is_ascii_digit)
        {
            let h: u64 = ds.parse().unwrap_or(0);
            let m: u64 = text[e + 1..e + 3].parse().unwrap_or(0);
            let mut end = e + 3;
            let mut s = None;
            if b.get(end) == Some(&b':')
                && b.get(end + 1..end + 3)
                    .is_some_and(|x| x.iter().all(u8::is_ascii_digit))
            {
                s = text[end + 1..end + 3].parse::<u64>().ok();
                end += 3;
            }
            if h <= 24 && m < 60 {
                let words = if style == Style::YueEspeak {
                    let mut w = vec![
                        number_words(ds, style),
                        number_words(&text[e + 1..e + 3], style),
                    ];
                    if s.is_some() {
                        w.push(number_words(&text[e + 4..e + 6], style));
                    }
                    w.join(" ")
                } else if espeak {
                    let mut w = vec![espeak_cardinal(h)];
                    if m > 0 {
                        w.push(espeak_cardinal(m));
                    }
                    if let Some(s) = s.filter(|&s| s > 0) {
                        w.push(espeak_cardinal(s));
                    }
                    w.join(" ")
                } else {
                    let mut w = if h == 2 {
                        v.liang.to_string()
                    } else {
                        cardinal_v(v, h)
                    };
                    w.push(v.dian);
                    if m == 30 && s.is_none() && style.spoken() {
                        w.push('半');
                    } else if m > 0 {
                        if m < 10 {
                            w.push('零');
                        }
                        w.push_str(&cardinal_v(v, m));
                        w.push('分');
                    }
                    if let Some(s) = s.filter(|&s| s > 0) {
                        w.push_str(&cardinal_v(v, s));
                        w.push('秒');
                    }
                    w
                };
                out.push(Piece {
                    range: i..end,
                    words,
                    kind: SpanKind::Time,
                });
                i = end;
                continue;
            }
        }
        // Telephone numbers: 138-1234-5678, 010-12345678, 13812345678,
        // 2345 6789, +852 2345 6789.
        if !espeak && !latin_before {
            let mut end = e;
            let mut groups = 1;
            while (b.get(end) == Some(&b'-') || b.get(end) == Some(&b' '))
                && b.get(end + 1).is_some_and(u8::is_ascii_digit)
            {
                let f = digits_at(b, end + 1, false);
                if f - end - 1 < 3 {
                    break;
                }
                end = f;
                groups += 1;
            }
            let all: String = text[i..end].chars().filter(char::is_ascii_digit).collect();
            let phone = plus
                || (groups >= 2 && all.len() >= 7 && ds.len() >= 3)
                || (groups == 1 && ds.len() == 11 && ds.starts_with('1'))
                || (groups == 1 && ds.len() >= 7 && ds.starts_with('0'))
                || (groups == 1 && ds.len() >= 3 && ds.len() <= 5 && rest.starts_with("号房"));
            let chotu_year_range = style == Style::Chotu
                && groups == 2
                && text[i..end]
                    .split(['-', ' '])
                    .filter(|g| !g.is_empty())
                    .all(|g| g.len() == 4);
            if phone && !chotu_year_range {
                let words: Vec<String> = text[i..end]
                    .split(['-', ' '])
                    .map(|g| digit_words(g, yao))
                    .collect();
                out.push(Piece {
                    range: start..end,
                    words: words.join(""),
                    kind: SpanKind::Phone,
                });
                i = end;
                continue;
            }
        }
        if plus {
            i = start + 1;
            continue;
        }
        let e = digits_at(b, i, true);
        let ds = &text[i..e];
        let rest = &text[e..];
        // Decimals and per cent.
        if b.get(e) == Some(&b'.') && b.get(e + 1).is_some_and(u8::is_ascii_digit) {
            let f = digits_at(b, e + 1, false);
            let frac = &text[e + 1..f];
            let mut end = f;
            let pct = text[f..].starts_with('%') || text[f..].starts_with('％');
            let mut words = decimal_words(ds, frac, style);
            let kind = if pct {
                end += text[f..].chars().next().map_or(0, char::len_utf8);
                words = if espeak {
                    format!("{words} percent")
                } else {
                    format!("百分之{words}")
                };
                SpanKind::Percent
            } else {
                SpanKind::Decimal
            };
            out.push(Piece {
                range: i..end,
                words,
                kind,
            });
            i = end;
            continue;
        }
        if rest.starts_with('%') || rest.starts_with('％') {
            let end = e + rest.chars().next().map_or(0, char::len_utf8);
            let n = number_words(ds, style);
            let words = if espeak {
                format!("{n} percent")
            } else {
                format!("百分之{n}")
            };
            out.push(Piece {
                range: i..end,
                words,
                kind: SpanKind::Percent,
            });
            i = end;
            continue;
        }
        // Ranges: 3-5 → 三到五 (Cantonese writing: 三至五). The Chotu
        // training labels keep the written hyphen instead.
        if !espeak && b.get(e) == Some(&b'-') && b.get(e + 1).is_some_and(u8::is_ascii_digit) {
            let f = digits_at(b, e + 1, true);
            let to = if yue && !style.spoken() { "至" } else { "到" };
            let words = if style == Style::Chotu {
                format!(
                    "{}-{}",
                    number_words(ds, style),
                    number_words(&text[e + 1..f], style)
                )
            } else {
                format!(
                    "{}{to}{}",
                    number_words(ds, style),
                    number_words(&text[e + 1..f], style)
                )
            };
            out.push(Piece {
                range: i..f,
                words,
                kind: SpanKind::Range,
            });
            i = f;
            continue;
        }
        // Fractions: 3/4 → 四分之三.
        if !espeak && b.get(e) == Some(&b'/') && b.get(e + 1).is_some_and(u8::is_ascii_digit) {
            let f = digits_at(b, e + 1, false);
            if !b.get(f).is_some_and(|x| matches!(x, b'/' | b'.')) {
                let words = format!(
                    "{}分之{}",
                    number_words(&text[e + 1..f], style),
                    number_words(ds, style)
                );
                out.push(Piece {
                    range: i..f,
                    words,
                    kind: SpanKind::Fraction,
                });
                i = f;
                continue;
            }
        }
        // Ordinals: 第3.
        let ordinal = text[..i].ends_with('第');
        // Money: 100元, 5块, 5蚊.
        let money_after = !espeak && ["元", "块", "蚊", "塊"].iter().any(|u| rest.starts_with(u));
        let mut words = number_words(ds, style);
        if !espeak && ds == "2" && !ordinal && starts_char(rest, v.measures).is_some() {
            // 两个, 两点; but 2号, 2月 are ordinal-like
            if !rest.starts_with(v.hao) && !rest.starts_with('月') {
                words = v.liang.to_string();
            }
        }
        let kind = if ordinal {
            SpanKind::Ordinal
        } else if money_after {
            SpanKind::Money
        } else {
            SpanKind::Number
        };
        out.push(Piece {
            range: i..e,
            words,
            kind,
        });
        i = e;
    }
    out
}

/// 十二元五角 for ¥12.50; `unit_after`: the text writes 元 after the
/// amount itself. Cantonese speech: 十二蚊五毫, 五毫, 十二蚊零五仙.
fn money(int: &str, frac: &str, unit: &str, unit_after: bool, style: Style) -> String {
    let v = style.v();
    let n = parse(int).unwrap_or(0);
    let mut w = cardinal_v(v, n);
    if n == 2 {
        w = v.liang.to_string();
    }
    let dollars = matches!(unit, "元" | "蚊" | "港元");
    if !dollars || frac.is_empty() {
        if !frac.is_empty() {
            w = decimal_words(int, frac, style);
        }
        if !unit_after {
            w.push_str(unit);
        }
        return w;
    }
    let (ten, one) = if unit == "蚊" {
        ('毫', '仙')
    } else {
        ('角', '分')
    };
    let f: Vec<u32> = frac.chars().filter_map(|c| c.to_digit(10)).collect();
    let jiao = f.first().copied().unwrap_or(0);
    let fen = f.get(1).copied().unwrap_or(0);
    if n > 0 || (jiao == 0 && fen == 0) {
        w.push_str(unit);
    } else {
        w.clear();
    }
    if jiao > 0 {
        w.push(if jiao == 2 && v.liang == '兩' {
            '兩'
        } else {
            DIGITS[jiao as usize]
        });
        w.push(ten);
    } else if fen > 0 && n > 0 {
        w.push('零');
    }
    if fen > 0 {
        w.push(DIGITS[fen as usize]);
        w.push(one);
    }
    w
}

/// A date starting at byte `i` (digits `i..e`): the end and its words.
fn date(text: &str, i: usize, e: usize, style: Style) -> Option<(usize, String)> {
    let b = text.as_bytes();
    let ds = &text[i..e];
    let espeak = style.espeak();
    if style == Style::YueEspeak {
        // The voice reads the numbers of a date as numbers.
        return None;
    }
    let year = |y: &str| -> String {
        if espeak {
            number_words(y, style)
        } else {
            digit_words(y, false)
        }
    };
    let num = |s: &str| number_words(s, style);
    let day = if style.spoken() { "號" } else { "日" };
    // 2024-03-05, 2024/3/5, 2024.3.5
    if ds.len() == 4 {
        if let Some(&sep) = b.get(e).filter(|s| matches!(s, b'-' | b'/' | b'.')) {
            let m0 = e + 1;
            let m1 = digits_at(b, m0, false);
            if (1..=2).contains(&(m1 - m0)) && b.get(m1) == Some(&sep) {
                let d0 = m1 + 1;
                let d1 = digits_at(b, d0, false);
                let (m, d) = (
                    parse(&text[m0..m1])?,
                    parse(&text[d0..d1.max(d0)]).unwrap_or(0),
                );
                if (1..=2).contains(&(d1 - d0)) && (1..=12).contains(&m) && (1..=31).contains(&d) {
                    let words = join(
                        style,
                        &[
                            &year(ds),
                            "年",
                            &num(&text[m0..m1]),
                            "月",
                            &num(&text[d0..d1]),
                            day,
                        ],
                    );
                    return Some((d1, words));
                }
            }
        }
    }
    // 15/08/2024, 15.08.2024: day, month, year.
    if (1..=2).contains(&ds.len()) {
        if let Some(&sep) = b.get(e).filter(|s| matches!(s, b'/' | b'.' | b'-')) {
            let m0 = e + 1;
            let m1 = digits_at(b, m0, false);
            if (1..=2).contains(&(m1 - m0)) && b.get(m1) == Some(&sep) {
                let y0 = m1 + 1;
                let y1 = digits_at(b, y0, false);
                let (d, m) = (parse(ds)?, parse(&text[m0..m1])?);
                if y1 - y0 == 4 && (1..=31).contains(&d) && (1..=12).contains(&m) {
                    let words = join(
                        style,
                        &[
                            &year(&text[y0..y1]),
                            "年",
                            &num(&text[m0..m1]),
                            "月",
                            &num(ds),
                            day,
                        ],
                    );
                    return Some((y1, words));
                }
            }
        }
    }
    // 2024年3月5日 (the year digit by digit), 3月5日, 5日 left to the cardinal.
    let rest = &text[e..];
    if ds.len() == 4 && rest.starts_with('年') {
        let mut end = e + '年'.len_utf8();
        let mut parts: Vec<String> = vec![year(ds), "年".into()];
        let m0 = end;
        let m1 = digits_at(b, m0, false);
        if m1 > m0 && m1 - m0 <= 2 && text[m1..].starts_with('月') {
            parts.push(num(&text[m0..m1]));
            parts.push("月".into());
            end = m1 + '月'.len_utf8();
            let d1 = digits_at(b, end, false);
            if d1 > end && d1 - end <= 2 {
                let tail = ["日", "号", "號"]
                    .into_iter()
                    .find(|t| text[d1..].starts_with(t));
                if let Some(tail) = tail {
                    parts.push(num(&text[end..d1]));
                    parts.push(tail.into());
                    end = d1 + tail.len();
                }
            }
        }
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        return Some((end, join(style, &refs)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(s: &str, style: Style) -> String {
        let p = pieces(s, style);
        let mut out = String::new();
        let mut at = 0;
        for x in p {
            out.push_str(&s[at..x.range.start]);
            out.push_str(&x.words);
            at = x.range.end;
        }
        out.push_str(&s[at..]);
        out
    }

    fn nat(s: &str) -> String {
        with(s, Style::Natural { yao: true })
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(10), "十");
        assert_eq!(cardinal(15), "十五");
        assert_eq!(cardinal(110), "一百一十");
        assert_eq!(cardinal(1005), "一千零五");
        assert_eq!(cardinal(2000), "两千");
        assert_eq!(cardinal(2222), "两千二百二十二");
        assert_eq!(cardinal(10010), "一万零一十");
        assert_eq!(cardinal(20000), "两万");
        assert_eq!(cardinal(120000), "十二万");
        assert_eq!(cardinal(100_000_000), "一亿");
        assert_eq!(cardinal(300_050_000), "三亿零五万");
        assert_eq!(
            espeak_cardinal(12_345_678),
            "十二 万 三百 四十五 千 六百 七十八"
        );
        assert_eq!(espeak_cardinal(1000), "一 千");
        assert_eq!(espeak_cardinal(110), "一百 十");
    }

    #[test]
    fn readings() {
        assert_eq!(nat("2024年3月5日"), "二零二四年三月五日");
        assert_eq!(nat("下午3:05"), "下午三点零五分");
        assert_eq!(nat("2个人"), "两个人");
        assert_eq!(nat("第2名"), "第二名");
        assert_eq!(nat("50%"), "百分之五十");
        assert_eq!(nat("3.14"), "三点一四");
        assert_eq!(nat("¥12.50"), "十二元五角");
        assert_eq!(nat("100元"), "一百元");
        assert_eq!(nat("13812345678"), "幺三八幺二三四五六七八");
        assert_eq!(nat("2:00"), "两点");
        assert_eq!(nat("-5度"), "负五度");
        assert_eq!(nat("15/08/2024"), "二零二四年八月十五日");
        assert_eq!(nat("3/4"), "四分之三");
        assert_eq!(nat("1,234"), "一千二百三十四");
    }

    #[test]
    fn cantonese() {
        let sp = |s: &str| with(s, Style::Yue { spoken: true });
        let wr = |s: &str| with(s, Style::Yue { spoken: false });
        assert_eq!(cardinal_yue(22), "廿二");
        assert_eq!(cardinal_yue(20), "二十");
        assert_eq!(cardinal_yue(125), "一百廿五");
        assert_eq!(cardinal_yue(31), "三十一");
        assert_eq!(cardinal_yue(200), "兩百");
        assert_eq!(cardinal_yue(2000), "兩千");
        assert_eq!(cardinal_yue(20000), "兩萬");
        assert_eq!(cardinal_yue(1005), "一千零五");
        assert_eq!(sp("2個人"), "兩個人");
        assert_eq!(sp("第2"), "第二");
        assert_eq!(sp("HK$12.50"), "十二蚊五毫");
        assert_eq!(wr("HK$12.50"), "十二港元五角");
        assert_eq!(sp("$0.50"), "五毫");
        assert_eq!(sp("$3.05"), "三蚊零五仙");
        assert_eq!(sp("$100"), "一百蚊");
        assert_eq!(sp("US$5"), "五美金");
        assert_eq!(sp("3:30"), "三點半");
        assert_eq!(wr("3:30"), "三點三十分");
        assert_eq!(sp("2:05"), "兩點零五分");
        assert_eq!(sp("2024年3月5日"), "二零二四年三月五日");
        assert_eq!(sp("2024-03-05"), "二零二四年三月五號");
        assert_eq!(wr("2024-03-05"), "二零二四年三月五日");
        assert_eq!(sp("3.14"), "三點一四");
        assert_eq!(sp("50%"), "百分之五十");
        assert_eq!(sp("-5"), "負五");
        assert_eq!(sp("2345 6789"), "二三四五六七八九");
        assert_eq!(sp("+852 2345 6789"), "八五二二三四五六七八九");
        assert_eq!(wr("3-5"), "三至五");
        assert_eq!(sp("3-5"), "三到五");
    }

    #[test]
    fn cantonese_reference() {
        let j = JOIN.to_string();
        let e = |n: u64| yue_espeak_cardinal(n).replace(&j, "+");
        assert_eq!(e(21), "二十+一");
        assert_eq!(e(101), "一+百+零+一");
        assert_eq!(e(110), "一+百+十");
        assert_eq!(e(1001), "一+千+零+一");
        assert_eq!(e(1010), "一+千+十");
        assert_eq!(e(2024), "二+千+二十+四");
        assert_eq!(e(10001), "一+萬 零+一");
        assert_eq!(e(10010), "一+萬 十");
        assert_eq!(e(12345), "一+萬 零+二+千 三+百+四十+五");
        assert_eq!(e(12_000_000), "一+億+二+百+萬");
        assert_eq!(e(100_000_000), "十+億+萬");
    }
}
