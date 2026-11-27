#!/usr/bin/env python3
"""Build the Arabic sets with full short-vowel marks (tashkeel).

    pip install pyarrow fsspec aiohttp
    python tools/eval/build_ar_sets.py

Arabic is normally written without its short vowels, so Arabic is measured
twice: on text as people write it (``ar_dev.tsv``, ``ar_heldout.tsv`` from
Tatoeba, built by ``build_lang_sets.py``) and on fully marked text, where the
reading is fixed by the marks. This script writes the marked sets:

* ``ar_diac_dev.tsv`` and ``ar_diac_heldout.tsv``: 1,000 sentences each of
  ClArTTS (MBZUAI, CC BY 4.0: the manually marked transcripts of a Classical
  Arabic audiobook), split by a hash of the utterance name as the other sets
  are. Only the ``text`` and ``file`` columns of its Parquet files are read
  (HTTP range requests), never the audio.
* ``ar_diac_tatoeba.tsv``: Tatoeba sentences (CC BY 2.0 FR) in the held-out
  half of the hash whose letters carry at least 0.6 marks each (fully or almost
  fully marked Modern Standard Arabic).

A vowel mark typed before shadda is moved after it (shadda first), the order
of the transcripts the Arabic Piper voice was trained on and of the output of
diacritisers: espeak-ng 1.51 drops a vowel typed before shadda, a slip the
voices never heard. The held-out sets also serve to measure diacritisation (the marks are
removed, restored and compared: ``ar_diac_eval.py``). Evaluation input only.
"""

from __future__ import annotations

import argparse
import bz2
import hashlib
import random
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
CLARTTS = "https://huggingface.co/datasets/MBZUAI/ClArTTS/resolve/main/data/"
FILES = ["test-00000-of-00001.parquet"] + [f"train-{i:05d}-of-00026.parquet" for i in range(26)]
MARKS = set("ًٌٍَُِّْ")


def bucket(key: str) -> int:
    return int(hashlib.sha1(key.encode()).hexdigest(), 16) % 1000


def shadda_first(t: str) -> str:
    return re.sub("([\u064b-\u0650])\u0651", "\u0651\\1", t)


def marked_ratio(t: str) -> float:
    letters = sum("ء" <= c <= "ي" for c in t)
    return sum(c in MARKS for c in t) / max(1, letters)


def clartts(work: Path) -> list[tuple[str, str]]:
    cache = work / "clartts_text.tsv"
    if not cache.exists():
        import fsspec  # type: ignore[import-not-found]
        import pyarrow.parquet as pq  # type: ignore[import-not-found]

        lines = []
        for name in FILES:
            with fsspec.open(CLARTTS + name, "rb", block_size=1 << 20) as fh:
                t = pq.ParquetFile(fh).read(columns=["file", "text"])
            for f, s in zip(t.column("file").to_pylist(), t.column("text").to_pylist()):
                lines.append(f"{f}\t{' '.join(s.split())}\n")
        cache.write_text("".join(lines), encoding="utf-8")
    rows = []
    for line in cache.read_text(encoding="utf-8").splitlines():
        f, s = line.split("\t", 1)
        rows.append((f"clartts-{f.removesuffix('.wav')}", shadda_first(s)))
    return rows


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--work", type=Path, default=HERE / ".work")
    ap.add_argument("--n", type=int, default=1000)
    args = ap.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    rows = [r for r in clartts(args.work) if 8 <= len(r[1]) <= 200 and marked_ratio(r[1]) >= 0.6]
    rng = random.Random(20261127)
    for name, keep in (("dev", lambda b: b < 500), ("heldout", lambda b: b >= 500)):
        part = [r for r in rows if keep(bucket(r[0]))]
        rng.shuffle(part)
        chosen = sorted(part[: args.n])
        path = HERE / "data" / f"ar_diac_{name}.tsv"
        path.write_text("".join(f"{i}\t{t}\n" for i, t in chosen), encoding="utf-8")
        print(f"{path.name}: {len(chosen)} sentences (ClArTTS, CC BY 4.0; evaluation only)")
    tatoeba = args.work / "ara_sentences.tsv.bz2"
    if tatoeba.exists():
        held = []
        with bz2.open(tatoeba, "rt", encoding="utf-8") as fh:
            for line in fh:
                f = line.rstrip("\n").split("\t")
                if len(f) >= 3 and bucket(f[0]) >= 500 and 8 <= len(f[2]) <= 200 and marked_ratio(f[2]) >= 0.6:
                    held.append((f[0], shadda_first(" ".join(f[2].split()))))
        held.sort()
        path = HERE / "data" / "ar_diac_tatoeba.tsv"
        path.write_text("".join(f"{i}\t{t}\n" for i, t in held), encoding="utf-8")
        print(f"{path.name}: {len(held)} sentences (Tatoeba, CC BY 2.0 FR; evaluation only)")
    else:
        print("ar_diac_tatoeba.tsv: run build_lang_sets.py ar with the same --work first")


if __name__ == "__main__":
    main()
