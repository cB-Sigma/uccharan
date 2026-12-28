//! Word tables of the data-driven languages (`data/sources/<lang>/words.tsv`:
//! word, then its phonemes in compatible mode). A language may also have
//! `data/sources/<lang>/lexicon.tsv`, readings for improved mode (Persian:
//! word, vowelled reading, ezafe counts), stored as entries `~word`.

use std::path::Path;
use uccharan::data::{Builder, Data};

pub fn build(root: &Path, lang: &str, source: &str) -> Vec<u8> {
    let text = std::fs::read_to_string(root.join("data/sources").join(lang).join("words.tsv"))
        .unwrap_or_default();
    let rows: Vec<(String, String)> = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut b = Builder::new();
    if lang == "nb" {
        b.section(*b"IMPR", improved_image(root, lang, &rows));
    } else {
        add_lexicon(root, lang, &mut b);
    }
    b.meta("lang", lang);
    b.meta("format", "1");
    b.meta("source", source);
    // Most words of running text are not in the table: a key filter
    // answers for them without decoding a block.
    b.key_filter(8);
    if !text.lines().any(|l| l.starts_with("#model")) {
        // A list of the words the letter rules read differently.
        for (k, v) in &rows {
            b.entry(k, v);
        }
        return b.build().expect("build");
    }
    // A full word list: a letter-to-sound model learns it, and the table
    // keeps the words that the run-time reading without a table entry
    // (spelled word, model, elision) does not give back.
    let Some(latin) = uccharan::Lang::parse(lang).and_then(uccharan::Lang::latin) else {
        // `#model N`: a context wider than three letters must be seen N times.
        let min_count = text
            .lines()
            .find_map(|l| l.strip_prefix("#model"))
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(1);
        return build_corrector(lang, &rows, min_count, b);
    };
    let trainable = |w: &str| w == w.to_lowercase() && !w.contains(['\'', '’']);
    // `train.tsv` next to the word list: more words (read alone) that only
    // teach the model; the table gets no entries for them.
    let extra = std::fs::read_to_string(root.join("data/sources").join(lang).join("train.tsv"))
        .unwrap_or_default();
    let listed: std::collections::HashSet<&str> = rows.iter().map(|(w, _)| w.as_str()).collect();
    let train: Vec<(String, String)> = rows
        .iter()
        .map(|(w, r)| (w.as_str(), r.as_str()))
        .chain(
            extra
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| l.split_once('\t'))
                .filter(|(w, _)| !listed.contains(w)),
        )
        .filter(|(w, _)| trainable(w))
        .map(|(w, r)| {
            (
                w.to_string(),
                plain(r).replace("ˈʔ", "ʔˈ").replace("ˌʔ", "ʔˌ"),
            )
        })
        .collect();
    let (letters, model) = crate::g2p::train(&train, 1, &crate::g2p::SHAPES, Some(latin));
    b.lts(model.outputs, model.tables);
    b.meta("letters", &letters);
    b.meta("stress", "latent");
    let differs = |d: &Data, w: &str, r: &str| latin.token(w, true, Some(d)).1 != r;
    let first = Data::from_vec(b.build().expect("build")).expect("image");
    let mut kept = 0usize;
    for (w, r) in &rows {
        if w.contains('\'') {
            continue;
        }
        if !trainable(w) || differs(&first, w, r) {
            b.entry(w, r);
            kept += 1;
        }
    }
    let second = Data::from_vec(b.build().expect("build")).expect("image");
    for (w, r) in rows.iter().filter(|(w, _)| w.contains('\'')) {
        if differs(&second, w, r) {
            b.entry(w, r);
            kept += 1;
        }
    }
    eprintln!("{lang}: {} words, {kept} table entries", rows.len());
    dump_entries(lang, &rows, &mut b);
    b.build().expect("build")
}

/// The improved-mode readings of `lexicon.tsv` as entries `~word`
/// (`reading;ezafe;before`), when the language has that file.
fn add_lexicon(root: &Path, lang: &str, b: &mut Builder) {
    let Ok(text) =
        std::fs::read_to_string(root.join("data/sources").join(lang).join("lexicon.tsv"))
    else {
        return;
    };
    let mut n = 0usize;
    for l in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 4 {
            continue;
        }
        b.entry(
            &format!("~{}", f[0]),
            &format!("{};{};{}", f[1], f[2], f[3]),
        );
        n += 1;
    }
    b.meta("improved", &n.to_string());
}

/// The image that only improved mode reads: a letter-to-sound model of
/// `lexicon.tsv` (word, reading, `1` when the word occurs in running text)
/// and those words of running text that the model misses. A dictionary gives
/// every word its stress; the small words that have none in a sentence, by
/// their reading in `words.tsv` (`running`), are listed without it.
fn improved_image(root: &Path, lang: &str, running: &[(String, String)]) -> Vec<u8> {
    let path = root.join("data/sources").join(lang).join("lexicon.tsv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let rows: Vec<(&str, &str, bool)> = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?, f.next()?, f.next()? == "1"))
        })
        .collect();
    let pairs: Vec<(String, String)> = rows
        .iter()
        .map(|(w, r, _)| (w.to_string(), r.to_string()))
        .collect();
    let latin = uccharan::Lang::parse(lang)
        .and_then(uccharan::Lang::latin)
        .expect("a language of the Latin script");
    let (letters, model) = crate::g2p::train(&pairs, 2, &crate::g2p::SHAPES, Some(latin));
    let mut b = Builder::new();
    b.lts(model.outputs, model.tables);
    b.meta("letters", &letters);
    b.meta("stress", "latent");
    b.meta("format", "1");
    b.key_filter(8);
    let model = Data::from_vec(b.build().expect("build")).expect("image");
    let small: std::collections::HashSet<&str> = running
        .iter()
        .filter(|(_, r)| !r.contains('ˈ'))
        .map(|(w, _)| w.as_str())
        .collect();
    let mut kept = 0usize;
    for (w, r, _) in rows.iter().filter(|x| x.2) {
        let r = if small.contains(w) {
            r.replace(['ˈ', 'ˌ'], "")
        } else {
            r.to_string()
        };
        if latin.model_word(w, &model).as_deref() != Some(&r) {
            b.entry(w, &r);
            kept += 1;
        }
    }
    eprintln!("{lang}, improved mode: {} words, {kept} listed", rows.len());
    b.build().expect("build")
}

/// A reading without the marks of a latent liaison consonant.
pub fn plain(r: &str) -> String {
    r.chars()
        .filter(|c| !matches!(c, 'ᶻ' | 'ᵗ' | 'ⁿ' | 'ʳ' | 'ᵖ'))
        .collect()
}

/// A word table for a language read by letter-decoding rules (Urdu,
/// Sindhi): the model learns to correct the rules' reading of a word, and
/// the table keeps the words that model and rules together still get wrong.
fn build_corrector(
    lang: &str,
    rows: &[(String, String)],
    min_count: u32,
    mut b: Builder,
) -> Vec<u8> {
    let indic = uccharan::Lang::parse(lang)
        .and_then(uccharan::Lang::indic)
        .expect("a language with a language file");
    let train: Vec<(String, String)> = rows
        .iter()
        .map(|(w, r)| (indic.word(w, true), r.clone()))
        .collect();
    let (letters, model) = crate::g2p::train(&train, min_count, &crate::g2p::SHAPES, None);
    b.lts(model.outputs, model.tables);
    b.meta("letters", &letters);
    b.meta("input", "rules");
    let first = Data::from_vec(b.build().expect("build")).expect("image");
    let mut kept = 0usize;
    for (w, r) in rows {
        if indic.read(w, true, false, Some(&first)) != *r {
            b.entry(w, r);
            kept += 1;
        }
    }
    eprintln!("{lang}: {} words, {kept} table entries", rows.len());
    dump_entries(lang, rows, &mut b);
    b.build().expect("build")
}

/// `LEXGEN_DUMP=<dir>`: write the words that became table entries to
/// `<dir>/<lang>_entries.txt`.
fn dump_entries(lang: &str, rows: &[(String, String)], b: &mut Builder) {
    let Ok(dir) = std::env::var("LEXGEN_DUMP") else {
        return;
    };
    let d = Data::from_vec(b.build().expect("build")).expect("image");
    let mut out = String::new();
    let mut found = String::new();
    for (w, _) in rows {
        if d.lookup(w, &mut found) {
            out.push_str(w);
            out.push('\n');
        }
    }
    let _ = std::fs::write(Path::new(&dir).join(format!("{lang}_entries.txt")), out);
}
