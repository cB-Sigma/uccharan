//! Model packs: small neural models shipped as optional downloads.
//!
//! A model pack is a `.ucd` container (see [`crate::data`]) whose `META`
//! section says `kind=model`, with two more sections:
//!
//! * `VOCB`: the model's symbols, one per line, `table<TAB>id<TAB>code
//!   points` (hexadecimal, joined by `+`; empty for the empty string). A
//!   diacritiser has the tables `input` (letters), `hint` (marks already
//!   written) and `target` (marks it predicts).
//! * `TNSR`: named tensors. `u32` count, then for each tensor a `u8` name
//!   length, the name, a `u8` type (0: 32-bit float, 1: 16-bit float), a
//!   `u8` rank, the dimensions as `u32`, the `u32` offset of its data from
//!   the start of the section and the `u32` length in bytes; then the data,
//!   little-endian, each tensor 4-byte aligned.
//!
//! `META` also names the task (`task=diacritise`), the language it serves
//! (`language=ar`) and the architecture (`arch=sarf`): the forward pass of
//! each architecture is written out in Rust in this module, without a
//! machine-learning runtime, so that it runs wherever the library does
//! (WebAssembly included). A new language reuses an architecture with its
//! own weights, or adds one next to [`sarf`]. Everything here is behind the
//! `models` cargo feature; without it [`crate::Phonemizer::load_pack`]
//! refuses model packs and the rule layer reads the text alone.
//!
//! The packs are built by `tools/model_packs/` and are never compiled in.

#[cfg(feature = "models")]
pub mod diacritise;
#[cfg(feature = "models")]
pub mod nakdimon;
#[cfg(feature = "models")]
mod nn;
#[cfg(feature = "models")]
pub mod sarf;

use std::collections::HashMap;

/// The `META` value of `key` in a `.ucd` image, read without parsing the
/// rest (used to tell model packs from word tables).
pub fn meta_value<'a>(bytes: &'a [u8], key: &str) -> Option<&'a str> {
    let (off, len) = section(bytes, b"META")?;
    std::str::from_utf8(&bytes[off..off + len])
        .ok()?
        .lines()
        .find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
}

/// True for the bytes of a model pack.
pub fn is_model_pack(bytes: &[u8]) -> bool {
    meta_value(bytes, "kind") == Some("model")
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Offset and length of a section.
fn section(b: &[u8], tag: &[u8; 4]) -> Option<(usize, usize)> {
    if b.len() < 8 || &b[..4] != b"UCD1" {
        return None;
    }
    let n = u32_at(b, 4)? as usize;
    for i in 0..n.min(64) {
        let at = 8 + i * 12;
        if b.get(at..at + 4)? == tag {
            let off = u32_at(b, at + 4)? as usize;
            let len = u32_at(b, at + 8)? as usize;
            if off.checked_add(len)? <= b.len() {
                return Some((off, len));
            }
            return None;
        }
    }
    None
}

/// A tensor: its shape and values (row-major).
#[derive(Clone, Debug)]
pub struct Tensor {
    /// Dimensions.
    pub shape: Vec<usize>,
    /// Values.
    pub data: Vec<f32>,
}

fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h >> 15) as u32) << 31;
    let exp = ((h >> 10) & 0x1f) as u32;
    let frac = (h & 0x3ff) as u32;
    let bits = if exp == 0 {
        if frac == 0 {
            sign
        } else {
            // Subnormal: normalise.
            let mut e = 127 - 15 + 1;
            let mut f = frac;
            while f & 0x400 == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((f & 0x3ff) << 13)
        }
    } else if exp == 31 {
        sign | 0x7f80_0000 | (frac << 13)
    } else {
        sign | ((exp + 127 - 15) << 23) | (frac << 13)
    };
    f32::from_bits(bits)
}

/// A parsed model pack.
#[derive(Clone, Debug)]
pub struct ModelPack {
    meta: HashMap<String, String>,
    vocab: HashMap<String, Vec<(u32, String)>>,
    tensors: HashMap<String, Tensor>,
}

impl ModelPack {
    /// Parse the bytes of a model pack.
    pub fn parse(b: &[u8]) -> Result<ModelPack, String> {
        if !is_model_pack(b) {
            return Err("not a model pack".into());
        }
        let (off, len) = section(b, b"META").ok_or("no META section")?;
        let meta = std::str::from_utf8(&b[off..off + len])
            .map_err(|_| "META is not UTF-8")?
            .lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let (off, len) = section(b, b"VOCB").ok_or("no VOCB section")?;
        let mut vocab: HashMap<String, Vec<(u32, String)>> = HashMap::new();
        for line in std::str::from_utf8(&b[off..off + len])
            .map_err(|_| "VOCB is not UTF-8")?
            .lines()
        {
            let mut f = line.split('\t');
            let (Some(table), Some(id), Some(cps)) = (f.next(), f.next(), f.next()) else {
                continue;
            };
            let id: u32 = id.parse().map_err(|_| "bad VOCB id")?;
            let mut s = String::new();
            for cp in cps.split('+').filter(|x| !x.is_empty()) {
                let c = u32::from_str_radix(cp, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or("bad VOCB code point")?;
                s.push(c);
            }
            vocab.entry(table.to_string()).or_default().push((id, s));
        }
        let (base, len) = section(b, b"TNSR").ok_or("no TNSR section")?;
        let t = &b[base..base + len];
        let count = u32_at(t, 0).ok_or("truncated TNSR")? as usize;
        let mut at = 4;
        let mut tensors = HashMap::with_capacity(count);
        for _ in 0..count {
            let nl = *t.get(at).ok_or("truncated TNSR")? as usize;
            let name = std::str::from_utf8(t.get(at + 1..at + 1 + nl).ok_or("truncated TNSR")?)
                .map_err(|_| "bad tensor name")?
                .to_string();
            at += 1 + nl;
            let ty = *t.get(at).ok_or("truncated TNSR")?;
            let rank = *t.get(at + 1).ok_or("truncated TNSR")? as usize;
            at += 2;
            let mut shape = Vec::with_capacity(rank);
            for _ in 0..rank {
                shape.push(u32_at(t, at).ok_or("truncated TNSR")? as usize);
                at += 4;
            }
            let doff = u32_at(t, at).ok_or("truncated TNSR")? as usize;
            let dlen = u32_at(t, at + 4).ok_or("truncated TNSR")? as usize;
            at += 8;
            let n: usize = shape.iter().product();
            let raw = t
                .get(doff..doff.checked_add(dlen).ok_or("bad tensor range")?)
                .ok_or("tensor data out of range")?;
            let data: Vec<f32> = match ty {
                0 if dlen == 4 * n => raw
                    .chunks_exact(4)
                    .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                    .collect(),
                1 if dlen == 2 * n => raw
                    .chunks_exact(2)
                    .map(|c| f16_to_f32(u16::from_le_bytes([c[0], c[1]])))
                    .collect(),
                _ => return Err(format!("tensor {name}: unknown type or bad length")),
            };
            tensors.insert(name, Tensor { shape, data });
        }
        Ok(ModelPack {
            meta,
            vocab,
            tensors,
        })
    }

    /// A `META` value.
    pub fn meta(&self, key: &str) -> Option<&str> {
        self.meta.get(key).map(String::as_str)
    }

    /// The symbols of a `VOCB` table, by id.
    pub fn vocab(&self, table: &str) -> &[(u32, String)] {
        self.vocab.get(table).map_or(&[], Vec::as_slice)
    }

    /// A tensor by name, checked against the shape the architecture expects
    /// (`0` in `shape` accepts any size).
    pub fn tensor(&self, name: &str, shape: &[usize]) -> Result<&Tensor, String> {
        let t = self
            .tensors
            .get(name)
            .ok_or_else(|| format!("tensor {name} missing"))?;
        if t.shape.len() != shape.len() || t.shape.iter().zip(shape).any(|(a, b)| *b != 0 && a != b)
        {
            return Err(format!(
                "tensor {name}: shape {:?}, expected {shape:?}",
                t.shape
            ));
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats() {
        assert_eq!(f16_to_f32(0x3c00), 1.0);
        assert_eq!(f16_to_f32(0xc000), -2.0);
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert!((f16_to_f32(0x3555) - 0.333_25).abs() < 1e-4);
        assert!((f16_to_f32(0x0001) - 5.96e-8).abs() < 1e-9);
    }
}
