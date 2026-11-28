#!/usr/bin/env python3
"""Build the Hebrew diacritisation model pack (``diac-he.ucd``) from Nakdimon's ONNX model.

    pip install onnx onnxruntime numpy
    pip download --no-deps nakdimon==0.2.1 -d /tmp/nak && unzip /tmp/nak/nakdimon-0.2.1-py3-none-any.whl -d /tmp/nak
    python tools/model_packs/nakdimon.py /tmp/nak/nakdimon/data/Nakdimon.onnx --out data/packs/diac-he.ucd

Nakdimon (Elazar Gershuni and Yuval Pinter, "Restoring Hebrew Diacritics
Without a Dictionary", Findings of NAACL 2022; MIT licence) is a character
model: an embedding of 43 symbols (the 27 Hebrew letters with final forms
(final forms included), space, eleven punctuation signs, and three classes: other letters,
digits, Yiddish digraphs), two bidirectional LSTMs of 400 units whose
directions are summed, a dense layer, and three classifiers per character:
the vowel point (16 classes), dagesh (3) and the shin/sin dot (4). Piper's
Hebrew phonemiser runs the same weights before reading the text.

This script reads the weights out of the ONNX graph, re-implements the
forward pass in NumPy, checks it against onnxruntime on sample sentences
(probabilities and every predicted class), and writes a uccharan pack (see
``crates/uccharan/src/model/``): ``META`` (``kind=model``, ``task=diacritise``,
``arch=nakdimon``), ``VOCB`` (``input``: character to symbol, with the
characters read as another; ``niqqud``, ``dagesh``, ``sin``: class to marks)
and ``TNSR`` (16-bit floats by default).

Nothing here is needed at run time; the pack is built once and published as
an optional download.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
import sys
from pathlib import Path

import numpy as np

SAMPLES = [
    "שלום עולם",
    "אני אוהב את הספר הזה.",
    "מה שלומך היום? טוב, תודה!",
    "הילדים הלכו לבית הספר בבוקר, ואחר כך חזרו הביתה.",
    "המחיר הוא 50 שקלים (בערך), כך אמרו ב-2024.",
]

RAFE = "ֿ"
LETTERS = [chr(c) for c in range(0x05D0, 0x05EA + 1)]
VALID = [" ", "!", '"', "'", "(", ")", ",", "-", ".", ":", ";", "?"] + LETTERS
SPECIAL = ["H", "O", "5"]
INPUT = [""] + SPECIAL + VALID  # id 0 is padding
NIQQUD = [""] + [RAFE] + [chr(c) for c in range(0x05B0, 0x05BC + 1)] + ["ַ"]
DAGESH = ["", RAFE, "ּ"]
SIN = ["", RAFE, "ׁ", "ׂ"]
# Characters the model reads as another (nakdimon/hebrew.py, normalize()).
ALIASES = {"\n": " ", "\t": " ", "־": "-", "‒": "-", "–": "-", "—": "-", "―": "-", "−": "-", "[": "(", "]": ")",
           "´": "'", "‘": "'", "’": "'", "“": '"', "”": '"', "״": '"', "…": ",", "ײ": "H", "װ": "H", "ױ": "H"}
CAN_DAGESH = "בגדהוזטיכלמנספצקשתךף"
CAN_SIN = "ש"
CAN_NIQQUD = "אבגדהוזחטיכלמנסעפצקרשתךן"
UNITS = 400


def symbol(c: str) -> int:
    # As nakdimon/hebrew.py normalize(): the final letters are in the letter
    # range and keep their own symbols.
    if c in INPUT[1:]:
        return INPUT.index(c)
    c = ALIASES.get(c, c)
    if c in INPUT[1:]:
        return INPUT.index(c)
    if c.isdigit():
        return INPUT.index("5")
    return INPUT.index("O")


def load(path: Path) -> dict[str, np.ndarray]:
    import onnx
    from onnx import numpy_helper

    g = onnx.load(str(path)).graph
    init = {t.name: numpy_helper.to_array(t).astype(np.float32) for t in g.initializer if t.data_type == 1}

    def find(suffix: str) -> np.ndarray:
        hits = [v for k, v in init.items() if k.endswith(suffix)]
        if len(hits) != 1:
            raise SystemExit(f"tensor {suffix}: {len(hits)} matches")
        return hits[0]

    w = {"emb": find("embedding/embedding_lookup/7339:0")}
    # Kernel, recurrent kernel and bias of each LSTM direction, in the order
    # the graph's MatMul and Add nodes use them (x·kernel + h·recurrent + b).
    for name, (layer, d, a, b, c) in {
        "l0.f": ("bidirectional", "forward_lstm", 3, 4, 5),
        "l0.b": ("bidirectional", "backward_lstm", 15, 16, 17),
        "l1.f": ("bidirectional_1", "forward_lstm_1", 27, 28, 29),
        "l1.b": ("bidirectional_1", "backward_lstm_1", 39, 40, 41),
    }.items():
        pre = f"model/{layer}/{d}/PartitionedCall/input/"
        w[f"{name}.W"] = init[f"Func/{pre}_{a}:0"]
        w[f"{name}.U"] = init[f"Func/{pre}_{b}:0"]
        w[f"{name}.b"] = init[f"Func/{pre}_{c}:0"]
    w["dense.w"] = find("model/dense/Tensordot/ReadVariableOp:0")
    w["dense.b"] = find("model/dense/BiasAdd/ReadVariableOp:0")
    for head in "NDS":
        w[f"{head}.w"] = find(f"model/{head}/Tensordot/ReadVariableOp:0")
        w[f"{head}.b"] = find(f"model/{head}/BiasAdd/ReadVariableOp:0")
    return w


def sigmoid(x):
    return 1.0 / (1.0 + np.exp(-x))


def lstm(x, W, U, b, reverse=False):
    t, h = x.shape[0], U.shape[0]
    gx = x @ W + b
    hs = np.zeros((t, h), np.float32)
    hh = np.zeros(h, np.float32)
    cc = np.zeros(h, np.float32)
    steps = range(t - 1, -1, -1) if reverse else range(t)
    for s in steps:
        g = gx[s] + hh @ U
        i, f, c, o = g[:h], g[h:2 * h], g[2 * h:3 * h], g[3 * h:]
        cc = sigmoid(f) * cc + sigmoid(i) * np.tanh(c)
        hh = sigmoid(o) * np.tanh(cc)
        hs[s] = hh
    return hs


def forward(w, ids):
    x = w["emb"][ids]
    for k in (0, 1):
        x = lstm(x, w[f"l{k}.f.W"], w[f"l{k}.f.U"], w[f"l{k}.f.b"]) + lstm(x, w[f"l{k}.b.W"], w[f"l{k}.b.U"], w[f"l{k}.b.b"], True)
    x = x @ w["dense.w"] + w["dense.b"]
    return [x @ w[f"{h}.w"] + w[f"{h}.b"] for h in "NDS"]


def softmax(x):
    e = np.exp(x - x.max(-1, keepdims=True))
    return e / e.sum(-1, keepdims=True)


def check(path: Path, w) -> None:
    import onnxruntime as ort

    sess = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    name = sess.get_inputs()[0].name
    worst = 0.0
    for s in SAMPLES:
        ids = np.array([symbol(c) for c in s], np.int64)
        ref = sess.run(None, {name: ids[None, :].astype(np.int32)})
        got = forward(w, ids)
        for r, g in zip(ref, got):
            worst = max(worst, float(np.abs(softmax(r[0]) - softmax(g)).max()))
            if (r[0].argmax(-1) != g.argmax(-1)).any():
                raise SystemExit(f"class mismatch on {s!r}")
    print(f"NumPy forward pass agrees with onnxruntime: max probability difference {worst:.2e}")
    if worst > 1e-4:
        raise SystemExit("too far from onnxruntime")


def to_f16(a: np.ndarray) -> np.ndarray:
    return a.astype("<f2")


def write_pack(path: Path, t: dict[str, np.ndarray], meta: dict[str, str], dtype: str) -> None:
    names = sorted(t)
    head = bytearray(struct.pack("<I", len(names)))
    for n in names:
        a = t[n]
        nb = n.encode()
        head += struct.pack("<B", len(nb)) + nb + struct.pack("<BB", 0, a.ndim) + struct.pack(f"<{a.ndim}I", *a.shape) + b"\0" * 8
    while len(head) % 4:
        head += b"\0"
    body = bytearray()
    fix = []
    for n in names:
        a = t[n]
        half = dtype == "f16" and a.size >= 64
        raw = to_f16(a).tobytes() if half else a.astype("<f4").tobytes()
        fix.append((len(head) + len(body), len(raw), 1 if half else 0))
        body += raw
        while len(body) % 4:
            body += b"\0"
    sec = bytearray(head) + body
    pos = 4
    for n, (off, ln, ty) in zip(names, fix):
        pos += 1 + len(n.encode())
        sec[pos] = ty
        pos += 2 + 4 * t[n].ndim
        struct.pack_into("<II", sec, pos, off, ln)
        pos += 8
    vocab = []
    cps = lambda s: "+".join(f"{ord(c):x}" for c in s)  # noqa: E731
    chars = sorted(set(INPUT[1:]) | set(ALIASES))
    for c in chars:
        if c in ("H", "O", "5"):
            continue
        vocab.append(f"input\t{symbol(c)}\t{cps(c)}")
    vocab.append(f"input\t{INPUT.index('O')}\t{cps('O')}")
    vocab.append(f"input\t{INPUT.index('5')}\t{cps('5')}")
    for table, items in (("niqqud", NIQQUD), ("dagesh", DAGESH), ("sin", SIN)):
        for i, s in enumerate(items):
            vocab.append(f"{table}\t{i}\t{cps(s.replace(RAFE, ''))}")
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
    ap.add_argument("onnx", type=Path, help="Nakdimon.onnx from the nakdimon wheel (0.2.1)")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--dtype", choices=["f16", "f32"], default="f16")
    args = ap.parse_args()
    w = load(args.onnx)
    check(args.onnx, w)
    if args.dtype == "f16":
        w16 = {k: (v.astype(np.float16).astype(np.float32) if v.size >= 64 else v) for k, v in w.items()}
        agree = all((a.argmax(-1) == b.argmax(-1)).all() for s in SAMPLES for a, b in zip(forward(w, [symbol(c) for c in s]), forward(w16, [symbol(c) for c in s])))
        print("16-bit weights give the same classes on the samples:", agree)
    meta = {
        "kind": "model",
        "lang": "diac-he",
        "task": "diacritise",
        "language": "he",
        "arch": "nakdimon",
        "units": str(UNITS),
        "numeral": "5",
        "other": "O",
        "dagesh-letters": CAN_DAGESH,
        "sin-letters": CAN_SIN,
        "niqqud-letters": CAN_NIQQUD,
        "source": "Nakdimon 0.2.1 (github.com/elazarg/nakdimon, PyPI nakdimon), nakdimon/data/Nakdimon.onnx sha256 "
        + hashlib.sha256(args.onnx.read_bytes()).hexdigest(),
        "license": "MIT (weights and code, Copyright 2022 Elazar Gershuni); training data: see DATA_LICENSES.md",
    }
    write_pack(args.out, w, meta, args.dtype)
    print(f"wrote {args.out} ({args.out.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
