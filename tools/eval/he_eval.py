#!/usr/bin/env python3
"""Hebrew: compatible mode against the phonemes Piper's Hebrew voice was
trained on, espeak-ng's Hebrew voice, and the diacritisation pack.

The Piper voice he_IL-saspeech-medium (``phoneme_type: hebrew``) is read by
Piper's own Hebrew phonemiser (piper1-gpl 1.6+, ``piper.phonemize_hebrew``):
Nakdimon restores the points, then a rule-based reader writes IPA. That
phonemiser is GPL; it is only **run** here, as a black box, from a checkout
given with ``--piper-src`` (nothing is copied from it, and its output is never
written to the repository: only aggregate numbers and a few examples go to the
result file). espeak-ng's Hebrew voice (``he``) is run as well, for the
record: it reads points as letter names and leaves out the vowels of the words
it does not list, and no voice learned its output.

Measured on ``tools/eval/data/he_<set>.tsv`` (Tatoeba, unpointed as written):

* uccharan compatible mode, rule layer only (no pack) and with the
  ``diac-he`` pack, against Piper's phonemiser on the same text;
* the reader alone: uccharan and Piper's reader on the same pointed text
  (the pack's points), so that only the reading differs;
* espeak-ng against Piper's phonemiser, and uccharan against espeak-ng.

PER = edit distance over code points / reference length, words separated by
single spaces, punctuation removed. ``--nakdimon-tests DIR`` (the
``tests/new/expected`` folder of github.com/elazarg/nakdimon, modern text held
out from Nakdimon's training; evaluation input only) adds the pack's own
accuracy: the points of each letter (vowel, dagesh, shin/sin dot) compared
with the hand-pointed text: DER (letters with any point wrong) and WER (words
with any letter wrong).

    python tools/eval/he_eval.py --set heldout --piper-src /path/piper1-gpl/src \\
        --pack /path/to/diac-he.ucd --nakdimon-tests /path/nakdimon/tests/new/expected --out tools/eval/results
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import subprocess
import sys
import types
from pathlib import Path

from common import align, find_binary, load_oracle, read_tsv

DATA = Path(__file__).resolve().parent / "data"
POINTS = re.compile("[֑-ׇֽֿׁׂׅׄ]")


def piper_phonemiser(src: Path):
    """Piper's HebrewPhonemizer, imported from a source checkout without
    importing the rest of the package (which needs its compiled parts)."""
    pkg = types.ModuleType("piper")
    pkg.__path__ = [str(src / "piper")]
    sys.modules["piper"] = pkg
    spec = importlib.util.spec_from_file_location("piper.hebrew", src / "piper/hebrew/__init__.py", submodule_search_locations=[str(src / "piper/hebrew")])
    mod = importlib.util.module_from_spec(spec)
    sys.modules["piper.hebrew"] = mod
    spec.loader.exec_module(mod)
    spec = importlib.util.spec_from_file_location("piper.phonemize_hebrew", src / "piper/phonemize_hebrew.py")
    ph = importlib.util.module_from_spec(spec)
    sys.modules["piper.phonemize_hebrew"] = ph
    spec.loader.exec_module(ph)
    p = ph.HebrewPhonemizer()
    return lambda text: " ".join("".join("".join(s) for s in p.phonemize(text)).split())


def clean(s: str) -> str:
    s = re.sub(r"\([a-z-]+\)", "", s)
    s = re.sub(r"[.,;:!?\"«»()]", " ", s)
    return " ".join(s.split())


def run(lines: list[str], *extra: str, binary: str | None = None) -> list[str]:
    args = [find_binary(binary), "-l", "he", "--no-punctuation", "--normalize", "espeak", *extra]
    out = subprocess.run(args, input="\n".join(lines) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    return [clean(o) for o in out[: len(lines)]]


def per(refs: list[str], hyps: list[str]) -> dict:
    err = tot = exact = 0
    for r, h in zip(refs, hyps):
        d, _ = align(list(r), list(h))
        err += d
        tot += len(r)
        exact += d == 0
    nostress = sum(align(list(r.replace("ˈ", "")), list(h.replace("ˈ", "")))[0] for r, h in zip(refs, hyps))
    return {"per": err / max(1, tot), "per_without_stress": nostress / max(1, sum(len(r.replace("ˈ", "")) for r in refs)), "exact_sentence": exact / max(1, len(refs))}


def letters_with_points(text: str) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    for c in text:
        if POINTS.match(c):
            if out:
                out[-1] = (out[-1][0], out[-1][1] + c)
        elif "א" <= c <= "ת":
            out.append((c, ""))
    # Points in a fixed order; meteg and rafe are not scored.
    return [(c, "".join(sorted(p.replace("ֽ", "").replace("ֿ", "")))) for c, p in out]


def diacritisation(folder: Path, pack: Path, binary: str | None) -> dict:
    gold_lines = []
    for f in sorted(folder.rglob("*.txt")):
        gold_lines += [line.strip() for line in f.read_text(encoding="utf-8").splitlines() if line.strip()]
    bare = [POINTS.sub("", g) for g in gold_lines]
    args = [find_binary(binary), "-l", "he", "-p", "diacritised", "--pack", str(pack)]
    out = subprocess.run(args, input="\n".join(bare) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")[: len(bare)]
    let_err = let_n = w_err = w_n = 0
    for g, o in zip(gold_lines, out):
        for gw, ow in zip(g.split(), o.split()):
            gl, ol = letters_with_points(gw), letters_with_points(ow)
            if not gl or len(gl) != len(ol):
                continue
            bad = sum(a != b for a, b in zip(gl, ol))
            let_err += bad
            let_n += len(gl)
            w_err += bad > 0
            w_n += 1
    return {"lines": len(gold_lines), "letters": let_n, "words": w_n, "der": let_err / max(1, let_n), "wer": w_err / max(1, w_n)}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--set", default="heldout")
    ap.add_argument("--piper-src", type=Path, help="the src folder of a piper1-gpl checkout (1.6 or later)")
    ap.add_argument("--pack", type=Path, help="a diac-he pack built with tools/model_packs/nakdimon.py")
    ap.add_argument("--nakdimon-tests", type=Path, help="tests/new/expected of github.com/elazarg/nakdimon")
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--out", type=Path)
    ap.add_argument("--uccharan-bin")
    args = ap.parse_args()
    rows = read_tsv(DATA / f"he_{args.set}.tsv")
    texts = [t for _, t in rows]
    res: dict = {"language": "he", "set": args.set, "sentences": len(rows), "systems": {}}
    rule = run(texts, binary=args.uccharan_bin)
    packed = run(texts, "--pack", str(args.pack), binary=args.uccharan_bin) if args.pack else None
    oracle = load_oracle()
    espeak = [clean(oracle.phonemize(t, "he")) for t in texts] if oracle else None
    if args.piper_src:
        piper = piper_phonemiser(args.piper_src)
        ref = [clean(piper(t)) for t in texts]
        res["reference"] = "Piper 1.6 Hebrew phonemiser (Nakdimon + its reader), run as a black box"
        res["systems"]["uccharan compatible, rule layer"] = per(ref, rule)
        if packed:
            res["systems"]["uccharan compatible + diac-he"] = per(ref, packed)
            # The reader alone: both read the same pointed text.
            dotted = subprocess.run([find_binary(args.uccharan_bin), "-l", "he", "-p", "diacritised", "--pack", str(args.pack)],
                                    input="\n".join(texts) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")[: len(texts)]
            res["systems"]["uccharan compatible on pointed text (reader alone)"] = per([clean(piper(d)) for d in dotted], run(dotted, binary=args.uccharan_bin))
        if espeak:
            res["systems"]["espeak-ng he"] = per(ref, espeak)
        if args.show:
            worst = sorted(((align(list(r), list(h))[0], t, r, h) for t, r, h in zip(texts, ref, packed or rule)), reverse=True)
            for d, t, r, h in worst[: args.show]:
                print(f"  {t}\n    ref {r}\n    got {h}")
        res["examples"] = [{"text": t, "reference": r, "uccharan": h} for t, r, h in list(zip(texts, ref, packed or rule))[:8]]
    if espeak:
        res["against_espeak_ng"] = {"espeak-ng": oracle.version(), "uccharan compatible, rule layer": per(espeak, rule)}
        if packed:
            res["against_espeak_ng"]["uccharan compatible + diac-he"] = per(espeak, packed)
    if args.nakdimon_tests and args.pack:
        res["diacritisation"] = diacritisation(args.nakdimon_tests, args.pack, args.uccharan_bin)
    print(json.dumps(res, ensure_ascii=False, indent=1))
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / f"agreement_he_{args.set}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
