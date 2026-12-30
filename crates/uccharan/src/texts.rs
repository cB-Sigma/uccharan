//! The rule files built into the library (`lang/`, the number rules and a few
//! word lists), unpacked when a language is first used. `texts.bin` is written
//! by `cargo run --release -p uccharan-lexgen -- texts` from the readable
//! files, which stay the source; the library's tests compare the two.

use std::sync::{Mutex, OnceLock};

use crate::squeeze::{unpack, Model};

const FILE: &[u8] = include_bytes!("texts.bin");

struct Entry {
    name: &'static str,
    parent: u8,
    len: usize,
    packed: &'static [u8],
    text: OnceLock<&'static str>,
}

struct Archive {
    /// The text that every file copies from.
    base: Vec<u8>,
    /// The coder after the base.
    model: Model,
    files: Vec<Entry>,
}

fn archive() -> &'static Archive {
    static A: OnceLock<Archive> = OnceLock::new();
    A.get_or_init(|| {
        let mut rest = FILE;
        let mut take = |n: usize| {
            let (a, b) = rest.split_at(n);
            rest = b;
            a
        };
        let number = |b: &[u8]| b.iter().rev().fold(0usize, |n, &x| n << 8 | x as usize);
        let count = number(take(2));
        let (base_len, base_packed) = (number(take(4)), number(take(4)));
        let mut files = Vec::with_capacity(count);
        for _ in 0..count {
            let n = take(1)[0] as usize;
            let name = std::str::from_utf8(take(n)).unwrap_or("");
            let parent = take(1)[0];
            files.push((name, parent, number(take(2)), number(take(2))));
        }
        let (mut base, mut model) = (Vec::new(), Model::default());
        unpack(&mut model, take(base_packed), &mut base, base_len);
        let files = files
            .into_iter()
            .map(|(name, parent, len, packed)| Entry {
                name,
                parent,
                len,
                packed: take(packed),
                text: OnceLock::new(),
            })
            .collect();
        Archive { base, model, files }
    })
}

/// The file `name`, without its comments; `a+b` is file a and then file b.
pub fn get(name: &str) -> &'static str {
    let a = archive();
    if name.contains('+') {
        static JOINED: Mutex<Vec<(String, &str)>> = Mutex::new(Vec::new());
        let mut joined = JOINED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = joined.iter().find(|x| x.0 == name) {
            return x.1;
        }
        let both: Vec<&str> = name.split('+').map(get).collect();
        let text: &'static str = Box::leak(both.join("\n").into_boxed_str());
        joined.push((name.to_string(), text));
        return text;
    }
    let Some(e) = a.files.iter().find(|e| e.name == name) else {
        debug_assert!(false, "no built-in file {name}");
        return "";
    };
    e.text.get_or_init(|| {
        let mut out = a.base.clone();
        if let Some(p) = a.files.get(e.parent as usize) {
            out.extend(get(p.name).as_bytes());
        }
        let from = out.len();
        unpack(&mut a.model.clone(), e.packed, &mut out, e.len);
        let text = String::from_utf8(out.split_off(from)).unwrap_or_default();
        Box::leak(text.into_boxed_str())
    })
}

/// Names of the files.
#[doc(hidden)]
pub fn names() -> Vec<&'static str> {
    archive().files.iter().map(|e| e.name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `texts.bin` holds what the readable files say.
    #[test]
    fn up_to_date() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for name in names() {
            let path = match name {
                "ar-words.txt" => root.join("src/ar/words.txt"),
                "arabic_names.txt" | "horn_names.txt" => root.join("src/en").join(name),
                _ if root.join("lang").join(name).exists() => root.join("lang").join(name),
                _ => root.join("lang/numbers").join(name),
            };
            let source = std::fs::read_to_string(&path).unwrap();
            let bare: Vec<&str> = source
                .lines()
                .filter(|l| !l.trim_start().starts_with('#'))
                .map(|l| match l.find(';') {
                    Some(i)
                        if name.ends_with(".lang") && (i == 0 || l.as_bytes()[i - 1] != b'\\') =>
                    {
                        &l[..i]
                    }
                    _ => l,
                })
                .map(str::trim_end)
                .filter(|l| !l.is_empty())
                .collect();
            assert!(
                get(name).lines().eq(bare),
                "{name} changed: run `cargo run --release -p uccharan-lexgen -- texts`"
            );
        }
        let files = ["lang", "lang/numbers"].map(|d| {
            let dir = std::fs::read_dir(root.join(d)).unwrap();
            dir.filter(|e| e.as_ref().unwrap().path().is_file()).count()
        });
        assert_eq!(
            names().len(),
            files[0] + files[1] + 3,
            "a rule file was added or removed"
        );
    }
}
