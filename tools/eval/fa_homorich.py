#!/usr/bin/env python3
"""Persian improved mode on the HomoRich sentences held out from the word list.

    python tools/eval/fa_homorich.py HOMORICH.parquet [--n 2000] [--out tools/eval/results]

HomoRich (huggingface.co/datasets/MahtaFetrat/HomoRich-G2P-Persian, CC0 1.0;
needs ``pyarrow``) gives Persian sentences with a phoneme transcription that
writes the ezafe. tools/fa_lexicon.py builds the vowelled word list from the
90 % of its sentences whose hash is below 900; this script draws ``--n`` of
the other 10 % (no digits or Latin letters; a fixed seed) and compares, word
by word and as a phoneme error rate, uccharan's improved mode and espeak-ng's
Persian voice with the transcription, in the broad comparison of
``bho_eval.py --lang fa`` (no stress; HomoRich's letters in uccharan's
symbols). Words whose transcription ends in an ezafe are counted separately,
which measures the ezafe rules. The held-out sentences share words, and many
share frames, with the 90 % the list was built from (HomoRich repeats
sentence frames around its homographs), so word readings here are not unseen
words; the ezafe decisions are made in sentences not seen.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import random
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from bho_eval import norm  # noqa: E402
from common import align, load_oracle, run_uccharan  # noqa: E402
from fa_lexicon import MAP, split_ezafe  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("parquet")
    ap.add_argument("--n", type=int, default=2000)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    import pyarrow.parquet as pq  # type: ignore[import-not-found]

    t = pq.read_table(args.parquet).to_pydict()
    rows = []
    seen = set()
    for g, p in zip(t["Grapheme"], t["Phoneme"]):
        g, p = " ".join((g or "").split()), " ".join((p or "").split())
        if not g or g in seen or int(hashlib.sha1(g.encode()).hexdigest(), 16) % 1000 < 900:
            continue
        seen.add(g)
        if re.search("[0-9۰-۹٠-٩A-Za-z]", g):
            continue
        words = re.findall(r"[ء-غف-ٰٟپچژکگیۀ‌]+", g)
        if len(words) != len(p.split()):
            continue
        rows.append((g, p, words))
    random.Random(20261127).shuffle(rows)
    rows = rows[: args.n]
    texts = [r[0] for r in rows]
    def hiatus(w: str) -> str:
        # As tools/fa_lexicon.py writes the list: i glides before a vowel,
        # other vowels meet with a glottal stop.
        w = re.sub("i(?=[aeoɑu])", "ij", w)
        return re.sub("(?<=[aeoɑu])(?=[aeiouɑ])", "ʔ", w)

    want = [" ".join(hiatus("".join(MAP.get(c, c) for c in w)) for w in r[1].split()) for r in rows]
    ezafe = [[split_ezafe(w, ph)[1] for w, ph in zip(r[2], r[1].split())] for r in rows]
    systems = {"uccharan improved": run_uccharan(texts, "fa", normalize="natural", extra=("--improved",))}
    oracle = load_oracle()
    if oracle is not None:
        systems["espeak-ng fa (reference)"] = [oracle.phonemize(x, "fa") for x in texts]
    res = {"lang": "fa", "set": "HomoRich held-out", "sentences": len(rows), "systems": {}}
    for name, outs in systems.items():
        err = tot = wok = wn = eok = en = 0
        for w, o, ez in zip(want, outs, ezafe):
            a, b = norm(w, "fa"), norm(o, "fa")
            d, _ = align(list(a), list(b))
            err += d
            tot += len(a)
            aw, bw = a.split(), b.split()
            if len(aw) == len(bw):
                for x, y, e in zip(aw, bw, ez):
                    wok += x == y
                    wn += 1
                    if e:
                        eok += x == y
                        en += 1
        res["systems"][name] = {"per": err / max(1, tot), "word_accuracy": wok / max(1, wn), "ezafe_words_accuracy": eok / max(1, en), "ezafe_words": en}
        print(f"{name:26s} PER {100 * err / max(1, tot):5.2f}%  words {100 * wok / max(1, wn):5.1f}% of {wn}  words with an ezafe {100 * eok / max(1, en):5.1f}% of {en}")
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / "fa_homorich_heldout.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
