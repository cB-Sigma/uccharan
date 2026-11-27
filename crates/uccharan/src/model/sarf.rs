//! The "Sarf" diacritisation network of the Hareef project (Musharraf
//! Omer, MIT licence), whose trained weights libtashkeel ships.
//!
//! Characters and the marks already written on them (hints) are embedded
//! and added, passed through three dense layers and four convolutions
//! (kernels 1, 3, 5, 7); three blocks then each apply, with residual
//! connections, a feed-forward layer at half weight, multi-head
//! self-attention with sinusoidal positions, a module of three
//! bidirectional GRUs (a GLU after the first, batch normalisation and SiLU
//! after the second), a second feed-forward layer and layer normalisation
//! followed by tanh. The output of the convolutions is added back, normalised
//! and classified per character into one of the target mark classes.

use super::nn::{sigmoid, silu, BiGru, Conv1d, LayerNorm, Linear};
use super::ModelPack;

#[derive(Clone, Debug)]
struct Ffm {
    ln: LayerNorm,
    w1: Linear,
    w2: Linear,
}

impl Ffm {
    fn load(p: &ModelPack, prefix: &str, d: usize) -> Result<Ffm, String> {
        let inner = p.tensor(&format!("{prefix}.w1"), &[d, 0])?.shape[1];
        Ok(Ffm {
            ln: LayerNorm::load(p, &format!("{prefix}.ln"), d)?,
            w1: Linear::load(
                p,
                &format!("{prefix}.w1"),
                Some(&format!("{prefix}.b1")),
                [d, inner],
            )?,
            w2: Linear::load(
                p,
                &format!("{prefix}.w2"),
                Some(&format!("{prefix}.b2")),
                [inner, d],
            )?,
        })
    }

    fn apply(&self, x: &[f32], t: usize) -> Vec<f32> {
        let mut h = self.w1.apply(&self.ln.apply(x), t);
        h.iter_mut().for_each(|v| *v = silu(*v));
        self.w2.apply(&h, t)
    }
}

#[derive(Clone, Debug)]
struct Block {
    ffm1: Ffm,
    attn_ln: LayerNorm,
    q: Linear,
    k: Linear,
    v: Linear,
    o: Linear,
    ccm_ln: LayerNorm,
    gru1: BiGru,
    gru2: BiGru,
    bn_scale: Vec<f32>,
    bn_shift: Vec<f32>,
    gru3: BiGru,
    ffm2: Ffm,
    post: LayerNorm,
}

/// The network with its weights.
#[derive(Clone, Debug)]
pub struct Sarf {
    d: usize,
    heads: usize,
    classes: usize,
    char_emb: Vec<f32>,
    chars: usize,
    diac_emb: Vec<f32>,
    hints: usize,
    dense: Vec<Linear>,
    conv: Vec<Conv1d>,
    inv_freq: Vec<f32>,
    pos_scale: f32,
    blocks: Vec<Block>,
    res_ln: LayerNorm,
    fc: Linear,
}

impl Sarf {
    /// Read the weights from a model pack (`arch=sarf`).
    pub fn from_pack(p: &ModelPack) -> Result<Sarf, String> {
        let ce = p.tensor("char_emb", &[0, 0])?;
        let d = ce.shape[1];
        let de = p.tensor("diac_emb", &[0, d])?;
        let heads: usize = p.meta("heads").and_then(|h| h.parse().ok()).unwrap_or(8);
        let n_blocks: usize = p.meta("blocks").and_then(|h| h.parse().ok()).unwrap_or(3);
        if heads == 0 || d % heads != 0 {
            return Err("model width is not a multiple of the head count".into());
        }
        let mut dense = Vec::new();
        let mut width = d;
        for k in 0..3 {
            let w = p.tensor(&format!("dense.{k}.w"), &[width, 0])?;
            let out = w.shape[1];
            dense.push(Linear::load(
                p,
                &format!("dense.{k}.w"),
                Some(&format!("dense.{k}.b")),
                [width, out],
            )?);
            width = out;
        }
        if width != d {
            return Err("the dense stack does not return to the model width".into());
        }
        let conv = (0..4)
            .map(|k| Conv1d::load(p, &format!("conv.{k}.w"), &format!("conv.{k}.b"), d))
            .collect::<Result<Vec<_>, _>>()?;
        let mut blocks = Vec::with_capacity(n_blocks);
        for i in 0..n_blocks {
            let q = format!("block.{i}");
            let g1 = p.tensor(&format!("{q}.ccm.gru1.R"), &[2, 0, 0])?.shape[2];
            let g2 = p.tensor(&format!("{q}.ccm.gru2.R"), &[2, 0, 0])?.shape[2];
            if g1 % 2 != 0 {
                return Err("odd GLU width".into());
            }
            blocks.push(Block {
                ffm1: Ffm::load(p, &format!("{q}.ffm1"), d)?,
                attn_ln: LayerNorm::load(p, &format!("{q}.attn.ln"), d)?,
                q: Linear::load(p, &format!("{q}.attn.q"), None, [d, d])?,
                k: Linear::load(p, &format!("{q}.attn.k"), None, [d, d])?,
                v: Linear::load(p, &format!("{q}.attn.v"), None, [d, d])?,
                o: Linear::load(p, &format!("{q}.attn.o"), None, [d, d])?,
                ccm_ln: LayerNorm::load(p, &format!("{q}.ccm.ln"), d)?,
                gru1: BiGru::load(p, &format!("{q}.ccm.gru1"), d, g1)?,
                gru2: BiGru::load(p, &format!("{q}.ccm.gru2"), g1 / 2, g2)?,
                bn_scale: p.tensor(&format!("{q}.ccm.bn.scale"), &[g2])?.data.clone(),
                bn_shift: p.tensor(&format!("{q}.ccm.bn.shift"), &[g2])?.data.clone(),
                gru3: BiGru::load(p, &format!("{q}.ccm.gru3"), g2, d)?,
                ffm2: Ffm::load(p, &format!("{q}.ffm2"), d)?,
                post: LayerNorm::load(p, &format!("{q}.post"), d)?,
            });
        }
        let fc_w = p.tensor("fc.w", &[d, 0])?;
        let classes = fc_w.shape[1];
        Ok(Sarf {
            d,
            heads,
            classes,
            char_emb: ce.data.clone(),
            chars: ce.shape[0],
            diac_emb: de.data.clone(),
            hints: de.shape[0],
            dense,
            conv,
            inv_freq: p.tensor("pos.inv_freq", &[d / 2])?.data.clone(),
            pos_scale: p.tensor("pos.scale", &[1])?.data[0],
            blocks,
            res_ln: LayerNorm::load(p, "res_ln", d)?,
            fc: Linear::load(p, "fc.w", Some("fc.b"), [d, classes])?,
        })
    }

    /// The number of output classes.
    pub fn classes(&self) -> usize {
        self.classes
    }

    /// Scores (before softmax) of each class for each character: `t ×
    /// classes` values. Ids out of range are read as the padding id 0.
    pub fn logits(&self, chars: &[u32], hints: &[u32]) -> Vec<f32> {
        let t = chars.len();
        let d = self.d;
        if t == 0 {
            return Vec::new();
        }
        let mut x = vec![0.0f32; t * d];
        for r in 0..t {
            let c = chars[r] as usize;
            let c = if c < self.chars { c } else { 0 };
            let h = hints.get(r).map_or(0, |&h| h as usize);
            let h = if h < self.hints { h } else { 0 };
            for k in 0..d {
                x[r * d + k] = self.char_emb[c * d + k] + self.diac_emb[h * d + k];
            }
        }
        for l in &self.dense {
            x = l.apply(&x, t);
        }
        for c in &self.conv {
            x = c.apply(&x, t);
        }
        let emb = x.clone();
        let half = d / 2;
        let mut pos = vec![0.0f32; t * d];
        for r in 0..t {
            for k in 0..half {
                let a = r as f32 * self.inv_freq[k];
                pos[r * d + k] = a.sin() * self.pos_scale;
                pos[r * d + half + k] = a.cos() * self.pos_scale;
            }
        }
        for b in &self.blocks {
            let f = b.ffm1.apply(&x, t);
            x.iter_mut().zip(&f).for_each(|(a, f)| *a += 0.5 * f);
            let mut h = b.attn_ln.apply(&x);
            h.iter_mut().zip(&pos).for_each(|(a, p)| *a += p);
            let a = self.attention(b, &h, t);
            x.iter_mut().zip(&a).for_each(|(x, a)| *x += a);
            // The GRU module.
            let h = b.ccm_ln.apply(&x);
            let g = b.gru1.apply(&h, t);
            let gw = b.gru1.h / 2;
            let mut glu = vec![0.0f32; t * gw];
            for r in 0..t {
                for k in 0..gw {
                    glu[r * gw + k] = g[r * b.gru1.h + k] * sigmoid(g[r * b.gru1.h + gw + k]);
                }
            }
            let mut g = b.gru2.apply(&glu, t);
            let w2 = b.gru2.h;
            for r in 0..t {
                for k in 0..w2 {
                    let v = &mut g[r * w2 + k];
                    *v = silu(*v * b.bn_scale[k] + b.bn_shift[k]);
                }
            }
            let g = b.gru3.apply(&g, t);
            x.iter_mut().zip(&g).for_each(|(x, g)| *x += g);
            let f = b.ffm2.apply(&x, t);
            x.iter_mut().zip(&f).for_each(|(a, f)| *a += 0.5 * f);
            x = b.post.apply(&x);
            x.iter_mut().for_each(|v| *v = v.tanh());
        }
        x.iter_mut().zip(&emb).for_each(|(x, e)| *x += e);
        let x = self.res_ln.apply(&x);
        self.fc.apply(&x, t)
    }

    fn attention(&self, b: &Block, h: &[f32], t: usize) -> Vec<f32> {
        let d = self.d;
        let hd = d / self.heads;
        let q = b.q.apply(h, t);
        let k = b.k.apply(h, t);
        let v = b.v.apply(h, t);
        let scale = 1.0 / (hd as f32).sqrt();
        let mut out = vec![0.0f32; t * d];
        let mut s = vec![0.0f32; t];
        for head in 0..self.heads {
            let off = head * hd;
            for i in 0..t {
                let qi = &q[i * d + off..i * d + off + hd];
                let mut max = f32::NEG_INFINITY;
                for (j, sj) in s.iter_mut().enumerate() {
                    let kj = &k[j * d + off..j * d + off + hd];
                    *sj = qi.iter().zip(kj).map(|(a, b)| a * b).sum::<f32>() * scale;
                    max = max.max(*sj);
                }
                let mut sum = 0.0;
                for sj in s.iter_mut() {
                    *sj = (*sj - max).exp();
                    sum += *sj;
                }
                let o = &mut out[i * d + off..i * d + off + hd];
                for (j, sj) in s.iter().enumerate() {
                    let w = sj / sum;
                    let vj = &v[j * d + off..j * d + off + hd];
                    for (a, b) in o.iter_mut().zip(vj) {
                        *a += w * b;
                    }
                }
            }
        }
        b.o.apply(&out, t)
    }
}
