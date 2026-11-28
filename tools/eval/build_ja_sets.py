#!/usr/bin/env python3
"""Build the Japanese evaluation sets.

    python tools/eval/build_ja_sets.py --work /path/to/downloads

Sentences come from the Tatoeba Japanese export and their readings from
Tatoeba's transcriptions export (both CC BY 2.0 FR): the furigana of the
sentence (``[漢字|かん|じ]``), kept only where a Tatoeba member wrote or
reviewed it (the transcriptions without a user name are machine-made and
are left out, since they come from a morphological analyser). The split is
fixed by a hash of the sentence id, as for the other languages: ids hashing
below 500 of 1000 are ``dev`` (rules may be tuned on them), the rest
``heldout`` (never used for tuning). Writes

* ``tools/eval/data/ja_dev.tsv``, ``ja_heldout.tsv`` (``id<TAB>text``);
* ``tools/eval/data/ja_reading_dev.tsv``, ``ja_reading_heldout.tsv``
  (``id<TAB>text<TAB>reading``), the reading in kana as the furigana give it.

Evaluation input only; nothing here is shipped.
"""

from __future__ import annotations

import argparse
import bz2
import csv
import hashlib
import random
import re
import tarfile
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
SENTENCES = "https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2"
TRANSCRIPTIONS = "https://downloads.tatoeba.org/exports/transcriptions.tar.bz2"


def fetch(url: str, dest: Path) -> Path:
    if not dest.exists():
        req = urllib.request.Request(url, headers={"User-Agent": "uccharan-eval/0.2"})
        with urllib.request.urlopen(req, timeout=300) as r:
            dest.write_bytes(r.read())
    return dest


def bucket(key: str) -> int:
    return int(hashlib.sha1(key.encode()).hexdigest(), 16) % 1000


def reading(furigana: str) -> str | None:
    """The kana of a furigana transcription: ``[漢字|かん|じ]`` -> かんじ."""
    out = re.sub(r"\[([^|\]]+)\|([^\]]+)\]", lambda m: m.group(2).replace("|", ""), furigana)
    if "[" in out or "]" in out or re.search(r"[㐀-鿿]", out):
        return None
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--work", type=Path, default=HERE / ".work")
    ap.add_argument("--dev", type=int, default=1000)
    ap.add_argument("--heldout", type=int, default=2000)
    args = ap.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    texts: dict[str, str] = {}
    with bz2.open(fetch(SENTENCES, args.work / "jpn_sentences.tsv.bz2"), "rt", encoding="utf-8") as fh:
        for line in fh:
            f = line.rstrip("\n").split("\t")
            if len(f) >= 3 and 4 <= len(f[2]) <= 120:
                texts[f[0]] = f[2]
    readings: dict[str, str] = {}
    with tarfile.open(fetch(TRANSCRIPTIONS, args.work / "transcriptions.tar.bz2")) as tar:
        member = tar.extractfile("transcriptions.csv")
        assert member is not None
        for raw in member:
            f = raw.decode("utf-8").rstrip("\n").split("\t")
            if len(f) == 5 and f[1] == "jpn" and f[3] not in ("", "\\N") and f[0] in texts:
                r = reading(f[4])
                if r:
                    readings[f[0]] = r
    rows = sorted((i, texts[i], r) for i, r in readings.items())
    rng = random.Random(20261128)
    for name, part, n in (
        ("dev", [r for r in rows if bucket(r[0]) < 500], args.dev),
        ("heldout", [r for r in rows if bucket(r[0]) >= 500], args.heldout),
    ):
        rng.shuffle(part)
        chosen = sorted(part[:n], key=lambda r: int(r[0]))
        (HERE / "data" / f"ja_{name}.tsv").write_text("".join(f"{i}\t{t}\n" for i, t, _ in chosen), encoding="utf-8")
        (HERE / "data" / f"ja_reading_{name}.tsv").write_text(
            "".join(f"{i}\t{t}\t{r}\n" for i, t, r in chosen), encoding="utf-8"
        )
        print(f"ja_{name}.tsv, ja_reading_{name}.tsv: {len(chosen)} sentences (Tatoeba, CC BY 2.0 FR; evaluation only)")


if __name__ == "__main__":
    main()
