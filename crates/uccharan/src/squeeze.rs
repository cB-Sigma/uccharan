//! The compressed form of the built-in rule files: matches and literals
//! (LZ77) through an adaptive binary range coder. One walk, [`Model::token`],
//! serves the reader here and the writer in `tools/lexgen`, so the two cannot
//! disagree about the format.

/// Codes one binary decision with an adaptive probability, or raw bits.
pub trait Coder {
    /// `b` is the decision when writing; the decision read otherwise.
    fn bit(&mut self, p: &mut u16, b: u32) -> u32;
    /// `n` bits without a model.
    fn raw(&mut self, n: u32, v: u32) -> u32;
}

/// One step of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    /// A byte.
    Lit(u8),
    /// `len` bytes copied from `dist` bytes back.
    Copy {
        /// Length, from [`MIN`] to [`MAX`].
        len: u32,
        /// Distance, from 1.
        dist: u32,
    },
}

/// The shortest and the longest copy.
pub const MIN: u32 = 2;
/// See [`MIN`].
pub const MAX: u32 = MIN + 15 + 255;

const HALF: u16 = 1 << 15;

/// Everything the coder has learnt so far.
#[derive(Clone)]
pub struct Model {
    lit: Vec<u16>,
    kind: [u16; 4],
    rep: [u16; 2],
    which: [u16; 4],
    len: [[u16; 16 + 256 + 1]; 2],
    slot: [[u16; 32]; 4],
    low: [u16; 16],
    /// The last three distances, and whether the last tokens were copies.
    pub reps: [u32; 3],
    after: usize,
}

impl Default for Model {
    fn default() -> Self {
        Model {
            lit: vec![HALF; 256 * 256],
            kind: [HALF; 4],
            rep: [HALF; 2],
            which: [HALF; 4],
            len: [[HALF; 273]; 2],
            slot: [[HALF; 32]; 4],
            low: [HALF; 16],
            reps: [1, 2, 3],
            after: 0,
        }
    }
}

/// `bits` decisions, highest first, each with the ones before it as context.
fn tree<C: Coder>(c: &mut C, p: &mut [u16], bits: u32, v: u32) -> u32 {
    let mut m = 1usize;
    for i in (0..bits).rev() {
        m = m * 2 + c.bit(&mut p[m], v >> i & 1) as usize;
    }
    m as u32 - (1 << bits)
}

impl Model {
    /// What changes with each token besides the probabilities.
    pub fn state(&self) -> ([u32; 3], usize) {
        (self.reps, self.after)
    }

    /// Put [`Model::state`] back.
    pub fn set_state(&mut self, s: ([u32; 3], usize)) {
        (self.reps, self.after) = s;
    }

    /// Code one token after the byte `prev`; `t` is ignored when reading.
    pub fn token<C: Coder>(&mut self, c: &mut C, prev: u8, t: Token) -> Token {
        let (is, len, dist, lit) = match t {
            Token::Lit(b) => (0, MIN, 1, b),
            Token::Copy { len, dist } => (1, len, dist, 0),
        };
        if c.bit(&mut self.kind[self.after], is) == 0 {
            self.after = (self.after * 2) & 3;
            let at = prev as usize * 256;
            return Token::Lit(tree(c, &mut self.lit[at..at + 256], 8, lit as u32) as u8);
        }
        let known = self.reps.iter().position(|&r| r == dist);
        let old = c.bit(&mut self.rep[self.after & 1], known.is_some() as u32) as usize;
        self.after = (self.after * 2 + 1) & 3;
        // Length: 0-14 in four bits, or 15 and a byte.
        let p = &mut self.len[old];
        let l = len - MIN;
        let mut l = match tree(c, &mut p[..16], 4, l.min(15)) {
            15 => 15 + tree(c, &mut p[16..272], 8, l.saturating_sub(15)),
            short => short,
        };
        l += MIN;
        let d = if old == 1 {
            let k = known.unwrap_or(0) as u32;
            let i = if c.bit(&mut self.which[0], (k > 0) as u32) == 0 {
                0
            } else {
                1 + c.bit(&mut self.which[1], (k > 1) as u32) as usize
            };
            let d = self.reps[i];
            self.reps.copy_within(0..i, 1);
            d
        } else {
            // Distance: its number of bits, then the bits, the lowest four
            // of them with a model.
            let ctx = (l - MIN).min(3) as usize;
            let n = tree(c, &mut self.slot[ctx], 5, 31 - dist.leading_zeros());
            let mut d = 1u32;
            if n > 4 {
                d = d << (n - 4) | c.raw(n - 4, dist >> 4 & ((1 << (n - 4)) - 1));
                d = d << 4 | tree(c, &mut self.low, 4, dist & 15);
            } else {
                d = d << n | c.raw(n, dist & ((1 << n) - 1));
            }
            self.reps.copy_within(0..2, 1);
            d
        };
        self.reps[0] = d;
        Token::Copy { len: l, dist: d }
    }
}

/// How fast the probabilities move.
const RATE: u32 = 4;

/// Move `p` (the probability of 0, of 65536) after the decision `b`.
pub fn learn(p: &mut u16, b: u32) {
    if b == 0 {
        *p += (65535 - *p) >> RATE;
    } else {
        *p -= *p >> RATE;
    }
}

/// The share of `range` that stands for 0.
pub fn split(range: u32, p: u16) -> u32 {
    (range >> 16) * (p as u32).clamp(64, 65535 - 64)
}

/// Reads decisions from bytes.
pub struct Reader<'a> {
    b: &'a [u8],
    range: u32,
    code: u32,
}

impl<'a> Reader<'a> {
    /// Start at the first byte of `b`.
    pub fn new(b: &'a [u8]) -> Self {
        let mut r = Reader {
            b,
            range: u32::MAX,
            code: 0,
        };
        for _ in 0..4 {
            r.code = r.code << 8 | r.next();
        }
        r
    }

    fn next(&mut self) -> u32 {
        match self.b.split_first() {
            Some((&x, rest)) => {
                self.b = rest;
                x as u32
            }
            None => 0,
        }
    }

    fn settle(&mut self) {
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | self.next();
        }
    }
}

impl Coder for Reader<'_> {
    fn bit(&mut self, p: &mut u16, _: u32) -> u32 {
        let zero = split(self.range, *p);
        let b = (self.code >= zero) as u32;
        if b == 0 {
            self.range = zero;
        } else {
            self.code -= zero;
            self.range -= zero;
        }
        learn(p, b);
        self.settle();
        b
    }

    fn raw(&mut self, n: u32, _: u32) -> u32 {
        let mut v = 0;
        for _ in 0..n {
            self.range >>= 1;
            let b = (self.code >= self.range) as u32;
            self.code -= self.range * b;
            v = v << 1 | b;
            self.settle();
        }
        v
    }
}

/// Append `len` bytes of text read from `b` to `out`, which holds what came
/// before (copies may reach into it).
pub fn unpack(m: &mut Model, b: &[u8], out: &mut Vec<u8>, len: usize) {
    let mut r = Reader::new(b);
    let end = out.len() + len;
    out.reserve(len);
    while out.len() < end {
        let prev = out.last().copied().unwrap_or(0);
        match m.token(&mut r, prev, Token::Lit(0)) {
            Token::Lit(b) => out.push(b),
            Token::Copy { len, dist } => {
                for _ in 0..len {
                    // (A damaged file cannot reach before the text.)
                    let b = out.len().checked_sub(dist as usize).map_or(0, |i| out[i]);
                    out.push(b);
                }
            }
        }
    }
    out.truncate(end);
}
