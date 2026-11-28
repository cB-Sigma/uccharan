//! The few neural-network operations the model architectures need, on
//! row-major `f32` buffers (a sequence of `t` vectors is `t × d` values).

use super::{ModelPack, Tensor};

/// A dense layer `x · W + b` with `W` stored `in × out`.
#[derive(Clone, Debug)]
pub(crate) struct Linear {
    w: Vec<f32>,
    b: Option<Vec<f32>>,
    pub(crate) inp: usize,
    pub(crate) out: usize,
}

impl Linear {
    /// From a weight of shape `in × out` and an optional bias.
    pub(crate) fn new(w: &Tensor, b: Option<&Tensor>) -> Linear {
        Linear {
            w: w.data.clone(),
            b: b.map(|b| b.data.clone()),
            inp: w.shape[0],
            out: w.shape[1],
        }
    }

    /// From a weight stored `out × in` (as a GRU's input weights).
    pub(crate) fn transposed(w: &[f32], out: usize, inp: usize, b: Option<Vec<f32>>) -> Linear {
        let mut t = vec![0.0; w.len()];
        for o in 0..out {
            for i in 0..inp {
                t[i * out + o] = w[o * inp + i];
            }
        }
        Linear { w: t, b, inp, out }
    }

    pub(crate) fn load(
        p: &ModelPack,
        w: &str,
        b: Option<&str>,
        shape: [usize; 2],
    ) -> Result<Linear, String> {
        let wt = p.tensor(w, &shape)?;
        let bt = match b {
            Some(b) => Some(p.tensor(b, &[shape[1]])?),
            None => None,
        };
        Ok(Linear::new(wt, bt))
    }

    pub(crate) fn apply(&self, x: &[f32], t: usize) -> Vec<f32> {
        let mut y = vec![0.0f32; t * self.out];
        for r in 0..t {
            let row = &mut y[r * self.out..(r + 1) * self.out];
            if let Some(b) = &self.b {
                row.copy_from_slice(b);
            }
            let xr = &x[r * self.inp..(r + 1) * self.inp];
            for (i, &xi) in xr.iter().enumerate() {
                if xi == 0.0 {
                    continue;
                }
                let w = &self.w[i * self.out..(i + 1) * self.out];
                for (o, &wv) in row.iter_mut().zip(w) {
                    *o += xi * wv;
                }
            }
        }
        y
    }
}

/// Layer normalisation over the last axis (ε = 1e-5).
#[derive(Clone, Debug)]
pub(crate) struct LayerNorm {
    w: Vec<f32>,
    b: Vec<f32>,
}

impl LayerNorm {
    pub(crate) fn load(p: &ModelPack, prefix: &str, d: usize) -> Result<LayerNorm, String> {
        Ok(LayerNorm {
            w: p.tensor(&format!("{prefix}.w"), &[d])?.data.clone(),
            b: p.tensor(&format!("{prefix}.b"), &[d])?.data.clone(),
        })
    }

    pub(crate) fn apply(&self, x: &[f32]) -> Vec<f32> {
        let d = self.w.len();
        let mut y = vec![0.0; x.len()];
        for (xr, yr) in x.chunks_exact(d).zip(y.chunks_exact_mut(d)) {
            let mean = xr.iter().sum::<f32>() / d as f32;
            let var = xr.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / d as f32;
            let inv = 1.0 / (var + 1e-5).sqrt();
            for k in 0..d {
                yr[k] = (xr[k] - mean) * inv * self.w[k] + self.b[k];
            }
        }
        y
    }
}

/// Dot product in eight lanes, so that the compiler can use vector
/// instructions (a plain running sum must keep its order and cannot).
#[inline]
pub(crate) fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0.0f32; 8];
    let ca = a.chunks_exact(8);
    let cb = b.chunks_exact(8);
    let tail: f32 = ca
        .remainder()
        .iter()
        .zip(cb.remainder())
        .map(|(x, y)| x * y)
        .sum();
    for (x, y) in ca.zip(cb) {
        for k in 0..8 {
            acc[k] += x[k] * y[k];
        }
    }
    acc.iter().sum::<f32>() + tail
}

pub(crate) fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

pub(crate) fn silu(x: f32) -> f32 {
    x * sigmoid(x)
}

/// A 1-D convolution over the sequence with "same" padding; weight
/// `out × in × k`, stored as one `in × out` matrix per tap.
#[derive(Clone, Debug)]
pub(crate) struct Conv1d {
    taps: Vec<Linear>,
    b: Vec<f32>,
}

impl Conv1d {
    pub(crate) fn load(p: &ModelPack, w: &str, b: &str, d: usize) -> Result<Conv1d, String> {
        let wt = p.tensor(w, &[d, d, 0])?;
        let k = wt.shape[2];
        if k % 2 == 0 {
            return Err(format!("tensor {w}: even kernel"));
        }
        let mut taps = Vec::with_capacity(k);
        for j in 0..k {
            let mut m = vec![0.0; d * d];
            for o in 0..d {
                for i in 0..d {
                    m[i * d + o] = wt.data[(o * d + i) * k + j];
                }
            }
            taps.push(Linear {
                w: m,
                b: None,
                inp: d,
                out: d,
            });
        }
        Ok(Conv1d {
            taps,
            b: p.tensor(b, &[d])?.data.clone(),
        })
    }

    pub(crate) fn apply(&self, x: &[f32], t: usize) -> Vec<f32> {
        let d = self.b.len();
        let k = self.taps.len();
        let pad = k / 2;
        let mut y = vec![0.0; t * d];
        for r in 0..t {
            y[r * d..(r + 1) * d].copy_from_slice(&self.b);
        }
        for (j, tap) in self.taps.iter().enumerate() {
            // Output row r reads input row r + j - pad.
            let lo = pad.saturating_sub(j);
            let hi = (t + pad).saturating_sub(j).min(t);
            if lo >= hi {
                continue;
            }
            let src = lo + j - pad;
            let part = tap.apply(&x[src * d..(src + hi - lo) * d], hi - lo);
            for (a, b) in y[lo * d..hi * d].iter_mut().zip(&part) {
                *a += b;
            }
        }
        y
    }
}

/// One direction of a GRU in the ONNX layout (gates z, r, h; the reset gate
/// applied after the recurrent product, as PyTorch does).
#[derive(Clone, Debug)]
struct GruDir {
    /// Input weights `in × 3h` with the input biases.
    w: Linear,
    /// Recurrent weights `3h × h` (row per gate unit) and biases.
    r: Vec<f32>,
    rb: Vec<f32>,
    h: usize,
}

impl GruDir {
    fn run(&self, x: &[f32], t: usize, reverse: bool, out: &mut [f32]) {
        let h = self.h;
        let gx = self.w.apply(x, t);
        let mut state = vec![0.0f32; h];
        let mut gh = vec![0.0f32; 3 * h];
        for s in 0..t {
            let step = if reverse { t - 1 - s } else { s };
            for (j, g) in gh.iter_mut().enumerate() {
                let row = &self.r[j * h..(j + 1) * h];
                *g = self.rb[j] + dot(row, &state);
            }
            let gxs = &gx[step * 3 * h..(step + 1) * 3 * h];
            for k in 0..h {
                let z = sigmoid(gxs[k] + gh[k]);
                let r = sigmoid(gxs[h + k] + gh[h + k]);
                let n = (gxs[2 * h + k] + r * gh[2 * h + k]).tanh();
                state[k] = (1.0 - z) * n + z * state[k];
            }
            out[step * h..(step + 1) * h]
                .iter_mut()
                .zip(&state)
                .for_each(|(o, s)| *o += s);
        }
    }
}

/// A bidirectional GRU whose two directions are summed and passed through
/// tanh.
#[derive(Clone, Debug)]
pub(crate) struct BiGru {
    dirs: [GruDir; 2],
    pub(crate) h: usize,
}

impl BiGru {
    pub(crate) fn load(p: &ModelPack, prefix: &str, inp: usize, h: usize) -> Result<BiGru, String> {
        let w = p.tensor(&format!("{prefix}.W"), &[2, 3 * h, inp])?;
        let r = p.tensor(&format!("{prefix}.R"), &[2, 3 * h, h])?;
        let b = p.tensor(&format!("{prefix}.B"), &[2, 6 * h])?;
        let dir = |d: usize| GruDir {
            w: Linear::transposed(
                &w.data[d * 3 * h * inp..(d + 1) * 3 * h * inp],
                3 * h,
                inp,
                Some(b.data[d * 6 * h..d * 6 * h + 3 * h].to_vec()),
            ),
            r: r.data[d * 3 * h * h..(d + 1) * 3 * h * h].to_vec(),
            rb: b.data[d * 6 * h + 3 * h..(d + 1) * 6 * h].to_vec(),
            h,
        };
        Ok(BiGru {
            dirs: [dir(0), dir(1)],
            h,
        })
    }

    pub(crate) fn apply(&self, x: &[f32], t: usize) -> Vec<f32> {
        let mut out = vec![0.0; t * self.h];
        self.dirs[0].run(x, t, false, &mut out);
        self.dirs[1].run(x, t, true, &mut out);
        out.iter_mut().for_each(|v| *v = v.tanh());
        out
    }
}

/// One direction of an LSTM in the Keras layout: kernel `in × 4h`,
/// recurrent kernel `h × 4h`, bias `4h`, gates in the order i, f, c, o.
#[derive(Clone, Debug)]
pub(crate) struct Lstm {
    w: Linear,
    u: Vec<f32>,
    h: usize,
}

impl Lstm {
    pub(crate) fn load(p: &ModelPack, prefix: &str, inp: usize, h: usize) -> Result<Lstm, String> {
        Ok(Lstm {
            w: Linear::load(
                p,
                &format!("{prefix}.W"),
                Some(&format!("{prefix}.b")),
                [inp, 4 * h],
            )?,
            u: p.tensor(&format!("{prefix}.U"), &[h, 4 * h])?.data.clone(),
            h,
        })
    }

    /// Run over `t` steps (backwards with `reverse`) and add the hidden
    /// states to `out` (`t × h`).
    pub(crate) fn run(&self, x: &[f32], t: usize, reverse: bool, out: &mut [f32]) {
        let h = self.h;
        let gx = self.w.apply(x, t);
        let mut hs = vec![0.0f32; h];
        let mut cs = vec![0.0f32; h];
        let mut g = vec![0.0f32; 4 * h];
        for s in 0..t {
            let step = if reverse { t - 1 - s } else { s };
            g.copy_from_slice(&gx[step * 4 * h..(step + 1) * 4 * h]);
            for (k, &hk) in hs.iter().enumerate() {
                if hk == 0.0 {
                    continue;
                }
                let row = &self.u[k * 4 * h..(k + 1) * 4 * h];
                for (a, &b) in g.iter_mut().zip(row) {
                    *a += hk * b;
                }
            }
            for k in 0..h {
                let i = sigmoid(g[k]);
                let f = sigmoid(g[h + k]);
                let c = g[2 * h + k].tanh();
                let o = sigmoid(g[3 * h + k]);
                cs[k] = f * cs[k] + i * c;
                hs[k] = o * cs[k].tanh();
            }
            out[step * h..(step + 1) * h]
                .iter_mut()
                .zip(&hs)
                .for_each(|(o, v)| *o += v);
        }
    }
}
