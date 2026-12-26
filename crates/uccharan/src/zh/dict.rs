//! The Mandarin tables of the `cmn` pack (built by `tools/lexgen`, `zh.rs`).
//!
//! All little-endian, used in place:
//!
//! * `ZHSY`: the syllables without tone, six bytes each (padded with
//!   spaces); a reading is the number `8 × index + tone` (tone 1–5, 5 the
//!   neutral tone; the syllable `r` is the erhua suffix).
//! * `ZHCH`: `u32 n`, then `n` × `[u16 character, u16 reading alone,
//!   u16 reading inside words (0: the same), u16 simplified form (0: none)]`,
//!   sorted by character.
//! * `ZHWD`: the segmentation dictionary. `u32 groups, u32 blocks`, then
//!   `groups` × `[u16 first character, u32 first block, u32 entries]`
//!   sorted by character, `blocks` × `u32` byte offsets into the entries
//!   (every 16th entry of a group starts a block), then the entries, sorted
//!   by their characters: `u8 n | 0x80 (has a reading)`, `u8 cost`
//!   (−10 ln p), `n × u16` the characters after the first, and with the flag
//!   `(n + 1) × u16` readings.
//! * `ZHKO` (Mandarin, optional): the words and characters that misaki's
//!   Chinese front end reads differently, for the `kokoro` profile. `u32 n`,
//!   `n × u32` byte offsets into the entries, then the entries sorted by
//!   their characters: `u8 len`, `len × u16` characters, `len × u16` readings.

use crate::data::Data;

fn u16_at(b: &[u8], at: usize) -> u16 {
    b.get(at..at + 2)
        .map_or(0, |s| u16::from_le_bytes([s[0], s[1]]))
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4)
        .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// The Mandarin tables of a loaded pack.
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    syl: &'a str,
    chars: &'a [u8],
    words: &'a [u8],
    kokoro: &'a [u8],
    /// The compatible-mode readings (the pack's lexicon).
    pub data: &'a Data,
}

/// One dictionary word starting at a position.
#[derive(Clone, Copy, Debug)]
pub struct Hit<'a> {
    /// Number of characters.
    pub len: usize,
    /// −10 ln of its probability.
    pub cost: u8,
    /// Its readings (`len` × u16), when it has its own.
    pub reading: Option<&'a [u8]>,
}

impl<'a> Tables<'a> {
    /// The tables of a `cmn` pack, or `None` when it has none.
    pub fn new(data: &'a Data) -> Option<Tables<'a>> {
        let syl = std::str::from_utf8(data.section(b"ZHSY")?).ok()?;
        Some(Tables {
            syl,
            chars: data.section(b"ZHCH")?,
            words: data.section(b"ZHWD")?,
            kokoro: data.section(b"ZHKO").unwrap_or(&[]),
            data,
        })
    }

    /// The readings of a word (its characters in simplified form) in the
    /// `kokoro` profile, when they are not the pack's own: two bytes each.
    pub fn kokoro_reading(&self, word: &[u16]) -> Option<&'a [u8]> {
        let n = u32_at(self.kokoro, 0) as usize;
        let body = 4 + n * 4;
        let entry = |k: usize| -> (usize, usize) {
            let at = body + u32_at(self.kokoro, 4 + k * 4) as usize;
            (at + 1, self.kokoro.get(at).copied().unwrap_or(0) as usize)
        };
        let (mut lo, mut hi) = (0usize, n);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (at, len) = entry(mid);
            let key = (0..len).map(|i| u16_at(self.kokoro, at + i * 2));
            match key.cmp(word.iter().copied()) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    return self.kokoro.get(at + len * 2..at + len * 4);
                }
            }
        }
        None
    }

    /// The syllable (without tone) of a reading.
    pub fn syllable(&self, id: u16) -> &'a str {
        let k = (id >> 3) as usize * 6;
        self.syl.get(k..k + 6).unwrap_or("").trim_end()
    }

    /// The reading of a syllable and tone, if the pack has the syllable.
    pub fn reading_of(&self, syl: &str, tone: u8) -> Option<u16> {
        let k = (0..self.syl.len() / 6)
            .find(|&k| self.syl.get(k * 6..k * 6 + 6).map(str::trim_end) == Some(syl))?;
        Some((k as u16) << 3 | tone as u16)
    }

    fn char_entry(&self, c: char) -> Option<usize> {
        let c = c as u32;
        if c > 0xffff {
            return None;
        }
        let n = u32_at(self.chars, 0) as usize;
        let (mut lo, mut hi) = (0usize, n);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let v = u16_at(self.chars, 4 + mid * 8) as u32;
            if v < c {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        (lo < n && u16_at(self.chars, 4 + lo * 8) as u32 == c).then_some(4 + lo * 8)
    }

    /// The reading of a character standing alone and inside a word.
    pub fn char_readings(&self, c: char) -> Option<(u16, u16)> {
        let at = self.char_entry(c)?;
        let alone = u16_at(self.chars, at + 2);
        let inside = u16_at(self.chars, at + 4);
        Some((alone, if inside == 0 { alone } else { inside }))
    }

    /// The simplified form of a traditional character (the character itself
    /// otherwise).
    pub fn simplified(&self, c: char) -> char {
        self.char_entry(c)
            .map(|at| u16_at(self.chars, at + 6))
            .filter(|&s| s != 0)
            .and_then(|s| char::from_u32(s as u32))
            .unwrap_or(c)
    }

    fn group(&self, first: u16) -> Option<(usize, usize)> {
        let n = u32_at(self.words, 0) as usize;
        let (mut lo, mut hi) = (0usize, n);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if u16_at(self.words, 8 + mid * 10) < first {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo == n || u16_at(self.words, 8 + lo * 10) != first {
            return None;
        }
        let g = 8 + lo * 10;
        Some((
            u32_at(self.words, g + 2) as usize,
            u32_at(self.words, g + 6) as usize,
        ))
    }

    fn entries_start(&self) -> usize {
        let groups = u32_at(self.words, 0) as usize;
        let blocks = u32_at(self.words, 4) as usize;
        8 + groups * 10 + blocks * 4
    }

    fn block(&self, k: usize) -> usize {
        let groups = u32_at(self.words, 0) as usize;
        self.entries_start() + u32_at(self.words, 8 + groups * 10 + k * 4) as usize
    }

    /// Entry at byte offset `at`: (rest characters, cost, reading, next offset).
    fn entry(&self, at: usize) -> (&'a [u8], u8, Option<&'a [u8]>, usize) {
        let w = self.words;
        let head = w.get(at).copied().unwrap_or(0);
        let n = (head & 0x7f) as usize;
        let cost = w.get(at + 1).copied().unwrap_or(255);
        let rest = w.get(at + 2..at + 2 + 2 * n).unwrap_or(&[]);
        let mut next = at + 2 + 2 * n;
        let reading = if head & 0x80 != 0 {
            let r = w.get(next..next + 2 * (n + 1));
            next += 2 * (n + 1);
            r
        } else {
            None
        };
        (rest, cost, reading, next)
    }

    /// Every dictionary word that starts at `text[i]` (text in simplified
    /// characters), shortest first.
    pub fn words_at(&self, text: &[u16], i: usize, out: &mut Vec<Hit<'a>>) {
        out.clear();
        let Some((first_block, count)) = self.group(text[i]) else {
            return;
        };
        let blocks = count.div_ceil(16);
        let cmp = |rest: &[u8], target: &[u16]| -> std::cmp::Ordering {
            let a = rest
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]));
            a.cmp(target.iter().copied())
        };
        let starts_with = |rest: &[u8], target: &[u16]| -> bool {
            rest.len() >= 2 * target.len()
                && rest
                    .chunks_exact(2)
                    .zip(target)
                    .all(|(p, &t)| u16::from_le_bytes([p[0], p[1]]) == t)
        };
        let max = (text.len() - i).min(32);
        for len in 1..=max {
            let target = &text[i + 1..i + len];
            // The last block whose first entry is not after the target.
            let (mut lo, mut hi) = (0usize, blocks);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                let (rest, ..) = self.entry(self.block(first_block + mid));
                if cmp(rest, target) == std::cmp::Ordering::Greater {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            // Scan to the first entry not before the target.
            let mut at = self.block(first_block + lo);
            let mut left = count - lo * 16;
            let mut found = None;
            while left > 0 {
                let (rest, cost, reading, next) = self.entry(at);
                match cmp(rest, target) {
                    std::cmp::Ordering::Less => {
                        at = next;
                        left -= 1;
                    }
                    o => {
                        found = Some((o, rest, cost, reading));
                        break;
                    }
                }
            }
            let Some((o, rest, cost, reading)) = found else {
                break;
            };
            if o == std::cmp::Ordering::Equal {
                out.push(Hit { len, cost, reading });
            } else if !starts_with(rest, target) {
                break;
            }
        }
    }

    /// The compatible-mode reading of a character or word.
    pub fn compat(&self, key: &str, out: &mut String) -> bool {
        // Most keys tried are not words: the key filter answers first.
        self.data.may_have(key) && self.data.lookup(key, out)
    }
}

/// The reading `k` of a word's readings.
pub fn reading_at(r: &[u8], k: usize) -> u16 {
    u16_at(r, 2 * k)
}
