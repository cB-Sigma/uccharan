//! The Thai tables of the `th` pack (built by `tools/lexgen`, `th.rs`), and
//! word segmentation with them.
//!
//! Thai letters are stored one byte each, their code point minus U+0E00
//! (U+0E01–U+0E5B: 0x01–0x5B). All little-endian, used in place:
//!
//! * `THWD`: the segmentation dictionary. `u32 n`, then `(n + 1)` × `u32`
//!   offsets into the text (the last one its length), `n` × `u8` costs
//!   (−10 ln of the word's share of the Thai National Corpus, capped), then
//!   the words, sorted by their bytes.
//! * `THRD`: readings of words the spelling rules read wrongly. `u32 n`,
//!   then `(n + 1)` × `u32` offsets, then `n` lines `word\treading`, sorted
//!   by the word's bytes; the reading is a respelling in Thai letters with
//!   `-` between syllables.
//! * `THIX`: `0x60 × 0x60` × `[u32 first, u32 end]`, the range of the words
//!   of `THWD` that start with two given letters (the second 0 for a word of
//!   one letter).

use crate::data::Data;

fn u32_at(b: &[u8], at: usize) -> usize {
    b.get(at..at + 4)
        .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
}

/// The byte of a Thai character, or `None` outside the Thai letters.
pub fn byte(c: char) -> Option<u8> {
    let u = c as u32;
    (0x0e01..=0x0e5b).contains(&u).then(|| (u - 0x0e00) as u8)
}

/// The character of a byte.
pub fn char_of(b: u8) -> char {
    char::from_u32(0x0e00 + u32::from(b)).unwrap_or('?')
}

/// A sorted list of byte strings with offsets (THWD without its costs, THRD).
#[derive(Clone, Copy)]
struct List<'a> {
    n: usize,
    offs: &'a [u8],
    text: &'a [u8],
}

impl<'a> List<'a> {
    /// The list at the start of `b`, and the bytes after its offsets.
    fn parse(b: &'a [u8], extra_per_entry: usize) -> Option<(List<'a>, &'a [u8])> {
        let n = u32_at(b, 0);
        let offs = b.get(4..4 + 4 * (n + 1))?;
        let extra = b.get(4 + 4 * (n + 1)..4 + 4 * (n + 1) + n * extra_per_entry)?;
        let text = b.get(4 + 4 * (n + 1) + n * extra_per_entry..)?;
        Some((List { n, offs, text }, extra))
    }

    fn get(&self, k: usize) -> &'a [u8] {
        let (a, e) = (u32_at(self.offs, 4 * k), u32_at(self.offs, 4 * k + 4));
        self.text.get(a..e).unwrap_or(&[])
    }

    /// The first entry at or after `lo` whose first `depth` bytes are not
    /// below `key`'s (a lower bound inside a range sharing a prefix).
    fn lower(&self, mut lo: usize, mut hi: usize, key: &[u8]) -> usize {
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.get(mid) < key {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

/// The Thai tables of a loaded pack.
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    words: List<'a>,
    costs: &'a [u8],
    index: &'a [u8],
    readings: Option<List<'a>>,
}

/// A word of the dictionary starting at a position.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// Its length in letters.
    pub len: usize,
    /// −10 ln of its probability.
    pub cost: u8,
}

impl<'a> Tables<'a> {
    /// The tables of a `th` pack, or `None` when it has none.
    pub fn new(data: &'a Data) -> Option<Tables<'a>> {
        let (words, costs) = List::parse(data.section(b"THWD")?, 1)?;
        let readings = data
            .section(b"THRD")
            .and_then(|b| List::parse(b, 0))
            .map(|(l, _)| l);
        Some(Tables {
            words,
            costs,
            index: data.section(b"THIX")?,
            readings,
        })
    }

    /// Every dictionary word that starts at `text[i]`.
    pub fn words_at(&self, text: &[u8], i: usize, out: &mut Vec<Hit>) {
        out.clear();
        let Some(&first) = text.get(i) else {
            return;
        };
        let range = |second: u8| {
            let k = 8 * (first as usize * 0x60 + second as usize);
            (u32_at(self.index, k), u32_at(self.index, k + 4))
        };
        // A word of one letter.
        let (a, e) = range(0);
        if e > a && self.words.get(a) == [first] {
            out.push(Hit {
                len: 1,
                cost: self.costs.get(a).copied().unwrap_or(200),
            });
        }
        let Some(&second) = text.get(i + 1) else {
            return;
        };
        let (mut lo, mut hi) = range(second);
        if second as usize >= 0x60 || lo >= hi {
            return;
        }
        let mut end = i + 1;
        while end < text.len() && lo < hi {
            end += 1;
            let key = &text[i..end];
            // Entries with `key` as a prefix: [lower(key), lower(key + 0xff)).
            lo = self.words.lower(lo, hi, key);
            // The entries from `lo` on that start with `key`.
            let (mut a, mut b) = (lo, hi);
            while a < b {
                let mid = (a + b) / 2;
                if self.words.get(mid).starts_with(key) {
                    a = mid + 1;
                } else {
                    b = mid;
                }
            }
            hi = a;
            if lo < hi && self.words.get(lo) == key {
                out.push(Hit {
                    len: end - i,
                    cost: self.costs.get(lo).copied().unwrap_or(200),
                });
            }
        }
    }

    /// The respelling of a word the rules read wrongly.
    pub fn reading(&self, word: &[u8]) -> Option<&'a str> {
        let r = self.readings?;
        let mut key = word.to_vec();
        key.push(b'\t');
        let k = r.lower(0, r.n, &key);
        let line = r.get(k);
        let rest = line.strip_prefix(key.as_slice())?;
        std::str::from_utf8(rest).ok()
    }
}

/// Signs that never start a cluster of letters: vowels written after or
/// above and below the consonant, tone marks, the thanthakhat and others.
pub fn joins_previous(c: char) -> bool {
    matches!(
        c,
        '\u{0e30}'..='\u{0e3a}' | '\u{0e45}' | '\u{0e47}'..='\u{0e4e}'
    )
}

/// The vowels written before their consonant (เ แ โ ใ ไ).
pub fn preposed(c: char) -> bool {
    ('\u{0e40}'..='\u{0e44}').contains(&c)
}

/// The places a word may end inside a run of Thai letters: not before a
/// sign that belongs to the letter before it, not after a vowel written
/// before its consonant.
pub fn breaks(t: &[char]) -> Vec<bool> {
    let mut ok = vec![true; t.len() + 1];
    for i in 1..t.len() {
        ok[i] = !joins_previous(t[i]) && !preposed(t[i - 1]);
    }
    ok
}

/// Cost of a cluster of letters the dictionary does not know.
const UNKNOWN: u32 = 260;

/// The words of a run of Thai letters (without ๆ), found along the
/// cheapest path through the dictionary's words; letters it does not know
/// are kept together between known words.
pub fn segment(t: &[char], tables: &Tables) -> Vec<(usize, usize)> {
    let n = t.len();
    let bytes: Vec<u8> = t.iter().map(|&c| byte(c).unwrap_or(0)).collect();
    let ok = breaks(t);
    // best[i]: cost of t[i..] and the end of its first piece (and whether
    // that piece is a dictionary word).
    let mut best: Vec<(u32, usize, bool)> = vec![(u32::MAX, n, false); n + 1];
    best[n] = (0, n, true);
    let mut hits = Vec::new();
    for i in (0..n).rev() {
        if !ok[i] {
            continue;
        }
        tables.words_at(&bytes, i, &mut hits);
        for h in &hits {
            let e = i + h.len;
            if ok[e] && best[e].0 != u32::MAX {
                let c = best[e].0 + u32::from(h.cost) + 10;
                if c < best[i].0 {
                    best[i] = (c, e, true);
                }
            }
        }
        // An unknown cluster: up to the next place a word may start.
        let mut e = i + 1;
        while e < n && !ok[e] {
            e += 1;
        }
        if best[e].0 != u32::MAX {
            let c = best[e].0 + UNKNOWN;
            if c < best[i].0 {
                best[i] = (c, e, false);
            }
        }
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    let mut unknown_open = false;
    while i < n {
        let (_, e, known) = best[i];
        if !known && unknown_open {
            if let Some(last) = out.last_mut() {
                last.1 = e;
            }
        } else {
            out.push((i, e));
        }
        unknown_open = !known;
        i = e;
    }
    out
}
