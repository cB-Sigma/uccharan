//! Writes `crates/uccharan/src/texts.bin`: the rule files that are built into
//! the library, without their comments, compressed (see `uccharan::squeeze`
//! and `uccharan::texts`).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use uccharan::squeeze::{learn, split, unpack, Coder, Model, Token, MAX, MIN};

/// The files whose text every other file may copy from.
const BASE: &[&str] = &[
    "es.lang",
    "sk.lang",
    "de.lang",
    "ru.lang",
    "hi.txt",
    "bn.lang",
    "mr.lang",
    "ta.lang",
    "el.lang",
    "ord-es.txt",
    "ord-ru.txt",
    "sh.lang",
];

struct Writer {
    low: u64,
    range: u32,
    cache: u8,
    pending: u64,
    out: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Writer {
            low: 0,
            range: u32::MAX,
            cache: 0,
            pending: 0,
            out: Vec::new(),
        }
    }

    fn shift(&mut self) {
        if self.low < 0xff00_0000 || self.low > 0xffff_ffff {
            let carry = (self.low >> 32) as u8;
            if self.pending > 0 {
                self.out.push(self.cache.wrapping_add(carry));
                for _ in 1..self.pending {
                    self.out.push(0xffu8.wrapping_add(carry));
                }
            }
            self.pending = 0;
            self.cache = (self.low >> 24) as u8;
        }
        self.pending += 1;
        self.low = (self.low & 0x00ff_ffff) << 8;
    }

    fn settle(&mut self) {
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.shift();
        }
    }

    fn finish(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.shift();
        }
        // The reader takes missing bytes as zeros.
        while self.out.last() == Some(&0) {
            self.out.pop();
        }
        self.out
    }
}

impl Coder for Writer {
    fn bit(&mut self, p: &mut u16, b: u32) -> u32 {
        let zero = split(self.range, *p);
        if b == 0 {
            self.range = zero;
        } else {
            self.low += zero as u64;
            self.range -= zero;
        }
        learn(p, b);
        self.settle();
        b
    }

    fn raw(&mut self, n: u32, v: u32) -> u32 {
        for i in (0..n).rev() {
            self.range >>= 1;
            self.low += self.range as u64 * (v >> i & 1) as u64;
            self.settle();
        }
        v
    }
}

/// Adds up what a token would cost, in 1/256 bits, and learns nothing.
struct Price<'a>(u32, &'a [u32]);

impl Coder for Price<'_> {
    fn bit(&mut self, p: &mut u16, b: u32) -> u32 {
        let q = if b == 0 { *p as u32 } else { 65536 - *p as u32 };
        self.0 += self.1[(q >> 6) as usize];
        b
    }

    fn raw(&mut self, n: u32, v: u32) -> u32 {
        self.0 += n * 256;
        v
    }
}

/// The cheapest way to write `text[from..]` at the prices of `m`.
fn parse(
    m: &mut Model,
    start: ([u32; 3], usize),
    text: &[u8],
    from: usize,
    near: &[Vec<(u32, u32)>],
    logs: &[u32],
) -> Vec<Token> {
    let n = text.len() - from;
    #[derive(Clone, Copy)]
    struct At {
        cost: u32,
        step: Token,
        state: ([u32; 3], usize),
    }
    let mut best = vec![
        At {
            cost: u32::MAX,
            step: Token::Lit(0),
            state: start
        };
        n + 1
    ];
    best[0].cost = 0;
    for i in 0..n {
        let here = best[i];
        let pos = from + i;
        let prev = if pos == 0 { 0 } else { text[pos - 1] };
        let mut relax = |t: Token, len: usize, m: &mut Model| {
            m.set_state(here.state);
            let mut c = Price(here.cost, logs);
            m.token(&mut c, prev, t);
            if c.0 < best[i + len].cost {
                best[i + len] = At {
                    cost: c.0,
                    step: t,
                    state: m.state(),
                };
            }
        };
        relax(Token::Lit(text[pos]), 1, m);
        let room = (n - i).min(MAX as usize);
        for d in here.state.0 {
            if d as usize > pos {
                continue;
            }
            let l = (0..room)
                .take_while(|&k| text[pos + k] == text[pos + k - d as usize])
                .count();
            for len in MIN as usize..=l {
                relax(
                    Token::Copy {
                        len: len as u32,
                        dist: d,
                    },
                    len,
                    m,
                );
            }
        }
        let mut len = MIN as usize;
        for &(l, d) in &near[i] {
            while len <= (l as usize).min(room) {
                relax(
                    Token::Copy {
                        len: len as u32,
                        dist: d,
                    },
                    len,
                    m,
                );
                len += 1;
            }
        }
    }
    let mut out = Vec::new();
    let mut i = n;
    while i > 0 {
        let s = best[i].step;
        out.push(s);
        i -= match s {
            Token::Lit(_) => 1,
            Token::Copy { len, .. } => len as usize,
        };
    }
    out.reverse();
    out
}

/// For each position from `from`: the nearest copy of each greater length.
fn copies(text: &[u8], from: usize) -> Vec<Vec<(u32, u32)>> {
    let mut last: HashMap<[u8; 2], usize> = HashMap::new();
    let mut before = vec![usize::MAX; text.len()];
    let mut out = Vec::new();
    for i in 0..text.len() {
        let key = (i + 1 < text.len()).then(|| [text[i], text[i + 1]]);
        let mut j = key
            .and_then(|k| last.get(&k).copied())
            .unwrap_or(usize::MAX);
        before[i] = j;
        if i >= from {
            let (mut found, mut longest, mut tries) = (Vec::new(), 1usize, 0);
            let room = (text.len() - i).min(MAX as usize);
            while j != usize::MAX && tries < 6000 && longest < room {
                if text[j + longest] == text[i + longest] {
                    let l = (0..room)
                        .take_while(|&k| text[j + k] == text[i + k])
                        .count();
                    if l > longest {
                        longest = l;
                        found.push((l as u32, (i - j) as u32));
                    }
                }
                j = before[j];
                tries += 1;
            }
            out.push(found);
        }
        if let Some(k) = key {
            last.insert(k, i);
        }
    }
    out
}

/// `text` after `window`, written with a copy of `m`; also the model after it.
fn squeeze(m: &Model, window: &[u8], text: &[u8], logs: &[u32]) -> (Vec<u8>, Model) {
    let all = [window, text].concat();
    let near = copies(&all, window.len());
    let mut price = m.clone();
    let mut best: Option<(Vec<u8>, Model)> = None;
    for _ in 0..4 {
        let steps = parse(&mut price, m.state(), &all, window.len(), &near, logs);
        let (mut w, mut now, mut i) = (Writer::new(), m.clone(), window.len());
        for t in steps {
            now.token(&mut w, if i == 0 { 0 } else { all[i - 1] }, t);
            i += match t {
                Token::Lit(_) => 1,
                Token::Copy { len, .. } => len as usize,
            };
        }
        price = now.clone();
        let b = w.finish();
        if best.as_ref().is_none_or(|x| b.len() < x.0.len()) {
            best = Some((b, now));
        }
    }
    best.unwrap()
}

/// A rule file without its comments and empty lines.
fn bare(name: &str, text: &str) -> String {
    let mut out = String::new();
    for l in text.lines() {
        let mut l = l.trim_end();
        if l.trim_start().starts_with('#') {
            continue;
        }
        if name.ends_with(".lang") {
            // `; …` ends a line, `\;` does not.
            if let Some(i) = l
                .find(';')
                .filter(|&i| i == 0 || l.as_bytes()[i - 1] != b'\\')
            {
                l = l[..i].trim_end();
            }
        }
        if !l.is_empty() {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

fn shingles(b: &[u8]) -> HashSet<&[u8]> {
    b.windows(7).collect()
}

/// The archive of every rule file under `root`.
pub fn build(root: &Path) -> Vec<u8> {
    let krate = root.join("crates/uccharan");
    let mut files: Vec<(String, String)> = Vec::new();
    for dir in ["lang", "lang/numbers"] {
        for e in std::fs::read_dir(krate.join(dir)).unwrap() {
            let p = e.unwrap().path();
            if p.is_file() {
                files.push((
                    p.file_name().unwrap().to_str().unwrap().to_string(),
                    std::fs::read_to_string(&p).unwrap(),
                ));
            }
        }
    }
    for (name, p) in [
        ("ar-words.txt", "src/ar/words.txt"),
        ("arabic_names.txt", "src/en/arabic_names.txt"),
        ("horn_names.txt", "src/en/horn_names.txt"),
    ] {
        files.push((name.into(), std::fs::read_to_string(krate.join(p)).unwrap()));
    }
    files.sort();
    for (name, t) in &mut files {
        *t = bare(name, t);
    }
    // The cost of a decision of probability i/1024.
    let logs: Vec<u32> = (0..1025)
        .map(|i| (-(((i as f64) + 0.5) / 1024.0).min(1.0).log2() * 256.0) as u32)
        .collect();
    let text = |n: &str| files.iter().find(|f| f.0 == n).map_or("", |f| f.1.as_str());
    let base: String = BASE.iter().map(|n| text(n)).collect();
    let (base_packed, after) = squeeze(&Model::default(), b"", base.as_bytes(), &logs);
    let common = shingles(base.as_bytes());

    // A file may also copy from one other file, its parent, which has none.
    let sets: Vec<HashSet<&[u8]>> = files
        .iter()
        .map(|f| {
            shingles(f.1.as_bytes())
                .into_iter()
                .filter(|s| !common.contains(s))
                .collect()
        })
        .collect();
    let mut wish: Vec<(usize, usize, usize)> = Vec::new();
    for a in 0..files.len() {
        for b in 0..files.len() {
            let shared = sets[a].intersection(&sets[b]).count();
            if a != b && shared > 700 {
                wish.push((shared, a, b));
            }
        }
    }
    wish.sort_by(|x, y| y.cmp(x));
    let mut parent = vec![usize::MAX; files.len()];
    let mut is_parent = vec![false; files.len()];
    for (_, a, b) in wish {
        if parent[a] == usize::MAX && !is_parent[a] && parent[b] == usize::MAX {
            parent[a] = b;
            is_parent[b] = true;
        }
    }

    // Header: counts, then name, parent, length and packed length of each.
    let mut head = Vec::new();
    let mut body = base_packed.clone();
    head.extend((files.len() as u16).to_le_bytes());
    head.extend((base.len() as u32).to_le_bytes());
    head.extend((base_packed.len() as u32).to_le_bytes());
    let packed: Vec<Vec<u8>> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..files.len())
            .map(|i| {
                let (files, base, after, logs, up) = (&files, &base, &after, &logs, parent[i]);
                s.spawn(move || {
                    let mut window = base.clone();
                    if up != usize::MAX {
                        window.push_str(&files[up].1);
                    }
                    let b = squeeze(after, window.as_bytes(), files[i].1.as_bytes(), logs).0;
                    let mut back = window.clone().into_bytes();
                    unpack(&mut after.clone(), &b, &mut back, files[i].1.len());
                    assert!(
                        &back[window.len()..] == files[i].1.as_bytes(),
                        "{} does not come back",
                        files[i].0
                    );
                    b
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for (i, (name, t)) in files.iter().enumerate() {
        head.push(name.len() as u8);
        head.extend(name.as_bytes());
        head.push(if parent[i] == usize::MAX {
            255
        } else {
            parent[i] as u8
        });
        head.extend((t.len() as u16).to_le_bytes());
        head.extend((packed[i].len() as u16).to_le_bytes());
        assert!(t.len() < 65536 && files.len() < 255);
        body.extend(&packed[i]);
    }
    eprintln!(
        "rule files: {} in {} bytes, base {} -> {}, packed {}",
        files.len(),
        files.iter().map(|f| f.1.len()).sum::<usize>(),
        base.len(),
        base_packed.len(),
        head.len() + body.len()
    );
    [head, body].concat()
}
