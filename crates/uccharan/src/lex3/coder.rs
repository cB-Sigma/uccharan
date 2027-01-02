//! The range coder and the context tables that the lexicon (`super`), the
//! Japanese words ([`super::words`]) and the packed tables ([`super::packed`])
//! are written with.

use crate::data::DataError;
use std::collections::{BTreeMap, HashMap};

/// Frequencies of a context add up to `1 << TOTAL`.
pub(super) const TOTAL: u32 = 15;
/// The low bits of a hash that name a context.
pub(super) const CONTEXT: u32 = 0xff_ffff;
/// The stored frequencies: about half an octave apart.
pub(super) const FREQ: [u32; 32] = [
    1, 2, 3, 4, 6, 8, 11, 16, 23, 32, 45, 64, 91, 128, 181, 256, 362, 512, 724, 1024, 1448, 2048,
    2896, 4096, 5793, 8192, 11585, 16384, 23170, 32768, 46341, 65535,
];

#[inline(always)]
pub(super) fn mix(a: u32, b: u32) -> u32 {
    let mut x = (a.rotate_left(5) ^ b.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0xc2b2_ae3d);
    x ^ (x >> 13)
}

// --- the range coder -------------------------------------------------------

pub(super) struct Writer {
    low: u64,
    range: u32,
    cache: u8,
    pending: usize,
    out: Vec<u8>,
}

impl Writer {
    pub(super) fn new() -> Self {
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
    pub(super) fn put(&mut self, start: u32, size: u32, bits: u32) {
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
    pub(super) fn finish(mut self) -> Vec<u8> {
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

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    range: u32,
    code: u32,
}

impl<'a> Reader<'a> {
    #[inline]
    pub(super) fn new(bytes: &'a [u8]) -> Self {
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
pub(super) struct Adaptive(Vec<u16>);

impl Adaptive {
    pub(super) fn new() -> Self {
        Adaptive(vec![1 << 11; 128 << 8])
    }

    /// A number below 2^24, such as a code point.
    pub(super) fn put_wide(&mut self, w: &mut Writer, v: u32) {
        for (k, shift) in [(0, 16), (1, 8), (2, 0)] {
            self.put(w, k, 8, v >> shift & 255);
        }
    }

    pub(super) fn get_wide(&mut self, r: &mut Reader) -> u32 {
        (0..3).fold(0, |v, k| v << 8 | self.get(r, k, 8))
    }

    fn learn(p: &mut u16, one: bool) {
        *p = if one {
            *p + ((4096 - *p) >> 4)
        } else {
            *p - (*p >> 4)
        }
        .clamp(32, 4064);
    }

    pub(super) fn put(&mut self, w: &mut Writer, context: usize, bits: u32, v: u32) {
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

    pub(super) fn get(&mut self, r: &mut Reader, context: usize, bits: u32) -> u32 {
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
pub(super) type Table = (u32, Vec<(u8, u8)>);

#[derive(Default)]
pub(super) struct Tables {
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

pub(super) const SEEN_WORDS: usize = 4096;

impl Tables {
    pub(super) fn new(tables: &[Table]) -> Self {
        Self::build(tables.len(), tables.iter().map(|t| (t.0, &t.1[..])))
    }

    /// The tables of `n` contexts, in order.
    fn build<'a>(n: usize, tables: impl Iterator<Item = (u32, &'a [(u8, u8)])>) -> Self {
        let mut t = Tables {
            slots: vec![(u32::MAX, 0); (n * 2).next_power_of_two()],
            seen: vec![0; SEEN_WORDS],
            ..Tables::default()
        };
        for (i, (context, symbols)) in tables.enumerate() {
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
            let mut at = t.slot(context);
            while t.slots[at].0 != u32::MAX {
                at = (at + 1) % t.slots.len();
            }
            t.slots[at] = (context, i as u32);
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
    pub(super) fn pick(&self, contexts: &[u32]) -> Option<&[u32]> {
        let t = contexts.iter().find_map(|c| self.find(c & CONTEXT))?;
        self.cells.get(self.starts[t] as usize..)
    }
}

/// One place where a symbol is counted, written or read; the contexts go
/// from the longest to the one that always has a table.
pub(super) trait Coder {
    fn code(&mut self, contexts: &[u32], symbol: u8) -> Option<u8>;
}

pub(super) struct Decode<'a> {
    pub(super) tables: &'a Tables,
    pub(super) r: Reader<'a>,
}

impl Decode<'_> {
    /// The next symbol, with the cells of a table on.
    #[inline(always)]
    pub(super) fn symbol(&mut self, cells: &[u32]) -> Option<u8> {
        let r = self.r.range >> TOTAL;
        let mut low = 0;
        for &cell in cells {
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

impl Coder for Decode<'_> {
    #[inline(always)]
    fn code(&mut self, contexts: &[u32], _: u8) -> Option<u8> {
        let cells = self.tables.pick(contexts)?;
        self.symbol(cells)
    }
}

pub(super) struct Encode<'a> {
    pub(super) tables: &'a Tables,
    pub(super) w: Writer,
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

pub(super) type Counts = BTreeMap<u8, u32>;

/// How often each symbol follows each chain of contexts.
#[derive(Default)]
pub(super) struct Count(HashMap<Vec<u32>, Counts>);

impl Coder for Count {
    fn code(&mut self, contexts: &[u32], symbol: u8) -> Option<u8> {
        let chain = contexts.iter().map(|c| c & CONTEXT).collect();
        *self.0.entry(chain).or_default().entry(symbol).or_insert(0) += 1;
        Some(symbol)
    }
}

pub(super) fn add(to: &mut Counts, from: &Counts) {
    for (s, n) in from {
        *to.entry(*s).or_insert(0) += n;
    }
}

/// The bits that `counts` take with the frequencies of `model`.
pub(super) fn bits(counts: &Counts, model: &Counts) -> f64 {
    let total: u32 = model.values().sum();
    counts
        .iter()
        .map(|(s, &n)| n as f64 * (total as f64 / model[s] as f64).log2())
        .sum()
}

impl Count {
    /// The tables that are worth their place: a context gets its own when
    /// that saves more than the table takes, else it uses the next shorter.
    pub(super) fn tables(&self) -> Vec<Table> {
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

/// The tables, as numbers that follow those before them.
pub(super) fn write_tables(a: &mut Adaptive, w: &mut Writer, tables: &[Table]) {
    a.put_wide(w, tables.len() as u32);
    let mut last = 0;
    for (context, symbols) in tables {
        let gap = context - last;
        last = *context;
        for (k, shift) in [(6, 16), (7, 8), (8, 0)] {
            a.put(w, k, 8, gap >> shift & 255);
        }
        let (mut f0, mut s0) = (31usize, 0usize);
        for (i, &(s, f)) in symbols.iter().enumerate() {
            a.put(w, 9 + i.min(3), 1, 1);
            a.put(w, 16 + f0 / 2, 5, f as u32);
            a.put(w, 32 + s0 / 8, 8, s as u32);
            (f0, s0) = (f as usize, s as usize);
        }
        a.put(w, 9 + symbols.len().min(3), 1, 0);
    }
}

/// The tables that [`write_tables`] wrote into a model of `size` bytes.
pub(super) fn read_tables(
    a: &mut Adaptive,
    r: &mut Reader,
    size: usize,
) -> Result<Vec<Table>, DataError> {
    const BAD: DataError = DataError("bad context tables");
    let count = a.get_wide(r) as usize;
    // Every table takes more than a bit.
    if count > size * 8 {
        return Err(BAD);
    }
    let mut tables: Vec<Table> = Vec::with_capacity(count);
    let mut last = 0u32;
    let mut cells = 0;
    for _ in 0..count {
        let gap = (6..9).fold(0, |v, k| v << 8 | a.get(r, k, 8));
        last += gap;
        let mut t = Vec::new();
        let (mut f0, mut s0) = (31usize, 0usize);
        while a.get(r, 9 + t.len().min(3), 1) == 1 {
            let f = a.get(r, 16 + f0 / 2, 5) as u8;
            let s = a.get(r, 32 + s0 / 8, 8) as u8;
            (f0, s0) = (f as usize, s as usize);
            t.push((s, f));
            if t.len() > 256 {
                return Err(BAD);
            }
        }
        cells += t.len();
        if t.is_empty() || last > CONTEXT || cells > size * 64 {
            return Err(BAD);
        }
        tables.push((last, t));
    }
    Ok(tables)
}

/// The contexts of the numbers of a model: a score of a letter class, how
/// many symbols a table has, a frequency after the one before it, and a
/// symbol after the one before it.
fn number_contexts(kind: u32, a: u32, b: u32) -> [u32; 3] {
    let x = mix(mix(90 + kind, 999), a);
    [mix(x, b), x, mix(90 + kind, 999)]
}

/// The scores and tables of a model, each number with the fixed frequencies
/// of its context: quicker to read than [`write_tables`], and as small.
pub(super) fn write_numbers(scores: &[i8], classes: usize, tables: &[Table]) -> Option<Vec<u8>> {
    let code = |c: &mut dyn Coder| -> Option<()> {
        for (i, &s) in scores.iter().enumerate() {
            c.code(&number_contexts(0, (i % classes) as u32, 0), s as u8)?;
        }
        for (_, cells) in tables {
            for part in [cells.len() >> 8, cells.len() & 255] {
                c.code(&number_contexts(1, 0, 0), part as u8)?;
            }
            let (mut f0, mut s0) = (31, 0);
            for (k, &(s, f)) in cells.iter().enumerate() {
                c.code(&number_contexts(2, f0, k.min(3) as u32), f)?;
                c.code(&number_contexts(3, s0 / 8, s0), s)?;
                (f0, s0) = (f as u32, s as u32);
            }
        }
        Some(())
    };
    let mut count = Count::default();
    code(&mut count)?;
    let own = count.tables();
    let (mut w, mut a) = (Writer::new(), Adaptive::new());
    write_tables(&mut a, &mut w, &own);
    let head = w.finish();
    let mut e = Encode {
        tables: &Tables::new(&own),
        w: Writer::new(),
    };
    code(&mut e)?;
    let mut out = Vec::new();
    for n in [head.len(), tables.len()] {
        out.extend((n as u32).to_le_bytes());
    }
    out.extend(head);
    let mut last = 0;
    for (context, _) in tables {
        let gap = context - last;
        last = *context;
        // The gaps are as good as random: plain bytes.
        out.extend((gap.min(0xffff) as u16).to_le_bytes());
        if gap >= 0xffff {
            out.extend(gap.to_le_bytes());
        }
    }
    out.extend(e.w.finish());
    Some(out)
}

/// What [`write_numbers`] wrote: `scores` scores, and the tables.
pub(super) fn read_numbers(b: &[u8], scores: usize, classes: usize) -> Option<(Vec<i8>, Tables)> {
    let u32_at = |at: usize| {
        let s = b.get(at..at + 4)?;
        Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    };
    let (head, count) = (u32_at(0)? as usize, u32_at(4)? as usize);
    let mut at = head.checked_add(8)?;
    let own = b.get(8..at)?;
    // Every table has a gap of two bytes.
    if count > b.len() {
        return None;
    }
    let own = read_tables(&mut Adaptive::new(), &mut Reader::new(own), head).ok()?;
    let own = Tables::new(&own);
    let mut contexts = Vec::with_capacity(count);
    let mut last = 0u32;
    for _ in 0..count {
        let s = b.get(at..at + 2)?;
        let mut gap = u16::from_le_bytes([s[0], s[1]]) as u32;
        at += 2;
        if gap == 0xffff {
            gap = u32_at(at)?;
            at += 4;
        }
        last = last.checked_add(gap).filter(|&c| c <= CONTEXT)?;
        contexts.push(last);
    }
    let mut c = Decode {
        tables: &own,
        r: Reader::new(&b[at..]),
    };
    let scores = (0..scores)
        .map(|i| Some(c.code(&number_contexts(0, (i % classes) as u32, 0), 0)? as i8))
        .collect::<Option<Vec<i8>>>()?;
    let mut cells: Vec<(u8, u8)> = Vec::new();
    let mut ends = Vec::with_capacity(count);
    for _ in 0..count {
        let high = c.code(&number_contexts(1, 0, 0), 0)? as usize;
        let n = high << 8 | c.code(&number_contexts(1, 0, 0), 0)? as usize;
        if !(1..=256).contains(&n) || cells.len() > b.len() * 64 {
            return None;
        }
        let (mut f0, mut s0) = (31, 0);
        for k in 0..n {
            let f = c.code(&number_contexts(2, f0, k.min(3) as u32), 0)?;
            let s = c.code(&number_contexts(3, s0 / 8, s0), 0)?;
            (f0, s0) = (f as u32, s as u32);
            cells.push((s, f));
        }
        ends.push(cells.len());
    }
    let starts = std::iter::once(0).chain(ends.iter().copied());
    let each = contexts
        .iter()
        .zip(starts.zip(&ends))
        .map(|(&c, (from, &to))| (c, &cells[from..to]));
    Some((scores, Tables::build(count, each)))
}
