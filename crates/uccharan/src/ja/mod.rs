//! Japanese: kana and kanji text read with a morphological dictionary.
//!
//! Japanese is written without spaces, and a kanji has several readings
//! (on and kun readings, voiced in compounds: rendaku), so words and their
//! readings come from a dictionary: the `ja` pack ([`dict`]), the Open JTalk
//! dictionary (NAIST-jdic with pronunciations and accent types; Modified
//! BSD), searched as a lattice for the cheapest segmentation. The
//! pronunciation of each word is in katakana (long vowels with ー, the
//! particles は へ を as ワ エ オ), and [`kana`] writes it in phonemes.
//! Numbers, dates, clock times and money are read by [`num`] with the sound
//! changes counters cause.
//!
//! Words are grouped into phrases (a content word and the particles and
//! auxiliaries after it, compound nouns joined), which are the words of the
//! output. Improved mode marks the accent nucleus of each phrase (ꜜ after
//! the accented mora) from the dictionary's accent types and chain rules,
//! and devoices high vowels between voiceless consonants. Without the pack
//! (a phonemizer with the rules fallback), kana are read as written and
//! kanji are left out.

pub mod dict;
pub mod kana;
pub mod num;

use crate::text::Terminator;
use crate::{Clause, Mode, Normalize, Options, Phonemizer, Sentence, WordOut};
use dict::{kata, Dict};

/// A word of the analysis, or a piece the normaliser read.
#[derive(Clone, Debug)]
struct Tok {
    surface: String,
    /// Katakana (with ’ after a devoiced vowel); empty for a symbol.
    pron: String,
    class: Class,
    major: String,
    acc: Option<u8>,
    chain: String,
    /// Read by the normaliser (numbers, dates, money).
    generated: bool,
}

/// The part of speech, as far as phrasing needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Noun,
    /// 接尾 nouns and counters: they join the word before.
    Suffix,
    /// 非自立 nouns (こと, もの, の).
    Dependent,
    Number,
    Verb,
    /// 非自立 and 接尾 verbs and adjectives (いる, ない after a verb).
    Auxiliary,
    Adjective,
    Particle,
    Prefix,
    Other,
    /// A word in Latin letters, read by English.
    Latin,
}

impl Class {
    fn of(p: &dict::Pos) -> Class {
        match (p.major.as_str(), p.sub.as_str()) {
            ("名詞", "数") => Class::Number,
            ("名詞", "接尾") => Class::Suffix,
            ("名詞", "非自立") => Class::Dependent,
            ("名詞", _) => Class::Noun,
            ("動詞" | "形容詞", "非自立" | "接尾") => Class::Auxiliary,
            ("動詞", _) => Class::Verb,
            ("形容詞", _) => Class::Adjective,
            ("助詞", _) => Class::Particle,
            ("助動詞", _) => Class::Auxiliary,
            ("接頭詞", _) => Class::Prefix,
            _ => Class::Other,
        }
    }

    /// Joins the phrase of the word before.
    fn attaches(self, prev: Class) -> bool {
        match self {
            Class::Particle | Class::Auxiliary | Class::Suffix | Class::Dependent => {
                prev != Class::Latin
            }
            Class::Noun => matches!(prev, Class::Noun | Class::Prefix | Class::Number),
            Class::Number => prev == Class::Prefix,
            _ => prev == Class::Prefix,
        }
    }
}

/// True for letters read by the dictionary.
pub fn is_japanese(c: char) -> bool {
    matches!(c,
        '\u{3041}'..='\u{309f}' | '\u{30a1}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}'
        | '\u{3005}' | '\u{3006}' | '\u{3007}' | '\u{303b}'
        | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
}

/// True when the text has kana (so that kanji text is read as Japanese).
pub fn has_kana(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, '\u{3041}'..='\u{309f}' | '\u{30a1}'..='\u{30fa}'))
}

/// Full-width letters and digits as ASCII, half-width katakana as
/// full-width, the ideographic space as a space.
pub fn fold(text: &str) -> String {
    // U+FF66 ｦ … U+FF9D ﾝ, in order.
    const FULL: &str = "ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン";
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{ff01}'..='\u{ff5e}'
                if !matches!(c, '！' | '？' | '（' | '）' | '，' | '：' | '；' | '％') =>
            {
                out.push(char::from_u32(c as u32 - 0xfee0).unwrap_or(c))
            }
            '\u{3000}' => out.push(' '),
            '\u{ff9e}' | '\u{ff9f}' => {
                // Half-width voiced and semi-voiced marks: on the letter before.
                if let Some(p) = out.pop() {
                    let step = if c == '\u{ff9e}' { 1 } else { 2 };
                    let voiced = char::from_u32(p as u32 + step).filter(|_| {
                        "カキクケコサシスセソタチツテトハヒフヘホウ".contains(p)
                            && (step == 1 || "ハヒフヘホ".contains(p))
                    });
                    match (p, voiced) {
                        ('ウ', Some(_)) => out.push('ヴ'),
                        (_, Some(v)) => out.push(v),
                        _ => out.push(p),
                    }
                }
            }
            '\u{ff66}'..='\u{ff9d}' => out.push(FULL.chars().nth(c as usize - 0xff66).unwrap_or(c)),
            _ => out.push(c),
        }
    }
    out
}

/// Katakana as hiragana, with the long-vowel sign written as the kana
/// spelling writes it (じゅう, ようか).
fn hira(s: &str) -> String {
    // A counter that is a loanword stays in katakana (ごじゅっパーセント).
    const LOAN: [&str; 11] = [
        "パーセント",
        "ドル",
        "ユーロ",
        "ポンド",
        "ページ",
        "ポイント",
        "センチ",
        "キロ",
        "メートル",
        "グラム",
        "リットル",
    ];
    if let Some(w) = LOAN.iter().find(|w| s.ends_with(*w)) {
        return hira(&s[..s.len() - w.len()]) + w;
    }
    let mut out = String::new();
    for c in s.chars().filter(|&c| c != '’') {
        let c = match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            'ー' => {
                let v = out
                    .chars()
                    .last()
                    .and_then(|p| kana::moras(&p.to_string()).last().map(|m| m.vowel));
                match v {
                    Some(b'a') => 'あ',
                    Some(b'i' | b'e') => 'い',
                    _ => 'う',
                }
            }
            c => c,
        };
        out.push(c);
    }
    out
}

/// A piece of the text before the dictionary reads it.
#[derive(Debug)]
enum Piece {
    /// Letters for the dictionary.
    Ja(String),
    /// A word in Latin letters.
    Latin(String),
    /// Read by the normaliser: (text, katakana, first and end letter).
    Read(String, String, usize, usize),
    /// A clause boundary.
    End(Terminator, String),
    /// A word boundary (space, bracket, quote).
    Gap,
}

fn terminator(c: char) -> Option<Terminator> {
    Some(match c {
        '、' | '，' | ',' => Terminator::Comma,
        '。' | '．' | '.' | '…' => Terminator::Period,
        '！' | '!' => Terminator::Exclamation,
        '？' | '?' => Terminator::Question,
        '：' | ':' => Terminator::Colon,
        '；' | ';' => Terminator::Semicolon,
        _ => return None,
    })
}

/// Read a number written in digits at `cs[i..]`: (characters used, text, katakana).
fn read_number(cs: &[char], i: usize, prev_month: bool) -> (usize, String, String) {
    let n = cs.len();
    let digit = |k: usize| k < n && cs[k].is_ascii_digit();
    let mut j = i;
    while digit(j) {
        j += 1;
    }
    // Grouped thousands: 1,000,000.
    let mut int: String = cs[i..j].iter().collect();
    while j + 3 < n + 1
        && j < n
        && cs[j] == ','
        && (1..=3).all(|k| digit(j + k))
        && !digit(j + 4)
        && int.len() <= 3 + 4 * 6
    {
        int.extend(&cs[j + 1..j + 4]);
        j += 4;
    }
    let text_of = |a: usize, b: usize| cs[a..b].iter().collect::<String>();
    // Clock time: 10:30.
    if j + 2 < n + 1 && j < n && cs[j] == ':' && digit(j + 1) && digit(j + 2) && !digit(j + 3) {
        let h: u64 = int.parse().unwrap_or(99);
        let m: u64 = text_of(j + 1, j + 3).parse().unwrap_or(99);
        if h <= 24 && m < 60 {
            let mut k = if h == 0 {
                "レイジ".to_string()
            } else {
                num::counted(h, "時", false)
            };
            if m > 0 {
                k += &num::counted(m, "分", false);
            }
            return (j + 3 - i, text_of(i, j + 3), k);
        }
    }
    // Digit strings: 090-1234-5678, 007.
    if int.len() > 1 && int.starts_with('0') || int.len() > 16 {
        let mut k = j;
        while k + 1 < n && cs[k] == '-' && digit(k + 1) {
            k += 1;
            while digit(k) {
                k += 1;
            }
        }
        let t = text_of(i, k);
        let read = t.split('-').map(num::digits).collect::<Vec<_>>().join("ノ");
        return (k - i, t, read);
    }
    let mut value: u64 = int.parse().unwrap_or(0);
    let mut kana_dec = String::new();
    if j + 1 < n && cs[j] == '.' && digit(j + 1) {
        let mut k = j + 1;
        while digit(k) {
            k += 1;
        }
        let ds: String = cs[j + 1..k].iter().collect();
        kana_dec = num::cat("テン", &num::decimals(&ds));
        j = k;
    }
    // 1億2000万, 3万.
    loop {
        let big = match cs.get(j) {
            Some('万') => 1_0000u64,
            Some('億') => 1_0000_0000,
            Some('兆') => 1_0000_0000_0000,
            _ => break,
        };
        if !kana_dec.is_empty() {
            break;
        }
        // 3万円: the scale is part of the number; 万一 is not.
        let rest_val = value % big;
        value = (value - rest_val) + rest_val.saturating_mul(big);
        j += 1;
        let mut k = j;
        while digit(k) {
            k += 1;
        }
        if k > j && matches!(cs.get(k), Some('万' | '千')) {
            let more: u64 = text_of(j, k).parse().unwrap_or(0);
            if cs[k] == '千' {
                value += more * 1000;
                j = k + 1;
                break;
            }
            value += more * 10000;
            j = k + 1;
            break;
        }
    }
    let rest: String = cs[j..].iter().take(8).collect();
    let used_text = text_of(i, j);
    if let Some(len) = num::counter_at(&rest) {
        let ctext: String = rest[..len].to_string();
        let k = ctext.chars().count();
        let kana = if kana_dec.is_empty() {
            num::counted(value, &ctext, prev_month)
        } else {
            let base = num::counted(1000, &ctext, false);
            let tail = base.strip_prefix("セン").unwrap_or(&base).to_string();
            num::cat(&num::cat(&num::cardinal(value), &kana_dec), &tail)
        };
        return (j + k - i, used_text + &ctext, kana);
    }
    let kana = if value == 0 && !kana_dec.is_empty() {
        num::cat("レイ", &kana_dec)
    } else {
        num::cat(&num::cardinal(value), &kana_dec)
    };
    (j - i, used_text, kana)
}

fn currency(c: char) -> Option<&'static str> {
    Some(match c {
        '¥' | '￥' => "円",
        '$' => "ドル",
        '€' => "ユーロ",
        '£' => "ポンド",
        _ => return None,
    })
}

/// Split prepared text into pieces.
fn pieces(text: &str) -> Vec<Piece> {
    let cs: Vec<char> = text.chars().collect();
    let n = cs.len();
    let mut out: Vec<Piece> = Vec::new();
    let mut i = 0;
    let mut prev_month = false;
    let push_ja = |out: &mut Vec<Piece>, c: char| match out.last_mut() {
        Some(Piece::Ja(s)) => s.push(c),
        _ => out.push(Piece::Ja(c.to_string())),
    };
    while i < n {
        let c = cs[i];
        // ¥1,000, $5.
        if let Some(word) = currency(c) {
            if i + 1 < n && cs[i + 1].is_ascii_digit() {
                let (used, t, k) = read_number(&cs, i + 1, false);
                let unit = if word == "円" { "エン" } else { word };
                let k = if word == "円" {
                    let v: String = t.chars().filter(char::is_ascii_digit).collect();
                    match v.parse::<u64>() {
                        Ok(v) if !t.contains('.') => num::counted(v, "円", false),
                        _ => k + unit,
                    }
                } else {
                    k + unit
                };
                out.push(Piece::Read(
                    num::cat(&c.to_string(), &t),
                    k,
                    i,
                    i + 1 + used,
                ));
                i += 1 + used;
                prev_month = false;
                continue;
            }
        }
        if c.is_ascii_digit() {
            let (mut used, mut t, mut k) = read_number(&cs, i, prev_month);
            // "5 €", "5€": the sign after its amount.
            let gap = usize::from(cs.get(i + used) == Some(&' '));
            let sign = cs.get(i + used + gap).copied().unwrap_or(' ');
            if let Some(word) = currency(sign).filter(|w| *w != "円") {
                if !cs.get(i + used + gap + 1).is_some_and(char::is_ascii_digit) {
                    k += word;
                    t.extend(&cs[i + used..=i + used + gap]);
                    used += gap + 1;
                }
            }
            prev_month = t.ends_with('月');
            out.push(Piece::Read(t, k, i, i + used));
            i += used;
            continue;
        }
        prev_month = false;
        if is_japanese(c) || c == 'ー' {
            push_ja(&mut out, c);
            i += 1;
            continue;
        }
        if c.is_alphabetic() {
            let mut j = i;
            while j < n && (cs[j].is_alphabetic() && !is_japanese(cs[j]) || cs[j] == '\'') {
                j += 1;
            }
            out.push(Piece::Latin(cs[i..j].iter().collect()));
            i = j;
            continue;
        }
        if let Some(t) = terminator(c) {
            let mut j = i + 1;
            while j < n && terminator(cs[j]).is_some() {
                j += 1;
            }
            out.push(Piece::End(t, cs[i..j].iter().collect()));
            i = j;
            continue;
        }
        if c == '%' || c == '％' {
            out.push(Piece::Read(c.to_string(), "パーセント".into(), i, i + 1));
        } else if !matches!(out.last(), Some(Piece::Gap) | None) {
            out.push(Piece::Gap);
        }
        i += 1;
    }
    out
}

impl Phonemizer {
    /// The Japanese analyser's tables, read from the loaded `ja` pack.
    fn ja_dict(&self) -> Option<(&crate::data::Data, &Dict)> {
        let data = self.data(crate::Lang::Ja)?;
        let d = self
            .ja
            .get_or_init(|| Dict::new(data).ok().map(std::sync::Arc::new))
            .as_deref()?;
        Some((data, d))
    }
}

/// Stands for a number the normaliser read, inside the text the
/// dictionary reads (the dictionary knows it as a number word, so the
/// words around it are analysed in context).
const PLACE: char = '〇';

fn read_tok(surface: String, pron: String) -> Tok {
    Tok {
        surface,
        pron,
        class: Class::Number,
        major: "名詞".into(),
        acc: None,
        chain: String::new(),
        generated: true,
    }
}

/// The words of a run of Japanese letters; each [`PLACE`] in it is the
/// next of `reads`.
fn analyse(
    p: &Phonemizer,
    text: &str,
    reads: &mut std::collections::VecDeque<(String, String)>,
) -> Vec<Tok> {
    let Some((data, d)) = p.ja_dict() else {
        // Without the dictionary: kana as written, kanji left out.
        let mut out = Vec::new();
        for (k, part) in text.split(PLACE).enumerate() {
            if k > 0 {
                if let Some((t, r)) = reads.pop_front() {
                    out.push(read_tok(t, r));
                }
            }
            let pron: String = part
                .chars()
                .filter(|&c| !matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '々'))
                .map(kata)
                .collect();
            if !part.is_empty() {
                out.push(Tok {
                    surface: part.to_string(),
                    pron,
                    class: Class::Noun,
                    major: "名詞".into(),
                    acc: None,
                    chain: String::new(),
                    generated: false,
                });
            }
        }
        return out;
    };
    let ms = d.analyse(data, text);
    let mut out: Vec<Tok> = Vec::with_capacity(ms.len());
    let mut k = 0;
    while k < ms.len() {
        let m = &ms[k];
        if m.surface.contains(PLACE) {
            for c in m.surface.chars() {
                if c == PLACE {
                    if let Some((t, r)) = reads.pop_front() {
                        out.push(read_tok(t, r));
                    }
                }
            }
            k += 1;
            continue;
        }
        let pos = d.pos(m.id);
        let class = Class::of(pos);
        // Numbers in kanji: 三百二十, 二〇二四, with a counter after them.
        if class == Class::Number {
            let mut j = k;
            let mut s = String::new();
            while j < ms.len()
                && Class::of(d.pos(ms[j].id)) == Class::Number
                && !ms[j].surface.contains(PLACE)
            {
                s.push_str(&ms[j].surface);
                j += 1;
            }
            if let Some(v) = num::kanji_value(&s) {
                let prev_month = out
                    .last()
                    .is_some_and(|t| t.generated && t.surface.ends_with('月'));
                let counter = ms
                    .get(j)
                    .filter(|c| num::counter_at(&c.surface) == Some(c.surface.len()));
                let (surface, pron, used) = match counter {
                    Some(c) => (
                        num::cat(&s, &c.surface),
                        num::counted(v, &c.surface, prev_month),
                        j + 1,
                    ),
                    None if j - k > 1 || s.chars().count() > 1 => (s.clone(), num::cardinal(v), j),
                    None => (s.clone(), m.pron.clone(), j),
                };
                out.push(Tok {
                    surface,
                    pron,
                    class: Class::Number,
                    major: "名詞".into(),
                    acc: None,
                    chain: String::new(),
                    generated: used > j || j - k > 1,
                });
                k = used;
                continue;
            }
        }
        let mut pron = m.pron.clone();
        // The volitional う after an o (ましょう, だろう) lengthens it.
        if pron == "ウ"
            && pos.major == "助動詞"
            && out
                .last()
                .and_then(|t| kana::moras(&t.pron).last().copied())
                .is_some_and(|x| x.vowel == b'o')
        {
            pron = "ー".into();
        }
        if pron.is_empty() && m.unknown {
            pron = m
                .surface
                .chars()
                .filter_map(|c| d.kanji_reading(data, c))
                .collect();
        }
        out.push(Tok {
            surface: m.surface.clone(),
            pron,
            class,
            major: pos.major.clone(),
            acc: m.acc,
            chain: m.chain.clone(),
            generated: false,
        });
        k += 1;
    }
    out
}

/// A clause: its words and how it ends.
struct RawClause {
    toks: Vec<Tok>,
    end: Terminator,
    punct: String,
}

fn clauses(p: &Phonemizer, text: &str, normalize: Normalize) -> Vec<RawClause> {
    let text = fold(text);
    let mut out = Vec::new();
    let mut cur: Vec<Tok> = Vec::new();
    let mut buf = String::new();
    let mut reads = std::collections::VecDeque::new();
    let flush = |buf: &mut String,
                 reads: &mut std::collections::VecDeque<(String, String)>,
                 cur: &mut Vec<Tok>| {
        if !buf.is_empty() {
            cur.extend(analyse(p, buf, reads));
            buf.clear();
        }
        // Reads the dictionary did not place (none expected).
        cur.extend(reads.drain(..).map(|(t, r)| read_tok(t, r)));
    };
    let blank = |major: &str, surface: String| Tok {
        surface,
        pron: String::new(),
        class: if major == "gap" {
            Class::Other
        } else {
            Class::Latin
        },
        major: major.into(),
        acc: None,
        chain: String::new(),
        generated: false,
    };
    for pc in pieces(&text) {
        match pc {
            Piece::Ja(s) => buf.push_str(&s.replace(PLACE, "零")),
            Piece::Read(t, k, ..) => {
                if normalize != Normalize::Off {
                    buf.push(PLACE);
                    reads.push_back((t, k));
                }
            }
            Piece::Latin(s) => {
                flush(&mut buf, &mut reads, &mut cur);
                cur.push(blank("", s));
            }
            Piece::Gap => {
                flush(&mut buf, &mut reads, &mut cur);
                cur.push(blank("gap", String::new()));
            }
            Piece::End(t, s) => {
                flush(&mut buf, &mut reads, &mut cur);
                out.push(RawClause {
                    toks: std::mem::take(&mut cur),
                    end: t,
                    punct: s,
                });
            }
        }
    }
    flush(&mut buf, &mut reads, &mut cur);
    if !cur.is_empty() {
        out.push(RawClause {
            toks: cur,
            end: Terminator::None,
            punct: String::new(),
        });
    }
    out
}

/// A phrase: the words that are said as one, and its accent.
struct Phrase<'a> {
    toks: &'a [Tok],
    accent: Option<usize>,
}

/// The accent of a phrase from the accent types and chain rules of its
/// words (Open JTalk's notation: the rule of a word is chosen by the part
/// of speech of the word before it).
fn accent(toks: &[Tok]) -> Option<usize> {
    let first = toks.first()?;
    let mut acc = first.acc? as usize;
    let mut moras = kana::moras(&first.pron).len();
    for (k, t) in toks.iter().enumerate().skip(1) {
        let n = kana::moras(&t.pron).len();
        let prev = &toks[k - 1].major;
        let mut rule = "";
        let mut plain = "";
        for opt in t.chain.split('/') {
            match opt.split_once('%') {
                Some((p, r)) if p == prev => {
                    rule = r;
                    break;
                }
                Some(_) => {}
                None => plain = opt,
            }
        }
        if rule.is_empty() {
            rule = plain;
        }
        let (rule, add) = match rule.split_once('@') {
            Some((r, a)) => (r, a.parse::<i64>().unwrap_or(0)),
            None => (rule, 0),
        };
        let own = t.acc.unwrap_or(0) as usize;
        let shifted = |a: i64| (moras as i64 + a).max(0) as usize;
        acc = match rule {
            "C1" if own > 0 => moras + own,
            "C1" | "C2" => moras + 1,
            "C3" => moras,
            "C4" => 0,
            "F2" if acc == 0 => shifted(add),
            "F3" if acc != 0 => shifted(add),
            "F4" => shifted(add),
            "F5" | "P6" => 0,
            "P1" if own == 0 => 0,
            "P1" | "P14" if own > 0 => moras + own,
            "P2" if own == 0 => moras + 1,
            "P2" => moras + own,
            _ => acc,
        };
        moras += n;
    }
    Some(acc.min(moras))
}

fn phrases(toks: &[Tok]) -> Vec<Phrase<'_>> {
    let mut out: Vec<Phrase<'_>> = Vec::new();
    let mut start = 0;
    for k in 0..=toks.len() {
        let split = k == toks.len()
            || k == 0
            || toks[k].major == "gap"
            || toks[k - 1].major == "gap"
            || toks[k].class == Class::Latin
            || !toks[k].class.attaches(toks[k - 1].class);
        if split && k > start {
            let part = &toks[start..k];
            let part = if part[0].major == "gap" {
                &part[1..]
            } else {
                part
            };
            if !part.is_empty() {
                out.push(Phrase {
                    toks: part,
                    accent: accent(part),
                });
            }
            start = k;
        } else if split {
            start = k;
        }
    }
    out
}

fn latin_words(p: &Phonemizer, words: &[&str], opt: &Options, compat: bool) -> Vec<WordOut> {
    let mut items = Vec::new();
    for w in words {
        let chunk = crate::text::Chunk {
            text: w.to_string(),
            dot: false,
            tight: false,
        };
        items.extend(crate::norm::expand_with(
            &chunk,
            opt.embedded_english,
            opt.normalize,
            !compat,
        ));
    }
    p.clause_words(&items, opt, compat)
}

/// Analyse Japanese text (the `ja` front end of [`Phonemizer::analyze`]).
#[inline(never)]
pub(crate) fn analyze(p: &Phonemizer, text: &str, opt: &Options) -> Vec<Sentence> {
    let compat = opt.mode == Mode::Compatible;
    let mut sentences = Vec::new();
    let mut cur = Sentence::default();
    for cl in clauses(p, text, opt.normalize) {
        let mut words: Vec<WordOut> = Vec::new();
        let ps = phrases(&cl.toks);
        let n = ps.len();
        let mut k = 0;
        while k < n {
            let ph = &ps[k];
            if ph.toks[0].class == Class::Latin {
                let mut j = k;
                let mut ws = Vec::new();
                while j < n && ps[j].toks[0].class == Class::Latin {
                    ws.push(ps[j].toks[0].surface.as_str());
                    j += 1;
                }
                words.extend(latin_words(p, &ws, opt, compat));
                k = j;
                continue;
            }
            let pron = ph
                .toks
                .iter()
                .map(|t| t.pron.as_str())
                .collect::<Vec<_>>()
                .join("|");
            let ms = kana::moras(&pron);
            k += 1;
            if ms.is_empty() {
                continue;
            }
            let ipa = if compat {
                kana::compat(&ms)
            } else {
                kana::improved(&ms, ph.accent, k == n)
            };
            let surface: String = ph.toks.iter().map(|t| t.surface.as_str()).collect();
            words.push(WordOut::new(&surface, ipa, crate::Lang::Ja, false));
        }
        let _ = &cl.punct;
        if words.is_empty() {
            if cl.end.ends_sentence() && !cur.clauses.is_empty() {
                if let Some(last) = cur.clauses.last_mut() {
                    last.terminator = cl.end;
                }
                sentences.push(std::mem::take(&mut cur));
            }
            continue;
        }
        cur.clauses.push(Clause {
            words,
            terminator: cl.end,
        });
        if cl.end.ends_sentence() {
            sentences.push(std::mem::take(&mut cur));
        }
    }
    if !cur.clauses.is_empty() {
        sentences.push(cur);
    }
    sentences
}

/// Japanese text in the symbols of misaki's Japanese front end (the Kokoro
/// profile): one group of symbols per dictionary word, punctuation as
/// misaki writes it, no space around a final ʔ.
#[inline(never)]
pub(crate) fn kokoro(p: &Phonemizer, text: &str) -> String {
    let mut out = String::new();
    for cl in clauses(p, text, Normalize::Natural) {
        for t in &cl.toks {
            let s = match t.class {
                Class::Latin => t.surface.clone(),
                _ => kana::kokoro(&kana::moras(&t.pron)),
            };
            if s.is_empty() {
                continue;
            }
            // misaki: no space before or after ʔ (except after punctuation).
            if !out.is_empty() && !out.ends_with([' ', 'ʔ']) && !s.starts_with('ʔ') {
                out.push(' ');
            }
            out.push_str(&s);
        }
        let punct: String = cl
            .punct
            .chars()
            .filter_map(|c| match c {
                '、' | '，' | ',' => Some(','),
                '。' | '．' | '.' => Some('.'),
                '！' | '!' => Some('!'),
                '？' | '?' => Some('?'),
                '：' | ':' => Some(':'),
                '；' | ';' => Some(';'),
                '…' => Some('…'),
                _ => None,
            })
            .collect();
        if !punct.is_empty() {
            while out.ends_with(' ') {
                out.pop();
            }
            out.push_str(&punct);
            out.push(' ');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// The pronunciation of Japanese text in katakana, one phrase per word (an
/// evaluation aid: the input the reference voice reads in the tests).
pub fn kana_text(p: &Phonemizer, text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for cl in clauses(p, text, Normalize::Natural) {
        for ph in phrases(&cl.toks) {
            if ph.toks[0].class == Class::Latin {
                out.push(ph.toks[0].surface.clone());
                continue;
            }
            let s: String = ph
                .toks
                .iter()
                .flat_map(|t| t.pron.chars())
                .filter(|&c| c != '’')
                .collect();
            if !s.is_empty() {
                out.push(s);
            }
        }
    }
    out.join(" ")
}

/// Normalise-only mode: numbers, dates, clock times and money written as
/// their reading in hiragana, everything else as written. Returns pieces
/// of (source byte range, output, read by the normaliser).
pub fn normalize_pieces(text: &str) -> Vec<(std::ops::Range<usize>, String, bool)> {
    let mut out = Vec::new();
    let cs: Vec<(usize, char)> = text.char_indices().collect();
    // Folded letter by letter, so that letters keep their places.
    let folded: String = cs
        .iter()
        .map(|&(_, c)| fold(&c.to_string()).chars().next().unwrap_or(c))
        .collect();
    let byte = |k: usize| cs.get(k).map_or(text.len(), |x| x.0);
    let mut at = 0;
    for p in pieces(&folded) {
        let Piece::Read(_, kana, a, b) = p else {
            continue;
        };
        if a > at {
            out.push((
                byte(at)..byte(a),
                text[byte(at)..byte(a)].to_string(),
                false,
            ));
        }
        out.push((byte(a)..byte(b), hira(&kana), true));
        at = b;
    }
    if at < cs.len() {
        out.push((byte(at)..text.len(), text[byte(at)..].to_string(), false));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding() {
        assert_eq!(fold("ＡＢＣ１２３"), "ABC123");
        assert_eq!(fold("ｶﾞｷﾞﾊﾟ"), "ガギパ");
    }

    #[test]
    fn numbers_in_digits() {
        let cs: Vec<char> = "3本".chars().collect();
        assert_eq!(read_number(&cs, 0, false).2, "サンボン");
        let cs: Vec<char> = "10:30".chars().collect();
        assert_eq!(read_number(&cs, 0, false).2, "ジュージサンジュップン");
        let cs: Vec<char> = "1,000円".chars().collect();
        assert_eq!(read_number(&cs, 0, false).2, "センエン");
        let cs: Vec<char> = "3.14".chars().collect();
        assert_eq!(read_number(&cs, 0, false).2, "サンテンイチヨン");
        let cs: Vec<char> = "1日".chars().collect();
        assert_eq!(read_number(&cs, 0, true).2, "ツイタチ");
        let cs: Vec<char> = "3万円".chars().collect();
        assert_eq!(read_number(&cs, 0, false).2, "サンマンエン");
    }

    #[test]
    fn normalise_only() {
        let p = normalize_pieces("2024年3月1日に");
        let s: String = p.iter().map(|x| x.1.as_str()).collect();
        assert_eq!(s, "にせんにじゅうよねんさんがつついたちに");
    }
}
