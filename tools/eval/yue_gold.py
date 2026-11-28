#!/usr/bin/env python3
"""Cantonese gold-set evaluation (improved mode, and espeak-ng as a yardstick).

Two references, both Jyutping with the tones as said (changed tones
included):

* ``gold/yue/gold.tsv``: sentences written by hand for uccharan; odd ids are
  the development half, even ids the held-out half;
* ``--hkcancor DIR``: the Hong Kong Cantonese Corpus (K. K. Luke and M. L. Y.
  Wong, CC BY 4.0; the ``.cha`` files shipped in PyCantonese), transcribed
  from recorded speech. Utterances written in Chinese characters only, whose
  every word has one syllable per character; files are split into
  development and held-out halves by a hash of the file name. Evaluation
  input only, never shipped.

The Jyutping is written in uccharan's improved-mode IPA by the same notation
(a separate implementation of the tables in ``src/zh/jyutping.rs``), and
uccharan's output is cut into syllables after each run of tone letters, so
the comparison measures the readings, not the notation:

* syllable error rate (edit distance over syllables / gold syllables), and
  the same for the tones alone and for the syllables without tone;
* sentences read exactly.

espeak-ng (voice yue) is scored on the same syllables: its output is turned
back into Jyutping (its symbols are Jyutping's, with ɡ, ŋ, ɜ for tone 3 and 7
for tone 1).

    python tools/eval/yue_gold.py --split heldout --out tools/eval/results
    python tools/eval/yue_gold.py --hkcancor DIR --split heldout --out tools/eval/results
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
from pathlib import Path

from common import align, load_oracle, run_uccharan

HERE = Path(__file__).resolve().parent

INI = {"b": "p", "p": "pʰ", "m": "m", "f": "f", "d": "t", "t": "tʰ", "n": "n", "l": "l", "g": "k", "k": "kʰ",
       "ng": "ŋ", "h": "h", "gw": "kʷ", "kw": "kʷʰ", "w": "w", "z": "ts", "c": "tsʰ", "s": "s", "j": "j", "": ""}
NUC = {"aa": "aː", "a": "ɐ", "e": "ɛː", "i": "iː", "o": "ɔː", "u": "uː", "oe": "œː", "eo": "ɵ", "yu": "yː"}
CODA = {"": "", "i": "i", "u": "u", "m": "m", "n": "n", "ng": "ŋ", "p": "p̚", "t": "t̚", "k": "k̚"}
WHOLE = {"m": "m̩", "ng": "ŋ̍", "ing": "ɪŋ", "ik": "ɪk̚", "ung": "ʊŋ", "uk": "ʊk̚", "oi": "ɔːy", "ui": "uːy",
         "eoi": "ɵy", "ou": "ou", "ei": "ei"}
TONES = {1: "˥", 2: "˧˥", 3: "˧", 4: "˨˩", 5: "˩˧", 6: "˨"}
SYL = re.compile(r"(ng|gw|kw|[bpmfdtnlgkhwzcsj])?(aa|oe|eo|yu|a|e|i|o|u)?(ng|[iumnptk])?([1-6])$")
TONE_CHARS = "˥˦˧˨˩"


def ipa(syl: str) -> str:
    tone = int(syl[-1])
    body = syl[:-1]
    if body in ("m", "ng"):
        return WHOLE[body] + TONES[tone]
    m = SYL.match(syl)
    if not m:
        raise ValueError(f"not a Jyutping syllable: {syl!r}")
    ini, nuc, coda = m.group(1) or "", m.group(2) or "", m.group(3) or ""
    fin = nuc + coda
    out = INI[ini] + (WHOLE[fin] if fin in WHOLE else NUC.get(nuc, "") + CODA[coda])
    return out + TONES[tone]


def split_tone(s: str) -> tuple[str, str]:
    k = len(s)
    while k > 0 and s[k - 1] in TONE_CHARS:
        k -= 1
    return s[:k], s[k:]


def syllables(out: str) -> list[str]:
    """uccharan's improved-mode output cut after each run of tone letters."""
    res, cur = [], ""
    s = re.sub(r"[\s.,;:!?…]", "", out)
    for i, c in enumerate(s):
        cur += c
        if c in TONE_CHARS and (i + 1 == len(s) or s[i + 1] not in TONE_CHARS):
            res.append(cur)
            cur = ""
    if cur:
        res.append(cur)
    return res


def espeak_jyutping(ref: str) -> list[str]:
    """espeak-ng's yue output back in Jyutping syllables."""
    s = re.sub(r"\([a-z-]+\)", "", ref).replace("ˈ", "").replace("ˌ", "")
    s = s.replace("ɡ", "g").replace("ŋ", "ng").replace("ɜ", "3").replace("7", "1")
    out = []
    for word in s.split():
        # The tone digit comes before a final m n p t k: move it after.
        for m in re.finditer(r"([a-z]+?)([1-6])([mnptk](?![aeiouy]))?", word):
            out.append(m.group(1) + (m.group(3) or "") + m.group(2))
    return out


def score(pairs: list[tuple[list[str], list[str]]]) -> dict:
    tot = {"syl": 0, "err": 0, "tone_err": 0, "seg_err": 0, "exact": 0}
    for gold, hyp in pairs:
        tot["syl"] += len(gold)
        tot["err"] += align(gold, hyp)[0]
        tot["tone_err"] += align([split_tone(g)[1] for g in gold], [split_tone(h)[1] for h in hyp])[0]
        tot["seg_err"] += align([split_tone(g)[0] for g in gold], [split_tone(h)[0] for h in hyp])[0]
        tot["exact"] += gold == hyp
    n = max(tot["syl"], 1)
    return {
        "sentences": len(pairs),
        "syllables": tot["syl"],
        "syllable_error_rate": tot["err"] / n,
        "tone_error_rate": tot["tone_err"] / n,
        "segment_error_rate_without_tone": tot["seg_err"] / n,
        "sentence_exact": tot["exact"] / max(len(pairs), 1),
    }


def gold_rows(split: str) -> list[tuple[str, str, list[str], str]]:
    rows = []
    for line in (HERE / "gold" / "yue" / "gold.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        sid, text, jp, cat = line.split("\t")
        if split != "all" and (int(sid) % 2 == 1) != (split == "dev"):
            continue
        rows.append((sid, text, jp.split(), cat))
    return rows


def hkcancor_rows(d: Path, split: str) -> list[tuple[str, str, list[str], str]]:
    rows = []
    for f in sorted(d.glob("*.cha")):
        half = "dev" if int(hashlib.sha1(f.name.encode()).hexdigest(), 16) % 2 == 0 else "heldout"
        if split != "all" and half != split:
            continue
        lines = f.read_text(encoding="utf-8").replace("\n\t", " ").splitlines()
        for k, line in enumerate(lines):
            if not line.startswith("*") or k + 1 >= len(lines) or not lines[k + 1].startswith("%mor:"):
                continue
            words = line.split("\t", 1)[1].split()
            mor = lines[k + 1].split("\t", 1)[1].split()
            if len(words) != len(mor):
                continue
            text, jp, ok = "", [], True
            for w, m in zip(words, mor):
                if all(c in ".,?!-" for c in w):
                    continue
                r = m.split("|", 1)[-1]
                syl = re.findall(r"[a-z]+[1-6]", r)
                if not all("㐀" <= c <= "鿿" for c in w) or len(syl) != len(w) or "".join(syl) != r:
                    ok = False
                    break
                text += w
                jp += syl
            if ok and len(jp) >= 4:
                rows.append((f"{f.stem}:{k}", text, jp, "hkcancor"))
    return rows


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--split", default="heldout", choices=["dev", "heldout", "all"])
    ap.add_argument("--hkcancor", type=Path, help="directory of HKCanCor .cha files")
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--out", type=Path)
    ap.add_argument("--uccharan-bin")
    args = ap.parse_args()
    rows = hkcancor_rows(args.hkcancor, args.split) if args.hkcancor else gold_rows(args.split)
    texts = [t for _, t, _, _ in rows]
    hyp = run_uccharan(texts, "yue", extra=("--improved",), normalize="natural", binary=args.uccharan_bin)
    pairs, cats, shown = [], {}, 0
    for (sid, text, jp, cat), h in zip(rows, hyp):
        gold = [ipa(s) for s in jp]
        hs = syllables(h)
        pairs.append((gold, hs))
        cats.setdefault(cat, []).append((gold, hs))
        if gold != hs and shown < args.show:
            shown += 1
            print(sid, text)
            print("   gold", " ".join(jp))
            print("   gold", "".join(gold))
            print("   got ", "".join(hs))
    res = {"set": str(args.hkcancor.name if args.hkcancor else "gold/yue/gold.tsv") + f" ({args.split})"}
    res.update(score(pairs))
    if not args.hkcancor:
        res["by_category"] = {k: {kk: v for kk, v in score(p).items() if kk in ("syllables", "syllable_error_rate")}
                              for k, p in sorted(cats.items())}
    oracle = load_oracle()
    if oracle is not None:
        ep = []
        for (_, text, jp, _) in rows:
            ep.append(([ipa(s) for s in jp], [ipa(s) for s in espeak_jyutping(oracle.phonemize(text, "yue"))
                                              if SYL.match(s) or s[:-1] in ("m", "ng")]))
        res["espeak_ng"] = {"version": oracle.version(), **score(ep)}
    print(json.dumps(res, ensure_ascii=False, indent=1))
    if args.out:
        name = "yue_hkcancor" if args.hkcancor else "yue_gold"
        (args.out / f"{name}_{args.split}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n",
                                                            encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
