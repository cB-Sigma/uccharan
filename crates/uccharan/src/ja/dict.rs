//! The Japanese dictionary (`ja` pack) and the morphological analyser: a
//! lattice of the dictionary words that start at each letter, with
//! MeCab-style unknown words, searched for the path of least word and
//! connection cost (Viterbi).
//!
//! The pack is built by `tools/lexgen` (`lexgen ja`) from the Open JTalk
//! dictionary; its sections are described in `tools/lexgen/src/ja.rs`.

use crate::data::Data;

/// The part of speech of a context id: the dictionary's first two levels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    /// 名詞, 動詞, 助詞 …
    pub major: String,
    /// The second level (数, 接尾, 非自立 …; `*` when not given).
    pub sub: String,
}

/// One word of the analysis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Morph {
    /// The text of the word.
    pub surface: String,
    /// Its context id (part of speech).
    pub id: u16,
    /// Its pronunciation in katakana (long vowels written ー, particles as
    /// said: ワ, エ, オ). Empty for a symbol or an unknown kanji word.
    pub pron: String,
    /// Accent type: the mora after which the pitch falls (0: none).
    pub acc: Option<u8>,
    /// Accent chain rule (Open JTalk notation: C1 … C5, F1 … F5, P1 …,
    /// optionally per part of speech of the word before).
    pub chain: String,
    /// Not in the dictionary.
    pub unknown: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cat {
    Default,
    Space,
    Kanji,
    Symbol,
    Numeric,
    Alpha,
    Hiragana,
    Katakana,
    KanjiNumeric,
    Greek,
    Cyrillic,
}

const CATS: [(&str, Cat); 11] = [
    ("DEFAULT", Cat::Default),
    ("SPACE", Cat::Space),
    ("KANJI", Cat::Kanji),
    ("SYMBOL", Cat::Symbol),
    ("NUMERIC", Cat::Numeric),
    ("ALPHA", Cat::Alpha),
    ("HIRAGANA", Cat::Hiragana),
    ("KATAKANA", Cat::Katakana),
    ("KANJINUMERIC", Cat::KanjiNumeric),
    ("GREEK", Cat::Greek),
    ("CYRILLIC", Cat::Cyrillic),
];

/// The character class of a letter (MeCab's `char.def` of the dictionary).
fn cat(c: char) -> Cat {
    match c {
        '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九' | '十' | '百' | '千'
        | '万' | '億' | '兆' => Cat::KanjiNumeric,
        '\u{3041}'..='\u{309f}' => Cat::Hiragana,
        '\u{30a1}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}' => {
            Cat::Katakana
        }
        '\u{2e80}'..='\u{2fdf}'
        | '\u{3005}'
        | '\u{3007}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}' => Cat::Kanji,
        '0'..='9' | '０'..='９' => Cat::Numeric,
        'a'..='z' | 'A'..='Z' | 'ａ'..='ｚ' | 'Ａ'..='Ｚ' | '\u{c0}'..='\u{24f}' => Cat::Alpha,
        '\u{370}'..='\u{3ff}' => Cat::Greek,
        '\u{400}'..='\u{52f}' => Cat::Cyrillic,
        ' ' | '\t' | '\n' | '\r' => Cat::Space,
        c if c.is_alphanumeric() => Cat::Default,
        _ => Cat::Symbol,
    }
}

/// Katakana of a hiragana letter (other letters unchanged).
pub fn kata(c: char) -> char {
    match c {
        'ぁ'..='ゖ' | 'ゝ' | 'ゞ' => char::from_u32(c as u32 + 0x60).unwrap_or(c),
        _ => c,
    }
}

/// The analyser's tables, read from the pack once.
#[derive(Debug)]
pub struct Dict {
    nl: usize,
    nr: usize,
    /// Connection cost / scale, right id of the left word × left id of the right word.
    mat: Vec<i16>,
    scale: i32,
    cost_shift: u32,
    pos: Vec<Pos>,
    chains: Vec<String>,
    /// Per class: invoke, group, length, and its unknown-word entries (id, cost).
    unk: Vec<UnkClass>,
}

/// A character class for unknown words: the class, whether it always
/// makes unknown words (invoke), whether a run of it is one word (group),
/// the lengths of the shorter words it makes, and its entries (id, cost).
type UnkClass = (Cat, bool, bool, usize, Vec<(u16, i32)>);

/// The longest dictionary word looked for, in letters.
const MAX_WORD: usize = 16;

struct Node {
    start: usize,
    end: usize,
    id: u16,
    cost: i32,
    best: i64,
    prev: usize,
    /// Index into `entries` (dictionary words) or `usize::MAX` (unknown).
    entry: usize,
}

struct Entry {
    pron: String,
    acc: Option<u8>,
    chain: u16,
}

impl Dict {
    /// Read the tables of a `ja` pack.
    pub fn new(data: &Data) -> Result<Dict, String> {
        let meta_num = |k: &str| -> Result<i64, String> {
            data.meta(k)
                .and_then(|v| v.parse().ok())
                .ok_or_else(|| format!("ja pack: no {k}"))
        };
        let dims = data.meta("matrix").ok_or("ja pack: no matrix")?;
        let (nr, nl) = dims
            .split_once(' ')
            .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)))
            .ok_or("ja pack: bad matrix size")?;
        let scale = meta_num("jmat-scale")? as i32;
        let min = meta_num("jmat-min")? as i32;
        let cost_shift = meta_num("cost-shift")? as u32;
        let mut mat = vec![0i16; nr * nl];
        if let Some(grid) = data.stored(b"jmat") {
            let (costs, width) = crate::lex3::packed::read_grid(grid).map_err(|e| e.to_string())?;
            if width != nl || costs.len() != mat.len() {
                return Err("ja pack: bad matrix size".into());
            }
            for (m, c) in mat.iter_mut().zip(costs) {
                *m = (c as i32 + min) as i16;
            }
        } else {
            let jmat = data.section(b"JMAT").ok_or("ja pack: no JMAT")?;
            let lex = crate::lex2::Lex2::parse(jmat, 0, jmat.len()).map_err(|e| e.to_string())?;
            let mut row = String::new();
            for r in 0..nr {
                if !lex.lookup(jmat, &format!("{r:04}"), &mut row, |_| String::new()) {
                    return Err(format!("ja pack: matrix row {r} missing"));
                }
                for (l, c) in row.chars().take(nl).enumerate() {
                    mat[r * nl + l] = (c as i32 - 0x10000 + min) as i16;
                }
            }
        }
        let text = |tag: &[u8; 4]| -> Result<&str, String> {
            let b = data.section(tag).ok_or("ja pack: missing section")?;
            std::str::from_utf8(b).map_err(|e| e.to_string())
        };
        let mut pos: Vec<Pos> = Vec::new();
        for line in text(b"JPOS")?.lines() {
            let Some((id, p)) = line.split_once('\t') else {
                continue;
            };
            let id: usize = id.parse().map_err(|_| "ja pack: bad JPOS")?;
            let mut f = p.split(',');
            if pos.len() <= id {
                pos.resize(id + 1, Pos::default());
            }
            pos[id] = Pos {
                major: f.next().unwrap_or("*").into(),
                sub: f.next().unwrap_or("*").into(),
            };
        }
        let chains = text(b"JCHN")?.lines().map(str::to_string).collect();
        let mut unk: Vec<UnkClass> = Vec::new();
        for line in text(b"JUNK")?.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if let Some(name) = f[0].strip_prefix('@') {
                if let (Some(&(_, c)), 4) = (CATS.iter().find(|x| x.0 == name), f.len()) {
                    unk.push((
                        c,
                        f[1] == "1",
                        f[2] == "1",
                        f[3].parse().unwrap_or(0),
                        Vec::new(),
                    ));
                }
            } else if f.len() == 3 {
                if let Some(&(_, c)) = CATS.iter().find(|x| x.0 == f[0]) {
                    if let Some(u) = unk.iter_mut().find(|u| u.0 == c) {
                        u.4.push((f[1].parse().unwrap_or(0), f[2].parse().unwrap_or(0)));
                    }
                }
            }
        }
        Ok(Dict {
            nl,
            nr,
            mat,
            scale,
            cost_shift,
            pos,
            chains,
            unk,
        })
    }

    /// The part of speech of a context id.
    pub fn pos(&self, id: u16) -> &Pos {
        static NONE: Pos = Pos {
            major: String::new(),
            sub: String::new(),
        };
        self.pos.get(id as usize).unwrap_or(&NONE)
    }

    fn conn(&self, right: u16, left: u16) -> i64 {
        let (r, l) = (right as usize, left as usize);
        if r >= self.nr || l >= self.nl {
            return 0;
        }
        self.mat[r * self.nl + l] as i64 * self.scale as i64
    }

    /// Decode the entries of a surface.
    fn entries(&self, value: &str, surface: &str, out: &mut Vec<(u16, i32, Entry)>) {
        for part in value.split('|') {
            let mut cs = part.chars();
            let (Some(id), Some(cost)) = (cs.next(), cs.next()) else {
                continue;
            };
            let id = (id as u32).wrapping_sub(0xE000) as u16;
            let cost = ((cost as u32 - 0xF0000) << self.cost_shift) as i32 - 32768
                + (1 << self.cost_shift) / 2;
            let mut acc = None;
            let mut chain = 0u16;
            let mut pron = String::with_capacity(part.len());
            for c in cs {
                match c as u32 {
                    0xE800..=0xE8FF => acc = Some((c as u32 - 0xE800) as u8),
                    0xE900..=0xE9FF => chain = (c as u32 - 0xE900) as u16,
                    0xEA00..=0xEAFF => {
                        let n = (c as u32 - 0xEA00) as usize;
                        let k = surface.chars().count();
                        pron.extend(surface.chars().skip(k.saturating_sub(n)).map(kata));
                    }
                    _ => pron.push(c),
                }
            }
            out.push((id, cost, Entry { pron, acc, chain }));
        }
    }

    /// The pronunciation of a lone kanji (the cheapest entry that has one).
    pub fn kanji_reading(&self, data: &Data, c: char) -> Option<String> {
        let mut v = String::new();
        let key = c.to_string();
        if !data.lookup(&key, &mut v) {
            return None;
        }
        let mut es = Vec::new();
        self.entries(&v, &key, &mut es);
        es.into_iter()
            .filter(|e| !e.2.pron.is_empty())
            .min_by_key(|e| e.1)
            .map(|e| e.2.pron)
    }

    /// Split a run of Japanese text into words with their readings.
    pub fn analyse(&self, data: &Data, text: &str) -> Vec<Morph> {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let n = chars.len();
        if n == 0 {
            return Vec::new();
        }
        let byte = |i: usize| if i == n { text.len() } else { chars[i].0 };
        let mut nodes: Vec<Node> = Vec::new();
        let mut entries: Vec<Entry> = Vec::new();
        let mut ends: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        let mut value = String::new();
        let mut found: Vec<(u16, i32, Entry)> = Vec::new();
        for i in 0..n {
            if i > 0 && ends[i].is_empty() {
                continue;
            }
            let first = nodes.len();
            let mut any = false;
            for len in 1..=MAX_WORD.min(n - i) {
                let key = &text[byte(i)..byte(i + len)];
                // The key filter first: most of these strings are not words.
                if !data.may_have(key) || !data.lookup(key, &mut value) {
                    continue;
                }
                found.clear();
                self.entries(&value, key, &mut found);
                for (id, cost, e) in found.drain(..) {
                    any = true;
                    nodes.push(Node {
                        start: i,
                        end: i + len,
                        id,
                        cost,
                        best: 0,
                        prev: usize::MAX,
                        entry: entries.len(),
                    });
                    entries.push(e);
                }
            }
            // Unknown words (MeCab: when the class asks for them, or when no
            // dictionary word starts here).
            let c = cat(chars[i].1);
            let u = self
                .unk
                .iter()
                .find(|u| u.0 == c)
                .or_else(|| self.unk.iter().find(|u| u.0 == Cat::Default));
            if let Some(u) = u.filter(|u| u.1 || !any) {
                let same = |x: char| {
                    let k = cat(x);
                    k == c || (c == Cat::Kanji && k == Cat::KanjiNumeric)
                };
                let run = chars[i..].iter().take_while(|x| same(x.1)).count().max(1);
                let mut lens: Vec<usize> = (1..=u.3.min(run)).collect();
                if (u.2 || lens.is_empty()) && !lens.contains(&run) {
                    lens.push(if u.2 { run } else { 1 });
                }
                for len in lens {
                    for &(id, cost) in &u.4 {
                        nodes.push(Node {
                            start: i,
                            end: i + len,
                            id,
                            cost,
                            best: 0,
                            prev: usize::MAX,
                            entry: usize::MAX,
                        });
                    }
                }
            }
            // Nodes are made per start position, so a node's predecessors
            // are all scored when it is.
            self.score(&mut nodes, &ends, first);
            for k in first..nodes.len() {
                ends[nodes[k].end].push(k);
            }
        }
        // End of the run.
        let mut best = i64::MAX;
        let mut last = usize::MAX;
        for &k in &ends[n] {
            let c = nodes[k].best + self.conn(nodes[k].id, 0);
            if c < best {
                best = c;
                last = k;
            }
        }
        let mut path = Vec::new();
        while last != usize::MAX {
            path.push(last);
            last = nodes[last].prev;
        }
        path.reverse();
        path.into_iter()
            .map(|k| {
                let nd = &nodes[k];
                let surface = text[byte(nd.start)..byte(nd.end)].to_string();
                match entries.get(nd.entry) {
                    Some(e) => Morph {
                        pron: e.pron.clone(),
                        acc: e.acc,
                        chain: self
                            .chains
                            .get(e.chain as usize)
                            .cloned()
                            .unwrap_or_default(),
                        id: nd.id,
                        surface,
                        unknown: false,
                    },
                    None => {
                        let pron = if surface
                            .chars()
                            .all(|c| matches!(cat(c), Cat::Hiragana | Cat::Katakana))
                        {
                            surface.chars().map(kata).collect()
                        } else {
                            String::new()
                        };
                        Morph {
                            pron,
                            acc: None,
                            chain: String::new(),
                            id: nd.id,
                            surface,
                            unknown: true,
                        }
                    }
                }
            })
            .collect()
    }

    fn score(&self, nodes: &mut [Node], ends: &[Vec<usize>], first: usize) {
        for k in first..nodes.len() {
            let start = nodes[k].start;
            let (mut best, mut prev) = (i64::MAX, usize::MAX);
            if start == 0 {
                best = self.conn(0, nodes[k].id);
            } else {
                for &p in &ends[start] {
                    let c = nodes[p].best + self.conn(nodes[p].id, nodes[k].id);
                    if c < best {
                        best = c;
                        prev = p;
                    }
                }
            }
            nodes[k].best = best.saturating_add(nodes[k].cost as i64);
            nodes[k].prev = prev;
        }
    }
}
