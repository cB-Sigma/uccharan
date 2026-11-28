//! Mandarin Chinese (`cmn`): word segmentation, readings, tone sandhi and
//! erhua, read from the `cmn` pack.
//!
//! * **Segmentation**: the most probable path through the graph of the
//!   dictionary words of a run of characters (the method of jieba; its
//!   dictionary, MIT, is the word list), traditional characters looked up
//!   by their simplified forms.
//! * **Readings**: a word's own reading where the pack has one (polyphonic
//!   characters, lexical neutral tones, erhua), else each character's
//!   reading inside a word, or alone for a one-character word; a few
//!   context rules for one-character words (只 after a numeral, 地 after an
//!   adverb, 长 before 大 得 出, 还 before 给).
//! * **Tone sandhi** (improved mode, from Chen, *Tone Sandhi*, 2000, and
//!   Duanmu 2007): 一 and 不 before a fourth tone (yí, bú) and 一 before the
//!   others (yì), not in counting or after 第; neutral 一 and 不 between a
//!   repeated verb (看一看, 是不是); third tone before third tone becomes
//!   rising inside a word (the last of a run keeps it; a three-syllable word
//!   whose last two syllables form a word keeps the first, 小老虎) and
//!   between a one-syllable word and its neighbour; a third tone before
//!   another syllable is the half third tone ˨˩.
//! * **Erhua**: a word read with the suffix r (一点儿, 玩儿), or a 儿 left
//!   alone after a word, r-colours the syllable before it.
//!
//! Compatible mode reproduces the reference voice (espeak-ng's `cmn`):
//! words are matched left to right, longest first, against the words it
//! reads as one, with its reading of each word and character from the
//! pack; 不 before a fourth tone is joined to the next word with a rising
//! tone, as it does.

pub mod dict;
pub mod norm;
pub mod pinyin;

use crate::data::Data;
use crate::norm::Item;
use crate::{Lang, Normalize, WordOut};
use dict::Tables;

/// Marks a number word of the reference voice's reading in the prepared
/// text (an invisible separator).
pub const NUMBER_MARK: char = '\u{2063}';

/// True for a character read by the Mandarin front end.
pub fn is_han(c: char) -> bool {
    matches!(c, '\u{3007}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
}

fn fullwidth(c: char) -> char {
    match c {
        '０'..='９' | 'Ａ'..='Ｚ' | 'ａ'..='ｚ' => {
            char::from_u32(c as u32 - 0xfee0).unwrap_or(c)
        }
        '．' => '.',
        _ => c,
    }
}

/// Text for the clause scanner: numbers read in characters (`normalize`),
/// Chinese punctuation as the clause signs it stands for with a space after
/// it, and a space between Chinese characters and other letters or digits.
/// `compat`: compatible mode (the reference voice's number readings with
/// `Normalize::EspeakLike`).
pub fn prepare(text: &str, compat: bool, normalize: Normalize) -> String {
    let wide: String = text.chars().map(fullwidth).collect();
    let mut s = String::with_capacity(wide.len() + 16);
    if normalize == Normalize::Off {
        s = wide;
    } else {
        let style = if compat && normalize == Normalize::EspeakLike {
            norm::Style::Espeak
        } else {
            norm::Style::Natural { yao: !compat }
        };
        let mut at = 0;
        for p in norm::pieces(&wide, style) {
            s.push_str(&wide[at..p.range.start]);
            if style == norm::Style::Espeak {
                for w in p.words.split(' ') {
                    s.push(' ');
                    if w.chars().any(is_han) {
                        s.push(NUMBER_MARK);
                    }
                    s.push_str(w);
                }
                s.push(' ');
            } else {
                s.push_str(&p.words);
            }
            at = p.range.end;
        }
        s.push_str(&wide[at..]);
    }
    let mut out = String::with_capacity(s.len() + 16);
    let mut prev: Option<char> = None;
    for c in s.chars() {
        let rep: Option<&str> = match c {
            '，' | '、' => Some(", "),
            '。' | '｡' => Some(". "),
            '！' => Some("! "),
            '？' => Some("? "),
            '；' => Some("; "),
            '：' => Some(": "),
            '…' => Some("… "),
            '（' | '）' | '「' | '」' | '『' | '』' | '《' | '》' | '〈' | '〉' | '“' | '”'
            | '‘' | '’' | '【' | '】' | '〔' | '〕' | '·' | '・' | '—' | '～' | '﹏' | '　' => {
                Some(" ")
            }
            _ => None,
        };
        if let Some(r) = rep {
            out.push_str(r);
            prev = Some(' ');
            continue;
        }
        if let Some(p) = prev {
            let (a, b) = (is_han(p), is_han(c));
            if a != b
                && p != NUMBER_MARK
                && !p.is_whitespace()
                && !c.is_whitespace()
                && (p.is_alphanumeric() || c.is_alphanumeric())
            {
                out.push(' ');
            }
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

/// A syllable of a word: its reading (`8 × syllable + tone`) and whether
/// an erhua r follows it.
#[derive(Clone, Copy, Debug)]
struct Syl {
    id: u16,
    erhua: bool,
}

impl Syl {
    fn tone(self) -> u8 {
        (self.id & 7) as u8
    }
    fn set_tone(&mut self, t: u8) {
        self.id = self.id & !7 | t as u16;
    }
}

#[derive(Clone, Debug)]
struct Word {
    text: String,
    chars: Vec<char>,
    syls: Vec<Syl>,
}

/// Cost of a character that is no dictionary word (about frequency one).
const UNKNOWN: u32 = 190;

/// Segment a run of Chinese characters (`simp`: their simplified forms).
fn segment<'a>(t: &Tables<'a>, simp: &[u16]) -> Vec<(usize, usize, Option<&'a [u8]>)> {
    let n = simp.len();
    let mut best: Vec<(u32, usize, Option<&'a [u8]>)> = vec![(0, 0, None); n + 1];
    let mut hits = Vec::new();
    for i in (0..n).rev() {
        t.words_at(simp, i, &mut hits);
        let mut b = (UNKNOWN + best[i + 1].0, 1usize, None);
        for h in &hits {
            let c = h.cost as u32 + best[i + h.len].0;
            if c < b.0 || (c == b.0 && h.len > b.1) {
                b = (c, h.len, h.reading);
            }
        }
        best[i] = b;
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let (_, len, r) = best[i];
        out.push((i, len, r));
        i += len;
    }
    out
}

const NUMERALS: &str = "零〇一二三四五六七八九十两百千万亿几";

fn words_of(t: &Tables, chars: &[char]) -> Vec<Word> {
    let simp: Vec<u16> = chars
        .iter()
        .map(|&c| {
            let s = t.simplified(c) as u32;
            if s > 0xffff {
                0
            } else {
                s as u16
            }
        })
        .collect();
    let mut words = Vec::new();
    for (i, len, reading) in segment(t, &simp) {
        let cs = &chars[i..i + len];
        let mut syls: Vec<Syl> = Vec::with_capacity(len);
        for (k, &c) in cs.iter().enumerate() {
            let id = match reading {
                Some(r) => dict::reading_at(r, k),
                None => t
                    .char_readings(c)
                    .map(|(a, b)| if len == 1 { a } else { b })
                    .unwrap_or(0),
            };
            if t.syllable(id) == "r" && !syls.is_empty() {
                let last: &mut Syl = syls.last_mut().unwrap();
                last.erhua = true;
                continue;
            }
            syls.push(Syl { id, erhua: false });
        }
        words.push(Word {
            text: cs.iter().collect(),
            chars: cs.to_vec(),
            syls,
        });
    }
    words
}

fn set(t: &Tables, w: &mut Word, k: usize, syl: &str, tone: u8) {
    if let (Some(id), Some(s)) = (t.reading_of(syl, tone), w.syls.get_mut(k)) {
        s.id = id;
    }
}

/// Context rules for one-character words, 一 and 不, and a 儿 left alone.
fn context(t: &Tables, words: &mut Vec<Word>) {
    let n = words.len();
    for i in 0..n {
        if words[i].chars.len() != 1 || words[i].syls.is_empty() {
            continue;
        }
        let c = words[i].chars[0];
        let prev = i.checked_sub(1).map(|k| words[k].chars.clone());
        let next = words.get(i + 1).map(|w| w.chars.clone());
        let next_tone = words
            .get(i + 1)
            .and_then(|w| w.syls.first())
            .map(|s| s.tone());
        let prev_last = prev.as_ref().and_then(|p| p.last().copied());
        let next_first = next.as_ref().and_then(|p| p.first().copied());
        let repeated = prev_last.is_some() && prev_last == next_first;
        match c {
            '一' => {
                let counting = prev_last.is_some_and(|p| p == '第' || NUMERALS.contains(p))
                    || next_first.is_some_and(|x| NUMERALS.contains(x) && !"百千万亿".contains(x));
                if repeated {
                    set(t, &mut words[i], 0, "yi", 5);
                } else if counting || next_tone.is_none() {
                    set(t, &mut words[i], 0, "yi", 1);
                } else if next_tone == Some(4) {
                    set(t, &mut words[i], 0, "yi", 2);
                } else if next_tone != Some(5) {
                    set(t, &mut words[i], 0, "yi", 4);
                }
            }
            '不' => {
                if repeated {
                    set(t, &mut words[i], 0, "bu", 5);
                } else if next_tone == Some(4) {
                    set(t, &mut words[i], 0, "bu", 2);
                }
            }
            '只' if prev_last.is_some_and(|p| NUMERALS.contains(p) || "这那哪每".contains(p)) =>
            {
                set(t, &mut words[i], 0, "zhi", 1);
            }
            '地' if prev.as_ref().is_some_and(|p| p.len() >= 2) && next.is_some() => {
                set(t, &mut words[i], 0, "de", 5);
            }
            '长' if next_first.is_some_and(|x| "大得出了高成".contains(x)) => {
                set(t, &mut words[i], 0, "zhang", 3);
            }
            '里' if prev.is_some() => {
                set(t, &mut words[i], 0, "li", 5);
            }
            '还' if next_first.is_some_and(|x| "给钱债书清款".contains(x)) => {
                set(t, &mut words[i], 0, "huan", 2);
            }
            '得' if prev_last.is_some_and(|p| "我你他她它们".contains(p)) && next.is_some() =>
            {
                set(t, &mut words[i], 0, "dei", 3);
            }
            '种' if !prev_last
                .is_some_and(|p| NUMERALS.contains(p) || "这那哪各某每何此该".contains(p))
                && next.as_ref().is_some_and(|x| x.len() == 1) =>
            {
                set(t, &mut words[i], 0, "zhong", 4);
            }
            _ => {}
        }
    }
    // A 儿 standing alone after a word r-colours its last syllable.
    let mut i = 1;
    while i < words.len() {
        if words[i].text == "儿" && !words[i - 1].syls.is_empty() {
            let prev = &mut words[i - 1];
            if let Some(s) = prev.syls.last_mut() {
                if !s.erhua && t.syllable(s.id) != "er" {
                    s.erhua = true;
                    prev.text.push('儿');
                    prev.chars.push('儿');
                    words.remove(i);
                    continue;
                }
            }
        }
        i += 1;
    }
}

/// Third-tone sandhi, inside words and across a one-syllable word.
fn third_tone(t: &Tables, words: &mut [Word]) {
    for w in words.iter_mut() {
        let n = w.syls.len();
        let mut k = 0;
        while k < n {
            if w.syls[k].tone() != 3 {
                k += 1;
                continue;
            }
            let mut e = k;
            while e + 1 < n && w.syls[e + 1].tone() == 3 {
                e += 1;
            }
            if e > k {
                // 小老虎: a word of three whose last two form a word keeps
                // the first syllable's third tone.
                let keep_first = n == 3 && k == 0 && e == 2 && {
                    let tail: Vec<u16> = w.chars[1..]
                        .iter()
                        .map(|&c| t.simplified(c) as u32 as u16)
                        .collect();
                    let head: Vec<u16> = w.chars[..2]
                        .iter()
                        .map(|&c| t.simplified(c) as u32 as u16)
                        .collect();
                    let mut h = Vec::new();
                    t.words_at(&tail, 0, &mut h);
                    let tail_word = h.iter().any(|x| x.len == 2);
                    t.words_at(&head, 0, &mut h);
                    let head_word = h.iter().any(|x| x.len == 2);
                    tail_word && !head_word
                };
                for (j, s) in w.syls[k..e].iter_mut().enumerate() {
                    if !(keep_first && j == 0) {
                        s.set_tone(2);
                    }
                }
            }
            k = e + 1;
        }
    }
    // Across words, right to left.
    for i in (0..words.len().saturating_sub(1)).rev() {
        let (a, b) = words.split_at_mut(i + 1);
        let (wa, wb) = (&mut a[i], &b[0]);
        let mono = wa.syls.len() == 1 || wb.syls.len() == 1;
        if !mono {
            continue;
        }
        if let (Some(x), Some(y)) = (wa.syls.last_mut(), wb.syls.first()) {
            if x.tone() == 3 && y.tone() == 3 && !x.erhua {
                x.set_tone(2);
            }
        }
    }
}

fn render_improved(t: &Tables, words: &[Word], last: bool) -> Vec<WordOut> {
    let mut out = Vec::with_capacity(words.len());
    let total: usize = words.iter().map(|w| w.syls.len()).sum();
    let mut seen = 0;
    for w in words {
        let mut ipa = String::new();
        for s in &w.syls {
            seen += 1;
            let half = seen < total || !last;
            pinyin::ipa(t.syllable(s.id), s.tone(), s.erhua, half, &mut ipa);
        }
        out.push(WordOut::new(&w.text, ipa, Lang::Cmn, false));
    }
    out
}

/// The reference voice's syllables of a reading: the tone symbols end them.
fn espeak_tones(s: &str) -> usize {
    s.chars()
        .filter(|c| matches!(c, '1' | '2' | '5' | 'ɜ'))
        .count()
}

/// Several readings of the reference voice as one word: stress on the
/// last syllable, secondary stress on every other syllable from the first
/// when there are three or more.
fn espeak_unit(parts: &[String]) -> String {
    let syls: usize = parts.iter().map(|p| espeak_tones(p)).sum();
    let mut out = String::new();
    let mut k = 0;
    for p in parts {
        let mut marked = false;
        let mut pos_mark: Option<char> = None;
        for c in p.chars() {
            match c {
                'ˈ' | 'ˌ' => {}
                '1' | '2' | '5' | 'ɜ' => {
                    out.push(c);
                    k += 1;
                    marked = false;
                    pos_mark = None;
                }
                _ => {
                    if !marked && is_espeak_vowel(c) {
                        let m = if k + 1 == syls {
                            Some('ˈ')
                        } else if syls >= 3 && k % 2 == 0 && k + 2 < syls {
                            Some('ˌ')
                        } else {
                            None
                        };
                        if let Some(m) = m.or(pos_mark) {
                            out.push(m);
                        }
                        marked = true;
                    }
                    out.push(c);
                }
            }
        }
    }
    out
}

fn is_espeak_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'ɑ' | 'ə' | 'ɛ' | 'æ')
}

/// The pack's compatible reading of a character, or its rendering.
fn compat_char(t: &Tables, c: char, s: &mut String) -> bool {
    let mut b = [0u8; 4];
    if t.compat(c.encode_utf8(&mut b), s) {
        return true;
    }
    let sc = t.simplified(c);
    if sc != c && t.compat(sc.encode_utf8(&mut b), s) {
        return true;
    }
    if let Some((alone, _)) = t.char_readings(c) {
        *s = pinyin::espeak(t.syllable(alone), (alone & 7) as u8);
        return !s.is_empty();
    }
    false
}

fn span_compat(t: &Tables, it: &Item) -> Vec<WordOut> {
    let chars: Vec<char> = it.text.chars().filter(|&c| is_han(c)).collect();
    let simp: Vec<char> = chars.iter().map(|&c| t.simplified(c)).collect();
    let mut toks: Vec<(String, String)> = Vec::new();
    let mut s = String::new();
    if it.generated {
        // A number word of the reference voice: one word.
        let key: String = simp.iter().collect();
        if chars.len() > 1 && t.compat(&key, &mut s) {
            return vec![WordOut::new(&it.text, s, Lang::Cmn, false)];
        }
        let mut parts: Vec<String> = Vec::new();
        for &c in &chars {
            if compat_char(t, c, &mut s) {
                parts.push(s.clone());
            }
        }
        return vec![WordOut::new(
            &it.text,
            espeak_unit(&parts),
            Lang::Cmn,
            false,
        )];
    }
    let n = chars.len();
    let mut i = 0;
    while i < n {
        let mut done = false;
        for len in (2..=(n - i).min(8)).rev() {
            let key: String = chars[i..i + len].iter().collect();
            let skey: String = simp[i..i + len].iter().collect();
            if t.compat(&key, &mut s) || (skey != key && t.compat(&skey, &mut s)) {
                toks.push((chars[i..i + len].iter().collect(), s.clone()));
                i += len;
                done = true;
                break;
            }
        }
        if !done {
            if compat_char(t, chars[i], &mut s) {
                toks.push((chars[i].to_string(), s.clone()));
            }
            i += 1;
        }
    }
    // 不 before a fourth tone: one word with the next, 不 rising.
    let mut out: Vec<WordOut> = Vec::with_capacity(toks.len());
    let mut k = 0;
    while k < toks.len() {
        let (text, ipa) = &toks[k];
        if text == "不" && k + 1 < toks.len() {
            let next_first = toks[k + 1].0.chars().next().unwrap_or(' ');
            let tone4 = t.char_readings(next_first).is_some_and(|(a, b)| {
                (if toks[k + 1].0.chars().count() == 1 {
                    a
                } else {
                    b
                }) & 7
                    == 4
            });
            if tone4 {
                let bu = ipa.replace('5', "ɜ");
                let joined = espeak_unit(&[bu, toks[k + 1].1.clone()]);
                out.push(WordOut::new(
                    &format!("{text}{}", toks[k + 1].0),
                    joined,
                    Lang::Cmn,
                    false,
                ));
                k += 2;
                continue;
            }
        }
        out.push(WordOut::new(text, ipa.clone(), Lang::Cmn, false));
        k += 1;
    }
    out
}

/// Read a span of items written in Chinese characters.
pub fn span(items: &[Item], last: bool, compat: bool, pack: Option<&Data>) -> Vec<WordOut> {
    let Some(t) = pack.and_then(Tables::new) else {
        // Without the pack there is nothing to read characters with.
        return Vec::new();
    };
    let mut out = Vec::new();
    if compat {
        for it in items {
            out.extend(span_compat(&t, it));
        }
        return out;
    }
    // Improved mode: the items of a clause are read together (sandhi
    // crosses them).
    let mut words: Vec<Word> = Vec::new();
    for it in items {
        let chars: Vec<char> = it.text.chars().filter(|&c| is_han(c)).collect();
        if !chars.is_empty() {
            words.extend(words_of(&t, &chars));
        }
    }
    context(&t, &mut words);
    third_tone(&t, &mut words);
    out.extend(render_improved(&t, &words, last));
    out
}
