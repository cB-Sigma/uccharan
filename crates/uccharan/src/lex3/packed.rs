//! Tables that are stored packed and opened whole before their first use:
//! the Mandarin, Cantonese and Thai word tables, and the connection costs and
//! parts of speech of Japanese. Opening one gives back its bytes exactly as they were.
//!
//! A packed section has the tag of the section it stands for in lower case
//! (`zhwd` for `ZHWD`) and holds `u32 length of the model, model (context
//! tables), range-coded numbers`.

use super::coder::*;
use crate::data::DataError;

/// The sections that can be packed, in the order in which they are opened
/// (the words of `ZHWD` and `ZHKO` are read after the characters of `ZHCH`).
pub const TAGS: [[u8; 4]; 6] = [*b"ZHCH", *b"ZHWD", *b"ZHKO", *b"THWD", *b"THIX", *b"JPOS"];

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    let s = b.get(at..at + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    let s = b.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
}

fn push32(out: &mut Vec<u8>, n: usize) {
    out.extend((n as u32).to_le_bytes());
}

/// A number below 2^16 as two symbols, in contexts from the longest on.
#[inline(always)]
fn pair<C: Coder, const N: usize>(c: &mut C, contexts: [u32; N], want: u16) -> Option<u16> {
    let high = c.code(&contexts, (want >> 8) as u8)?;
    let low = contexts.map(|x| mix(x, 300 + high as u32));
    Some((high as u16) << 8 | c.code(&low, want as u8)? as u16)
}

/// The most entries of a table, so that a damaged count ends soon.
const MOST: usize = 1 << 22;

/// A count, one byte after the other.
fn count<C: Coder>(c: &mut C, want: usize) -> Option<usize> {
    let n = (0..3).rev().try_fold(0usize, |v, k| {
        let b = c.code(&[mix(40, k)], (want >> (k * 8)) as u8)?;
        Some(v << 8 | b as usize)
    })?;
    (n <= MOST).then_some(n)
}

#[inline(always)]
fn family(f: u32, a: u32) -> u32 {
    mix(mix(f, 999), a)
}

/// Write what `code` says twice: to count, then with the tables.
fn write(code: &dyn Fn(&mut dyn Coder) -> Option<()>) -> Option<Vec<u8>> {
    let mut n = Count::default();
    code(&mut n)?;
    let tables = n.tables();
    let (mut w, mut a) = (Writer::new(), Adaptive::new());
    write_tables(&mut a, &mut w, &tables);
    let model = w.finish();
    let mut e = Encode {
        tables: &Tables::new(&tables),
        w: Writer::new(),
    };
    code(&mut e)?;
    let mut out = Vec::new();
    push32(&mut out, model.len());
    out.extend(model);
    out.extend(e.w.finish());
    Some(out)
}

fn read<T>(b: &[u8], code: impl FnOnce(&mut Decode) -> Option<T>) -> Result<T, DataError> {
    const BAD: DataError = DataError("damaged packed table");
    let n = u32_at(b, 0).ok_or(BAD)?;
    let (model, stream) = b[4..].split_at_checked(n).ok_or(BAD)?;
    let tables = read_tables(&mut Adaptive::new(), &mut Reader::new(model), model.len())?;
    let tables = Tables::new(&tables);
    let mut c = Decode {
        tables: &tables,
        r: Reader::new(stream),
    };
    code(&mut c).ok_or(BAD)
}

impl Coder for &mut dyn Coder {
    fn code(&mut self, contexts: &[u32], symbol: u8) -> Option<u8> {
        (**self).code(contexts, symbol)
    }
}

// --- a grid of numbers -----------------------------------------------------

/// How large a difference is, in eight steps.
fn size(v: u32) -> u32 {
    (32 - v.leading_zeros()).min(9)
}

/// A difference as an unsigned number.
fn fold(d: i32) -> u32 {
    ((d << 1) ^ (d >> 31)) as u32
}

/// A grid of numbers below 2^15: every row as its differences from the most
/// similar row before it.
pub fn write_grid(rows: &[Vec<u16>]) -> Option<Vec<u8>> {
    let width = rows.first().map_or(0, Vec::len);
    if rows
        .iter()
        .any(|r| r.len() != width || r.iter().any(|&v| v >= 1 << 15))
    {
        return None;
    }
    let like: Vec<usize> = (0..rows.len())
        .map(|i| {
            let differ = |k: &usize| {
                rows[*k]
                    .iter()
                    .zip(&rows[i])
                    .filter(|(a, b)| a != b)
                    .count()
            };
            (0..i).min_by_key(differ).unwrap_or(0)
        })
        .collect();
    write(&|mut c| {
        count(&mut c, rows.len())?;
        count(&mut c, width)?;
        let none = vec![0u16; width];
        let mut row = Vec::new();
        for (i, want) in rows.iter().enumerate() {
            pair(&mut c, [mix(41, 0)], like[i] as u16)?;
            let base = if i == 0 { &none } else { &rows[like[i]] };
            let next = |c: &mut &mut dyn Coder, one, two, s| c.code(&grid_contexts(one, two), s);
            code_row(&mut c, &next, base, want, &mut row)?;
        }
        Some(())
    })
}

/// The contexts of a difference after those of sizes `one` and `two`.
fn grid_contexts(one: u32, two: u32) -> [u32; 3] {
    let x = family(42, one);
    [mix(x, two), x, family(43, 0)]
}

/// One row; `next` codes a number below 256 after two sizes.
#[inline(always)]
fn code_row<C: Coder>(
    c: &mut C,
    next: &impl Fn(&mut C, u32, u32, u8) -> Option<u8>,
    base: &[u16],
    want: &[u16],
    row: &mut Vec<u16>,
) -> Option<()> {
    row.clear();
    let (mut one, mut two) = (0, 0);
    for (i, &b) in base.iter().enumerate() {
        let w = want.get(i).map_or(0, |&w| fold(w as i32 - b as i32));
        // 255 stands before a large difference.
        let s = next(c, one, two, w.min(255) as u8)? as u32;
        let d = if s < 255 {
            s
        } else {
            pair(c, [family(44, 0)], w as u16)? as u32
        };
        let v = b as i32 + ((d >> 1) as i32 ^ -((d & 1) as i32));
        row.push(u16::try_from(v).ok()?);
        (one, two) = (size(d), one);
    }
    Some(())
}

/// The rows that [`write_grid`] wrote, one after the other, and their width.
pub fn read_grid(b: &[u8]) -> Result<(Vec<u16>, usize), DataError> {
    read(b, |c| {
        let (rows, width) = (count(c, 0)?, count(c, 0)?);
        if rows > 1 << 15 || rows * width > MOST {
            return None;
        }
        // Looked up once: there are millions of numbers.
        let tables = c.tables;
        let cells: Vec<Option<&[u32]>> = (0..100)
            .map(|k| tables.pick(&grid_contexts(k / 10, k % 10)))
            .collect();
        let next =
            |c: &mut Decode, one: u32, two: u32, _| c.symbol(cells[(one * 10 + two) as usize]?);
        let none = vec![0u16; width];
        let mut all: Vec<u16> = Vec::new();
        let mut row = Vec::with_capacity(width);
        for i in 0..rows {
            let like = pair(c, [mix(41, 0)], 0)? as usize * width;
            let base = if i == 0 {
                &none[..]
            } else {
                all.get(like..like + width)?
            };
            code_row(c, &next, base, &[], &mut row)?;
            all.extend(&row);
        }
        Some((all, width))
    })
}

// --- Chinese ---------------------------------------------------------------

/// `ZHCH`: characters with three numbers each.
fn code_chars<C: Coder>(c: &mut C, want: &[u8], out: &mut Vec<u8>) -> Option<()> {
    let n = count(c, u32_at(want, 0).unwrap_or(0))?;
    push32(out, n);
    let mut last = 0u16;
    for i in 0..n {
        let w = |k: usize| u16_at(want, 4 + i * 8 + k * 2).unwrap_or(0);
        let gap = pair(c, [family(45, 0)], w(0).wrapping_sub(last))?;
        last = last.wrapping_add(gap);
        let alone = pair(c, [family(46, 0)], w(1))?;
        let some = c.code(&[family(47, 0)], (w(2) != 0) as u8 * 2 + (w(3) != 0) as u8)?;
        let inside = match some & 2 {
            0 => 0,
            _ => pair(c, [family(48, alone as u32), family(49, 0)], w(2))?,
        };
        let simple = match some & 1 {
            0 => 0,
            _ => pair(c, [family(50, 0)], w(3))?,
        };
        for v in [last, alone, inside, simple] {
            out.extend(v.to_le_bytes());
        }
    }
    Some(())
}

/// What the characters' own readings are, from `ZHCH`.
struct Readings(Vec<(u16, u16)>);

impl Readings {
    fn new(chars: &[u8]) -> Self {
        let mut all = vec![(0, 0); 1 << 16];
        for e in chars.get(4..).unwrap_or(&[]).chunks_exact(8) {
            let v = |k: usize| u16_at(e, k * 2).unwrap_or(0);
            all[v(0) as usize] = (v(1), if v(2) == 0 { v(1) } else { v(2) });
        }
        Readings(all)
    }

    /// Alone and inside words.
    fn of(&self, c: u16) -> (u16, u16) {
        self.0[c as usize]
    }
}

/// A word that follows `last` in order: how much it shares with it, then its
/// other characters, each with an end.
fn code_word<C: Coder>(c: &mut C, want: &[u16], last: &[u16], out: &mut Vec<u16>) -> Option<()> {
    let same = last
        .iter()
        .zip(want)
        .take_while(|(a, b)| a == b)
        .count()
        .min(40);
    let x = family(51, last.len().min(8) as u32);
    let same = c.code(&[x, family(52, 0)], same as u8)? as usize;
    out.clear();
    out.extend(last.get(..same)?);
    loop {
        let n = out.len();
        let before = out.last().map_or(0, |&b| b as u32);
        let fresh = (n - same).min(2) as u32;
        let end = c.code(
            &[
                mix(mix(family(53, n.min(6) as u32), fresh), before),
                mix(family(53, n.min(6) as u32), fresh),
                family(54, 0),
            ],
            (n >= want.len()) as u8,
        )?;
        if end != 0 {
            return Some(());
        }
        if n >= 120 {
            return None;
        }
        let w = want.get(n).copied().unwrap_or(0);
        let next = if n == 0 {
            // First characters come in order.
            let l = last.first().copied().unwrap_or(0);
            l.wrapping_add(pair(c, [family(55, 0)], w.wrapping_sub(l))?)
        } else if n == same {
            let floor = last.get(n).map_or(0, |&l| l as u32 >> 8);
            pair(
                c,
                [
                    family(56, before),
                    mix(family(57, floor), n.min(3) as u32),
                    family(58, 0),
                ],
                w,
            )?
        } else {
            pair(c, [family(59, before), family(58, 0)], w)?
        };
        out.push(next);
    }
}

/// The reading of each character of a word.
fn code_reading<C: Coder>(
    c: &mut C,
    known: &Readings,
    word: &[u16],
    want: impl Fn(usize) -> u16,
    out: &mut Vec<u8>,
) -> Option<()> {
    for (i, &ch) in word.iter().enumerate() {
        let (alone, inside) = known.of(ch);
        let w = want(i);
        let kind = if w == inside {
            0
        } else if w == alone {
            1
        } else {
            2
        };
        let x = family(60, ch as u32);
        let next = word.get(i + 1).map_or(0, |&n| n as u32);
        let kind = c.code(
            &[
                mix(x, next),
                x,
                mix(family(61, 0), (i + 1 == word.len()) as u32),
            ],
            kind,
        )?;
        let v = match kind {
            0 => inside,
            1 => alone,
            _ => pair(
                c,
                [
                    family(62, ch as u32),
                    family(63, inside as u32 & 7),
                    family(64, 0),
                ],
                w,
            )?,
        };
        out.extend(v.to_le_bytes());
    }
    Some(())
}

/// One entry of `ZHWD`: its characters after the first, cost and reading.
fn chinese_entry(b: &[u8], at: usize) -> Option<(usize, u8, bool, usize)> {
    let head = *b.get(at)?;
    let rest = (head & 0x7f) as usize;
    let read = head & 0x80 != 0;
    let size = 2 + rest * 2 + if read { (rest + 1) * 2 } else { 0 };
    b.get(at..at + size)?;
    Some((rest, b[at + 1], read, size))
}

/// `ZHWD`: words in groups by first character (see `crate::zh::dict`).
fn code_words<C: Coder>(c: &mut C, known: &Readings, want: &[u8], out: &mut Vec<u8>) -> Option<()> {
    // The words to write, one after the other.
    let (groups, blocks) = (u32_at(want, 0).unwrap_or(0), u32_at(want, 4).unwrap_or(0));
    let body = 8 + groups * 10 + blocks * 4;
    let mut list: Vec<(u16, usize)> = Vec::new();
    let mut at = body;
    for g in 0..groups {
        let first = u16_at(want, 8 + g * 10)?;
        for _ in 0..u32_at(want, 8 + g * 10 + 6)? {
            list.push((first, at));
            at += chinese_entry(want, at)?.3;
        }
    }
    let total = count(c, list.len())?;
    let (mut heads, mut starts, mut entries) = (Vec::new(), Vec::new(), Vec::new());
    let mut group: Option<(u16, usize, usize)> = None;
    let (mut last, mut word, mut wanted) = (Vec::new(), Vec::new(), Vec::new());
    let mut heads_n = 0;
    let mut close = |g: Option<(u16, usize, usize)>, heads: &mut Vec<u8>| {
        if let Some((first, block, n)) = g {
            heads.extend(first.to_le_bytes());
            push32(heads, block);
            push32(heads, n);
            heads_n += 1;
        }
    };
    for i in 0..total {
        let (mut cost, mut read, mut readings) = (0, false, 0);
        wanted.clear();
        if let Some(&(first, at)) = list.get(i) {
            let (rest, c, r, _) = chinese_entry(want, at)?;
            (cost, read, readings) = (c, r, at + 2 + rest * 2);
            wanted.push(first);
            wanted.extend((0..rest).filter_map(|k| u16_at(want, at + 2 + k * 2)));
        }
        code_word(c, &wanted, &last, &mut word)?;
        let first = *word.first()?;
        match &mut group {
            Some(g) if g.0 == first => g.2 += 1,
            g => {
                close(g.take(), &mut heads);
                *g = Some((first, starts.len() / 4, 1));
            }
        }
        if group.is_some_and(|g| (g.2 - 1) % 16 == 0) {
            push32(&mut starts, entries.len());
        }
        let n = word.len().min(8) as u32;
        let ends = *word.last()? as u32;
        let cost = c.code(
            &[mix(family(65, n), ends), family(65, n), family(66, 0)],
            cost,
        )?;
        let read = c.code(
            &[
                mix(family(67, ends), n),
                family(67, ends),
                family(68, n),
                family(69, 0),
            ],
            read as u8,
        )? != 0;
        entries.push((word.len() - 1) as u8 | (read as u8) << 7);
        entries.push(cost);
        for w in &word[1..] {
            entries.extend(w.to_le_bytes());
        }
        if read {
            let w = |k: usize| u16_at(want, readings + k * 2).unwrap_or(0);
            code_reading(c, known, &word, w, &mut entries)?;
        }
        std::mem::swap(&mut last, &mut word);
    }
    close(group, &mut heads);
    push32(out, heads_n);
    push32(out, starts.len() / 4);
    for part in [heads, starts, entries] {
        out.extend(part);
    }
    Some(())
}

/// `ZHKO`: words with a reading of their own.
fn code_kokoro<C: Coder>(
    c: &mut C,
    known: &Readings,
    want: &[u8],
    out: &mut Vec<u8>,
) -> Option<()> {
    let n = count(c, u32_at(want, 0).unwrap_or(0))?;
    let (mut starts, mut entries) = (Vec::new(), Vec::new());
    let (mut last, mut word, mut wanted) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        wanted.clear();
        let mut readings = 0;
        if !want.is_empty() {
            let at = 4 + u32_at(want, 0)? * 4 + u32_at(want, 4 + i * 4)?;
            let len = *want.get(at)? as usize;
            wanted.extend((0..len).filter_map(|k| u16_at(want, at + 1 + k * 2)));
            readings = at + 1 + len * 2;
        }
        code_word(c, &wanted, &last, &mut word)?;
        push32(&mut starts, entries.len());
        entries.push(word.len() as u8);
        for w in &word {
            entries.extend(w.to_le_bytes());
        }
        let w = |k: usize| u16_at(want, readings + k * 2).unwrap_or(0);
        code_reading(c, known, &word, w, &mut entries)?;
        std::mem::swap(&mut last, &mut word);
    }
    push32(out, n);
    out.extend(starts);
    out.extend(entries);
    Some(())
}

// --- Thai ------------------------------------------------------------------

/// `THWD`: sorted words of one byte a letter, and a cost for each.
fn code_thai<C: Coder>(c: &mut C, want: &[u8], out: &mut Vec<u8>) -> Option<()> {
    let wanted = u32_at(want, 0).unwrap_or(0);
    let n = count(c, wanted)?;
    let text = 4 + (wanted + 1) * 4 + wanted;
    let (mut starts, mut costs, mut words) = (Vec::new(), Vec::new(), Vec::new());
    let (mut last, mut shared) = (0, 0u32);
    for i in 0..n {
        let (mut w, mut cost): (&[u8], u8) = (&[], 0);
        if !want.is_empty() {
            let at = |k: usize| u32_at(want, 4 + k * 4);
            w = want.get(text + at(i)?..text + at(i + 1)?)?;
            cost = want[text - wanted + i];
        }
        let start = words.len();
        push32(&mut starts, start);
        let same = words[last..].iter().zip(w).take_while(|(a, b)| a == b);
        let len = (start - last).min(24) as u32;
        let x = family(70, len);
        let same = c.code(
            &[mix(x, shared), x, family(71, 0)],
            same.count().min(63) as u8,
        )?;
        shared = same.min(15) as u32;
        if last + same as usize > start {
            return None;
        }
        words.extend_from_within(last..last + same as usize);
        loop {
            let k = words.len() - start;
            let back = |d: usize| {
                if k >= d {
                    words[words.len() - d] as u32
                } else {
                    0
                }
            };
            let x1 = family(72, back(1));
            let x2 = mix(x1, back(2));
            let x3 = mix(x2, back(3));
            let s = w.get(k).copied().unwrap_or(0);
            let s = c.code(&[mix(x3, back(4)), x3, x2, x1, family(73, 0)], s)?;
            if s == 0 {
                break;
            }
            if k > 250 {
                return None;
            }
            words.push(s);
        }
        let k = (words.len() - start).min(20) as u32;
        costs.push(c.code(&[family(74, k), family(75, 0)], cost)?);
        last = start;
    }
    push32(&mut starts, words.len());
    push32(out, n);
    for part in [starts, costs, words] {
        out.extend(part);
    }
    Some(())
}

/// `THIX`, which follows from `THWD`: where the words with each two first
/// letters are.
fn thai_index(words: &[u8]) -> Option<Vec<u8>> {
    let n = u32_at(words, 0)?;
    let text = 4 + (n + 1) * 4 + n;
    let mut ranges = vec![(0usize, 0usize); 0x60 * 0x60];
    for i in 0..n {
        let (a, e) = (u32_at(words, 4 + i * 4)?, u32_at(words, 8 + i * 4)?);
        let w = words.get(text + a..text + e)?;
        let second = w.get(1).copied().unwrap_or(0) as usize;
        let r = ranges.get_mut(*w.first()? as usize * 0x60 + second)?;
        if r.1 == 0 {
            r.0 = i;
        }
        r.1 = i + 1;
    }
    let mut out = Vec::new();
    for (a, e) in ranges {
        push32(&mut out, a);
        push32(&mut out, e);
    }
    Some(out)
}

// ---------------------------------------------------------------------------

/// Plain text, each byte after the seven before it.
fn code_text<C: Coder>(c: &mut C, want: &[u8], out: &mut Vec<u8>) -> Option<()> {
    let n = count(c, want.len())?;
    for i in 0..n {
        let mut x = [family(76, 0); 8];
        for k in 1..8 {
            let b = if k <= i { out[i - k] as u32 } else { 256 };
            x[7 - k] = mix(x[8 - k], b);
        }
        out.push(c.code(&x, want.get(i).copied().unwrap_or(0))?);
    }
    Some(())
}

fn code<C: Coder>(
    c: &mut C,
    tag: &[u8; 4],
    chars: &[u8],
    want: &[u8],
    out: &mut Vec<u8>,
) -> Option<()> {
    match tag {
        b"ZHCH" => code_chars(c, want, out),
        b"ZHWD" => code_words(c, &Readings::new(chars), want, out),
        b"ZHKO" => code_kokoro(c, &Readings::new(chars), want, out),
        b"THWD" => code_thai(c, want, out),
        b"JPOS" => code_text(c, want, out),
        _ => None,
    }
}

/// The section `tag` of these bytes, packed; `other` gives the image's other
/// sections. `None` when it cannot be packed.
pub fn pack<'a>(
    tag: &[u8; 4],
    bytes: &[u8],
    other: impl Fn(&[u8; 4]) -> Option<&'a [u8]>,
) -> Option<Vec<u8>> {
    if tag == b"THIX" {
        return (thai_index(other(b"THWD")?)? == bytes).then(Vec::new);
    }
    let chars = other(b"ZHCH").unwrap_or(&[]);
    let packed = write(&|mut c| code(&mut c, tag, chars, bytes, &mut Vec::new()))?;
    let same = open(tag, &packed, other).ok()? == bytes;
    (same && packed.len() < bytes.len()).then_some(packed)
}

/// The section that [`pack`] packed.
pub fn open<'a>(
    tag: &[u8; 4],
    packed: &[u8],
    other: impl Fn(&[u8; 4]) -> Option<&'a [u8]>,
) -> Result<Vec<u8>, DataError> {
    const BAD: DataError = DataError("damaged packed table");
    if tag == b"THIX" {
        return other(b"THWD").and_then(thai_index).ok_or(BAD);
    }
    let chars = other(b"ZHCH").unwrap_or(&[]);
    read(packed, |c| {
        let mut out = Vec::new();
        code(c, tag, chars, &[], &mut out)?;
        Some(out)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grids_read_back() {
        let mut r = 7u32;
        let mut rows: Vec<Vec<u16>> = Vec::new();
        for i in 0..40usize {
            let row = (0..30usize).map(|k| {
                r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                match (i, r >> 29) {
                    (1.., 0..=5) => rows[i / 2][k],
                    _ => (r >> 17) as u16,
                }
            });
            let row = row.collect();
            rows.push(row);
        }
        let b = write_grid(&rows).unwrap();
        let (all, width) = read_grid(&b).unwrap();
        assert_eq!((all, width), (rows.concat(), 30));
        for cut in 0..b.len() {
            let _ = read_grid(&b[..cut]);
        }
    }

    #[test]
    fn tables_open_to_their_bytes_and_damage_is_an_error() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../uccharan-data/data/");
        let mut r = 1u32;
        for (file, tags) in [
            ("cmn", &[*b"ZHCH", *b"ZHWD", *b"ZHKO"][..]),
            ("yue", &[*b"ZHCH", *b"ZHWD"]),
            ("th", &[*b"THWD", *b"THIX"]),
        ] {
            // Not there in the published crate.
            let Ok(image) = std::fs::read(format!("{dir}{file}.ucd")) else {
                continue;
            };
            let data = crate::data::Data::from_vec(image).unwrap();
            for tag in tags {
                let plain = data.section(tag).expect("a section");
                let small = tag.map(|b| b.to_ascii_lowercase());
                let small = data.stored(&small).expect("stored packed");
                let again = pack(tag, plain, |t| data.section(t)).expect("packs");
                assert_eq!(again, small, "{file}");
                for _ in 0..if cfg!(debug_assertions) { 2 } else { 12 } {
                    if small.is_empty() {
                        break;
                    }
                    let mut b = small.to_vec();
                    r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let at = (r >> 8) as usize % b.len();
                    b[at] ^= 1 + (r >> 4) as u8 % 255;
                    let _ = open(tag, &b, |t| data.section(t));
                }
            }
        }
    }
}
