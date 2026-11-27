//! Optional stress packs for Russian and Ukrainian (`stress-ru.ucd`,
//! `stress-uk.ucd`): the stressed vowel of each inflected form listed in
//! Wiktionary's inflection tables (CC BY-SA 4.0, through the kaikki.org
//! extracts). The packs are not part of the Apache-2.0 core.
//!
//! Input: a TSV of `plain<TAB>stressed<TAB>count` lines, as written by
//! `tools/stress/kaikki_stress.py` from a kaikki.org JSONL dump; `stressed`
//! marks the stressed vowel with U+0301 after it (Russian forms may also
//! carry ё). The pack maps the plain spelling, lower case and with ё
//! written as е, to a short code read by `uccharan::cyr`:
//!
//! * `N`: the N-th vowel letter (from 1) is stressed;
//! * `N.M.K`: as `N`, and the vowel letters M, K … are ё.
//!
//! Where one spelling has several stresses (за́мок, замо́к), the form listed
//! most often wins; a spelling written with е is preferred to a ё reading
//! of it (все, not всё), since the text wrote е.

use std::collections::BTreeMap;
use std::path::Path;
use uccharan::data::Builder;

/// The vowel letters of the language.
pub fn vowels(lang: &str) -> &'static str {
    if lang == "uk" {
        "аеєиіїоуюя"
    } else {
        "аеёиоуыэюя"
    }
}

/// The pack code of one stressed form, or `None` when it has no stress
/// mark and no ё.
pub fn code(lang: &str, stressed: &str) -> Option<String> {
    let vs = vowels(lang);
    let mut n = 0usize;
    let mut stress = None;
    let mut yo = Vec::new();
    for c in stressed.chars() {
        if vs.contains(c) {
            n += 1;
            if c == 'ё' {
                yo.push(n);
            }
        } else if c == '\u{301}' && stress.is_none() && n > 0 {
            stress = Some(n);
        }
    }
    let s = stress.or_else(|| yo.first().copied())?;
    let mut out = s.to_string();
    for y in yo {
        out.push('.');
        out.push_str(&y.to_string());
    }
    Some(out)
}

/// Build a pack from the TSV at `src`: (bytes, entries).
pub fn build(lang: &str, src: &Path, source_note: &str) -> (Vec<u8>, usize) {
    let text = std::fs::read_to_string(src).expect("stress TSV");
    // key -> (written with е as the key is, count, code)
    let mut best: BTreeMap<String, (bool, usize, String)> = BTreeMap::new();
    for line in text.lines() {
        let mut f = line.split('\t');
        let (Some(plain), Some(stressed)) = (f.next(), f.next()) else {
            continue;
        };
        let count: usize = f.next().and_then(|c| c.parse().ok()).unwrap_or(1);
        let vs = vowels(lang);
        if plain.chars().filter(|c| vs.contains(*c)).count() < 2 {
            // One vowel: the reader stresses it without help.
            continue;
        }
        let Some(code) = code(lang, stressed) else {
            continue;
        };
        let key = plain.replace('ё', "е");
        let exact = key == plain;
        let better = match best.get(&key) {
            None => true,
            Some(&(e, n, _)) => (exact, count) > (e, n),
        };
        if better {
            best.insert(key, (exact, count, code));
        }
    }
    let mut b = Builder::new();
    for (k, (_, _, v)) in &best {
        b.entry(k, v);
    }
    b.key_filter(8);
    b.meta("lang", &format!("stress-{lang}"))
        .meta("license", "CC-BY-SA-4.0")
        .meta("source", source_note)
        .meta(
            "format",
            "stressed vowel number (from 1), then .N for each vowel written ё",
        );
    (b.build().expect("build"), best.len())
}
