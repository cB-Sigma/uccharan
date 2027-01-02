//! The small lexicon section (`LEX3`): the sorted word → pronunciation table
//! of [`crate::data`], about a third to a half of the size of a `LEX2`
//! section ([`crate::lex2`]) and, like it, read in place: a lookup decodes
//! the first key of a few blocks (binary search) and then one block.
//!
//! Every symbol is written by a range coder with the frequencies of its
//! context: a letter of a key after the letters before it, a phoneme after
//! the letters it stands for. Nothing adapts while a block is read, so blocks
//! are independent. Which letter a phoneme stands for is not stored: writer
//! and reader follow the word with the same table of scores ([`Model::step`]).
//! All arithmetic is on integers.
//!
//! ```text
//! u8 version (2), u8 words per block, u8 kind, u8 0, u32 words, u32 blocks, u32 length of the
//! model, model (u32 length of the symbols and letters, these, alignment scores and context tables),
//! u32 offset of every 16th block, u16 offset from it * blocks, fence * blocks, blocks
//!
//! A block is three range-coded parts: the keys of its words, the
//! pronunciations of the first half of them, and those of the second half,
//! after the lengths of the first two parts (u8, or 255 and u16). Its fence
//! is the first six bytes of its first key (zero-padded), which the block
//! leaves out.
//! ```
//!
//! Kind 0 is for pronunciations as said above. Kind 1 is for the entries of
//! the Japanese dictionary ([`words`]); its model is the context tables alone.

mod coder;
pub mod packed;
mod words;

use crate::data::DataError;
use coder::*;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// Words per block unless the builder asks for another number.
pub const DEFAULT_BLOCK: usize = 16;
const MAX_BLOCK: usize = 64;
/// Version 1, of uccharan 1.5.0, had the whole model in one adaptive stream,
/// which took longer to read.
const VERSION: u8 = 2;
/// Longest key in bytes, and longest pronunciation in symbols.
const MAX_KEY: usize = 255;
const MAX_VALUE: usize = 4096;
/// Bytes of a fence.
const FENCE: usize = 6;
/// Blocks per absolute offset.
const SUPER: usize = 16;
/// Letters with an alignment score of their own (classes 1..=62; 0 is the
/// end of the word, 63 any other letter).
const LETTERS: usize = 62;
const CLASSES: usize = 64;
/// Longest shared start that is stored.
const MAX_SHARED: usize = 63;
/// What a symbol of a pronunciation does to the place in the word.
const CONSONANT: u8 = 0;
const VOWEL: u8 = 1;
const MARK: u8 = 2;
const BAR: u8 = 3;

/// Character sequences that are one symbol when a lexicon uses them.
const UNITS: &[&str] = &[
    "DEFAULT=", "NOUN=", "VERB=", "ADJ=", "ADV=", "DT=", "VBD=", "VBN=", "VBP=", "None=", "eɪ",
    "aɪ", "aʊ", "oʊ", "ɔɪ", "tʃ", "dʒ", "əʊ", "iː", "uː", "ɑː", "ɔː", "ɜː",
];

/// The roots of the three families of contexts.
fn root(family: u32) -> u32 {
    mix(family, 999)
}
const SHARED: u32 = 1;
const KEY: u32 = 2;
const VALUE: u32 = 3;

// --- the model -------------------------------------------------------------

struct Symbol {
    text: String,
    class: u8,
}

/// The symbols of the pronunciations, the letters of the keys, and how well
/// each symbol goes with each letter.
struct Model {
    /// Symbol 0 is the end of a pronunciation.
    symbols: Vec<Symbol>,
    /// The letters of classes 1, 2, …
    letters: Vec<char>,
    /// Classes of the ASCII letters, and of the others sorted by letter.
    ascii: [u8; 128],
    wide: Vec<(char, u8)>,
    /// `CLASSES` scores for each symbol.
    scores: Vec<i8>,
}

/// The letters of a word as contexts use them: the class, or for a letter
/// without one its code point after the classes.
type Word = Vec<u32>;

/// Marks at the start of a key that are not letters of the word.
fn first_letter(word: &[u32]) -> usize {
    let marks = ['<' as u32 + CLASSES as u32, '^' as u32 + CLASSES as u32];
    (word.len() > 1 && marks.contains(&word[0])) as usize
}

impl Model {
    fn index_letters(&mut self) {
        self.ascii = [0; 128];
        self.wide.clear();
        for (i, &c) in self.letters.iter().enumerate() {
            match self.ascii.get_mut(c as usize) {
                Some(a) => *a = i as u8 + 1,
                None => self.wide.push((c, i as u8 + 1)),
            }
        }
        self.wide.sort_unstable();
    }

    #[inline]
    fn word(&self, key: &[u8], out: &mut Word) -> Option<()> {
        out.clear();
        for c in std::str::from_utf8(key).ok()?.chars() {
            let class = match self.ascii.get(c as usize) {
                Some(&a) => a,
                None => self
                    .wide
                    .binary_search_by_key(&c, |w| w.0)
                    .map_or(0, |i| self.wide[i].1),
            };
            out.push(if class > 0 {
                class as u32
            } else {
                c as u32 + CLASSES as u32
            });
        }
        Some(())
    }

    /// The letter that `symbol` stands for: the best of the next four from
    /// `at`, each letter further a little worse.
    #[inline(always)]
    fn step(&self, word: &[u32], at: usize, symbol: u8) -> usize {
        let row = symbol as usize * CLASSES;
        let Some(scores) = self.scores.get(row..row + CLASSES) else {
            return at;
        };
        let (mut best, mut place) = (i32::MIN, at);
        for (k, &l) in word.iter().skip(at).take(4).enumerate() {
            let score = scores[l.min(CLASSES as u32 - 1) as usize] as i32 - 7 * k as i32;
            if score > best {
                (best, place) = (score, at + k);
            }
        }
        place
    }

    /// Split a pronunciation into symbols, longest first.
    fn split(&self, text: &str) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let mut rest = text;
        while !rest.is_empty() {
            let (i, s) = self
                .symbols
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, s)| rest.starts_with(s.text.as_str()))
                .max_by_key(|(_, s)| s.text.len())?;
            out.push(i as u8);
            rest = &rest[s.text.len()..];
        }
        Some(out)
    }

    /// The model of these entries; `None` when they have too many symbols.
    fn learn(entries: &[(String, String)]) -> Option<(Model, Vec<Vec<u8>>)> {
        let mut letters: BTreeMap<char, usize> = BTreeMap::new();
        let mut chars = std::collections::BTreeSet::new();
        for (k, v) in entries {
            for c in k.chars().filter(|c| !"<^".contains(*c)) {
                *letters.entry(c).or_insert(0) += 1;
            }
            chars.extend(v.chars());
        }
        if chars.len() + UNITS.len() > 250 {
            return None;
        }
        let mut letters: Vec<(char, usize)> = letters.into_iter().collect();
        letters.sort_by_key(|&(c, n)| (std::cmp::Reverse(n), c));
        let used = |u: &&&str| entries.iter().any(|e| e.1.contains(**u));
        let texts = UNITS
            .iter()
            .filter(used)
            .map(|u| u.to_string())
            .chain(chars.iter().map(|c| c.to_string()));
        let symbols: Vec<Symbol> = std::iter::once(String::new())
            .chain(texts)
            .map(|text| {
                let class = match text.chars().next() {
                    Some('|') => BAR,
                    Some('ˈ' | 'ˌ' | 'ꜜ') => MARK,
                    Some(c) if crate::data::is_vowel(c) || "AIOWYQː".contains(c) => VOWEL,
                    _ => CONSONANT,
                };
                Symbol { text, class }
            })
            .collect();
        let mut m = Model {
            scores: vec![0; symbols.len() * CLASSES],
            symbols,
            letters: letters.iter().take(LETTERS).map(|l| l.0).collect(),
            ascii: [0; 128],
            wide: Vec::new(),
        };
        m.index_letters();
        let mut words = Vec::with_capacity(entries.len());
        let mut values = Vec::with_capacity(entries.len());
        for (k, v) in entries {
            let mut w = Word::new();
            m.word(k.as_bytes(), &mut w)?;
            words.push(w);
            values.push(m.split(v)?);
        }
        // Spread the symbols evenly over the word, then follow the scores.
        for round in 0..6 {
            let mut seen = vec![0.5f64; m.scores.len()];
            for (w, v) in words.iter().zip(&values).filter(|(w, _)| !w.is_empty()) {
                let first = first_letter(w);
                let mut at = first;
                for (i, &s) in v.iter().enumerate() {
                    match m.symbols[s as usize].class {
                        BAR => at = first,
                        MARK => {}
                        _ => {
                            at = if round == 0 {
                                first + i * (w.len() - first) / v.len()
                            } else {
                                m.step(w, at, s)
                            };
                            let class = w[at].min(CLASSES as u32 - 1) as usize;
                            seen[s as usize * CLASSES + class] += 1.0;
                        }
                    }
                }
            }
            for (row, out) in seen.chunks(CLASSES).zip(m.scores.chunks_mut(CLASSES)) {
                let total: f64 = row.iter().sum();
                for (n, s) in row.iter().zip(out) {
                    *s = ((n / total).ln() * 8.0).round().max(-127.0) as i8;
                }
            }
        }
        Some((m, values))
    }

    fn write(&self, tables: &[Table]) -> Option<Vec<u8>> {
        let mut w = Writer::new();
        let mut a = Adaptive::new();
        a.put(&mut w, 3, 8, self.symbols.len() as u32);
        for s in &self.symbols {
            a.put(&mut w, 4, 2, s.class as u32);
            a.put(&mut w, 5, 8, s.text.chars().count() as u32);
            for c in s.text.chars() {
                a.put_wide(&mut w, c as u32);
            }
        }
        a.put(&mut w, 3, 8, self.letters.len() as u32);
        for &c in &self.letters {
            a.put_wide(&mut w, c as u32);
        }
        let head = w.finish();
        let mut out = (head.len() as u32).to_le_bytes().to_vec();
        out.extend(head);
        out.extend(write_numbers(&self.scores, CLASSES, tables)?);
        Some(out)
    }

    fn read(image: &[u8], version: u8) -> Result<(Model, Tables), DataError> {
        const BAD: DataError = DataError("bad lexicon model");
        // Version 2: the symbols and letters, then the numbers.
        let (bytes, numbers) = match version {
            1 => (image, None),
            _ => {
                let (n, rest) = image.split_at_checked(4).ok_or(BAD)?;
                let n = u32::from_le_bytes([n[0], n[1], n[2], n[3]]) as usize;
                let (head, rest) = rest.split_at_checked(n).ok_or(BAD)?;
                (head, Some(rest))
            }
        };
        let mut r = Reader::new(bytes);
        let mut a = Adaptive::new();
        let mut symbols = Vec::new();
        for _ in 0..a.get(&mut r, 3, 8) {
            let class = a.get(&mut r, 4, 2) as u8;
            let mut text = String::new();
            for _ in 0..a.get(&mut r, 5, 8) {
                text.push(char::from_u32(a.get_wide(&mut r)).ok_or(BAD)?);
            }
            symbols.push(Symbol { text, class });
        }
        let n = a.get(&mut r, 3, 8) as usize;
        if symbols.is_empty() || n > LETTERS {
            return Err(BAD);
        }
        let mut letters = Vec::new();
        for _ in 0..n {
            letters.push(char::from_u32(a.get_wide(&mut r)).ok_or(BAD)?);
        }
        let count = symbols.len() * CLASSES;
        let (scores, tables) = match numbers {
            Some(b) => read_numbers(b, count, CLASSES).ok_or(BAD)?,
            None => {
                let scores = (0..count)
                    .map(|i| a.get(&mut r, 64 + i % CLASSES, 8) as u8 as i8)
                    .collect();
                let tables = read_tables(&mut a, &mut r, bytes.len())?;
                (scores, Tables::new(&tables))
            }
        };
        let mut m = Model {
            symbols,
            letters,
            ascii: [0; 128],
            wide: Vec::new(),
            scores,
        };
        m.index_letters();
        Ok((m, tables))
    }
}

// --- keys and pronunciations, for writer and reader alike ------------------

/// The key after `keys[prev..]` is added to `keys`; `want` is the key to
/// write. Returns the length of the start it shares.
#[inline(always)]
fn code_key<C: Coder>(
    c: &mut C,
    keys: &mut Vec<u8>,
    prev: usize,
    shared: usize,
    want: &[u8],
) -> Option<usize> {
    let start = keys.len();
    let len = (start - prev).min(24) as u32;
    let same = keys[prev..].iter().zip(want).take_while(|(a, b)| a == b);
    let x = mix(SHARED, len);
    let n = c.code(
        &[mix(x, shared.min(15) as u32), x, root(SHARED)],
        same.count().min(MAX_SHARED) as u8,
    )? as usize;
    if prev + n > start {
        return None;
    }
    keys.extend_from_within(prev..prev + n);
    code_letters(c, keys, start, want)?;
    Some(n)
}

/// The rest of the key that starts at `start`.
#[inline(always)]
fn code_letters<C: Coder>(c: &mut C, keys: &mut Vec<u8>, start: usize, want: &[u8]) -> Option<()> {
    let before = |k: usize| {
        if keys.len() - start >= k {
            keys[keys.len() - k] as u32
        } else {
            0
        }
    };
    let mut last = [before(1), before(2), before(3), before(4)];
    loop {
        let x1 = mix(KEY, last[0]);
        let x2 = mix(x1, last[1]);
        let x3 = mix(x2, last[2]);
        let s = want.get(keys.len() - start).copied().unwrap_or(0);
        let s = c.code(&[mix(x3, last[3]), x3, x2, x1, root(KEY)], s)?;
        if s == 0 {
            return Some(());
        }
        if keys.len() - start >= MAX_KEY {
            return None;
        }
        keys.push(s);
        last = [s as u32, last[0], last[1], last[2]];
    }
}

/// The pronunciation of `word` into `out`; `want` is the one to write.
#[inline(always)]
fn code_value<C: Coder>(
    c: &mut C,
    m: &Model,
    word: &[u32],
    want: &[u8],
    out: &mut Vec<u8>,
) -> Option<()> {
    out.clear();
    let first = first_letter(word);
    let letter = |i: usize| word.get(i).copied().unwrap_or(0);
    let (mut at, mut last, mut marked) = (first, 0u32, 0u32);
    loop {
        let x1 = mix(VALUE, letter(at));
        let x2 = mix(x1, letter(at + 1));
        let x3 = mix(x2, last);
        let x4 = mix(x3, letter(at + 2));
        let x5 = mix(x4, if at > 0 { word[at - 1] } else { 77 });
        let x6 = mix(mix(x5, letter(at + 3)), marked);
        let s = want.get(out.len()).copied().unwrap_or(0);
        let s = c.code(&[x6, x5, x4, x3, x2, x1, root(VALUE)], s)?;
        if s == 0 {
            return Some(());
        }
        if out.len() >= MAX_VALUE {
            return None;
        }
        out.push(s);
        match m.symbols.get(s as usize)?.class {
            BAR => (at, marked) = (first, 0),
            MARK => marked = 1,
            _ => at = m.step(word, at, s),
        }
        last = s as u32;
    }
}

/// The first bytes of a key as a number that sorts as the key does.
fn fence_of(key: &[u8]) -> u64 {
    (0..FENCE).fold(0, |f, i| f << 8 | key.get(i).copied().unwrap_or(0) as u64)
}

/// The start of a key that a fence holds, and whether that is all of it.
fn fence_key(fence: u64, keys: &mut Vec<u8>) -> bool {
    for i in (0..FENCE).rev() {
        match (fence >> (i * 8)) as u8 {
            0 => return true,
            b => keys.push(b),
        }
    }
    false
}

/// The length of a part of a block.
fn put_len(out: &mut Vec<u8>, n: usize) -> Option<()> {
    match n {
        0..=254 => out.push(n as u8),
        _ => {
            out.push(255);
            out.extend(u16::try_from(n).ok()?.to_le_bytes());
        }
    }
    Some(())
}

fn get_len(b: &mut &[u8]) -> Option<usize> {
    let (&n, rest) = b.split_first()?;
    *b = rest;
    if n < 255 {
        return Some(n as usize);
    }
    let (n, rest) = b.split_at_checked(2)?;
    *b = rest;
    Some(u16::from_le_bytes([n[0], n[1]]) as usize)
}

// --- the section -----------------------------------------------------------

/// A parsed `LEX3` section (offsets into the image).
#[derive(Clone)]
pub struct Lex3 {
    /// Number of words.
    pub entries: usize,
    block: usize,
    blocks: usize,
    supers: usize,
    offsets: usize,
    fences: usize,
    stream: usize,
    end: usize,
    /// Where the model is, and the model once it was read.
    model: (usize, usize),
    kind: u8,
    version: u8,
    shared: Arc<OnceLock<Option<(Values, Tables)>>>,
}

/// How the values are written.
enum Values {
    Sounds(Box<Model>),
    Words,
}

impl Values {
    /// Decode the next value, the one of `key`, as text.
    #[inline]
    fn read(&self, c: &mut Decode, key: &[u8], out: &mut String, tmp: &mut Scratch) -> Option<()> {
        match self {
            Values::Sounds(m) => {
                m.word(key, &mut tmp.word)?;
                code_value(c, m, &tmp.word, &[], &mut tmp.value)?;
                out.clear();
                for &s in &tmp.value {
                    out.push_str(&m.symbols[s as usize].text);
                }
                Some(())
            }
            Values::Words => {
                tmp.chars.clear();
                tmp.chars.extend(std::str::from_utf8(key).ok()?.chars());
                words::code(c, &tmp.chars, &[], out)
            }
        }
    }
}

/// Buffers that the values of a block share.
#[derive(Default)]
struct Scratch {
    word: Word,
    value: Vec<u8>,
    chars: Vec<char>,
}

fn rd32(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

impl Lex3 {
    /// Parse the section at `off..off + len` of image `b`.
    pub fn parse(b: &[u8], off: usize, len: usize) -> Result<Lex3, DataError> {
        const SHORT: DataError = DataError("truncated");
        let end = off + len;
        let head = b.get(off..off + 16).filter(|_| len >= 16).ok_or(SHORT)?;
        if !(1..=VERSION).contains(&head[0]) {
            return Err(DataError("lexicon of a newer version of uccharan"));
        }
        let block = head[1] as usize;
        let num = |at: usize| rd32(head, at).map(|v| v as usize).ok_or(SHORT);
        let (entries, blocks, model) = (num(4)?, num(8)?, num(12)?);
        if !(1..=MAX_BLOCK).contains(&block) || blocks != entries.div_ceil(block) || model > len {
            return Err(DataError("bad lexicon header"));
        }
        let supers = off + 16 + model;
        // A 32-bit machine must not overflow on a damaged count.
        if blocks > len {
            return Err(SHORT);
        }
        let offsets = supers + blocks.div_ceil(SUPER) * 4;
        let fences = offsets + blocks * 2;
        let stream = fences + blocks * FENCE;
        if stream > end {
            return Err(SHORT);
        }
        if head[2] > 1 {
            return Err(DataError("lexicon of a newer version of uccharan"));
        }
        Ok(Lex3 {
            entries,
            block,
            blocks,
            supers,
            offsets,
            fences,
            stream,
            end,
            model: (off + 16, supers),
            kind: head[2],
            version: head[0],
            shared: Arc::default(),
        })
    }

    /// The model, read on first use (it takes some milliseconds).
    #[inline]
    fn shared(&self, b: &[u8]) -> Option<&(Values, Tables)> {
        let read = || {
            let image = b.get(self.model.0..self.model.1)?;
            Some(match (self.kind, self.version) {
                (0, v) => {
                    let (m, t) = Model::read(image, v).ok()?;
                    (Values::Sounds(Box::new(m)), t)
                }
                (_, 1) => {
                    let (mut r, mut a) = (Reader::new(image), Adaptive::new());
                    let tables = read_tables(&mut a, &mut r, image.len()).ok()?;
                    (Values::Words, Tables::new(&tables))
                }
                _ => (Values::Words, read_numbers(image, 0, CLASSES)?.1),
            })
        };
        self.shared.get_or_init(read).as_ref()
    }

    /// Whether the model can be read (a lexicon without one has no words).
    pub fn is_sound(&self, b: &[u8]) -> bool {
        self.shared(b).is_some()
    }

    fn fence(&self, b: &[u8], i: usize) -> u64 {
        let at = self.fences + i * FENCE;
        b.get(at..at + FENCE).map_or(0, fence_of)
    }

    fn start(&self, b: &[u8], i: usize) -> Option<usize> {
        if i == self.blocks {
            return Some(self.end);
        }
        let near = b.get(self.offsets + i * 2..self.offsets + i * 2 + 2)?;
        let far = rd32(b, self.supers + i / SUPER * 4)? as usize;
        Some(self.stream + far + u16::from_le_bytes([near[0], near[1]]) as usize)
    }

    /// The three parts of block `i`.
    fn parts<'a>(&self, b: &'a [u8], i: usize) -> Option<[&'a [u8]; 3]> {
        let mut bytes = b.get(self.start(b, i)?..self.start(b, i + 1)?)?;
        let (keys, first) = (get_len(&mut bytes)?, get_len(&mut bytes)?);
        let (keys, rest) = bytes.split_at_checked(keys)?;
        let (first, second) = rest.split_at_checked(first)?;
        Some([keys, first, second])
    }

    fn decode<'a>(&'a self, b: &[u8], part: &'a [u8]) -> Option<Decode<'a>> {
        Some(Decode {
            tables: &self.shared(b)?.1,
            r: Reader::new(part),
        })
    }

    /// The block that has `key` if any has.
    fn locate(&self, b: &[u8], key: &[u8]) -> Option<usize> {
        let want = fence_of(key);
        let search = |mut lo: usize, mut hi: usize, before: &dyn Fn(usize) -> Option<bool>| {
            while lo < hi {
                let mid = (lo + hi) / 2;
                if before(mid)? {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            Some(lo)
        };
        let lo = search(0, self.blocks, &|i| Some(self.fence(b, i) < want))?;
        let hi = search(lo, self.blocks, &|i| Some(self.fence(b, i) == want))?;
        let first = |i: usize| {
            let mut k = Vec::with_capacity(64);
            if !fence_key(want, &mut k) {
                code_letters(&mut self.decode(b, self.parts(b, i)?[0])?, &mut k, 0, &[])?;
            }
            Some(k.as_slice() <= key)
        };
        // Blocks that start with the same four bytes: read their first key.
        search(lo, hi, &first)?.checked_sub(1)
    }

    /// The keys of block `i`, one after the other in `keys`, each ending at
    /// its place in `ends`, up to the first that is not before `stop`.
    /// Returns how many there are.
    #[inline]
    fn keys(
        &self,
        b: &[u8],
        i: usize,
        part: &[u8],
        stop: Option<&[u8]>,
        keys: &mut Vec<u8>,
        ends: &mut [usize; MAX_BLOCK],
    ) -> Option<usize> {
        let n = self.block.min(self.entries - i * self.block);
        let mut c = self.decode(b, part)?;
        if !fence_key(self.fence(b, i), keys) {
            code_letters(&mut c, keys, 0, &[])?;
        }
        ends[0] = keys.len();
        let (mut prev, mut shared) = (0, 0);
        for k in 1..n {
            if stop.is_some_and(|s| &keys[prev..] >= s) {
                return Some(k);
            }
            shared = code_key(&mut c, keys, prev, shared, &[])?;
            prev = ends[k - 1];
            ends[k] = keys.len();
        }
        Some(n)
    }

    /// Look `key` up; on success `out` holds the pronunciation(s), variants
    /// separated by `|`.
    pub fn lookup(&self, b: &[u8], key: &str, out: &mut String) -> bool {
        !key.is_empty() && key.len() <= MAX_KEY && self.find(b, key.as_bytes(), out).is_some()
    }

    fn find(&self, b: &[u8], key: &[u8], out: &mut String) -> Option<()> {
        let i = self.locate(b, key)?;
        let parts = self.parts(b, i)?;
        let mut keys = Vec::with_capacity(512);
        let mut ends = [0; MAX_BLOCK];
        let n = self.keys(b, i, parts[0], Some(key), &mut keys, &mut ends)?;
        let from = |k: usize| if k == 0 { 0 } else { ends[k - 1] };
        let hit = n - 1;
        if &keys[from(hit)..ends[hit]] != key {
            return None;
        }
        let half = self.half();
        let (first, part) = if hit < half {
            (0, parts[1])
        } else {
            (half, parts[2])
        };
        let mut c = self.decode(b, part)?;
        let mut tmp = Scratch::default();
        for k in first..=hit {
            self.shared(b)?
                .0
                .read(&mut c, &keys[from(k)..ends[k]], out, &mut tmp)?;
        }
        Some(())
    }

    /// How many words the second part of a block is for.
    fn half(&self) -> usize {
        self.block.div_ceil(2)
    }

    /// Call `f` with every word and its pronunciation(s), in order; false
    /// when the section is damaged.
    pub fn each(&self, b: &[u8], mut f: impl FnMut(&str, &str)) -> bool {
        let mut block = |i: usize| {
            let parts = self.parts(b, i)?;
            let (mut keys, mut ends) = (Vec::new(), [0; MAX_BLOCK]);
            let n = self.keys(b, i, parts[0], None, &mut keys, &mut ends)?;
            let (mut tmp, mut text, mut from) = (Scratch::default(), String::new(), 0);
            let mut c = self.decode(b, parts[1])?;
            for (k, &end) in ends[..n].iter().enumerate() {
                if k == self.half() {
                    c = self.decode(b, parts[2])?;
                }
                let key = &keys[from..end];
                from = end;
                self.shared(b)?.0.read(&mut c, key, &mut text, &mut tmp)?;
                f(std::str::from_utf8(key).ok()?, &text);
            }
            Some(())
        };
        (0..self.blocks).all(|i| block(i).is_some())
    }
}

fn code_keys<C: Coder>(c: &mut C, entries: &[(String, String)]) -> Option<()> {
    let mut keys = Vec::new();
    let (mut prev, mut shared) = (0, 0);
    for (i, (k, _)) in entries.iter().enumerate() {
        let start = keys.len();
        if i > 0 {
            shared = code_key(c, &mut keys, prev, shared, k.as_bytes())?;
        } else if !fence_key(fence_of(k.as_bytes()), &mut keys) {
            code_letters(c, &mut keys, 0, k.as_bytes())?;
        }
        prev = start;
    }
    Some(())
}

/// The values to write.
enum Wanted {
    Sounds(Box<Model>, Vec<Vec<u8>>),
    Words(Vec<Vec<words::Entry>>),
}

/// The values of `entries`, which start at number `at`.
fn code_values<C: Coder>(
    c: &mut C,
    wanted: &Wanted,
    entries: &[(String, String)],
    at: usize,
) -> Option<()> {
    let mut tmp = Scratch::default();
    for (i, (k, v)) in entries.iter().enumerate() {
        match wanted {
            Wanted::Sounds(m, values) => {
                m.word(k.as_bytes(), &mut tmp.word)?;
                code_value(c, m, &tmp.word, &values[at + i], &mut tmp.value)?;
            }
            Wanted::Words(values) => {
                let chars: Vec<char> = k.chars().collect();
                let mut text = String::new();
                words::code(c, &chars, &values[at + i], &mut text)?;
                if text != *v {
                    return None;
                }
            }
        }
    }
    Some(())
}

/// Encode sorted, de-duplicated `(key, pronunciation)` entries; `None` when
/// they do not fit the format (too many different symbols, a key or a
/// pronunciation that is too long): a `LEX2` section holds those.
pub fn encode(entries: &[(String, String)], block: usize) -> Option<Vec<u8>> {
    let plain = |k: &str| !k.is_empty() && k.len() <= MAX_KEY && !k.contains('\0');
    if !(1..=MAX_BLOCK).contains(&block) || !entries.iter().all(|e| plain(&e.0)) {
        return None;
    }
    let (kind, wanted) = match Model::learn(entries) {
        Some((m, values)) => (0, Wanted::Sounds(Box::new(m), values)),
        None => (1, Wanted::Words(words::learn(entries)?)),
    };
    if let Wanted::Sounds(_, values) = &wanted {
        if values.iter().any(|v| v.len() >= MAX_VALUE) {
            return None;
        }
    }
    // Japanese text asks for far more words than it has: smaller blocks.
    let block = if kind == 1 { block.div_ceil(2) } else { block };
    let mut count = Count::default();
    for (i, e) in entries.chunks(block).enumerate() {
        code_keys(&mut count, e)?;
        code_values(&mut count, &wanted, e, i * block)?;
    }
    let tables = count.tables();
    let image = match &wanted {
        Wanted::Sounds(m, _) => m.write(&tables)?,
        Wanted::Words(_) => write_numbers(&[], CLASSES, &tables)?,
    };
    let tables = Tables::new(&tables);
    let (mut supers, mut offsets, mut fences) = (Vec::new(), Vec::new(), Vec::new());
    let mut stream: Vec<u8> = Vec::new();
    let mut base = 0;
    for (i, e) in entries.chunks(block).enumerate() {
        if i % SUPER == 0 {
            base = stream.len();
            supers.extend((base as u32).to_le_bytes());
        }
        offsets.extend(u16::try_from(stream.len() - base).ok()?.to_le_bytes());
        fences.extend(&fence_of(e[0].0.as_bytes()).to_be_bytes()[8 - FENCE..]);
        let part = |write: &dyn Fn(&mut Encode) -> Option<()>| {
            let mut c = Encode {
                tables: &tables,
                w: Writer::new(),
            };
            write(&mut c)?;
            Some(c.w.finish())
        };
        let half = block.div_ceil(2).min(e.len());
        let keys = part(&|c| code_keys(c, e))?;
        let first = part(&|c| code_values(c, &wanted, &e[..half], i * block))?;
        let second = part(&|c| code_values(c, &wanted, &e[half..], i * block + half))?;
        put_len(&mut stream, keys.len())?;
        put_len(&mut stream, first.len())?;
        for p in [keys, first, second] {
            stream.extend(p);
        }
    }
    let mut out = vec![VERSION, block as u8, kind, 0];
    for n in [entries.len(), entries.len().div_ceil(block), image.len()] {
        out.extend((n as u32).to_le_bytes());
    }
    for part in [image, supers, offsets, fences, stream] {
        out.extend(part);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<(String, String)> {
        let mut e: Vec<(String, String)> = Vec::new();
        for a in ["b", "ch", "str", "é", "क", "<t", "^x", "-"] {
            for b in ["a", "ee", "ough", "i", "ा", "o'"] {
                for c in ["", "t", "ng", "tion", "s", "ly", "日本"] {
                    let v = format!("ˈ{}{}", a.replace("ch", "tʃ"), b.replace("ee", "iː"));
                    e.push((format!("{a}{b}{c}"), format!("{v}{c}|{v}")));
                }
            }
        }
        e.push(("a".into(), "ˈeɪ".into()));
        e.push(("four".into(), String::new()));
        e.push(("z".repeat(255), "z".into()));
        e.sort();
        e.dedup_by(|a, b| a.0 == b.0);
        e
    }

    #[test]
    fn reads_back_what_it_wrote() {
        let entries = sample();
        for block in [1, 2, 16, 64] {
            let b = encode(&entries, block).unwrap();
            let l = Lex3::parse(&b, 0, b.len()).unwrap();
            let mut s = String::new();
            for (k, v) in &entries {
                assert!(l.lookup(&b, k, &mut s), "{k} ({block})");
                assert_eq!(&s, v, "{k} ({block})");
                for near in [format!("{k}q"), format!("!{k}"), String::new()] {
                    assert!(!l.lookup(&b, &near, &mut s), "{near}");
                }
            }
            let mut all = Vec::new();
            assert!(l.each(&b, |k, v| all.push((k.to_string(), v.to_string()))));
            assert_eq!(all, entries);
        }
    }

    #[test]
    fn empty_lexicon() {
        let b = encode(&[], 16).unwrap();
        let l = Lex3::parse(&b, 0, b.len()).unwrap();
        assert!(!l.lookup(&b, "a", &mut String::new()));
    }

    #[test]
    fn damaged_sections_do_not_panic() {
        let entries = sample();
        let good = encode(&entries, 16).unwrap();
        let mut r = 1u32;
        let mut next = || {
            r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (r >> 8) as usize
        };
        for round in 0..3000 {
            let mut b = good.clone();
            for _ in 0..1 + round % 3 {
                // Half of the damage goes to the header and the model.
                let n = if round % 2 == 0 { 400 } else { b.len() };
                let i = next() % n.min(b.len());
                b[i] = next() as u8;
            }
            if round % 5 == 0 {
                b.truncate(next() % b.len());
            }
            if let Ok(l) = Lex3::parse(&b, 0, b.len()) {
                let mut s = String::new();
                for (k, _) in entries.iter().step_by(17) {
                    l.lookup(&b, k, &mut s);
                }
                l.each(&b, |_, _| {});
            }
        }
    }

    #[test]
    fn too_many_symbols() {
        let e: Vec<(String, String)> = (0..400u32)
            .map(|i| {
                (
                    format!("{i:04}"),
                    char::from_u32(0x4e00 + i).unwrap().into(),
                )
            })
            .collect();
        assert!(encode(&e, 16).is_none());
    }
}
