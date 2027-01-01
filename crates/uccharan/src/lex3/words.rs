//! The values of the Japanese dictionary in a lexicon section: one or more
//! entries of a context id, a word cost, an accent type, a chain rule and a
//! reading in katakana (see `tools/lexgen/src/ja.rs` for how they are spelled
//! as text, which is what goes in and comes out).
//!
//! Each field is a symbol or two in the context of the word and of the fields
//! before it. A reading is written character by character of the word: the
//! kana of the first character, an end, those of the second, and so on, which
//! makes them nearly certain after the character. The writer finds which kana
//! belong to which character; the reader needs no table for it.

use super::coder::*;
use std::collections::HashMap;

const ID: u32 = 0xe000;
const COST: u32 = 0xf0000;
const ACCENT: u32 = 0xe800;
const CHAIN: u32 = 0xe900;
const TAIL: u32 = 0xea00;
/// Kana symbols: 0 ends a character's reading, 1..=191 are U+3041..=U+30FF,
/// and 255 stands before any other character.
const KANA: u32 = 0x3040;
const OTHER: u8 = 255;
/// Entries of one word, and characters of a reading, at most.
const MAX_ENTRIES: usize = 200;
const MAX_READING: usize = 400;

/// One entry, for the writer.
#[derive(Clone, Debug, Default)]
pub(super) struct Entry {
    id: u16,
    cost: u16,
    accent: Option<u8>,
    chain: u8,
    /// The reading, one part for each character before the tail.
    parts: Vec<Vec<char>>,
    /// How many kana at the end of the word read as written.
    tail: u8,
}

/// 0 hiragana, 1 katakana, 2 kanji, 3 anything else.
fn script(c: char) -> u32 {
    match c {
        '\u{3040}'..='\u{309f}' => 0,
        '\u{30a0}'..='\u{30ff}' => 1,
        '\u{3400}'..='\u{9fff}' | '々' | '〆' => 2,
        _ => 3,
    }
}

fn kata(c: char) -> char {
    match c {
        'ぁ'..='ゖ' | 'ゝ' | 'ゞ' => char::from_u32(c as u32 + 0x60).unwrap_or(c),
        _ => c,
    }
}

/// What the contexts use of a word.
struct Word<'a> {
    chars: &'a [char],
    len: u32,
    last: u32,
    before: u32,
    shape: u32,
    /// Kana at its end.
    kana: u32,
}

impl Word<'_> {
    fn new(chars: &[char]) -> Word<'_> {
        let back = |k: usize| chars.iter().rev().nth(k).copied();
        Word {
            chars,
            len: chars.len().min(12) as u32,
            last: back(0).map_or(0, |c| c as u32),
            before: back(1).map_or(0, |c| c as u32),
            shape: (0..3).fold(0, |s, k| s * 5 + back(k).map_or(4, script)),
            kana: chars.iter().rev().take_while(|&&c| script(c) < 2).count() as u32,
        }
    }
}

/// A number of up to 16 bits as two symbols, the second after the first.
#[inline(always)]
fn code_pair<C: Coder>(c: &mut C, contexts: [u32; 4], want: u16) -> Option<u16> {
    let high = c.code(&contexts, (want >> 8) as u8)?;
    let low = contexts.map(|x| mix(x, 300 + high as u32));
    Some((high as u16) << 8 | c.code(&low, want as u8)? as u16)
}

/// The entries of a word; `want` are those to write. `out` gets them as text.
pub(super) fn code<C: Coder>(
    c: &mut C,
    chars: &[char],
    want: &[Entry],
    out: &mut String,
) -> Option<()> {
    let none = Entry::default();
    let w = Word::new(chars);
    let x = |family: u32, a: u32| mix(mix(family, 999), a);
    let mut reading = String::new();
    let mut previous = 0;
    out.clear();
    for n in 0..MAX_ENTRIES {
        let e = want.get(n).unwrap_or(&none);
        let contexts = if n == 0 {
            [
                mix(x(10, w.last), mix(w.before, w.len)),
                mix(x(11, w.last), w.len),
                mix(x(12, w.shape), w.len),
                x(13, 0),
            ]
        } else {
            [
                mix(x(14, previous), w.last),
                mix(x(14, previous), w.shape),
                x(14, previous),
                x(15, 0),
            ]
        };
        let id = code_pair(c, contexts, e.id)?;
        let i = id as u32;
        previous = i + 1;
        let cost = code_pair(
            c,
            [
                mix(mix(x(16, i), w.len), w.last),
                mix(x(16, i), w.len),
                x(16, i),
                x(17, 0),
            ],
            e.cost,
        )?;
        let chain = c.code(&[mix(x(18, i), w.last), x(18, i), x(19, 0)], e.chain)?;
        let t = x(20, w.kana.min(15));
        let tail = c.code(&[mix(t, i), t, x(21, 0)], e.tail)?;
        let head = chars.len().checked_sub(tail as usize)?;
        // Whether there is a reading at all.
        reading.clear();
        let read = e.parts.iter().any(|p| !p.is_empty()) as u8;
        let read = c.code(&[mix(x(22, i), tail as u32), x(22, i), x(23, 0)], read)?;
        let mut kana = 0u32;
        if read != 0 {
            for k in 0..head.max(1) {
                let part = e.parts.get(k).map_or(&[][..], |p| p);
                code_part(c, &w, k, part, &mut reading, &mut kana)?;
            }
        }
        let morae = mix(x(24, kana.min(20)), tail as u32);
        let accent = c.code(
            &[mix(mix(morae, i), w.last), mix(morae, i), morae, x(25, 0)],
            e.accent.map_or(0, |a| a + 1),
        )?;
        if n > 0 {
            out.push('|');
        }
        out.push(char::from_u32(ID + id as u32)?);
        out.push(char::from_u32(COST + cost as u32)?);
        if accent > 0 {
            out.push(char::from_u32(ACCENT + accent as u32 - 1)?);
        }
        out.push(char::from_u32(CHAIN + chain as u32)?);
        out.push_str(&reading);
        if tail > 0 {
            out.push(char::from_u32(TAIL + tail as u32)?);
        }
        let more = mix(x(26, i), n.min(4) as u32);
        let go_on = (n + 1 < want.len()) as u8;
        if c.code(&[mix(more, w.last), more, x(27, 0)], go_on)? == 0 {
            return Some(());
        }
    }
    None
}

/// The reading of character `k` of the word.
#[inline(always)]
fn code_part<C: Coder>(
    c: &mut C,
    w: &Word,
    k: usize,
    want: &[char],
    reading: &mut String,
    kana: &mut u32,
) -> Option<()> {
    let at = |i: usize| w.chars.get(i).map_or(0, |&c| c as u32);
    let this = at(k);
    let (before, after) = (if k > 0 { at(k - 1) } else { 1 }, at(k + 1));
    let kind = w.chars.get(k).map_or(4, |&c| script(c));
    let (mut so_far, mut last) = (0u32, 0u32);
    for n in 0.. {
        let x1 = mix(mix(28, 999), kind);
        let x2 = mix(x1, last);
        let x3 = mix(mix(29, this), so_far);
        let x4 = mix(x3, (k == 0) as u32 * 2 + (after == 0) as u32);
        let x5 = mix(x4, before);
        let symbol = want
            .get(n)
            .map_or(0, |&c| match (c as u32).wrapping_sub(KANA) {
                s @ 1..=191 => s as u8,
                _ => OTHER,
            });
        let s = c.code(&[mix(x5, after), x5, x4, x3, x2, x1], symbol)?;
        let letter = match s {
            0 => return Some(()),
            OTHER => {
                let v = want.get(n).map_or(0, |&c| c as u32);
                let mut got = 0;
                for shift in [16, 8, 0] {
                    got = got << 8 | c.code(&[mix(30, shift)], (v >> shift) as u8)? as u32;
                }
                char::from_u32(got)?
            }
            s => char::from_u32(KANA + s as u32)?,
        };
        if reading.len() >= MAX_READING * 4 {
            return None;
        }
        reading.push(letter);
        *kana += !matches!(
            letter,
            'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ャ' | 'ュ' | 'ョ'
        ) as u32;
        last = letter as u32;
        so_far = mix(so_far, last);
    }
    None
}

/// The entries that `value` spells; `None` when it is not such a value.
fn parse(value: &str, chars: &[char]) -> Option<(Entry, Vec<char>)> {
    let mut cs = value.chars();
    let within = |c: Option<char>, base: u32, n: u32| {
        let v = (c? as u32).checked_sub(base)?;
        (v < n).then_some(v)
    };
    let mut e = Entry {
        id: within(cs.next(), ID, 0x800)? as u16,
        cost: within(cs.next(), COST, 0x10000)? as u16,
        ..Entry::default()
    };
    let mut rest = cs.as_str();
    let mut field = |base: u32, n: u32| {
        let v = within(rest.chars().next(), base, n)?;
        rest = &rest[rest.chars().next()?.len_utf8()..];
        Some(v)
    };
    e.accent = field(ACCENT, 255).map(|a| a as u8);
    e.chain = field(CHAIN, 256)? as u8;
    let mut reading: Vec<char> = rest.chars().collect();
    if let Some(t) = within(reading.last().copied(), TAIL, 256) {
        reading.pop();
        e.tail = t as u8;
    }
    let plain = |c: &char| !('\u{e000}'..='\u{ebff}').contains(c) && *c != '|';
    let ok = reading.iter().all(plain) && e.tail as usize <= chars.len();
    (ok && reading.len() < MAX_READING).then_some((e, reading))
}

/// Read every value and divide the readings among the characters.
pub(super) fn learn(entries: &[(String, String)]) -> Option<Vec<Vec<Entry>>> {
    let keys: Vec<Vec<char>> = entries.iter().map(|e| e.0.chars().collect()).collect();
    let mut all: Vec<Vec<(Entry, Vec<char>)>> = Vec::with_capacity(entries.len());
    for ((_, v), k) in entries.iter().zip(&keys) {
        let items: Option<Vec<_>> = v.split('|').map(|p| parse(p, k)).collect();
        all.push(items.filter(|i| i.len() < MAX_ENTRIES)?);
    }
    // How often a character has a reading. The first round divides evenly.
    let mut seen: HashMap<(char, Vec<char>), u32> = HashMap::new();
    let mut total: HashMap<char, u32> = HashMap::new();
    for round in 0..5 {
        let mut new_seen = HashMap::new();
        let mut new_total = HashMap::new();
        for (items, k) in all.iter_mut().zip(&keys) {
            for (e, reading) in items {
                let head = &k[..k.len() - e.tail as usize];
                e.parts = match (head.len(), round) {
                    (0 | 1, _) => vec![reading.clone()],
                    (n, 0) => (0..n)
                        .map(|i| {
                            reading[i * reading.len() / n..(i + 1) * reading.len() / n].to_vec()
                        })
                        .collect(),
                    _ => divide(head, reading, &seen, &total),
                };
                for (&c, p) in head.iter().zip(&e.parts) {
                    *new_seen.entry((c, p.clone())).or_insert(0) += 1;
                    *new_total.entry(c).or_insert(0) += 1;
                }
            }
        }
        (seen, total) = (new_seen, new_total);
    }
    let strip = |items: Vec<(Entry, Vec<char>)>| items.into_iter().map(|i| i.0).collect();
    Some(all.into_iter().map(strip).collect())
}

/// The most likely division of a reading among the characters of `head`.
fn divide(
    head: &[char],
    reading: &[char],
    seen: &HashMap<(char, Vec<char>), u32>,
    total: &HashMap<char, u32>,
) -> Vec<Vec<char>> {
    const LONGEST: usize = 6;
    let (n, m) = (head.len(), reading.len());
    let cost = |c: char, part: &[char]| {
        let guess = match part.len() {
            0 => 0.001,
            1 if part[0] == kata(c) => 0.9,
            l => 0.3 * 0.1f64.powi(l as i32),
        };
        let have = seen.get(&(c, part.to_vec())).copied().unwrap_or(0) as f64;
        -((have + guess) / (total.get(&c).copied().unwrap_or(0) as f64 + 1.0)).ln()
    };
    let mut best = vec![vec![(f64::INFINITY, 0usize); m + 1]; n + 1];
    best[0][0].0 = 0.0;
    for i in 0..n {
        for j in 0..=m {
            if best[i][j].0.is_infinite() {
                continue;
            }
            let far = if n == 1 { m } else { (j + LONGEST).min(m) };
            for end in j..=far {
                let total = best[i][j].0 + cost(head[i], &reading[j..end]);
                if total < best[i + 1][end].0 {
                    best[i + 1][end] = (total, j);
                }
            }
        }
    }
    let mut parts = vec![Vec::new(); n];
    if best[n][m].0.is_infinite() {
        // Longer than the parts allow: all of it on the first character.
        parts[0] = reading.to_vec();
        return parts;
    }
    let mut end = m;
    for i in (0..n).rev() {
        let start = best[i + 1][end].1;
        parts[i] = reading[start..end].to_vec();
        end = start;
    }
    parts
}
