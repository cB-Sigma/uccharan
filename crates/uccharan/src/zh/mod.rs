//! Mandarin Chinese (`cmn`) and Cantonese (`yue`): word segmentation,
//! readings, tone sandhi and erhua, read from the `cmn` and `yue` packs (the
//! same tables: a dictionary of words with their frequencies and readings,
//! each character's readings, and the reference voice's readings).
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
//!
//! Cantonese is read by the same segmentation from the `yue` pack (words
//! from rime-cantonese, in traditional characters, with their readings as
//! said, changed tones included; simplified characters and the variant
//! forms of Hong Kong text looked up by their standard traditional forms),
//! with its own context rules (Matthews and Yip, *Cantonese: A
//! Comprehensive Grammar*, 2011, on changed tones): the high rising changed
//! tone of a one-syllable name after 阿 (阿陳) and of the second syllable of
//! a reduplicated adjective before 哋 (慢慢哋, 紅紅哋), 吓 after a verb, 隻
//! written 只 after a numeral. No tone sandhi of the Mandarin kind. Jyutping
//! to IPA is `jyutping.rs`; compatible mode reproduces espeak-ng's `yue`
//! voice the way it does `cmn`, with its number readings in stretches.

pub mod dict;
pub mod jyutping;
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
/// `yue`: Cantonese.
pub fn prepare(text: &str, compat: bool, normalize: Normalize, yue: bool) -> String {
    let mut wide: String = text.chars().map(fullwidth).collect();
    if yue && !compat && wide.contains('卅') {
        // The colloquial 卅 of the thirties (卅一) is read as 三十.
        wide = wide.replace('卅', "三十");
    }
    let mut s = String::with_capacity(wide.len() + 16);
    if normalize == Normalize::Off {
        s = wide;
    } else {
        let espeak = compat && normalize == Normalize::EspeakLike;
        let style = match (yue, espeak) {
            (false, true) => norm::Style::Espeak,
            (false, false) => norm::Style::Natural { yao: !compat },
            (true, true) => norm::Style::YueEspeak,
            (true, false) => norm::Style::Yue { spoken: true },
        };
        let mut at = 0;
        for p in norm::pieces(&wide, style) {
            s.push_str(&wide[at..p.range.start]);
            if espeak {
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
                && p != norm::JOIN
                && c != norm::JOIN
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
fn compat_char(t: &Tables, c: char, s: &mut String, lang: Lang) -> bool {
    let mut b = [0u8; 4];
    if t.compat(c.encode_utf8(&mut b), s) {
        return true;
    }
    let sc = t.simplified(c);
    if sc != c && t.compat(sc.encode_utf8(&mut b), s) {
        return true;
    }
    if let Some((alone, _)) = t.char_readings(c) {
        let (syl, tone) = (t.syllable(alone), (alone & 7) as u8);
        *s = if lang == Lang::Yue {
            jyutping::espeak(syl, tone)
        } else {
            pinyin::espeak(syl, tone)
        };
        return !s.is_empty();
    }
    false
}

/// The syllables of a reading of the Cantonese reference voice (without
/// stress marks): each ends after its tone symbol and a final m n p t k.
fn yue_syllables(s: &str, out: &mut Vec<String>) {
    let cs: Vec<char> = s.chars().filter(|&c| c != 'ˈ' && c != 'ˌ').collect();
    let vowel = |c: Option<&char>| c.is_some_and(|c| "aeiouy".contains(*c));
    let mut cur = String::new();
    let mut k = 0;
    while k < cs.len() {
        let c = cs[k];
        cur.push(c);
        k += 1;
        if c.is_ascii_digit() || c == 'ɜ' {
            if cs.get(k).is_some_and(|x| "mnptk".contains(*x)) && !vowel(cs.get(k + 1)) {
                cur.push(cs[k]);
                k += 1;
            }
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
}

/// One stretch of the Cantonese reference voice's number words: primary
/// stress on the last syllable, secondary on every other syllable from the
/// first when there are three or more (before the vowel, or before a
/// syllabic nasal).
fn yue_stretch(t: &Tables, text: &str) -> Vec<WordOut> {
    let mut words: Vec<(String, Vec<String>)> = Vec::new();
    let mut s = String::new();
    for w in text.split(norm::JOIN).filter(|w| !w.is_empty()) {
        let mut syls = Vec::new();
        for c in w.chars() {
            if t.compat(&format!("={c}"), &mut s) || compat_char(t, c, &mut s, Lang::Yue) {
                yue_syllables(&s, &mut syls);
            }
        }
        words.push((w.to_string(), syls));
    }
    let n: usize = words.iter().map(|w| w.1.len()).sum();
    let mut k = 0;
    let mut out = Vec::with_capacity(words.len());
    for (w, syls) in words {
        let mut ipa = String::new();
        for syl in syls {
            let mark = if k + 1 == n {
                Some('ˈ')
            } else if n >= 3 && k % 2 == 0 && k + 2 < n {
                Some('ˌ')
            } else {
                None
            };
            let at = syl.find(|c: char| "aeiouy".contains(c)).unwrap_or(0);
            ipa.push_str(&syl[..at]);
            if let Some(m) = mark {
                ipa.push(m);
            }
            ipa.push_str(&syl[at..]);
            k += 1;
        }
        out.push(WordOut::new(&w, ipa, Lang::Yue, false));
    }
    out
}

fn span_compat(t: &Tables, it: &Item, lang: Lang) -> Vec<WordOut> {
    if lang == Lang::Yue && it.generated {
        return yue_stretch(t, &it.text);
    }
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
            if compat_char(t, c, &mut s, lang) {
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
    let (mut key, mut skey) = (String::new(), String::new());
    while i < n {
        let mut done = false;
        for len in (2..=(n - i).min(8)).rev() {
            key.clear();
            key.extend(&chars[i..i + len]);
            let same = chars[i..i + len] == simp[i..i + len];
            if !same {
                skey.clear();
                skey.extend(&simp[i..i + len]);
            }
            if t.compat(&key, &mut s) || (!same && t.compat(&skey, &mut s)) {
                toks.push((chars[i..i + len].iter().collect(), s.clone()));
                i += len;
                done = true;
                break;
            }
        }
        if !done {
            if compat_char(t, chars[i], &mut s, lang) {
                toks.push((chars[i].to_string(), s.clone()));
            }
            i += 1;
        }
    }
    // Cantonese: a syllabic ng (唔, 五) before ŋ or another syllabic ng is
    // said ŋ, without stress (as the reference voice does).
    if lang == Lang::Yue {
        for k in 1..toks.len() {
            let next = toks[k].1.trim_start_matches(['ˈ', 'ˌ']);
            let prev = &toks[k - 1].1;
            if (next.starts_with('ŋ') || next.starts_with("nɡ"))
                && prev.starts_with("ˈnɡ")
                && prev.chars().count() == 4
            {
                let tone = prev.chars().last().unwrap_or('4');
                toks[k - 1].1 = format!("ŋ{tone}");
            }
        }
    }
    // 不 before a fourth tone: one word with the next, 不 rising.
    let mut out: Vec<WordOut> = Vec::with_capacity(toks.len());
    let mut k = 0;
    while k < toks.len() {
        let (text, ipa) = &toks[k];
        if text == "不" && k + 1 < toks.len() && lang == Lang::Cmn {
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
        out.push(WordOut::new(text, ipa.clone(), lang, false));
        k += 1;
    }
    out
}

/// Read a span of items written in Chinese characters (`lang`: `Cmn` or
/// `Yue`).
pub fn span(
    items: &[Item],
    last: bool,
    compat: bool,
    pack: Option<&Data>,
    lang: Lang,
) -> Vec<WordOut> {
    let Some(t) = pack.and_then(Tables::new) else {
        // Without the pack there is nothing to read characters with.
        return Vec::new();
    };
    let mut out = Vec::new();
    if compat {
        for it in items {
            out.extend(span_compat(&t, it, lang));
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
    if lang == Lang::Yue {
        context_yue(&t, &mut words);
        for w in &words {
            let mut ipa = String::new();
            for s in &w.syls {
                jyutping::ipa(t.syllable(s.id), s.tone(), &mut ipa);
            }
            out.push(WordOut::new(&w.text, ipa, Lang::Yue, false));
        }
        return out;
    }
    context(&t, &mut words);
    third_tone(&t, &mut words);
    out.extend(render_improved(&t, &words, last));
    out
}

/// Cantonese context rules: changed tones, 吓 after a verb, 只 as 隻.
fn context_yue(t: &Tables, words: &mut [Word]) {
    let n = words.len();
    for i in 0..n {
        if words[i].chars.len() != 1 || words[i].syls.is_empty() {
            continue;
        }
        let c = words[i].chars[0];
        let prev = (i > 0).then(|| words[i - 1].chars.clone());
        let prev_last = prev.as_ref().and_then(|p| p.last().copied());
        let mono_next = words.get(i + 1).filter(|w| w.syls.len() == 1).is_some();
        match c {
            // 阿 before a one-syllable name: high rising (阿陳 aa3 can2).
            '阿' if mono_next && words[i + 1].syls[0].tone() == 4 => {
                set(t, &mut words[i], 0, "aa", 3);
                words[i + 1].syls[0].set_tone(2);
            }
            // 呢 before another word of the clause is "this" (ni1), at the
            // end the particle (ne1).
            '呢' if i + 1 < n => set(t, &mut words[i], 0, "ni", 1),
            '吓' if prev.is_some() => set(t, &mut words[i], 0, "haa", 5),
            // The delimitative 下 after a one-syllable verb (睇下 a look).
            '下' if prev.as_ref().is_some_and(|p| {
                p.len() == 1 && !"上之底中一兩幾天地樓鄉".contains(p[0]) && is_han(p[0])
            }) && !words
                .get(i + 1)
                .and_then(|w| w.chars.first())
                .is_some_and(|c| "年晝次個午週星月班屆面邊去嚟來降半".contains(*c)) =>
            {
                set(t, &mut words[i], 0, "haa", 5)
            }
            '只' if prev_last
                .is_some_and(|p| "一二兩三四五六七八九十幾呢嗰邊每這那哪".contains(p)) =>
            {
                set(t, &mut words[i], 0, "zek", 3)
            }
            _ => {}
        }
    }
    // A reduplicated syllable before 哋 or 地 rises (慢慢哋, 紅紅哋).
    let flat: Vec<(usize, usize, char)> = words
        .iter()
        .enumerate()
        .flat_map(|(wi, w)| {
            w.chars
                .iter()
                .enumerate()
                .filter(move |(k, _)| *k < w.syls.len())
                .map(move |(k, &c)| (wi, k, c))
        })
        .collect();
    for x in flat.windows(3) {
        if x[0].2 == x[1].2 && matches!(x[2].2, '哋' | '地') && is_han(x[0].2) {
            words[x[1].0].syls[x[1].1].set_tone(2);
            set(t, &mut words[x[2].0], x[2].1, "dei", 2);
        }
    }
}

/// A pinyin syllable in the symbols of misaki's Chinese front end (its
/// adaptation of pinyin-to-ipa, MIT: glides j w ɥ, ɨ for both apical vowels,
/// the diphthongs without their marks), with the tone as an arrow after the
/// vowel: → first, ↗ second, ↓ third, ↘ fourth, none for the neutral tone.
fn misaki_syllable(syl: &str, tone: u8, out: &mut String) {
    let whole = match syl {
        "o" => "ɔ0",
        "m" => "m0",
        "n" => "n0",
        "ng" => "ŋ0",
        "hm" => "hm0",
        "hng" => "hŋ0",
        "r" => "ɚ0",
        _ => "",
    };
    let (ini, fin) = pinyin::split(syl);
    let (head, body) = if whole.is_empty() {
        let head = match ini {
            "b" => "p",
            "p" => "pʰ",
            "d" => "t",
            "t" => "tʰ",
            "g" => "k",
            "k" => "kʰ",
            "h" => "x",
            "j" => "ʨ",
            "q" => "ʨʰ",
            "x" => "ɕ",
            "zh" => "ꭧ",
            "ch" => "ꭧʰ",
            "sh" => "ʂ",
            "r" => "ɻ",
            "z" => "ʦ",
            "c" => "ʦʰ",
            other => other,
        };
        let body = match fin.as_str() {
            "a" => "a0",
            "ai" | "iai" => "ai0",
            "an" => "a0n",
            "ang" => "a0ŋ",
            "ao" => "au0",
            "e" => "ɤ0",
            "ê" => "ɛ0",
            "ei" => "ei0",
            "en" => "ə0n",
            "eng" => "ə0ŋ",
            "er" => "ɚ0",
            "i" if matches!(ini, "zh" | "ch" | "sh" | "r" | "z" | "c" | "s") => "ɨ0",
            "i" => "i0",
            "ia" => "ja0",
            "ian" => "jɛ0n",
            "iang" => "ja0ŋ",
            "iao" => "jau0",
            "ie" => "je0",
            "in" => "i0n",
            "ing" => "i0ŋ",
            "iong" => "jʊ0ŋ",
            "iu" | "iou" => "jou0",
            "ong" => "ʊ0ŋ",
            "ou" => "ou0",
            "u" => "u0",
            "ua" => "wa0",
            "uai" => "wai0",
            "uan" => "wa0n",
            "uang" => "wa0ŋ",
            "ui" | "uei" => "wei0",
            "un" | "uen" => "wə0n",
            "ueng" => "wə0ŋ",
            "uo" | "o" | "io" => "wo0",
            "ü" => "y0",
            "üe" | "ue" => "ɥe0",
            "üan" => "ɥɛ0n",
            "ün" => "y0n",
            _ => "",
        };
        (head, body)
    } else {
        ("", whole)
    };
    if body.is_empty() {
        return;
    }
    let arrow = match tone {
        1 => "→",
        2 => "↗",
        3 => "↓",
        4 => "↘",
        _ => "",
    };
    out.push_str(head);
    out.push_str(&body.replace('0', arrow));
}

/// Mandarin in the symbols Kokoro's Chinese voices were trained on: the
/// Neutral-second words from the official Python frontend used to generate
/// the Chotu v13 training labels (see `bilingual_frontend.py`).
const CHOTU_NEUTRAL_SECOND: &[&str] = &[
    "认识", "知道", "时候", "朋友", "东西", "事情", "地方", "什么", "怎么", "喜欢", "明白", "告诉",
    "意思", "关系", "便宜", "清楚", "舒服", "麻烦", "客气", "玻璃", "衣服", "眼睛", "耳朵", "头发",
    "名字", "声音", "太阳", "月亮", "先生", "学生", "医生", "我们", "你们", "他们", "她们", "它们",
];

/// Fused words that the official frontend's jieba split still neutralises the
/// final neutral-second word for (什么|时候, 不|知道). General suffixes such as
/// 有时候 / 小时候 are single jieba words in the official output and keep their
/// full tone, so only these lexical forms are matched.
const CHOTU_NEUTRAL_SUFFIX: &[&str] = &["什么时候", "不知道"];

/// Words whose 一 keeps its first tone in the official Python frontend.
const CHOTU_YI_KEEP_FIRST: &[&str] = &[
    "第一", "第二", "第三", "统一", "之一", "唯一", "单一", "一一",
];

/// Apply the official Python frontend's deterministic tone rules to words from
/// `words_of`. This intentionally mirrors `BilingualFrontend._zh_sandhi_tokens`
/// (third-tone runs, 一/不 sandhi, `_NEUTRAL_SECOND`, `_YI_KEEP_FIRST`) so the
/// opt-in Chotu mode can reproduce training-label readings.
fn chotu_tone_rules(words: &mut [Word]) {
    for w in words.iter_mut() {
        let neutral = if w.syls.len() == 2 && CHOTU_NEUTRAL_SECOND.contains(&w.text.as_str()) {
            true
        } else {
            w.syls.len() > 2 && CHOTU_NEUTRAL_SUFFIX.contains(&w.text.as_str())
        };
        if neutral {
            if let Some(last) = w.syls.last_mut() {
                last.set_tone(5);
            }
        }
    }

    // Entries are per syllable, in reading order, carrying their word index so
    // run-length rules can see jieba-style word boundaries.
    let mut entries: Vec<(usize, usize, char)> = Vec::new();
    for (wi, w) in words.iter().enumerate() {
        for si in 0..w.syls.len() {
            let ch = w.chars.get(si).copied().unwrap_or(' ');
            entries.push((wi, si, ch));
        }
    }
    let tone_of = |w: &[Word], e: (usize, usize, char)| w[e.0].syls[e.1].tone();

    // 不 before a fourth tone becomes rising.
    for k in 0..entries.len().saturating_sub(1) {
        if entries[k].2 == '不' && tone_of(words, entries[k + 1]) == 4 {
            let (wi, si, _) = entries[k];
            words[wi].syls[si].set_tone(2);
        }
    }
    // 一 before a fourth tone becomes rising; otherwise before tones 1–3 it
    // becomes falling. Counting/ordinal words are kept by the list above.
    for k in 0..entries.len().saturating_sub(1) {
        if entries[k].2 != '一' {
            continue;
        }
        let (wi, si, _) = entries[k];
        if CHOTU_YI_KEEP_FIRST.contains(&words[wi].text.as_str()) {
            continue;
        }
        match tone_of(words, entries[k + 1]) {
            4 => words[wi].syls[si].set_tone(2),
            1 | 2 | 3 => words[wi].syls[si].set_tone(4),
            _ => {}
        }
    }
    // Third-tone runs: the same word-boundary heuristics as the official
    // frontend, including the three/four-syllable exceptions.
    let mut i = 0;
    while i < entries.len() {
        if tone_of(words, entries[i]) != 3 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < entries.len() && tone_of(words, entries[j]) == 3 {
            j += 1;
        }
        let run = j - i;
        if run == 2 {
            let (wi, si, _) = entries[i];
            words[wi].syls[si].set_tone(2);
        } else if run >= 3 {
            for k in i..j - 1 {
                let (wi, si, _) = entries[k];
                let wi_next = entries[k + 1].0;
                let mut keep = false;
                if run == 3 && k == i && wi != wi_next && wi_next == entries[k + 2].0 {
                    keep = true;
                }
                if run >= 4
                    && k > i
                    && k + 2 < j
                    && wi != wi_next
                    && wi == entries[k - 1].0
                    && wi_next == entries[k + 2].0
                {
                    keep = true;
                }
                if !keep {
                    words[wi].syls[si].set_tone(2);
                }
            }
        }
        i = j;
    }
}

/// The official frontend's jieba split reads 都 in 都会 as dōu in ordinary
/// contexts (都会来/都会有), but keeps dū in the noun uses 大都会 and 都会区.
/// This is a lexical polyphone, not a tone-sandhi rule.
fn chotu_duhui_rules(t: &Tables<'_>, words: &mut [Word]) {
    // Pinyin `dou` is the unaspirated [t] of 都 (dōu); `tou` would be [tʰ].
    let Some(tou) = t.reading_of("dou", 1) else {
        return;
    };
    let mut fixes = Vec::new();
    for (wi, w) in words.iter().enumerate() {
        for (ci, &ch) in w.chars.iter().enumerate() {
            if ch != '都' {
                continue;
            }
            let next = w
                .chars
                .get(ci + 1)
                .copied()
                .or_else(|| words.get(wi + 1).and_then(|n| n.chars.first()).copied());
            if !matches!(next, Some('会') | Some('會')) {
                continue;
            }
            let prev = if ci > 0 {
                w.chars.get(ci - 1).copied()
            } else {
                words
                    .get(wi.wrapping_sub(1))
                    .and_then(|p| p.chars.last())
                    .copied()
            };
            let after = if ci + 2 < w.chars.len() {
                w.chars.get(ci + 2).copied()
            } else if ci + 1 < w.chars.len() {
                words.get(wi + 1).and_then(|n| n.chars.first()).copied()
            } else {
                words
                    .get(wi + 1)
                    .and_then(|n| n.chars.get(1))
                    .copied()
                    .or_else(|| words.get(wi + 2).and_then(|n| n.chars.first()).copied())
            };
            if prev == Some('大') || matches!(after, Some('区') | Some('區')) {
                continue;
            }
            fixes.push((wi, ci));
        }
    }
    for (wi, ci) in fixes {
        if let Some(syl) = words[wi].syls.get_mut(ci) {
            syl.id = tou;
        }
    }
}

/// Small lexical readings where the official jieba split differs from the
/// Kokoro readings: 朋友们 (but not 小朋友们/男朋友们/女朋友们/老朋友们),
/// 干嘛 (嘛 má), and 合得来 (得 dé).
fn chotu_lexical_rules(words: &mut [Word]) {
    let chars: Vec<char> = words.iter().flat_map(|w| w.chars.iter().copied()).collect();
    let positions: Vec<(usize, usize)> = words
        .iter()
        .enumerate()
        .flat_map(|(wi, w)| (0..w.chars.len()).map(move |si| (wi, si)))
        .collect();
    let mut tone_fixes: Vec<(usize, usize, u8)> = Vec::new();
    for k in 0..chars.len() {
        if chars[k] == '朋' && chars.get(k + 1) == Some(&'友') && chars.get(k + 2) == Some(&'们')
        {
            let prev = k.checked_sub(1).and_then(|p| chars.get(p)).copied();
            if !matches!(prev, Some('小') | Some('男') | Some('女') | Some('老')) {
                if let Some(&(wi, si)) = positions.get(k + 1) {
                    tone_fixes.push((wi, si, 5));
                }
            }
        }
        if chars[k] == '干' && chars.get(k + 1) == Some(&'嘛') {
            if let Some(&(wi, si)) = positions.get(k + 1) {
                tone_fixes.push((wi, si, 2));
            }
        }
        if chars[k] == '合' && chars.get(k + 1) == Some(&'得') && chars.get(k + 2) == Some(&'来')
        {
            if let Some(&(wi, si)) = positions.get(k + 1) {
                tone_fixes.push((wi, si, 2));
            }
        }
    }
    for (wi, si, tone) in tone_fixes {
        if let Some(syl) = words[wi].syls.get_mut(si) {
            syl.set_tone(tone);
        }
    }
}

/// output of misaki's Chinese front end as kokoro builds it for Kokoro-82M
/// (jieba's words, each word's syllables written together with no tone
/// sandhi beyond the lexical 一 and 不, words separated by spaces,
/// punctuation as the Western marks). Numbers are read out first. `english`
/// reads a stretch of Latin letters (misaki passes the letters through,
/// which a Kokoro voice cannot say).
pub fn misaki(
    text: &str,
    pack: Option<&Data>,
    english: &dyn Fn(&str) -> Option<String>,
    chotu_tone: bool,
) -> String {
    let Some(t) = pack.and_then(Tables::new) else {
        return String::new();
    };
    let wide: String = text.chars().map(fullwidth).collect();
    let mut s = String::with_capacity(wide.len() + 16);
    let mut at = 0;
    let number_style = if chotu_tone {
        norm::Style::Chotu
    } else {
        norm::Style::Natural { yao: false }
    };
    for p in norm::pieces(&wide, number_style) {
        s.push_str(&wide[at..p.range.start]);
        s.push_str(&p.words);
        at = p.range.end;
    }
    s.push_str(&wide[at..]);
    let mut out = String::with_capacity(s.len() * 3);
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_han(c) {
            let end = chars[i..]
                .iter()
                .position(|&x| !is_han(x))
                .map_or(chars.len(), |k| i + k);
            let mut words = words_of(&t, &chars[i..end]);
            if chotu_tone {
                // Start from the readings Kokoro's Chinese voices were trained
                // on (the ZHKO overrides), then apply the Chotu tone rules.
                for w in words.iter_mut() {
                    let simp: Vec<u16> = w
                        .chars
                        .iter()
                        .map(|&c| u16::try_from(t.simplified(c) as u32).unwrap_or(0))
                        .collect();
                    if let Some(r) = t.kokoro_reading(&simp) {
                        let syls: Vec<Syl> = r
                            .chunks_exact(2)
                            .map(|b| Syl {
                                id: u16::from_le_bytes([b[0], b[1]]),
                                erhua: false,
                            })
                            .collect();
                        if syls.len() == w.chars.len() {
                            w.syls = syls;
                        }
                    }
                }
                chotu_duhui_rules(&t, &mut words);
                chotu_lexical_rules(&mut words);
                chotu_tone_rules(&mut words);
                for (k, w) in words.iter().enumerate() {
                    if k > 0 {
                        out.push(' ');
                    }
                    for syl in &w.syls {
                        misaki_syllable(t.syllable(syl.id), syl.tone(), &mut out);
                        if syl.erhua {
                            misaki_syllable("er", 2, &mut out);
                        }
                    }
                }
            } else {
                // No context rules: misaki reads each word by itself.
                for (k, w) in words.iter().enumerate() {
                    if k > 0 {
                        out.push(' ');
                    }
                    let simp: Vec<u16> = w
                        .chars
                        .iter()
                        .map(|&c| u16::try_from(t.simplified(c) as u32).unwrap_or(0))
                        .collect();
                    if let Some(r) = t.kokoro_reading(&simp) {
                        for id in r.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])) {
                            misaki_syllable(t.syllable(id), (id & 7) as u8, &mut out);
                        }
                        continue;
                    }
                    for syl in &w.syls {
                        misaki_syllable(t.syllable(syl.id), syl.tone(), &mut out);
                        if syl.erhua {
                            // pypinyin reads the suffix as its own syllable.
                            misaki_syllable("er", 2, &mut out);
                        }
                    }
                }
            }
            i = end;
            continue;
        }
        if c.is_ascii_alphabetic() {
            let end = chars[i..]
                .iter()
                .position(|&x| !(x.is_ascii_alphabetic() || matches!(x, '\'' | '-' | ' ')))
                .map_or(chars.len(), |k| i + k);
            let run: String = chars[i..end].iter().collect();
            if let Some(e) = english(run.trim()) {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push_str(e.trim());
                out.push(' ');
            }
            i = end;
            continue;
        }
        let mark = match c {
            '、' | '，' => ", ",
            '。' | '．' | '｡' => ". ",
            '！' => "! ",
            '：' => ": ",
            '；' => "; ",
            '？' => "? ",
            '«' | '《' | '「' | '【' | '『' => " “",
            '»' | '》' | '」' | '】' | '』' => "” ",
            '（' => " (",
            '）' => ") ",
            _ => "",
        };
        if mark.is_empty() {
            out.push(c);
        } else {
            out.push_str(mark);
        }
        i += 1;
    }
    // Single spaces, none before a closing mark.
    let mut tidy = String::with_capacity(out.len());
    for c in out.trim().chars() {
        if c == ' ' && tidy.ends_with(' ') {
            continue;
        }
        if matches!(c, ',' | '.' | '!' | '?' | ':' | ';' | '”' | ')') && tidy.ends_with(' ') {
            tidy.pop();
        }
        tidy.push(c);
    }
    tidy
}
