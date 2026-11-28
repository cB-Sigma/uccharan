#!/usr/bin/env python3
"""Korean gold set (tools/eval/gold/ko/gold.tsv): phonemic agreement of the
reference phonemizer, uccharan's compatible mode and uccharan's improved mode
with hand-written standard pronunciations.

The expected pronunciations are written in Hangul as dictionaries write them
([구지], [궁물]). Expected Hangul and each system's IPA are turned into one
broad phonemic alphabet: lax, tense and aspirated stops and affricates kept
apart (k k' kh, c c' ch), voicing of lax stops, the allophones of ㅅ (ɕ) and
ㄹ (ɾ l ɫ), stress, length and word spaces left out; a tense mark on a
consonant before another consonant or at the end of a word is dropped (the
reference marks final stops so), as is a y glide after an affricate or s.
Scores: phoneme error rate over these symbols (the best of the expected
alternatives per item) and the share of items read exactly.

    python tools/eval/ko_gold.py --split heldout --out tools/eval/results
"""

from __future__ import annotations

import argparse
import json
import re
from collections import defaultdict
from pathlib import Path

from common import align, load_oracle, run_uccharan

GOLD = Path(__file__).resolve().parent / "gold" / "ko" / "gold.tsv"

ONSET = ["k", "k'", "n", "t", "t'", "l", "m", "p", "p'", "s", "s'", "", "c", "c'", "ch", "kh", "th", "ph", "h"]
VOWEL = ["a", "ɛ", "ja", "jɛ", "ʌ", "e", "jʌ", "je", "o", "wa", "wɛ", "we", "jo", "u", "wʌ", "we", "wi", "ju", "ɯ", "ɰi", "i"]
CODA = {0: "", 1: "k", 4: "n", 7: "t", 8: "l", 16: "m", 17: "p", 21: "ŋ"}
TOKEN = re.compile(r"k'|t'|p'|s'|c'|ch|kh|th|ph|ɰi|.")


def from_hangul(text: str) -> list[str]:
    out = []
    for c in text:
        u = ord(c) - 0xAC00
        if 0 <= u < 11172:
            out.append(ONSET[u // 588] + VOWEL[(u % 588) // 28] + CODA.get(u % 28, "?"))
    return finish("".join(out))


IMPROVED_MAP = [("t͈ɕ", "c'"), ("tɕʰ", "ch"), ("tɕ", "c"), ("dʑ", "c"), ("k͈", "k'"), ("t͈", "t'"), ("p͈", "p'"),
                ("s͈", "s'"), ("ɕ͈", "s'"), ("kʰ", "kh"), ("tʰ", "th"), ("pʰ", "ph"), ("ɡ", "k"), ("d", "t"),
                ("b", "p"), ("ɕ", "s"), ("ɾ", "l"), ("ɫ", "l")]
REFERENCE_MAP = [("tʃhʲ", "ch"), ("tʃh", "ch"), ("tɕh", "ch"), ("tɕ", "c"), ("dʑ", "c"), ("q-", "k'"), ("k-", "k'"),
                 ("t-", "t'"), ("d-", "t'"), ("p-", "p'"), ("s-", "s'"), ("q", "k"), ("ɡ", "k"), ("d", "t"),
                 ("b", "p"), ("ɐ", "a"), ("ɾ", "l"), ("ɫ", "l"), ("ʃ", "s"), ("ʲ", ""), ("ɯj", "ɰi")]


def from_ipa(ipa: str, table) -> list[str]:
    s = re.sub(r"[ˈˌː\s]", "", ipa)
    for a, b in table:
        s = s.replace(a, b)
    return finish(s)


def finish(s: str) -> list[str]:
    toks = TOKEN.findall(s)
    out = []
    vowels = set("aɛeʌouɯi") | {"ɰi"}
    for i, t in enumerate(toks):
        nxt = toks[i + 1] if i + 1 < len(toks) else None
        if t.endswith("'") and (nxt is None or (nxt not in vowels and nxt not in ("j", "w"))):
            t = t[0]
        if t == "j" and out and out[-1] in ("c", "c'", "ch", "s", "s'"):
            continue
        out.append(t)
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--split", default="heldout", choices=["dev", "heldout", "all"])
    ap.add_argument("--show", type=int, default=0, help="print this many disagreements of improved mode (dev only)")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--uccharan-bin")
    args = ap.parse_args()
    rows = []
    for line in GOLD.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            f = line.split("\t")
            if args.split == "all" or f[5] == args.split:
                rows.append(f)
    texts = [r[2] for r in rows]
    systems = {
        "uccharan compatible": run_uccharan(texts, "ko", binary=args.uccharan_bin),
        "uccharan improved": run_uccharan(texts, "ko", normalize="natural", binary=args.uccharan_bin, extra=("--improved",)),
    }
    oracle = load_oracle()
    if oracle is not None:
        systems["espeak-ng ko (reference)"] = [re.sub(r"\([a-z-]+\)", "", oracle.phonemize(t, "ko")) for t in texts]
    res = {"lang": "ko", "set": f"gold {args.split}", "items": len(rows), "systems": {}}
    if oracle is not None:
        res["reference"] = f"espeak-ng {oracle.version()} voice ko"
    for name, outs in systems.items():
        table = IMPROVED_MAP if name == "uccharan improved" else REFERENCE_MAP
        tot = defaultdict(lambda: [0, 0, 0, 0])  # errors, symbols, exact, items
        shown = 0
        for r, o in zip(rows, outs):
            got = from_ipa(o, table)
            best = None
            for alt in r[3].split("|"):
                exp = from_hangul(alt)
                d, _ = align(exp, got)
                if best is None or d < best[0]:
                    best = (d, len(exp))
            for key in ("all", r[1], "cat:" + r[4]):
                t = tot[key]
                t[0] += best[0]
                t[1] += best[1]
                t[2] += best[0] == 0
                t[3] += 1
            if best[0] and name == "uccharan improved" and shown < args.show and args.split == "dev":
                print(f"  {r[0]} {r[2]}  expected {r[3]}  got {o}  ({''.join(got)})")
                shown += 1
        res["systems"][name] = {k: {"per": v[0] / max(1, v[1]), "exact": v[2] / max(1, v[3]), "items": v[3]} for k, v in sorted(tot.items())}
        a = tot["all"]
        print(f"{name:28s} PER {100 * a[0] / a[1]:5.2f}%  exact {100 * a[2] / a[3]:5.1f}%  ({a[3]} items)")
        for k in ("word", "num", "sentence"):
            if k in tot:
                v = tot[k]
                print(f"    {k:10s} PER {100 * v[0] / max(1, v[1]):5.2f}%  exact {100 * v[2] / v[3]:5.1f}%  ({v[3]})")
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / f"ko_gold_{args.split}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
