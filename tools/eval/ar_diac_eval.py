#!/usr/bin/env python3
"""Arabic without its short vowels: diacritisation accuracy and reading.

    cargo build --release -p uccharan --features models
    python tools/eval/ar_diac_eval.py --set heldout --pack data/packs/diac-ar.ucd

The fully marked sentences of ``ar_diac_<set>.tsv`` (and ``ar_diac_tatoeba.tsv``)
lose their marks (fatha, kasra, damma, tanwin, shadda, sukun) and are read again:

* **DER / WER** of the diacritisation model (``-p diacritised``): per Arabic
  letter, its marks against the original's (shadda and vowel in either
  order), over all letters and over the letters the original marks; a word
  is wrong when one of its letters is. "Without case ending" leaves out the
  last letter of each word.
* **PER of the reading**: compatible mode on the unmarked sentence, with and
  without the model pack, against espeak-ng on the *marked* sentence (what
  the Arabic Piper voice was trained on); and espeak-ng's own reading of the
  unmarked sentence against the same reference, for scale.

Reference output is produced at run time and never written to the repository.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import time
from pathlib import Path

from common import align, find_binary, load_oracle, nfd, read_tsv, run_uccharan

DATA = Path(__file__).resolve().parent / "data"
MARKS = "ًٌٍَُِّْ"
LETTER = re.compile("[ء-ي]")


def strip(t: str) -> str:
    return "".join(c for c in t if c not in MARKS)


def letters(t: str) -> list[list[tuple[str, str]]]:
    """Words as lists of (letter, marks in canonical order)."""
    out = []
    for w in t.split():
        cur: list[tuple[str, str]] = []
        for c in w:
            if c in MARKS:
                if cur:
                    cur[-1] = (cur[-1][0], cur[-1][1] + c)
            elif LETTER.match(c):
                cur.append((c, ""))
        cur = [(l, "".join(sorted(m, key=lambda x: (x != "ّ", x)))) for l, m in cur]
        if cur:
            out.append(cur)
    return out


def der(gold: list[str], hyp: list[str]) -> dict:
    n = {k: 0 for k in ("letters", "letters_err", "marked", "marked_err", "nocase", "nocase_err", "words", "words_err", "words_nocase_err")}
    skipped = 0
    for g, h in zip(gold, hyp):
        gw, hw = letters(g), letters(h)
        if [[l for l, _ in w] for w in gw] != [[l for l, _ in w] for w in hw]:
            skipped += 1
            continue
        for a, b in zip(gw, hw):
            wrong = wrong_nc = False
            for k, ((_, ma), (_, mb)) in enumerate(zip(a, b)):
                bad = ma != mb
                n["letters"] += 1
                n["letters_err"] += bad
                if ma:
                    n["marked"] += 1
                    n["marked_err"] += bad
                if k + 1 < len(a):
                    n["nocase"] += 1
                    n["nocase_err"] += bad
                    wrong_nc |= bad
                wrong |= bad
            n["words"] += 1
            n["words_err"] += wrong
            n["words_nocase_err"] += wrong_nc
    return {
        "DER": n["letters_err"] / max(1, n["letters"]),
        "DER_marked_letters": n["marked_err"] / max(1, n["marked"]),
        "DER_no_case_ending": n["nocase_err"] / max(1, n["nocase"]),
        "WER": n["words_err"] / max(1, n["words"]),
        "WER_no_case_ending": n["words_nocase_err"] / max(1, n["words"]),
        "letters": n["letters"],
        "words": n["words"],
        "sentences_skipped": skipped,
    }


def per(refs: list[str], hyps: list[str]) -> float:
    err = tot = 0
    for r, h in zip(refs, hyps):
        d, _ = align(nfd(r), nfd(h))
        err += d
        tot += len(nfd(r))
    return err / max(1, tot)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--set", default="heldout", help="dev | heldout | tatoeba")
    ap.add_argument("--pack", type=Path, help="the diac-ar pack (without it only the rule layer is measured)")
    ap.add_argument("--uccharan-bin")
    ap.add_argument("--limit", type=int, default=0)
    args = ap.parse_args()
    rows = read_tsv(DATA / f"ar_diac_{args.set}.tsv")
    if args.limit:
        rows = rows[: args.limit]
    gold = [t for _, t in rows]
    bare = [strip(t) for t in gold]
    binary = find_binary(args.uccharan_bin)
    print(f"[ar_diac_{args.set}] {len(rows)} sentences")
    if args.pack:
        t0 = time.perf_counter()
        out = subprocess.run([binary, "-l", "ar", "-p", "diacritised", "--pack", str(args.pack)],
                             input="\n".join(bare) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")[: len(bare)]
        dt = time.perf_counter() - t0
        r = der(gold, out)
        print(f"  diacritisation: DER {100 * r['DER']:.2f}% (letters marked in the original {100 * r['DER_marked_letters']:.2f}%), "
              f"without case ending {100 * r['DER_no_case_ending']:.2f}%; WER {100 * r['WER']:.2f}%, without case ending "
              f"{100 * r['WER_no_case_ending']:.2f}% ({r['letters']} letters, {r['words']} words, {r['sentences_skipped']} sentences skipped); "
              f"{1000 * dt / len(bare):.1f} ms per sentence including start-up")
    oracle = load_oracle()
    if oracle is None:
        print("reference phonemizer not installed; reading not measured")
        return 0
    refs = [" ".join(re.sub(r"\([a-z-]+\)", "", oracle.phonemize(t, "ar")).split()) for t in gold]
    raw = [" ".join(re.sub(r"\([a-z-]+\)", "", oracle.phonemize(t, "ar")).split()) for t in bare]
    print(f"  espeak-ng on the unmarked text: PER {100 * per(refs, raw):.2f}%")
    rules = run_uccharan(bare, "ar", binary=binary)
    print(f"  compatible mode, rule layer:    PER {100 * per(refs, rules):.2f}%")
    if args.pack:
        model = run_uccharan(bare, "ar", binary=binary, extra=("--pack", str(args.pack)))
        print(f"  compatible mode, with the pack: PER {100 * per(refs, model):.2f}%")
    marked = run_uccharan(gold, "ar", binary=binary)
    print(f"  compatible mode on the marked text: PER {100 * per(refs, marked):.2f}%")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
