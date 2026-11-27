#!/usr/bin/env python3
"""Russian and Ukrainian gold-set evaluation (improved mode).

Scores the hand-written gold set ``gold/<lang>/gold.tsv`` (see its header)
for uccharan's improved mode, without and with the optional stress pack
(``--pack data/packs/stress-<lang>.ucd``), and for the espeak-ng voice of
the language as a yardstick (its symbols differ from the gold set's, so its
row measures how far the reference voice is from the gold transcription,
not a target). Words: exact match with stress marks, and without them.
Sentences: phoneme error rate (NFD code points, stress marks counted) and
exact match. Only tie bars and punctuation are removed before comparing.

    python tools/eval/cyr_gold.py --lang ru --split heldout --pack data/packs/stress-ru.ucd
"""

from __future__ import annotations

import argparse
import json
import re
import unicodedata
from pathlib import Path

from common import align, load_oracle, run_uccharan

HERE = Path(__file__).resolve().parent


def norm(s: str) -> str:
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[͡‿.,?!;:]", "", s)
    return " ".join(s.split())


def unstressed(s: str) -> str:
    return s.replace("ˈ", "").replace("ˌ", "")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--lang", default="ru")
    ap.add_argument("--split", default="dev", choices=["dev", "heldout", "all"])
    ap.add_argument("--pack", help="the stress pack (stress-<lang>.ucd)")
    ap.add_argument("--show", default="", help="print failures of this system (dev only)")
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    lines = (HERE / "gold" / args.lang / "gold.tsv").read_text(encoding="utf-8").splitlines()
    rows = [l.split("\t") for l in lines if l and not l.startswith("#")]
    rows = [r for r in rows if args.split in ("all", r[6])]
    texts = [r[2] for r in rows]
    systems = {}
    oracle = load_oracle()
    if oracle is not None:
        systems[f"espeak-ng {args.lang}"] = [oracle.phonemize(t, args.lang) for t in texts]
    systems["uccharan compatible"] = run_uccharan(texts, args.lang, normalize="natural")
    systems["uccharan improved"] = run_uccharan(texts, args.lang, normalize="natural", extra=("--improved",))
    if args.pack:
        systems["uccharan improved + pack"] = run_uccharan(
            texts, args.lang, normalize="natural", extra=("--improved", "--pack", args.pack)
        )
    res = {"lang": args.lang, "split": args.split, "systems": {}}
    nw = sum(r[1] == "word" for r in rows)
    ns = sum(r[1] == "sentence" for r in rows)
    print(f"{args.lang} gold ({args.split}): words {nw}, sentences {ns}")
    for name, outs in systems.items():
        wok = wok_ns = sok = 0
        err = tot = 0
        for r, o in zip(rows, outs):
            got = norm(o)
            wants = [norm(x) for x in r[3].split("|")]
            want = min(wants, key=lambda w: align(list(w), list(got))[0])
            if r[1] == "word":
                # A hyphenated word may come out as two words.
                got = got.replace(" ", "")
                wants = [w.replace(" ", "") for w in wants]
                ok = got in wants
                wok += ok
                wok_ns += unstressed(got) in [unstressed(w) for w in wants]
            else:
                d, _ = align(list(want), list(got))
                err += d
                tot += len(want)
                ok = got == want
                sok += ok
            if not ok and args.show and args.show in name and args.split == "dev":
                print("   FAIL", r[0], "|", got, "| want", want)
        res["systems"][name] = {
            "word_accuracy": wok / max(1, nw),
            "word_accuracy_without_stress": wok_ns / max(1, nw),
            "sentence_per": err / max(1, tot),
            "sentence_exact": sok / max(1, ns),
        }
        print(
            f"  {name:28s} words {100 * wok / max(1, nw):5.1f}% (without stress {100 * wok_ns / max(1, nw):5.1f}%)"
            f"  sentences PER {100 * err / max(1, tot):5.2f}%  exact {100 * sok / max(1, ns):5.1f}%"
        )
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / f"{args.lang}_gold_{args.split}.json").write_text(
            json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
