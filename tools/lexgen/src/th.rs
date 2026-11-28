//! The Thai pack `th.ucd` (see `uccharan::th::dict` for the format) from
//! data/sources/th: words.tsv (tools/th_lexicon.py) and lexicon.tsv (the
//! respellings written for uccharan).

use std::path::Path;
use uccharan::data::Builder;

fn rows(path: &Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// The pack's bytes of a word (Thai letters only).
fn bytes(w: &str) -> Option<Vec<u8>> {
    w.chars().map(uccharan::th::dict::byte).collect()
}

/// `u32 n`, `(n + 1)` offsets, the extra bytes, then the texts.
fn list(items: &[(Vec<u8>, u8)], extra: bool) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend((items.len() as u32).to_le_bytes());
    let mut off = 0u32;
    for (t, _) in items {
        out.extend(off.to_le_bytes());
        off += t.len() as u32;
    }
    out.extend(off.to_le_bytes());
    if extra {
        out.extend(items.iter().map(|x| x.1));
    }
    for (t, _) in items {
        out.extend(t);
    }
    out
}

pub fn build(root: &Path) -> Vec<u8> {
    let dir = root.join("data/sources/th");
    let text = std::fs::read_to_string(dir.join("words.tsv")).expect("words.tsv");
    let total: f64 = text
        .lines()
        .find_map(|l| l.strip_prefix("# total\t"))
        .and_then(|t| t.parse().ok())
        .expect("words.tsv: # total line");
    let mut words: Vec<(Vec<u8>, u8)> = Vec::new();
    for r in rows(&dir.join("words.tsv")) {
        let Some(b) = bytes(&r[0]) else { continue };
        // −10 ln of the corpus share, capped below the cost of a word the
        // corpus does not have.
        let cost = match r.get(1).and_then(|f| f.parse::<f64>().ok()) {
            Some(f) if f > 0.0 => (10.0 * (total / f).ln()).round().clamp(0.0, 199.0) as u8,
            _ => 200,
        };
        words.push((b, cost));
    }
    words.sort();
    words.dedup_by(|a, b| a.0 == b.0);
    let mut readings: Vec<(Vec<u8>, u8)> = Vec::new();
    for r in rows(&dir.join("lexicon.tsv")) {
        let mut line = bytes(&r[0]).unwrap_or_else(|| panic!("lexicon.tsv: {:?}", r[0]));
        line.push(b'\t');
        line.extend(r[1].as_bytes());
        readings.push((line, 0));
    }
    readings.sort();
    // THIX: for each first two letters (the second 0 for a word of one
    // letter), the range of the words that start with them.
    const N: usize = 0x60;
    let mut index = vec![(0u32, 0u32); N * N];
    for (k, (w, _)) in words.iter().enumerate() {
        let key = w[0] as usize * N + w.get(1).map_or(0, |&c| c as usize);
        let e = &mut index[key];
        if e.1 == 0 {
            e.0 = k as u32;
        }
        e.1 = k as u32 + 1;
    }
    let mut thix = Vec::with_capacity(N * N * 8);
    for (a, e) in &index {
        thix.extend(a.to_le_bytes());
        thix.extend(e.to_le_bytes());
    }
    let mut b = Builder::new();
    b.meta("lang", "th")
        .meta(
            "source",
            "PyThaiNLP words_th.txt and tnc_freq.txt (Thai National Corpus frequencies), \
             CC0-1.0; respellings written for uccharan",
        )
        .section(*b"THWD", list(&words, true))
        .section(*b"THRD", list(&readings, false))
        .section(*b"THIX", thix);
    b.build().expect("build th")
}
