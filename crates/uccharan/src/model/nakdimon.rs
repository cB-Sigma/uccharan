//! The Nakdimon Hebrew diacritisation network (Elazar Gershuni and Yuval
//! Pinter, "Restoring Hebrew Diacritics Without a Dictionary", 2022; MIT
//! licence).
//!
//! Characters are embedded, passed through two bidirectional LSTMs whose
//! two directions are summed, and a dense layer; three classifiers then
//! give each character its vowel point, its dagesh and its shin or sin dot.

use super::nn::{Linear, Lstm};
use super::ModelPack;

/// The network with its weights.
#[derive(Clone, Debug)]
pub struct Nakdimon {
    d: usize,
    emb: Vec<f32>,
    symbols: usize,
    layers: Vec<[Lstm; 2]>,
    dense: Linear,
    heads: [Linear; 3],
}

impl Nakdimon {
    /// Read the weights of a pack with `arch=nakdimon`.
    pub fn from_pack(p: &ModelPack) -> Result<Nakdimon, String> {
        let d: usize = p
            .meta("units")
            .and_then(|v| v.parse().ok())
            .ok_or("the pack does not give its number of units")?;
        let emb = p.tensor("emb", &[0, d])?;
        let mut layers = Vec::new();
        for k in 0..2 {
            layers.push([
                Lstm::load(p, &format!("l{k}.f"), d, d)?,
                Lstm::load(p, &format!("l{k}.b"), d, d)?,
            ]);
        }
        let head = |n: &str| -> Result<Linear, String> {
            let w = p.tensor(&format!("{n}.w"), &[d, 0])?;
            let out = w.shape[1];
            Linear::load(p, &format!("{n}.w"), Some(&format!("{n}.b")), [d, out])
        };
        Ok(Nakdimon {
            d,
            symbols: emb.shape[0],
            emb: emb.data.clone(),
            layers,
            dense: Linear::load(p, "dense.w", Some("dense.b"), [d, d])?,
            heads: [head("N")?, head("D")?, head("S")?],
        })
    }

    /// The number of classes of each head (vowel point, dagesh, dot).
    pub fn classes(&self) -> [usize; 3] {
        [self.heads[0].out, self.heads[1].out, self.heads[2].out]
    }

    /// The best class of each head for each symbol.
    pub fn predict(&self, ids: &[u32]) -> Vec<[usize; 3]> {
        let t = ids.len();
        let d = self.d;
        let mut x = vec![0.0f32; t * d];
        for (r, &id) in ids.iter().enumerate() {
            let id = (id as usize).min(self.symbols - 1);
            x[r * d..(r + 1) * d].copy_from_slice(&self.emb[id * d..(id + 1) * d]);
        }
        for [f, b] in &self.layers {
            let mut y = vec![0.0f32; t * d];
            f.run(&x, t, false, &mut y);
            b.run(&x, t, true, &mut y);
            x = y;
        }
        let x = self.dense.apply(&x, t);
        let logits: Vec<Vec<f32>> = self.heads.iter().map(|h| h.apply(&x, t)).collect();
        (0..t)
            .map(|r| {
                let mut best = [0usize; 3];
                for (k, l) in logits.iter().enumerate() {
                    let n = self.heads[k].out;
                    let row = &l[r * n..(r + 1) * n];
                    best[k] = row
                        .iter()
                        .enumerate()
                        .fold(
                            (0, f32::NEG_INFINITY),
                            |a, (i, &v)| if v > a.1 { (i, v) } else { a },
                        )
                        .0;
                }
                best
            })
            .collect()
    }
}
