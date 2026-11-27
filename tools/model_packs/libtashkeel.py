#!/usr/bin/env python3
"""Build the Arabic diacritisation model pack (``diac-ar.ucd``) from libtashkeel's ONNX model.

    pip install onnx onnxruntime numpy
    git clone --depth 1 https://github.com/mush42/libtashkeel /tmp/libtashkeel
    python tools/model_packs/libtashkeel.py /tmp/libtashkeel --out data/packs/diac-ar.ucd

libtashkeel (Musharraf Omer, MIT licence) ships a trained "Sarf" model of the
Hareef project (MIT): character and hint embeddings, a dense stack, four 1-D
convolutions, three conformer-style blocks whose convolution module is made of
bidirectional GRUs, and a classifier over 15 mark classes. This script reads
the weights out of ``crates/core/data/ort/model.onnx`` by the module path of the
graph node that uses each of them, re-implements the forward pass in NumPy,
checks it against onnxruntime on sample sentences, and writes the weights into
a uccharan pack (see ``crates/uccharan/src/model/``): sections ``META``
(``kind=model``, task, language, architecture), ``VOCB`` (the input, hint and
target symbols) and ``TNSR`` (named tensors, 16-bit floats by default).

Nothing here is needed at run time; the pack is built once and published as an
optional download.
"""

from __future__ import annotations

import argparse
import json
import struct
import sys
from pathlib import Path

import numpy as np

SAMPLES = [
    "إن روعة اللغة العربية لا تتبدى إلا لعشاقها",
    "ذهب الولد إلى المدرسة في الصباح الباكر.",
    "بِسمِ اللّه الرّحمن الرّحيم",
    "قال الرئيس إن الاقتصاد سينمو بنسبة 3 في المئة هذا العام.",
    "هل تستطيع أن تساعدني؟",
]


def load_onnx(path: Path):
    import onnx
    from onnx import numpy_helper

    m = onnx.load(str(path))
    g = m.graph
    init = {t.name: numpy_helper.to_array(t).astype(np.float32) for t in g.initializer if t.data_type == 1}
    consts = {}
    for n in g.node:
        if n.op_type == "Constant":
            consts[n.output[0]] = numpy_helper.to_array(n.attribute[0].t)
    w: dict[str, np.ndarray] = {}
    # Named parameters keep their PyTorch names.
    for name, a in init.items():
        if not name.startswith("onnx::"):
            w[name] = a
    # Anonymous ones are named after the module of the node that uses them.
    for n in g.node:
        path_ = n.output[0].lstrip("/").rsplit("/", 1)[0].replace("/", ".")
        if n.op_type == "MatMul" and n.input[1] in init:
            w[path_.removesuffix(".attn") + ".weight"] = init[n.input[1]]
        elif n.op_type == "Conv":
            w[path_ + ".weight"] = init[n.input[1]]
        elif n.op_type == "GRU":
            base = path_.removesuffix(".gru")
            w[base + ".W"], w[base + ".R"], w[base + ".B"] = (init[n.input[k]] for k in (1, 2, 3))
        elif n.op_type == "Einsum":
            w["pos_enc.inv_freq"] = consts[n.input[1]].astype(np.float32)
    return w


def tidy(w: dict[str, np.ndarray]) -> dict[str, np.ndarray]:
    """The tensors under the names the run-time reads, embedding scales folded in."""
    out: dict[str, np.ndarray] = {}
    hint = float(w["hint_scale"].ravel()[0])
    out["char_emb"] = w["char_emb.weight"] * 16.0
    out["diac_emb"] = w["diac_emb.weight"] * hint * 16.0
    out["pos.inv_freq"] = w["pos_enc.inv_freq"]
    out["pos.scale"] = w["pos_enc.scale"].reshape(1)
    for k in range(3):
        out[f"dense.{k}.w"] = w[f"dense.dense.{k}.weight"]
        out[f"dense.{k}.b"] = w[f"dense.{k}.bias"]
    for k in range(4):
        out[f"conv.{k}.w"] = w[f"conv.{k}.conv.weight"]
        out[f"conv.{k}.b"] = w[f"conv.{k}.conv.bias"]
    for i in range(3):
        p, q = f"attn_layers.{i}", f"block.{i}"
        for f in ("ffm1", "ffm2"):
            out[f"{q}.{f}.ln.w"] = w[f"{p}.{f}.ffm.0.weight"]
            out[f"{q}.{f}.ln.b"] = w[f"{p}.{f}.ffm.0.bias"]
            out[f"{q}.{f}.w1"] = w[f"{p}.{f}.ffm.ffm.1.weight"]
            out[f"{q}.{f}.b1"] = w[f"{p}.{f}.ffm.1.bias"]
            out[f"{q}.{f}.w2"] = w[f"{p}.{f}.ffm.ffm.4.weight"]
            out[f"{q}.{f}.b2"] = w[f"{p}.{f}.ffm.4.bias"]
        out[f"{q}.attn.ln.w"] = w[f"{p}.attn.layernorm.weight"]
        out[f"{q}.attn.ln.b"] = w[f"{p}.attn.layernorm.bias"]
        for x in "qkvo":
            out[f"{q}.attn.{x}"] = w[f"{p}.attn.attn.{x}_proj.weight"]
        out[f"{q}.ccm.ln.w"] = w[f"{p}.ccm.layernorm.weight"]
        out[f"{q}.ccm.ln.b"] = w[f"{p}.ccm.layernorm.bias"]
        for g in ("gru1", "gru2", "gru3"):
            for x in "WRB":
                out[f"{q}.ccm.{g}.{x}"] = w[f"{p}.ccm.{g}.{x}"]
        bn = f"{p}.ccm.batchnorm"
        scale = w[bn + ".weight"] / np.sqrt(w[bn + ".running_var"] + 1e-5)
        out[f"{q}.ccm.bn.scale"] = scale
        out[f"{q}.ccm.bn.shift"] = w[bn + ".bias"] - w[bn + ".running_mean"] * scale
        out[f"{q}.post.w"] = w[f"{p}.post_norm.weight"]
        out[f"{q}.post.b"] = w[f"{p}.post_norm.bias"]
    out["res_ln.w"] = w["res_layernorm.weight"]
    out["res_ln.b"] = w["res_layernorm.bias"]
    out["fc.w"] = w["fc_out.weight"]
    out["fc.b"] = w["fc_out.bias"]
    return {k: np.ascontiguousarray(v, dtype=np.float32) for k, v in out.items()}


# ---- NumPy forward pass (the reference for the Rust implementation) ----

def ln(x, w, b):
    m = x.mean(-1, keepdims=True)
    v = ((x - m) ** 2).mean(-1, keepdims=True)
    return (x - m) / np.sqrt(v + 1e-5) * w + b


def silu(x):
    return x / (1 + np.exp(-x))


def sigmoid(x):
    return 1 / (1 + np.exp(-x))


def gru_dir(x, W, R, B, reverse):
    h_size = R.shape[1]
    T = x.shape[0]
    h = np.zeros(h_size, np.float32)
    out = np.zeros((T, h_size), np.float32)
    wb, rb = B[: 3 * h_size], B[3 * h_size :]
    gx = x @ W.T + wb
    order = range(T - 1, -1, -1) if reverse else range(T)
    for t in order:
        gh = R @ h + rb
        z = sigmoid(gx[t, :h_size] + gh[:h_size])
        r = sigmoid(gx[t, h_size : 2 * h_size] + gh[h_size : 2 * h_size])
        n = np.tanh(gx[t, 2 * h_size :] + r * gh[2 * h_size :])
        h = (1 - z) * n + z * h
        out[t] = h
    return out


def bigru(x, W, R, B):
    """Bidirectional GRU, the two directions summed, then tanh."""
    return np.tanh(gru_dir(x, W[0], R[0], B[0], False) + gru_dir(x, W[1], R[1], B[1], True))


def conv1d(x, w, b):
    # x [T, C]; w [out, in, k]; same padding
    k = w.shape[2]
    pad = k // 2
    xp = np.pad(x, ((pad, pad), (0, 0)))
    T = x.shape[0]
    out = np.zeros((T, w.shape[0]), np.float32) + b
    for j in range(k):
        out += xp[j : j + T] @ w[:, :, j].T
    return out


def forward(t, chars, hints, heads=8):
    x = t["char_emb"][chars] + t["diac_emb"][hints]
    for k in range(3):
        x = x @ t[f"dense.{k}.w"] + t[f"dense.{k}.b"]
    for k in range(4):
        x = conv1d(x, t[f"conv.{k}.w"], t[f"conv.{k}.b"])
    emb = x
    T, d = x.shape
    ang = np.arange(T, dtype=np.float32)[:, None] * t["pos.inv_freq"][None, :]
    pos = np.concatenate([np.sin(ang), np.cos(ang)], -1) * t["pos.scale"][0]
    hd = d // heads
    for i in range(3):
        q = f"block.{i}"

        def ffm(x, f):
            h = ln(x, t[f"{q}.{f}.ln.w"], t[f"{q}.{f}.ln.b"])
            h = silu(h @ t[f"{q}.{f}.w1"] + t[f"{q}.{f}.b1"])
            return h @ t[f"{q}.{f}.w2"] + t[f"{q}.{f}.b2"]

        x = x + 0.5 * ffm(x, "ffm1")
        h = ln(x, t[f"{q}.attn.ln.w"], t[f"{q}.attn.ln.b"]) + pos
        Q = (h @ t[f"{q}.attn.q"]).reshape(T, heads, hd).transpose(1, 0, 2)
        K = (h @ t[f"{q}.attn.k"]).reshape(T, heads, hd).transpose(1, 0, 2)
        V = (h @ t[f"{q}.attn.v"]).reshape(T, heads, hd).transpose(1, 0, 2)
        s = Q @ K.transpose(0, 2, 1) / np.sqrt(hd)
        s = np.exp(s - s.max(-1, keepdims=True))
        s /= s.sum(-1, keepdims=True)
        a = (s @ V).transpose(1, 0, 2).reshape(T, d)
        x = x + a @ t[f"{q}.attn.o"]
        h = ln(x, t[f"{q}.ccm.ln.w"], t[f"{q}.ccm.ln.b"])
        h = bigru(h, t[f"{q}.ccm.gru1.W"], t[f"{q}.ccm.gru1.R"], t[f"{q}.ccm.gru1.B"])
        half = h.shape[1] // 2
        h = h[:, :half] * sigmoid(h[:, half:])
        h = bigru(h, t[f"{q}.ccm.gru2.W"], t[f"{q}.ccm.gru2.R"], t[f"{q}.ccm.gru2.B"])
        h = silu(h * t[f"{q}.ccm.bn.scale"] + t[f"{q}.ccm.bn.shift"])
        h = bigru(h, t[f"{q}.ccm.gru3.W"], t[f"{q}.ccm.gru3.R"], t[f"{q}.ccm.gru3.B"])
        x = x + h
        x = x + 0.5 * ffm(x, "ffm2")
        x = np.tanh(ln(x, t[f"{q}.post.w"], t[f"{q}.post.b"]))
    x = ln(x + emb, t["res_ln.w"], t["res_ln.b"])
    return x @ t["fc.w"] + t["fc.b"]


# ---- text <-> ids, as libtashkeel does it ----

MARKS = set("ًٌٍَُِّْ")
DIGITS = set("0123456789٠١٢٣٤٥٦٧٨٩")


def encode(text, maps):
    inp, hint = maps["input"], maps["hint"]
    chars, hints = [], []
    for c in text:
        if c in MARKS:
            if chars:
                hints[-1] += c
            continue
        c = "#" if c in DIGITS else c
        if c in inp:
            chars.append(c)
            hints.append("")
    ids = [inp[c] for c in chars]
    hid = []
    for h in hints:
        if h not in hint:
            h = {"َّ": "َّ", "ُّ": "ُّ", "ِّ": "ِّ",
                 "ًّ": "ًّ", "ٌّ": "ٌّ", "ٍّ": "ٍّ"}.get(h, "")
        hid.append(hint.get(h, hint[""]))
    return np.array(ids), np.array(hid)


def to_f16(a):
    return a.astype(np.float16)


def write_pack(path: Path, t: dict[str, np.ndarray], maps, meta: dict[str, str], dtype: str) -> None:
    # TNSR: u32 count, then per tensor: u8 name length, name, u8 type (0 f32, 1 f16),
    # u8 rank, u32 dims, u32 offset from the start of the section, u32 byte length;
    # then the data, each tensor 4-byte aligned, little-endian.
    names = sorted(t)
    head = bytearray(struct.pack("<I", len(names)))
    entries = []
    for n in names:
        a = t[n]
        nb = n.encode()
        entries.append((n, nb, a))
        head += struct.pack("<B", len(nb)) + nb + struct.pack("<BB", 0, a.ndim) + struct.pack(f"<{a.ndim}I", *a.shape) + b"\0" * 8
    while len(head) % 4:
        head += b"\0"
    body = bytearray()
    fixups = []
    for n, nb, a in entries:
        half = dtype == "f16" and a.size >= 64
        raw = to_f16(a).tobytes() if half else a.astype("<f4").tobytes()
        fixups.append((len(head) + len(body), len(raw), 1 if half else 0))
        body += raw
        while len(body) % 4:
            body += b"\0"
    sec = bytearray(head) + body
    # patch type, offset, length
    pos = 4
    for (n, nb, a), (off, ln_, ty) in zip(entries, fixups):
        pos += 1 + len(nb)
        sec[pos] = ty
        pos += 2 + 4 * a.ndim
        struct.pack_into("<II", sec, pos, off, ln_)
        pos += 8
    vocab = []
    for kind in ("input", "hint", "target"):
        for s, i in sorted(maps[kind].items(), key=lambda x: x[1]):
            vocab.append(f"{kind}\t{i}\t{'+'.join(f'{ord(c):x}' for c in s)}")
    sections = [(b"META", "".join(f"{k}={v}\n" for k, v in meta.items()).encode()), (b"VOCB", ("\n".join(vocab) + "\n").encode()), (b"TNSR", bytes(sec))]
    out = bytearray(b"UCD1" + struct.pack("<I", len(sections)))
    off = 8 + 12 * len(sections)
    for tag, data in sections:
        while off % 4:
            off += 1
        out += tag + struct.pack("<II", off, len(data))
        off += len(data)
    for tag, data in sections:
        while len(out) % 4:
            out += b"\0"
        out += data
    path.write_bytes(bytes(out))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("libtashkeel", type=Path, help="a clone of github.com/mush42/libtashkeel")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--dtype", choices=["f16", "f32"], default="f16")
    ap.add_argument("--revision", default="", help="the libtashkeel commit, recorded in the pack")
    args = ap.parse_args()
    data = args.libtashkeel / "crates/core/data"
    maps = {k: json.loads((data / f"{k}_id_map.json").read_text(encoding="utf-8")) for k in ("input", "hint", "target")}
    onnx_path = data / "ort/model.onnx"
    t = tidy(load_onnx(onnx_path))
    import onnxruntime as ort

    sess = ort.InferenceSession(str(onnx_path))
    worst = 0.0
    for s in SAMPLES:
        ids, hid = encode(s, maps)
        ref = sess.run(None, {"char_inputs": ids[None], "diac_inputs": hid[None], "input_lengths": np.array([len(ids)])})[1][0]
        logits = forward(t, ids, hid)
        p = np.exp(logits - logits.max(-1, keepdims=True))
        p /= p.sum(-1, keepdims=True)
        worst = max(worst, float(np.abs(p - ref).max()))
        same = (p.argmax(-1) == ref.argmax(-1)).mean()
        if args.dtype == "f16":
            t16 = {k: (to_f16(v).astype(np.float32) if v.size >= 64 else v) for k, v in t.items()}
            l16 = forward(t16, ids, hid)
            same16 = (l16.argmax(-1) == ref.argmax(-1)).mean()
            print(f"{s[:30]}: max |p - onnxruntime| {np.abs(p - ref).max():.2e}, argmax agreement {same:.3f}, f16 {same16:.3f}")
    if worst > 1e-3:
        print("the NumPy forward pass does not match onnxruntime", file=sys.stderr)
        return 1
    params = sum(v.size for v in t.values())
    meta = {
        "lang": "diac-ar",
        "kind": "model",
        "task": "diacritise",
        "language": "ar",
        "arch": "sarf",
        "d_model": str(t["char_emb"].shape[1]),
        "heads": "8",
        "blocks": "3",
        "numeral": "#",
        "parameters": str(params),
        "source": f"libtashkeel {args.revision} crates/core/data/ort/model.onnx (Musharraf Omer, MIT licence); a Sarf model of the Hareef project (MIT)".replace("  ", " "),
        "licence": "MIT",
        "training-data": "not documented by the authors (a corpus of Classical and Modern Standard Arabic shared without a licence)",
    }
    write_pack(args.out, t, maps, meta, args.dtype)
    print(f"wrote {args.out} ({args.out.stat().st_size} bytes, {params} parameters, {args.dtype})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
