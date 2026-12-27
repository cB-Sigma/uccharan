//! The Mandarin and Cantonese packs `cmn.ucd` and `yue.ucd` (see
//! `uccharan::zh::dict` for the format) from data/sources/<tag>: chars.tsv,
//! words.tsv and compat.tsv, written by tools/zh_lexicon.py and
//! tools/yue_lexicon.py, and for Mandarin kokoro.tsv (tools/zh_kokoro.py).

use std::collections::BTreeMap;
use std::path::Path;
use uccharan::data::Builder;

/// Words below this frequency are left out unless they have a reading of
/// their own (they hardly change the segmentation).
const MIN_FREQ: u64 = 4;

fn rows(path: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

struct Syllables {
    list: Vec<String>,
}

impl Syllables {
    fn id(&mut self, r: &str) -> u16 {
        let (syl, tone) = r.split_at(r.len() - 1);
        let tone: u16 = tone.parse().unwrap_or_else(|_| panic!("bad reading {r:?}"));
        let k = match self.list.iter().position(|s| s == syl) {
            Some(k) => k,
            None => {
                self.list.push(syl.to_string());
                self.list.len() - 1
            }
        };
        (k as u16) << 3 | tone
    }
}

/// `tag`: `cmn` or `yue`.
pub fn build(root: &Path, tag: &str) -> Vec<u8> {
    let dir = root.join("data/sources").join(tag);
    let chars = rows(&dir.join("chars.tsv"));
    let words = rows(&dir.join("words.tsv"));
    let compat = rows(&dir.join("compat.tsv"));
    // Syllables in sorted order, so that the table does not depend on the
    // order the readings are met in.
    let mut all: Vec<String> = Vec::new();
    let mut note = |r: &str| {
        let s = &r[..r.len() - 1];
        if !all.iter().any(|x| x == s) {
            all.push(s.to_string());
        }
    };
    for c in &chars {
        note(&c[1]);
        if c.len() > 2 && !c[2].is_empty() {
            note(&c[2]);
        }
    }
    for w in &words {
        if let Some(r) = w.get(2) {
            r.split(' ').for_each(&mut note);
        }
    }
    // Mandarin: the readings Kokoro's Chinese voices were trained on, where
    // they are not the pack's.
    let kokoro_path = dir.join("kokoro.tsv");
    let kokoro = if kokoro_path.exists() {
        rows(&kokoro_path)
    } else {
        Vec::new()
    };
    for w in &kokoro {
        w[1].split(' ').for_each(&mut note);
    }
    all.sort();
    let mut syl = Syllables { list: all };
    // ZHCH
    let mut ch: BTreeMap<u16, (u16, u16, u16)> = BTreeMap::new();
    for c in &chars {
        let k = c[0].chars().next().unwrap() as u32;
        if k > 0xffff {
            continue;
        }
        let alone = syl.id(&c[1]);
        let inside = match c.get(2) {
            Some(r) if !r.is_empty() => syl.id(r),
            _ => 0,
        };
        let simp = c.get(3).and_then(|s| s.chars().next()).map_or(0, |s| {
            if (s as u32) < 0x10000 {
                s as u32 as u16
            } else {
                0
            }
        });
        ch.insert(k as u16, (alone, inside, simp));
    }
    let mut zhch = Vec::new();
    zhch.extend((ch.len() as u32).to_le_bytes());
    for (k, (a, i, s)) in &ch {
        for v in [*k, *a, *i, *s] {
            zhch.extend(v.to_le_bytes());
        }
    }
    // ZHWD
    let total: u64 = words
        .iter()
        .map(|w| w[1].parse::<u64>().unwrap_or(0))
        .sum::<u64>()
        .max(1);
    let mut entries: Vec<(Vec<u16>, u8, Option<Vec<u16>>)> = Vec::new();
    for w in &words {
        let f: u64 = w[1].parse().unwrap_or(1);
        let reading = w.get(2).filter(|r| !r.is_empty());
        if f < MIN_FREQ && reading.is_none() {
            continue;
        }
        let cs: Vec<u32> = w[0].chars().map(|c| c as u32).collect();
        if cs.iter().any(|&c| c > 0xffff) || cs.len() > 32 {
            continue;
        }
        let cost = (-(f as f64 / total as f64).ln() * 10.0)
            .round()
            .clamp(0.0, 254.0) as u8;
        let r = reading.map(|r| r.split(' ').map(|x| syl.id(x)).collect::<Vec<u16>>());
        if r.as_ref().is_some_and(|r| r.len() != cs.len()) {
            panic!("words.tsv: {}: reading length", w[0]);
        }
        entries.push((cs.iter().map(|&c| c as u16).collect(), cost, r));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries.dedup_by(|b, a| a.0 == b.0);
    let mut groups: Vec<(u16, u32, u32)> = Vec::new();
    let mut skip: Vec<u32> = Vec::new();
    let mut body: Vec<u8> = Vec::new();
    let mut k = 0;
    while k < entries.len() {
        let first = entries[k].0[0];
        let mut e = k;
        while e < entries.len() && entries[e].0[0] == first {
            e += 1;
        }
        groups.push((first, skip.len() as u32, (e - k) as u32));
        for (j, (cs, cost, r)) in entries[k..e].iter().enumerate() {
            if j % 16 == 0 {
                skip.push(body.len() as u32);
            }
            let n = cs.len() - 1;
            body.push(n as u8 | if r.is_some() { 0x80 } else { 0 });
            body.push(*cost);
            for c in &cs[1..] {
                body.extend(c.to_le_bytes());
            }
            if let Some(r) = r {
                for x in r {
                    body.extend(x.to_le_bytes());
                }
            }
        }
        k = e;
    }
    let mut zhwd = Vec::new();
    zhwd.extend((groups.len() as u32).to_le_bytes());
    zhwd.extend((skip.len() as u32).to_le_bytes());
    for (f, s, n) in &groups {
        zhwd.extend(f.to_le_bytes());
        zhwd.extend(s.to_le_bytes());
        zhwd.extend(n.to_le_bytes());
    }
    for s in &skip {
        zhwd.extend(s.to_le_bytes());
    }
    zhwd.extend(body);
    // ZHKO
    let mut zhko = Vec::new();
    if !kokoro.is_empty() {
        let mut list: Vec<(Vec<u16>, Vec<u16>)> = Vec::new();
        for w in &kokoro {
            let cs: Vec<u32> = w[0].chars().map(|c| c as u32).collect();
            let r: Vec<u16> = w[1].split(' ').map(|x| syl.id(x)).collect();
            if cs.iter().any(|&c| c > 0xffff) || cs.len() > 32 {
                continue;
            }
            assert_eq!(r.len(), cs.len(), "kokoro.tsv: {}: reading length", w[0]);
            list.push((cs.iter().map(|&c| c as u16).collect(), r));
        }
        list.sort();
        list.dedup_by(|b, a| a.0 == b.0);
        let mut body: Vec<u8> = Vec::new();
        zhko.extend((list.len() as u32).to_le_bytes());
        for (cs, r) in &list {
            zhko.extend((body.len() as u32).to_le_bytes());
            body.push(cs.len() as u8);
            for v in cs.iter().chain(r) {
                body.extend(v.to_le_bytes());
            }
        }
        zhko.extend(body);
    }
    // ZHSY
    let mut zhsy = Vec::new();
    for s in &syl.list {
        assert!(s.len() <= 6, "syllable {s:?}");
        zhsy.extend(format!("{s:<6}").bytes());
    }
    let mut b = Builder::new();
    for row in &compat {
        b.entry(&row[0], &row[1]);
    }
    let source = if tag == "yue" {
        "rime-cantonese and rime-cantonese-upstream word, character and frequency lists \
         (CC BY 4.0); Unicode Han Database (Unicode License v3); hand-written readings; \
         compatible readings derived from running espeak-ng 1.52.0 on the characters and words"
    } else {
        "jieba dictionary (MIT); Unicode Han Database (Unicode License v3); AOSP PinyinIME \
         word list (Apache-2.0); hand-written readings; compatible readings derived from \
         running espeak-ng 1.52.0 on the characters and words; Kokoro readings derived from \
         running pypinyin 0.56.0 (MIT) on the words"
    };
    b.key_filter(10)
        .meta("lang", tag)
        .meta("source", source)
        .section(*b"ZHSY", zhsy)
        .section(*b"ZHCH", zhch)
        .section(*b"ZHWD", zhwd);
    if !zhko.is_empty() {
        b.section(*b"ZHKO", zhko);
    }
    b.build().expect("build zh pack")
}
