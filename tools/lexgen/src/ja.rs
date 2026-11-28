//! The Japanese dictionary pack (`data/packs/ja.ucd`), built from the
//! Open JTalk dictionary (mecab-naist-jdic of Open JTalk 1.11: NAIST-jdic
//! with Open JTalk's pronunciation and accent fields; BSD-3-Clause).
//! `tools/ja_dict.py` downloads and checks the source and runs this.
//!
//! Sections (read by `uccharan::ja::dict`):
//!
//! * `LEX2` + `BLM1`: surface → entries joined by `|`. One entry is the
//!   context id (U+E000 + id), the word cost (U+F0000 + (cost + 32768) >>
//!   `cost-shift`), the accent type (U+E800 +
//!   type, absent when the dictionary has none), the accent chain rule
//!   (U+E900 + its index in `JCHN`), then the pronunciation in katakana. A
//!   pronunciation that ends in the katakana of the last *n* letters of the
//!   surface ends with U+EA00 + *n* instead of those letters.
//! * `JMAT`: the connection costs, a `LEX2` body of one entry per right
//!   context id (the id in four digits) whose value is one symbol per left
//!   id, U+10000 + cost / scale − minimum (`jmat-scale`, `jmat-min` in
//!   `META`).
//! * `JPOS`: `id<TAB>part of speech` per context id (`_left-id.def`).
//! * `JCHN`: the accent chain rules, one per line.
//! * `JUNK`: unknown-word entries, `category<TAB>id<TAB>cost` (`unk.def`),
//!   and the categories' `invoke group length` (`char.def`) as
//!   `category<TAB>invoke<TAB>group<TAB>length` lines starting with `@`.

use std::collections::BTreeMap;
use std::path::Path;
use uccharan::data::Builder;

/// Divisor of the connection costs.
const SCALE: i32 = 8;
/// Word costs are stored as (cost + 32768) >> COST_SHIFT, one symbol from COST.
const COST_SHIFT: u32 = 4;
const COST: u32 = 0xF0000;

fn kata(c: char) -> char {
    match c {
        'ぁ'..='ゖ' => char::from_u32(c as u32 + 0x60).unwrap_or(c),
        _ => c,
    }
}

/// Build the pack from an unpacked `mecab-naist-jdic` directory: (bytes, entries).
pub fn build(dir: &Path) -> (Vec<u8>, usize) {
    let read =
        |n: &str| std::fs::read_to_string(dir.join(n)).unwrap_or_else(|e| panic!("{}: {e}", n));
    // Preferred readings (data/sources/ja/prefer.tsv): (surface, pron).
    let prefer_text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sources/ja/prefer.tsv"),
    )
    .unwrap_or_default();
    let prefer: Vec<(&str, &str)> = prefer_text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .collect();
    // The cheapest cost per (surface, id), for the preferred readings.
    let mut cheapest: std::collections::HashMap<(String, String), i32> = Default::default();
    for file in ["naist-jdic.csv"] {
        for line in read(file).lines() {
            let f: Vec<&str> = line.split(',').collect();
            if f.len() == 15 && prefer.iter().any(|p| p.0 == f[0]) {
                let c: i32 = f[3].parse().unwrap_or(0);
                let e = cheapest
                    .entry((f[0].to_string(), f[1].to_string()))
                    .or_insert(c);
                *e = (*e).min(c);
            }
        }
    }
    let mut chains: Vec<String> = Vec::new();
    let mut by_surface: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut n = 0usize;
    // NAIST-jdic only: the UniDic-CSJ entries Open JTalk adds (302,000,
    // mostly rare inflected forms and names) made the pack 44 % larger and
    // did not change the readings of the Japanese dev set (kana error rate
    // 0.53 % either way).
    let files = ["naist-jdic.csv"];
    for file in files {
        for line in read(file).lines() {
            let f: Vec<&str> = line.split(',').collect();
            if f.len() != 15 || f[0].is_empty() {
                continue;
            }
            let surface = f[0];
            let id: u32 = f[1].parse().expect("id");
            let mut cost: i32 = f[3].parse().expect("cost");
            if prefer.iter().any(|p| p.0 == surface && p.1 == f[12]) {
                if let Some(&c) = cheapest.get(&(surface.to_string(), f[1].to_string())) {
                    cost = cost.min(c - 1);
                }
            }
            let mut v = String::new();
            v.push(char::from_u32(0xE000 + id).unwrap());
            v.push(char::from_u32(COST + ((cost + 32768) as u32 >> COST_SHIFT)).unwrap());
            if let Some((a, _)) = f[13].split_once('/') {
                if let Ok(a) = a.parse::<u32>() {
                    v.push(char::from_u32(0xE800 + a.min(255)).unwrap());
                }
            }
            let chain = f[14].to_string();
            let ci = match chains.iter().position(|c| *c == chain) {
                Some(i) => i,
                None => {
                    chains.push(chain);
                    chains.len() - 1
                }
            };
            v.push(char::from_u32(0xE900 + ci as u32).unwrap());
            let pron = if f[12] == "*" { "" } else { f[12] };
            let pc: Vec<char> = pron.chars().collect();
            let sc: Vec<char> = surface.chars().collect();
            // The longest kana tail of the surface that the pronunciation ends with.
            let mut tail = 0;
            while tail < sc.len()
                && tail < pc.len()
                && matches!(sc[sc.len() - 1 - tail], 'ぁ'..='ゖ' | 'ァ'..='ヺ')
                && kata(sc[sc.len() - 1 - tail]) == pc[pc.len() - 1 - tail]
            {
                tail += 1;
            }
            let tail = tail.min(255);
            v.extend(&pc[..pc.len() - tail]);
            if tail > 0 {
                v.push(char::from_u32(0xEA00 + tail as u32).unwrap());
            }
            if v.contains('|') {
                continue;
            }
            by_surface.entry(surface.to_string()).or_default().push(v);
            n += 1;
        }
    }
    let mut b = Builder::new();
    for (k, v) in &by_surface {
        if k.len() <= 255 {
            b.entry(k, &v.join("|"));
        }
    }
    b.block_size(8).key_filter(10);
    // Connection costs.
    let m = read("matrix.def");
    let mut lines = m.lines();
    let dims: Vec<usize> = lines
        .next()
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let (nr, nl) = (dims[0], dims[1]);
    let mut mat = vec![0i32; nr * nl];
    for l in lines {
        let p: Vec<i32> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
        if p.len() == 3 {
            mat[p[0] as usize * nl + p[1] as usize] = p[2];
        }
    }
    let q = |c: i32| (c as f64 / SCALE as f64).round() as i32;
    let min = mat.iter().map(|&c| q(c)).min().unwrap_or(0);
    let rows: Vec<(String, String)> = (0..nr)
        .map(|r| {
            let v: String = (0..nl)
                .map(|l| char::from_u32(0x10000 + (q(mat[r * nl + l]) - min) as u32).unwrap())
                .collect();
            (format!("{r:04}"), v)
        })
        .collect();
    let jmat = uccharan::lex2::encode(&rows, 4, |_| None).expect("matrix");
    b.section(*b"JMAT", jmat);
    // Parts of speech of the context ids.
    let mut pos = String::new();
    for l in read("_left-id.def").lines() {
        if let Some((id, p)) = l.split_once(' ') {
            pos.push_str(id);
            pos.push('\t');
            pos.push_str(p);
            pos.push('\n');
        }
    }
    b.section(*b"JPOS", pos.into_bytes());
    b.section(*b"JCHN", (chains.join("\n") + "\n").into_bytes());
    let mut unk = String::new();
    for l in read("char.def").lines() {
        let l = l.split('#').next().unwrap_or("");
        let p: Vec<&str> = l.split_whitespace().collect();
        if p.len() == 4 && !p[0].starts_with("0x") {
            unk.push_str(&format!("@{}\t{}\t{}\t{}\n", p[0], p[1], p[2], p[3]));
        }
    }
    for l in read("unk.def").lines() {
        let f: Vec<&str> = l.split(',').collect();
        if f.len() > 4 {
            unk.push_str(&format!("{}\t{}\t{}\n", f[0], f[1], f[3]));
        }
    }
    b.section(*b"JUNK", unk.into_bytes());
    b.meta("lang", "ja")
        .meta("kind", "morph")
        .meta("matrix", &format!("{nr} {nl}"))
        .meta("jmat-scale", &SCALE.to_string())
        .meta("jmat-min", &min.to_string())
        .meta("cost-shift", &COST_SHIFT.to_string())
        .meta(
            "source",
            "Open JTalk 1.11 dictionary (mecab-naist-jdic: NAIST-jdic 0.6.3b with Open JTalk's \
             pronunciation and accent fields)",
        )
        .meta(
            "license",
            "BSD-3-Clause (NAIST 2009; Nagoya Institute of Technology 2008-2016)",
        );
    (b.build().expect("ja pack"), n)
}
