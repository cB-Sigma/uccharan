//! Bengali and Nepali for improved mode: a letter-to-sound model over the
//! units of `uccharan::spoken` and the words it misses, from Google's
//! pronunciation dictionaries (`data/sources/{bn,ne}/lexicon.tsv`, CC BY 4.0).

use crate::lts;
use std::path::Path;
use uccharan::data::{Builder, Data};
use uccharan::spoken::{self, Reader};

/// Segments that both dictionaries write alike, with aspiration as `h`.
const SHARED: &str = "a a|i i|u u|e e|o o|s s|h h|l l|t t|th tʰ|d d|dh dʰ|k k|kh kʰ|g ɡ|gh ɡʰ|p p|\
b b|bh bʰ|m m|n n";
/// The dictionary's symbols (its `transcription.md`) in uccharan's.
const BENGALI: &str = "O ɔ|E æ|i^ j|e^ j|u^ w|o^ w|sh ʃ|f f|r ɾ|c tʃ|ch tʃʰ|j dʒ|jh dʒʰ|\
T ʈ|Th ʈʰ|D ɖ|Dh ɖʰ|N ŋ";
/// `ax` is the inherent vowel; `ts` and `jh` are the alveolar affricates of
/// Nepali. A vowel's `n` is nasalisation, its `j` or `w` a glide.
const NEPALI: &str = "ax ʌ|aa aː|y j|w w|ng ŋ|nn ɳ|r ɾ|tt ʈ|tth ʈʰ|dd ɖ|ddh ɖʰ|ph pʰ|\
ts ts|tsh tsʰ|jh dz|jhh dzʰ|\
axj ʌ j|axw ʌ w|aaj aː j|aaw aː w|oj o j|ow o w|ew e w|\
axn ʌ \u{303}|aan aː \u{303}|in i \u{303}|un u \u{303}|en e \u{303}|own o \u{303} w|\
axjn ʌ \u{303} j|axwn ʌ \u{303} w|aajn aː \u{303} j|aawn aː \u{303} w|ojn o \u{303} j";

const NASAL: &str = "\u{303}";

struct Word {
    spelling: String,
    units: Vec<char>,
    readings: Vec<Vec<&'static str>>,
}

fn load(root: &Path, reader: &Reader) -> Vec<Word> {
    let path = root.join(format!("data/sources/{}/lexicon.tsv", reader.tag));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let own = if reader.tag == "bn" { BENGALI } else { NEPALI };
    let phones: std::collections::HashMap<&str, Vec<&'static str>> = SHARED
        .split('|')
        .chain(own.split('|'))
        .map(|line| {
            let mut parts = line.split(' ');
            (parts.next().expect("symbol"), parts.collect())
        })
        .collect();
    let mut out: Vec<Word> = Vec::new();
    let mut at = std::collections::HashMap::new();
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut cols = line.split('\t');
        let (Some(word), Some(said)) = (cols.next(), cols.next()) else {
            continue;
        };
        if matches!(cols.next(), Some("letter" | "symbol")) {
            continue;
        }
        let reading: Option<Vec<&'static str>> = said
            .split(' ')
            .filter(|p| *p != "." && !p.is_empty())
            .map(|p| phones.get(p))
            .try_fold(Vec::new(), |mut all, p| {
                all.extend(p?);
                Some(all)
            });
        // The spelling has the sign of a nasal vowel after its glide.
        let reading = reading.map(|mut r: Vec<&'static str>| {
            for i in 1..r.len() {
                if r[i - 1] == NASAL && matches!(r[i], "j" | "w") {
                    r.swap(i - 1, i);
                }
            }
            r
        });
        let units = reader.units(word).filter(|u| !u.is_empty());
        let (Some(units), Some(reading)) = (units, reading) else {
            continue;
        };
        let k = *at.entry(units.clone()).or_insert_with(|| {
            out.push(Word {
                spelling: word.to_string(),
                units,
                readings: Vec::new(),
            });
            out.len() - 1
        });
        if !out[k].readings.contains(&reading) {
            out[k].readings.push(reading);
        }
    }
    out
}

fn is_vowel(p: &str) -> bool {
    p.starts_with(['a', 'i', 'u', 'e', 'o', 'ɔ', 'æ', 'ʌ'])
}

/// What a letter says when nothing special happens, by its place in the
/// Indic block.
fn plain(reader: &Reader, unit: char) -> Vec<&'static str> {
    let bn = reader.tag == "bn";
    let place = match unit {
        'Y' => 0x2f,
        'B' => 0x2c,
        'M' => 0x2e,
        c => c as u32 & 0x7f,
    };
    let pick = |a: &'static str, b: &'static str| vec![if bn { a } else { b }];
    match place {
        0x15 => vec!["k"],
        0x16 => vec!["kʰ"],
        0x17 => vec!["ɡ"],
        0x18 => vec!["ɡʰ"],
        0x19 => vec!["ŋ"],
        0x02 if bn => vec!["ŋ"],
        0x1a => pick("tʃ", "ts"),
        0x1b => pick("tʃʰ", "tsʰ"),
        0x1c => pick("dʒ", "dz"),
        0x1d => pick("dʒʰ", "dzʰ"),
        0x1e | 0x28 => vec!["n"],
        0x23 => pick("n", "ɳ"),
        0x1f => vec!["ʈ"],
        0x20 => vec!["ʈʰ"],
        0x21 => vec!["ɖ"],
        0x22 => vec!["ɖʰ"],
        0x24 | 0x4e => vec!["t"],
        0x25 => vec!["tʰ"],
        0x26 => vec!["d"],
        0x27 => vec!["dʰ"],
        0x2a => vec!["p"],
        0x2b => pick("f", "pʰ"),
        0x2c => vec!["b"],
        0x2d => vec!["bʰ"],
        0x2e => vec!["m"],
        0x2f => pick("dʒ", "j"),
        0x30 => vec!["ɾ"],
        0x5c | 0x5d if bn => vec!["ɾ"],
        0x5c => vec!["ɖ"],
        0x5d => vec!["ɖʰ"],
        0x32 | 0x33 => vec!["l"],
        0x35 => vec!["b"],
        0x36..=0x38 => pick("ʃ", "s"),
        0x39 => vec!["h"],
        0x5f => vec!["j"],
        0x05 => pick("ɔ", "ʌ"),
        0x06 | 0x3e => pick("a", "aː"),
        0x07 | 0x08 | 0x3f | 0x40 => vec!["i"],
        0x09 | 0x0a | 0x41 | 0x42 => vec!["u"],
        0x0b | 0x43 => vec!["ɾ", "i"],
        0x0f | 0x47 | 0x0d | 0x45 => vec!["e"],
        0x13 | 0x4b | 0x11 | 0x49 => vec!["o"],
        0x10 | 0x48 => vec![if bn { "o" } else { "ʌ" }, "j"],
        0x14 | 0x4c => vec![if bn { "o" } else { "ʌ" }, "w"],
        _ => vec![],
    }
}

const NEVER: u32 = 90;

/// How unlikely it is that a unit says these segments (tenths).
fn cost(reader: &Reader, unit: char, own: &[&str], said: &[&str]) -> u32 {
    let vowel = said.first().is_some_and(|p| is_vowel(p));
    let phala = matches!(unit, 'B' | 'M');
    let nasal_sign = reader.is_nasal_sign(unit);
    // A nasal vowel is written by the signs for it, a glide by a vowel.
    if said.contains(&NASAL) {
        let anusvara = unit as u32 & 0x7f == 2;
        return match said {
            [NASAL] if nasal_sign => 0,
            [NASAL] if anusvara => 2,
            [NASAL] => 25,
            _ => NEVER,
        };
    }
    if nasal_sign {
        return match said {
            [] => 6,
            [p] if !vowel && matches!(*p, "n" | "m" | "ŋ" | "ɳ") => 8,
            _ => NEVER,
        };
    }
    match (unit, said.len()) {
        (spoken::SILENT, 0) => return 0,
        (spoken::SILENT, 1) if matches!(said[0], "ʌ" | "ɔ" | "o") => return 15,
        (spoken::SILENT, _) => return NEVER,
        (spoken::INHERENT, 0) => return 5,
        (spoken::INHERENT, 1) => {
            return match said[0] {
                "ɔ" | "o" | "ʌ" => 0,
                _ if vowel => 20,
                _ => NEVER,
            }
        }
        (spoken::INHERENT, _) => return NEVER,
        ('Y', 0) => return 0,
        ('Y', 1) if !vowel => return 3,
        ('Y', 1) => return if said[0] == "æ" { 4 } else { 10 },
        ('Y', 2) if !vowel && said[1] == "æ" => return 9,
        ('Y', _) => return NEVER,
        _ => {}
    }
    // Anusvara (as the nasal of the next letter) and visarga.
    match (unit as u32 & 0x7f, said.len()) {
        (3, 0) => return 0,
        (3, 1) if !vowel => return 8,
        (3, _) => return NEVER,
        (2, 0) if own.is_empty() => return 10,
        (2, 1) if own.is_empty() && matches!(said[0], "n" | "m" | "ŋ" | "ɳ") => return 0,
        (2, _) if own.is_empty() => return NEVER,
        _ => {}
    }
    if said == own {
        return 0;
    }
    let bare = |p: &str| p.trim_end_matches('ʰ').to_string();
    let place = unit as u32 & 0x7f;
    if phala || reader.is_consonant(unit) || place == 0x4e || place == 2 {
        let glide_letter = place == 0x5f || (place == 0x2f || place == 0x35) && reader.tag == "ne";
        return match said {
            [] if glide_letter => 3,
            [] if phala => 4,
            [] => 15,
            ["s" | "ʃ"] if matches!(place, 0x36..=0x38) => 1,
            ["j" | "w"] if glide_letter => 1,
            ["n" | "ŋ" | "j" | "ɳ"] if matches!(place, 0x1e | 0x23 | 0x28) => 2,
            [_] if vowel => {
                if glide_letter {
                    10
                } else {
                    60
                }
            }
            [p] if phala || bare(p) == bare(own[0]) => 5 + 5 * u32::from(unit != 'B'),
            [_] => 20,
            [p, q] if [*q] == *own && *p == bare(q) => 6,
            ["ŋ", "ɡ"] if place == 0x19 => 2,
            // Nepali क्ष (k tsʰ, ktsʰj) and ज्ञ (ɡ, ɡɡj).
            ["tsʰ", "j"] if place == 0x37 => 2,
            ["ɡ", "ɡ"] | ["ɡ", "j"] if place == 0x1c => 8,
            [p, "j"] if place == 0x1e && !is_vowel(p) => 12,
            _ => NEVER,
        };
    }
    match said {
        [] => 40,
        ["j"] if matches!(own, ["i" | "e"]) => 1,
        ["w"] if matches!(own, ["u" | "o"]) => 1,
        ["æ"] if own == ["e"] => 1,
        ["o"] if own == ["ɔ"] => 1,
        [_] if vowel => 10,
        [_] => 50,
        [_, _] if own.len() == 2 => 10,
        _ => NEVER,
    }
}

/// The segments each unit says: the cheapest way to share out the reading.
fn align(reader: &Reader, units: &[char], said: &[&str]) -> Option<Vec<String>> {
    const FAR: u32 = u32::MAX / 2;
    let (n, m) = (units.len(), said.len());
    let mut best = vec![vec![(FAR, 0usize); m + 1]; n + 1];
    best[0][0].0 = 0;
    for i in 0..n {
        let own = plain(reader, units[i]);
        for j in 0..=m {
            let so_far = best[i][j].0;
            if so_far >= FAR {
                continue;
            }
            for k in 0..=2.min(m - j) {
                let c = so_far + cost(reader, units[i], &own, &said[j..j + k]);
                if c < best[i + 1][j + k].0 {
                    best[i + 1][j + k] = (c, k);
                }
            }
        }
    }
    if best[n][m].0 >= NEVER {
        return None;
    }
    let mut out = vec![String::new(); n];
    let mut j = m;
    for i in (0..n).rev() {
        let k = best[i + 1][j].1;
        out[i] = said[j - k..j].concat();
        j -= k;
        if reader.tag == "bn" {
            // What the spelling says and the dictionary leaves out: the
            // flaps (it writes ড় like র) and the nasal vowels.
            match units[i] {
                '\u{9dc}' => out[i] = out[i].replace('ɾ', "ɽ"),
                '\u{9dd}' => out[i] = out[i].replace('ɾ', "ɽʰ"),
                u if reader.is_nasal_sign(u) => out[i] = NASAL.into(),
                _ => {}
            }
        }
    }
    Some(out)
}

fn codes(reader: &Reader, units: &[char]) -> Vec<u8> {
    units
        .iter()
        .map(|&u| reader.code(u).expect("unit"))
        .collect()
}

fn train<'a>(reader: &Reader, words: impl Iterator<Item = &'a Word>) -> lts::Model {
    let examples: Vec<(Vec<u8>, Vec<String>)> = words
        .filter_map(|w| {
            Some((
                codes(reader, &w.units),
                align(reader, &w.units, &w.readings[0])?,
            ))
        })
        .collect();
    lts::train(&examples, 1)
}

/// Builds `crates/uccharan/src/spoken/<tag>.ucd`.
pub fn build(root: &Path, tag: &str) -> Vec<u8> {
    let reader = spoken::reader(tag).expect("reader");
    let words = load(root, reader);
    let all: Vec<&Word> = words.iter().collect();
    image(reader, tag, &all)
}

/// The model of `words` and those of them that it misses.
fn image(reader: &Reader, tag: &str, words: &[&Word]) -> Vec<u8> {
    let model = train(reader, words.iter().copied());
    let mut b = Builder::new();
    b.lts(model.outputs.clone(), model.tables.clone());
    let alone = Data::from_vec(b.build().expect("build")).expect("data");
    let mut b = Builder::new();
    b.lts(model.outputs, model.tables);
    for w in words {
        let Some(want) = align(reader, &w.units, &w.readings[0]) else {
            continue;
        };
        let want = want.concat();
        if reader.segments(&w.spelling, &alone).as_deref() != Some(&want) {
            b.entry(&w.units.iter().collect::<String>(), &want);
        }
    }
    // A stem that is listed changes the words made from it: a second look.
    let listed = Data::from_vec(b.build().expect("build")).expect("data");
    for w in words {
        let Some(want) = align(reader, &w.units, &w.readings[0]) else {
            continue;
        };
        let want = want.concat();
        if reader.segments(&w.spelling, &listed).as_deref() != Some(&want) {
            b.entry(&w.units.iter().collect::<String>(), &want);
        }
    }
    b.meta("lang", tag);
    b.meta("format", "1");
    b.meta(
        "source",
        if tag == "bn" {
            "Google Bengali pronunciation dictionary, Copyright 2015, 2016 Google Inc., CC BY 4.0"
        } else {
            "Google Nepali pronunciation dictionary, Copyright 2018 Google Inc., CC BY 4.0"
        },
    );
    b.build().expect("build")
}

/// `spoken-eval TAG`: trains without every fifth word (by hash) and scores
/// those. A reading counts when the dictionary lists it for the word.
pub fn eval(root: &Path, tag: &str) {
    let reader = spoken::reader(tag).expect("bn or ne");
    let words = load(root, reader);
    let unaligned = words
        .iter()
        .filter(|w| align(reader, &w.units, &w.readings[0]).is_none())
        .count();
    let held = |w: &Word| {
        w.spelling
            .bytes()
            .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32))
            % 5
            == 0
    };
    let taught: Vec<&Word> = words.iter().filter(|w| !held(w)).collect();
    let bytes = image(reader, tag, &taught);
    let size = bytes.len();
    let d = Data::from_vec(bytes).expect("data");
    let rules = uccharan::Lang::parse(tag)
        .and_then(|l| l.indic())
        .expect("rules");
    // Differences of notation between the rules and the dictionary, and
    // what the Bengali dictionary leaves out.
    let exact = |s: &str| {
        let s = uccharan::ipa::strip_stress(s)
            .replace("hr.", "ɾ")
            .replace("r.", "ɾ")
            .replace("ɽʰ", "ɾ")
            .replace(['ɽ', 'r'], "ɾ")
            .replace(['ː', 'ʲ'], "");
        if tag == "bn" {
            s.replace('ɟ', "dʒ").replace('\u{303}', "")
        } else {
            s.replace("cʰ", "tsʰ")
                .replace('c', "ts")
                .replace('ɟ', "dz")
                .replace("tʃ", "ts")
                .replace("dʒ", "dz")
                .replace(['ə', 'ɐ'], "ʌ")
                .replace('ɪ', "i")
                .replace('ʊ', "u")
                .replace(['ʃ', 'ʂ'], "s")
                .replace('f', "pʰ")
                .replace('ʋ', "w")
        }
    };
    let merged = |s: &str| s.replace(['ɔ', 'o'], "O");
    let mut ok = [[0usize; 2]; 2];
    let (mut n, mut len) = (0usize, 0usize);
    let mut edits = [0usize; 2];
    let show = std::env::var("SHOW").is_ok();
    for w in words.iter().filter(|w| held(w)) {
        n += 1;
        let want: Vec<String> = w.readings.iter().map(|r| exact(&r.concat())).collect();
        let got = [
            exact(&rules.word(&w.spelling, true)),
            exact(&reader.segments(&w.spelling, &d).unwrap_or_default()),
        ];
        for (k, g) in got.iter().enumerate() {
            ok[k][0] += usize::from(want.contains(g));
            ok[k][1] += usize::from(want.iter().any(|x| merged(x) == merged(g)));
            edits[k] += want
                .iter()
                .map(|x| crate::edit_distance(x, g))
                .min()
                .unwrap_or(0);
        }
        len += want[0].chars().count();
        if show && !want.contains(&got[1]) {
            println!("{}\t{}\t{}", w.spelling, want.join("|"), got[1]);
        }
    }
    let pc = |x: usize, of: usize| 100.0 * x as f64 / of as f64;
    println!(
        "{} words ({unaligned} not aligned), {n} held out, data {size} bytes",
        words.len()
    );
    println!("            words right   ɔ and o taken as one   phoneme error rate");
    for (k, name) in ["compatible", "improved  "].iter().enumerate() {
        println!(
            "{name}  {:10.1}%   {:19.1}%   {:17.2}%",
            pc(ok[k][0], n),
            pc(ok[k][1], n),
            pc(edits[k], len)
        );
    }
}
