//! Restoring the short-vowel marks of a text with a diacritisation model
//! (`task=diacritise`).
//!
//! The text is cut into pieces of at most [`MAX_PIECE`] model symbols at
//! sentence ends (and, inside a longer sentence, at spaces); each piece is
//! encoded as the model's letters, with the marks already written on a
//! letter given to the model as a hint (digits are the `numeral` symbol;
//! other characters are not shown to it). The model predicts the marks of
//! every letter. A letter written with marks keeps them; the others get the
//! predicted ones. Everything that is not one of the model's letters is
//! copied unchanged.

use super::sarf::Sarf;
use super::ModelPack;
use std::collections::HashMap;

/// The longest piece of text given to the model at once (the model was
/// trained on sentences of up to 400 characters).
pub const MAX_PIECE: usize = 400;

/// The marks a diacritiser reads and writes: tanwin, the short vowels,
/// shadda and sukun.
fn is_mark(c: char) -> bool {
    ('\u{064b}'..='\u{0652}').contains(&c)
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
        || ('\u{0660}'..='\u{0669}').contains(&c)
        || ('\u{06f0}'..='\u{06f9}').contains(&c)
}

/// A diacritisation model and its symbols.
#[derive(Clone, Debug)]
pub struct Diacritiser {
    model: Sarf,
    language: String,
    input: HashMap<char, u32>,
    hint: HashMap<String, u32>,
    target: Vec<String>,
    numeral: Option<char>,
    no_hint: u32,
}

impl Diacritiser {
    /// Read a diacritisation model pack.
    pub fn from_pack(p: &ModelPack) -> Result<Diacritiser, String> {
        if p.meta("task") != Some("diacritise") {
            return Err("the pack is not a diacritisation model".into());
        }
        let model = match p.meta("arch") {
            Some("sarf") => Sarf::from_pack(p)?,
            Some(a) => return Err(format!("unknown model architecture {a:?}")),
            None => return Err("the pack names no architecture".into()),
        };
        let mut input = HashMap::new();
        for (id, s) in p.vocab("input") {
            let mut cs = s.chars();
            if let (Some(c), None) = (cs.next(), cs.next()) {
                input.insert(c, *id);
            }
        }
        let hint: HashMap<String, u32> = p
            .vocab("hint")
            .iter()
            .map(|(i, s)| (s.clone(), *i))
            .collect();
        let mut target = vec![String::new(); model.classes()];
        for (id, s) in p.vocab("target") {
            if let Some(t) = target.get_mut(*id as usize) {
                *t = s.clone();
            }
        }
        // The padding symbol is never written.
        if let Some(pad) = p.vocab("target").iter().find(|(_, s)| s == "_") {
            target[pad.0 as usize] = String::new();
        }
        let no_hint = *hint.get("").ok_or("the hint table has no empty hint")?;
        if input.is_empty() {
            return Err("the pack has no input symbols".into());
        }
        Ok(Diacritiser {
            model,
            language: p.meta("language").unwrap_or("").to_string(),
            numeral: p.meta("numeral").and_then(|n| n.chars().next()),
            input,
            hint,
            target,
            no_hint,
        })
    }

    /// The language tag the model serves (`ar`).
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The text with the marks of every letter restored.
    pub fn diacritise(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len() * 2);
        for piece in self.pieces(text) {
            self.piece(piece, &mut out);
        }
        out
    }

    /// The model symbol of a character, if the model reads it.
    fn symbol(&self, c: char) -> Option<u32> {
        if is_digit(c) {
            return self.numeral.and_then(|n| self.input.get(&n).copied());
        }
        self.input.get(&c).copied()
    }

    /// Cut the text at sentence ends, and longer sentences at spaces, into
    /// pieces of at most [`MAX_PIECE`] model symbols.
    fn pieces<'a>(&self, text: &'a str) -> Vec<&'a str> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut count = 0;
        let mut last_space: Option<usize> = None;
        let mut iter = text.char_indices().peekable();
        while let Some((i, c)) = iter.next() {
            if self.symbol(c).is_some() {
                count += 1;
            }
            if c.is_whitespace() {
                last_space = Some(i);
            }
            let end_of_sentence = matches!(c, '.' | '!' | '?' | '؟' | '۔' | '\n')
                && iter.peek().is_none_or(|(_, n)| n.is_whitespace());
            if end_of_sentence {
                let e = i + c.len_utf8();
                out.push(&text[start..e]);
                start = e;
                count = 0;
                last_space = None;
            } else if count >= MAX_PIECE {
                let cut = last_space
                    .filter(|&s| s > start)
                    .unwrap_or(i + c.len_utf8());
                out.push(&text[start..cut]);
                start = cut;
                count = text[start..i + c.len_utf8()]
                    .chars()
                    .filter(|&c| self.symbol(c).is_some())
                    .count();
                last_space = None;
            }
        }
        if start < text.len() {
            out.push(&text[start..]);
        }
        out
    }

    fn piece(&self, text: &str, out: &mut String) {
        // The model's letters: (byte offset in `text`, symbol, marks written).
        let mut letters: Vec<(usize, u32, String)> = Vec::new();
        let mut prev_letter = false;
        for (i, c) in text.char_indices() {
            if is_mark(c) {
                if prev_letter {
                    if let Some(l) = letters.last_mut() {
                        l.2.push(c);
                    }
                }
                continue;
            }
            match self.symbol(c) {
                Some(s) => {
                    letters.push((i, s, String::new()));
                    prev_letter = true;
                }
                None => prev_letter = false,
            }
        }
        if !letters
            .iter()
            .any(|l| is_letter(text[l.0..].chars().next().unwrap_or(' ')))
        {
            out.push_str(text);
            return;
        }
        let chars: Vec<u32> = letters.iter().map(|l| l.1).collect();
        let hints: Vec<u32> = letters.iter().map(|l| self.hint_id(&l.2)).collect();
        let logits = self.model.logits(&chars, &hints);
        let k = self.model.classes();
        let mut predicted: Vec<&str> = Vec::with_capacity(letters.len());
        for r in 0..letters.len() {
            let row = &logits[r * k..(r + 1) * k];
            let best = row
                .iter()
                .enumerate()
                .fold(
                    (0, f32::NEG_INFINITY),
                    |a, (i, &v)| if v > a.1 { (i, v) } else { a },
                );
            predicted.push(self.target.get(best.0).map_or("", String::as_str));
        }
        // Copy the text; after a letter without marks of its own, write the
        // predicted ones.
        let mut next = 0;
        for (i, c) in text.char_indices() {
            out.push(c);
            if next < letters.len() && letters[next].0 == i {
                if letters[next].2.is_empty() && is_letter(c) {
                    out.push_str(predicted[next]);
                }
                next += 1;
            }
        }
    }

    /// The hint id of the marks written on a letter (vowel and shadda in
    /// either order; a combination the model does not know is no hint).
    fn hint_id(&self, marks: &str) -> u32 {
        if marks.is_empty() {
            return self.no_hint;
        }
        if let Some(&h) = self.hint.get(marks) {
            return h;
        }
        // Shadda first, then the vowel.
        let mut v: Vec<char> = marks.chars().collect();
        v.sort_by_key(|&c| u8::from(c != '\u{0651}'));
        let s: String = v.into_iter().collect();
        self.hint.get(&s).copied().unwrap_or(self.no_hint)
    }
}

/// Arabic letters (the model also reads spaces and punctuation, which never
/// take marks).
fn is_letter(c: char) -> bool {
    ('\u{0621}'..='\u{064a}').contains(&c)
}

/// Read a diacritisation pack.
pub fn load(bytes: &[u8]) -> Result<Diacritiser, String> {
    Diacritiser::from_pack(&ModelPack::parse(bytes)?)
}
