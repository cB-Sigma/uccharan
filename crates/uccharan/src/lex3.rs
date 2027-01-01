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
//! u8 version (1), u8 words per block, u16 0, u32 words, u32 blocks, u32 length of the model,
//! model (range-coded: symbols, letters, alignment scores, context tables),
//! u32 offset of every 16th block, u16 offset from it * blocks, fence * blocks, blocks
//!
//! A block is three range-coded parts: the keys of its words, the
//! pronunciations of the first half of them, and those of the second half,
//! after the lengths of the first two parts (u8, or 255 and u16). Its fence
//! is the first six bytes of its first key (zero-padded), which the block
//! leaves out.
//! ```

use crate::data::DataError;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Words per block unless the builder asks for another number.
pub const DEFAULT_BLOCK: usize = 16;
const MAX_BLOCK: usize = 64;
const VERSION: u8 = 1;
/// Longest key in bytes, and longest pronunciation in symbols.
const MAX_KEY: usize = 255;
const MAX_VALUE: usize = 4096;
/// Bytes of a fence.
const FENCE: usize = 6;
/// Blocks per absolute offset.
const SUPER: usize = 16;
/// Frequencies of a context add up to `1 << TOTAL`.
const TOTAL: u32 = 15;
/// Letters with an alignment score of their own (classes 1..=62; 0 is the
/// end of the word, 63 any other letter).
const LETTERS: usize = 62;
const CLASSES: usize = 64;
/// Longest shared start that is stored.
const MAX_SHARED: usize = 63;
/// The low bits of a hash that name a context.
const CONTEXT: u32 = 0xff_ffff;
/// The stored frequencies: about half an octave apart.
const FREQ: [u32; 32] = [
    1, 2, 3, 4, 6, 8, 11, 16, 23, 32, 45, 64, 91, 128, 181, 256, 362, 512, 724, 1024, 1448, 2048,
    2896, 4096, 5793, 8192, 11585, 16384, 23170, 32768, 46341, 65535,
];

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

#[inline(always)]
fn mix(a: u32, b: u32) -> u32 {
    let mut x = (a.rotate_left(5) ^ b.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0xc2b2_ae3d);
    x ^ (x >> 13)
}

/// The roots of the three families of contexts.
fn root(family: u32) -> u32 {
    mix(family, 999)
}
const SHARED: u32 = 1;
const KEY: u32 = 2;
const VALUE: u32 = 3;

// --- the range coder -------------------------------------------------------

struct Writer {
    low: u64,
    range: u32,
    cache: u8,
    pending: usize,
    out: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Writer {
            low: 0,
            range: u32::MAX,
            cache: 0,
            pending: 1,
            out: Vec::new(),
        }
    }

    fn shift(&mut self) {
        if self.low < 0xff00_0000 || self.low > 0xffff_ffff {
            let carry = (self.low >> 32) as u8;
            self.out.push(self.cache.wrapping_add(carry));
            for _ in 1..self.pending {
                self.out.push(0xffu8.wrapping_add(carry));
            }
            self.pending = 0;
            self.cache = (self.low >> 24) as u8;
        }
        self.pending += 1;
        self.low = (self.low & 0x00ff_ffff) << 8;
    }

    /// The part `start..start + size` of `1 << bits`.
    fn put(&mut self, start: u32, size: u32, bits: u32) {
        let r = self.range >> bits;
        self.low += r as u64 * start as u64;
        self.range = if start + size == 1 << bits {
            self.range - r * start
        } else {
            r * size
        };
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.shift();
        }
    }

    /// The bytes, without the zeros at the end that a reader makes up.
    fn finish(mut self) -> Vec<u8> {
        let high = self.low + self.range as u64 - 1;
        let end = (0..32)
            .rev()
            .map(|k| high >> k << k)
            .find(|&v| v >= self.low);
        self.low = end.unwrap_or(high);
        for _ in 0..5 {
            self.shift();
        }
        self.out.remove(0);
        while self.out.last() == Some(&0) {
            self.out.pop();
        }
        self.out
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    range: u32,
    code: u32,
}

impl<'a> Reader<'a> {
    #[inline]
    fn new(bytes: &'a [u8]) -> Self {
        let mut r = Reader {
            bytes,
            at: 0,
            range: u32::MAX,
            code: 0,
        };
        for _ in 0..4 {
            r.code = r.code << 8 | r.next();
        }
        r
    }

    #[inline(always)]
    fn next(&mut self) -> u32 {
        let v = self.bytes.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        v as u32
    }

    #[inline(always)]
    fn take(&mut self, low: u32, size: u32) {
        self.code = self.code.wrapping_sub(low);
        self.range = size.max(1);
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | self.next();
        }
    }
}

/// Numbers of the model section, each bit with a probability that follows
/// what was read before.
struct Adaptive(Vec<u16>);

impl Adaptive {
    fn new() -> Self {
        Adaptive(vec![1 << 11; 128 << 8])
    }

    fn learn(p: &mut u16, one: bool) {
        *p = if one {
            *p + ((4096 - *p) >> 4)
        } else {
            *p - (*p >> 4)
        }
        .clamp(32, 4064);
    }

    fn put(&mut self, w: &mut Writer, context: usize, bits: u32, v: u32) {
        let mut node = 1usize;
        for k in (0..bits).rev() {
            let one = v >> k & 1 == 1;
            let p = &mut self.0[context << 8 | node];
            let size = *p as u32;
            if one {
                w.put(0, size, 12);
            } else {
                w.put(size, 4096 - size, 12);
            }
            Self::learn(p, one);
            node = node * 2 + one as usize;
        }
    }

    fn get(&mut self, r: &mut Reader, context: usize, bits: u32) -> u32 {
        let mut node = 1usize;
        for _ in 0..bits {
            let p = &mut self.0[context << 8 | node];
            let cut = (r.range >> 12) * *p as u32;
            let one = r.code < cut;
            if one {
                r.take(0, cut);
            } else {
                r.take(cut, r.range - cut);
            }
            Self::learn(p, one);
            node = node * 2 + one as usize;
        }
        node as u32 - (1 << bits)
    }
}

// --- the contexts ----------------------------------------------------------

/// A context and the symbols seen in it with their frequencies (an index
/// into [`FREQ`]), most frequent first.
type Table = (u32, Vec<(u8, u8)>);

#[derive(Default)]
struct Tables {
    /// Where each table starts in `cells`.
    starts: Vec<u32>,
    /// `end of the symbol's share << 8 | symbol`; a table ends with the
    /// cell whose end is `1 << TOTAL`.
    cells: Vec<u32>,
    /// context → table, open addressing (`u32::MAX`: free)
    slots: Vec<(u32, u32)>,
    /// One bit per low bits of a context that some table has.
    seen: Vec<u64>,
}

const SEEN_WORDS: usize = 4096;

impl Tables {
    fn new(tables: &[Table]) -> Self {
        let mut t = Tables {
            slots: vec![(u32::MAX, 0); (tables.len() * 2).next_power_of_two()],
            seen: vec![0; SEEN_WORDS],
            ..Tables::default()
        };
        for (i, (context, symbols)) in tables.iter().enumerate() {
            t.starts.push(t.cells.len() as u32);
            let total: u32 = symbols.iter().map(|s| FREQ[s.1 as usize & 31]).sum();
            let room = (1u32 << TOTAL) - symbols.len() as u32;
            let share = |s: &(u8, u8)| {
                1 + (FREQ[s.1 as usize & 31] as u64 * room as u64 / total as u64) as u32
            };
            // What rounding leaves goes to the most frequent symbol.
            let mut end = (1 << TOTAL) - symbols.iter().map(share).sum::<u32>();
            for s in symbols {
                end += share(s);
                t.cells.push(end << 8 | s.0 as u32);
            }
            t.seen[(context >> 6) as usize % SEEN_WORDS] |= 1 << (context & 63);
            let mut at = t.slot(*context);
            while t.slots[at].0 != u32::MAX {
                at = (at + 1) % t.slots.len();
            }
            t.slots[at] = (*context, i as u32);
        }
        t
    }

    #[inline(always)]
    fn slot(&self, context: u32) -> usize {
        (context.wrapping_mul(0x9e37_79b1) >> 8) as usize & (self.slots.len() - 1)
    }

    #[inline(always)]
    fn find(&self, context: u32) -> Option<usize> {
        if self.seen[(context >> 6) as usize % SEEN_WORDS] >> (context & 63) & 1 == 0 {
            return None;
        }
        let mut at = self.slot(context);
        loop {
            let (c, table) = self.slots[at];
            if c == context {
                return Some(table as usize);
            }
            if c == u32::MAX {
                return None;
            }
            at = (at + 1) & (self.slots.len() - 1);
        }
    }

    /// The cells from the start of the table of the longest context that
    /// has one.
    #[inline(always)]
    fn pick(&self, contexts: &[u32]) -> Option<&[u32]> {
        let t = contexts.iter().find_map(|c| self.find(c & CONTEXT))?;
        self.cells.get(self.starts[t] as usize..)
    }
}

/// One place where a symbol is counted, written or read; the contexts go
/// from the longest to the one that always has a table.
trait Coder {
    fn code(&mut self, contexts: &[u32], symbol: u8) -> Option<u8>;
}

struct Decode<'a> {
    tables: &'a Tables,
    r: Reader<'a>,
}

impl Coder for Decode<'_> {
    #[inline(always)]
    fn code(&mut self, contexts: &[u32], _: u8) -> Option<u8> {
        let r = self.r.range >> TOTAL;
        let mut low = 0;
        for &cell in self.tables.pick(contexts)? {
            let end = cell >> 8;
            if end == 1 << TOTAL {
                self.r.take(low, self.r.range - low);
                return Some(cell as u8);
            }
            let high = r * end;
            if self.r.code < high {
                self.r.take(low, high - low);
                return Some(cell as u8);
            }
            low = high;
        }
        None
    }
}

struct Encode<'a> {
    tables: &'a Tables,
    w: Writer,
}

impl Coder for Encode<'_> {
    fn code(&mut self, contexts: &[u32], symbol: u8) -> Option<u8> {
        let mut start = 0;
        for &cell in self.tables.pick(contexts)? {
            let end = cell >> 8;
            if cell as u8 == symbol {
                self.w.put(start, end - start, TOTAL);
                return Some(symbol);
            }
            if end == 1 << TOTAL {
                return None;
            }
            start = end;
        }
        None
    }
}

type Counts = BTreeMap<u8, u32>;

/// How often each symbol follows each chain of contexts.
#[derive(Default)]
struct Count(HashMap<Vec<u32>, Counts>);

impl Coder for Count {
    fn code(&mut self, contexts: &[u32], symbol: u8) -> Option<u8> {
        let chain = contexts.iter().map(|c| c & CONTEXT).collect();
        *self.0.entry(chain).or_default().entry(symbol).or_insert(0) += 1;
        Some(symbol)
    }
}

fn add(to: &mut Counts, from: &Counts) {
    for (s, n) in from {
        *to.entry(*s).or_insert(0) += n;
    }
}

/// The bits that `counts` take with the frequencies of `model`.
fn bits(counts: &Counts, model: &Counts) -> f64 {
    let total: u32 = model.values().sum();
    counts
        .iter()
        .map(|(s, &n)| n as f64 * (total as f64 / model[s] as f64).log2())
        .sum()
}

impl Count {
    /// The tables that are worth their place: a context gets its own when
    /// that saves more than the table takes, else it uses the next shorter.
    fn tables(&self) -> Vec<Table> {
        let longest = self.0.keys().map(Vec::len).max().unwrap_or(0);
        let mut all: Vec<HashMap<&[u32], Counts>> = vec![HashMap::new(); longest + 1];
        let mut left = all.clone();
        for (chain, counts) in &self.0 {
            for cut in 0..chain.len() {
                add(
                    all[chain.len() - cut].entry(&chain[cut..]).or_default(),
                    counts,
                );
            }
            add(left[chain.len()].entry(chain).or_default(), counts);
        }
        let mut own = std::collections::HashSet::new();
        for len in (1..=longest).rev() {
            for (chain, counts) in std::mem::take(&mut left[len]) {
                let cost = bits(&counts, &counts) + 13.0 + 9.0 * counts.len() as f64;
                if len > 1 && cost >= bits(&counts, &all[len - 1][&chain[1..]]) {
                    add(left[len - 1].entry(&chain[1..]).or_default(), &counts);
                } else {
                    own.insert(chain[0]);
                }
            }
        }
        // What each table gets, now that the set is known (two contexts may
        // share a name, which costs a little but reads back the same).
        let mut used: BTreeMap<u32, Counts> = BTreeMap::new();
        for (chain, counts) in &self.0 {
            if let Some(c) = chain.iter().find(|c| own.contains(c)) {
                add(used.entry(*c).or_default(), counts);
            }
        }
        used.into_iter()
            .map(|(context, counts)| {
                let total = counts.values().map(|&n| n as u64).sum::<u64>().max(60_000);
                let mut symbols: Vec<(u8, u8)> = counts
                    .iter()
                    .map(|(s, &n)| {
                        let n = (n as u64 * 60_000 / total).max(1) as f64;
                        let off = |i: &usize| (n / FREQ[*i] as f64).ln().abs();
                        let near = (0..32).min_by(|a, b| off(a).total_cmp(&off(b)));
                        (*s, near.unwrap_or(0) as u8)
                    })
                    .collect();
                symbols.sort_by_key(|&(s, f)| (std::cmp::Reverse(f), s));
                (context, symbols)
            })
            .collect()
    }
}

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

    fn write(&self, tables: &[Table]) -> Vec<u8> {
        let mut w = Writer::new();
        let mut a = Adaptive::new();
        let wide = |a: &mut Adaptive, w: &mut Writer, v: u32| {
            for (k, shift) in [(0, 16), (1, 8), (2, 0)] {
                a.put(w, k, 8, v >> shift & 255);
            }
        };
        a.put(&mut w, 3, 8, self.symbols.len() as u32);
        for s in &self.symbols {
            a.put(&mut w, 4, 2, s.class as u32);
            a.put(&mut w, 5, 8, s.text.chars().count() as u32);
            for c in s.text.chars() {
                wide(&mut a, &mut w, c as u32);
            }
        }
        a.put(&mut w, 3, 8, self.letters.len() as u32);
        for &c in &self.letters {
            wide(&mut a, &mut w, c as u32);
        }
        for (i, &s) in self.scores.iter().enumerate() {
            a.put(&mut w, 64 + i % CLASSES, 8, s as u8 as u32);
        }
        wide(&mut a, &mut w, tables.len() as u32);
        let mut last = 0;
        for (context, symbols) in tables {
            let gap = context - last;
            last = *context;
            for (k, shift) in [(6, 16), (7, 8), (8, 0)] {
                a.put(&mut w, k, 8, gap >> shift & 255);
            }
            let (mut f0, mut s0) = (31usize, 0usize);
            for (i, &(s, f)) in symbols.iter().enumerate() {
                a.put(&mut w, 9 + i.min(3), 1, 1);
                a.put(&mut w, 16 + f0 / 2, 5, f as u32);
                a.put(&mut w, 32 + s0 / 8, 8, s as u32);
                (f0, s0) = (f as usize, s as usize);
            }
            a.put(&mut w, 9 + symbols.len().min(3), 1, 0);
        }
        w.finish()
    }

    fn read(bytes: &[u8]) -> Result<(Model, Vec<Table>), DataError> {
        const BAD: DataError = DataError("bad lexicon model");
        let mut r = Reader::new(bytes);
        let mut a = Adaptive::new();
        fn wide(a: &mut Adaptive, r: &mut Reader) -> u32 {
            (0..3).fold(0, |v, k| v << 8 | a.get(r, k, 8))
        }
        let mut symbols = Vec::new();
        for _ in 0..a.get(&mut r, 3, 8) {
            let class = a.get(&mut r, 4, 2) as u8;
            let mut text = String::new();
            for _ in 0..a.get(&mut r, 5, 8) {
                text.push(char::from_u32(wide(&mut a, &mut r)).ok_or(BAD)?);
            }
            symbols.push(Symbol { text, class });
        }
        let n = a.get(&mut r, 3, 8) as usize;
        if symbols.is_empty() || n > LETTERS {
            return Err(BAD);
        }
        let mut letters = Vec::new();
        for _ in 0..n {
            letters.push(char::from_u32(wide(&mut a, &mut r)).ok_or(BAD)?);
        }
        let scores = (0..symbols.len() * CLASSES)
            .map(|i| a.get(&mut r, 64 + i % CLASSES, 8) as u8 as i8)
            .collect();
        let count = wide(&mut a, &mut r) as usize;
        // Every table takes more than a bit.
        if count > bytes.len() * 8 {
            return Err(BAD);
        }
        let mut tables: Vec<Table> = Vec::with_capacity(count);
        let mut last = 0u32;
        let mut cells = 0;
        for _ in 0..count {
            let gap = (6..9).fold(0, |v, k| v << 8 | a.get(&mut r, k, 8));
            last += gap;
            let mut t = Vec::new();
            let (mut f0, mut s0) = (31usize, 0usize);
            while a.get(&mut r, 9 + t.len().min(3), 1) == 1 {
                let f = a.get(&mut r, 16 + f0 / 2, 5) as u8;
                let s = a.get(&mut r, 32 + s0 / 8, 8) as u8;
                (f0, s0) = (f as usize, s as usize);
                t.push((s, f));
                if t.len() > 256 {
                    return Err(BAD);
                }
            }
            cells += t.len();
            if t.is_empty() || last > CONTEXT || cells > bytes.len() * 64 {
                return Err(BAD);
            }
            tables.push((last, t));
        }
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
    shared: Arc<(Model, Tables)>,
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
        if head[0] != VERSION {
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
        let (model, tables) = Model::read(&b[off + 16..supers])?;
        Ok(Lex3 {
            entries,
            block,
            blocks,
            supers,
            offsets,
            fences,
            stream,
            end,
            shared: Arc::new((model, Tables::new(&tables))),
        })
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

    fn decode<'a>(&'a self, part: &'a [u8]) -> Decode<'a> {
        Decode {
            tables: &self.shared.1,
            r: Reader::new(part),
        }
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
                code_letters(&mut self.decode(self.parts(b, i)?[0]), &mut k, 0, &[])?;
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
        let mut c = self.decode(part);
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
        let mut c = self.decode(part);
        let model = &self.shared.0;
        let (mut word, mut value) = (Word::with_capacity(32), Vec::with_capacity(32));
        for k in first..=hit {
            model.word(&keys[from(k)..ends[k]], &mut word)?;
            code_value(&mut c, model, &word, &[], &mut value)?;
        }
        out.clear();
        for &s in &value {
            out.push_str(&model.symbols[s as usize].text);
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
            let model = &self.shared.0;
            let (mut word, mut value, mut from) = (Word::new(), Vec::new(), 0);
            let mut c = self.decode(parts[1]);
            for (k, &end) in ends[..n].iter().enumerate() {
                if k == self.half() {
                    c = self.decode(parts[2]);
                }
                let key = &keys[from..end];
                from = end;
                model.word(key, &mut word)?;
                code_value(&mut c, model, &word, &[], &mut value)?;
                let text: String = value
                    .iter()
                    .map(|&s| model.symbols[s as usize].text.as_str())
                    .collect();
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

fn code_values<C: Coder>(
    c: &mut C,
    m: &Model,
    entries: &[(String, String)],
    values: &[Vec<u8>],
) -> Option<()> {
    let (mut word, mut out) = (Word::new(), Vec::new());
    for ((k, _), v) in entries.iter().zip(values) {
        m.word(k.as_bytes(), &mut word)?;
        code_value(c, m, &word, v, &mut out)?;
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
    let (model, values) = Model::learn(entries)?;
    if values.iter().any(|v| v.len() >= MAX_VALUE) {
        return None;
    }
    let blocks = || entries.chunks(block).zip(values.chunks(block));
    let mut count = Count::default();
    for (e, v) in blocks() {
        code_keys(&mut count, e)?;
        code_values(&mut count, &model, e, v)?;
    }
    let tables = count.tables();
    let image = model.write(&tables);
    let tables = Tables::new(&tables);
    let (mut supers, mut offsets, mut fences) = (Vec::new(), Vec::new(), Vec::new());
    let mut stream: Vec<u8> = Vec::new();
    let mut base = 0;
    for (i, (e, v)) in blocks().enumerate() {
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
        let first = part(&|c| code_values(c, &model, &e[..half], &v[..half]))?;
        let second = part(&|c| code_values(c, &model, &e[half..], &v[half..]))?;
        put_len(&mut stream, keys.len())?;
        put_len(&mut stream, first.len())?;
        for p in [keys, first, second] {
            stream.extend(p);
        }
    }
    let mut out = vec![VERSION, block as u8, 0, 0];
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
