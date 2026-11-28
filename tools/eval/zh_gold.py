#!/usr/bin/env python3
"""Mandarin gold-set evaluation (improved mode, and espeak-ng as a yardstick).

The gold set ``gold/cmn/gold.tsv`` gives, for each sentence, the pinyin as
said (tone sandhi applied, neutral tones, erhua). It is written in
uccharan's improved-mode IPA by the same notation (initials, finals, Chao
tone letters, ˨˩ for a third tone before another syllable of the clause),
so the comparison measures the readings, not the notation:

* syllables: uccharan's output is split into syllables by matching the
  closed inventory of written syllables; syllable error rate (edit distance
  over syllables / gold syllables), and the same for the tones alone and for
  the segments without tone;
* sentences: exact match, PER over NFD code points (spaces removed);
* tone classes, for comparing with espeak-ng (whose symbols merge tones 1
  and 4): the sequence of tone classes (1 and 4, 2, 3, neutral) of each
  system against the gold's, edit distance / gold syllables.

    python tools/eval/zh_gold.py --split heldout --out tools/eval/results
"""

from __future__ import annotations

import argparse
import json
import re
import unicodedata
from pathlib import Path

from common import align, load_oracle, run_uccharan

HERE = Path(__file__).resolve().parent

INITIALS = ["zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r", "z", "c", "s", "y", "w"]
INI = {"b": "p", "p": "pʰ", "m": "m", "f": "f", "d": "t", "t": "tʰ", "n": "n", "l": "l", "g": "k", "k": "kʰ", "h": "x",
       "j": "tɕ", "q": "tɕʰ", "x": "ɕ", "zh": "ʈʂ", "ch": "ʈʂʰ", "sh": "ʂ", "r": "ʐ", "z": "ts", "c": "tsʰ", "s": "s", "": ""}
FIN = {"a": "a", "o": "o", "e": "ɤ", "ai": "ai", "ei": "ei", "ao": "au", "ou": "ou", "an": "an", "en": "ən", "ang": "aŋ",
       "eng": "əŋ", "ong": "ʊŋ", "er": "ɚ", "i": "i", "ia": "ja", "ie": "jɛ", "iao": "jau", "iu": "jou", "ian": "jɛn",
       "in": "in", "iang": "jaŋ", "ing": "iŋ", "iong": "jʊŋ", "u": "u", "ua": "wa", "uo": "wo", "uai": "wai", "ui": "wei",
       "uan": "wan", "un": "wən", "uang": "waŋ", "ueng": "wəŋ", "ü": "y", "üe": "ɥɛ", "üan": "ɥɛn", "ün": "yn"}
ERHUA = {"ai": "ɐɚ", "an": "ɐɚ", "ian": "jɐɚ", "uai": "wɐɚ", "uan": "wɐɚ", "üan": "ɥɐɚ", "ei": "əɚ", "en": "əɚ",
         "ui": "wəɚ", "un": "wəɚ", "in": "jəɚ", "ün": "ɥəɚ", "ü": "ɥəɚ", "ang": "ɑ̃ɚ", "iang": "jɑ̃ɚ", "uang": "wɑ̃ɚ",
         "eng": "ɤ̃ɚ", "ing": "jɤ̃ɚ", "ong": "ʊ̃ɚ", "iong": "jʊ̃ɚ", "er": "ɚ"}
TONES = {1: "˥", 2: "˧˥", 3: "˨˩˦", 4: "˥˩", 5: ""}


def split(syl: str) -> tuple[str, str]:
    ini = next((i for i in INITIALS if syl.startswith(i)), "")
    fin = syl[len(ini):]
    if ini == "y":
        fin = fin if fin in ("i", "in", "ing") else ("ü" + fin[1:] if fin[:1] == "u" else ("iu" if fin == "ou" else "i" + fin))
        ini = ""
    elif ini == "w":
        fin = {"u": "u", "ei": "ui", "en": "un"}.get(fin, "u" + fin)
        ini = ""
    elif ini in ("j", "q", "x") and fin.startswith("u"):
        fin = "ü" + fin[1:]
    return ini, fin.replace("v", "ü")


def syllable_ipa(py: str, half: bool) -> tuple[str, int]:
    """IPA of one numeric-tone syllable (``dianr3`` for erhua), and its tone."""
    tone = int(py[-1])
    syl = py[:-1]
    er = syl.endswith("r") and syl != "er"
    if er:
        syl = syl[:-1]
    ini, fin = split(syl)
    if fin == "i" and ini in ("z", "c", "s"):
        f = "ɹ̩"
    elif fin == "i" and ini in ("zh", "ch", "sh", "r"):
        f = "ɻ̩"
    elif fin == "o" and ini in ("b", "p", "m", "f"):
        f = "wo"
    else:
        f = FIN[fin]
    if er:
        if fin == "i" and ini in ("z", "c", "s", "zh", "ch", "sh", "r"):
            f = "əɚ"
        elif fin == "i":
            f = "jəɚ"
        else:
            f = ERHUA.get(fin, f + "ɚ")
    t = "˨˩" if tone == 3 and half else TONES[tone]
    return INI[ini] + f + t, tone


def gold_syllables(pinyin: str) -> list[tuple[str, int]]:
    """A comma in the pinyin ends a clause (a third tone before it is full)."""
    pys = pinyin.split()
    out = []
    for k, p in enumerate(pys):
        if p == ",":
            continue
        last = k + 1 == len(pys) or pys[k + 1] == ","
        out.append(syllable_ipa(p, not last))
    return out


def inventory() -> list[str]:
    syls = set()
    for ini in INI:
        for fin in list(FIN) + ["-i"]:
            for t in range(1, 6):
                for er in (False, True):
                    base = (ini or "") + (fin if fin != "-i" else "i")
                    try:
                        for half in (False, True):
                            syls.add(syllable_ipa(f"{base}{'r' if er else ''}{t}", half)[0])
                    except KeyError:
                        pass
    return sorted(syls, key=len, reverse=True)


TONE_OF = {"˥": 1, "˧˥": 2, "˨˩˦": 3, "˨˩": 3, "˥˩": 4, "": 5}


def tokenize(ipa: str, inv: list[str]) -> list[tuple[str, int]] | None:
    """Split improved-mode IPA into syllables (longest match, tone letters last)."""
    s = ipa.replace(" ", "")
    out: list[tuple[str, int]] = []
    i = 0
    while i < len(s):
        for cand in inv:
            if s.startswith(cand, i):
                tl = re.search(r"[˥˧˨˩˦]*$", cand).group(0)
                out.append((cand, TONE_OF.get(tl, 5)))
                i += len(cand)
                break
        else:
            return None
    return out


def tone_class(t: int) -> str:
    return {1: "H", 4: "H", 2: "R", 3: "L", 5: "N"}[t]


def espeak_classes(ipa: str) -> list[str]:
    return [{"5": "H", "ɜ": "R", "2": "L", "1": "N"}[c] for c in ipa if c in "5ɜ21"]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--split", choices=["dev", "heldout", "all"], default="heldout")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--binary")
    ap.add_argument("--show", type=int, default=0)
    args = ap.parse_args()
    rows = []
    for line in (HERE / "gold" / "cmn" / "gold.tsv").read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        i, text, py, cat = line.split("\t")
        part = "dev" if int(i) % 2 else "heldout"
        if args.split in ("all", part):
            rows.append((int(i), text, py, cat))
    inv = inventory()
    hyp = run_uccharan([t for _, t, _, _ in rows], "cmn", extra=("--improved",), binary=args.binary)
    oracle = load_oracle()
    tot = {"syl": 0, "syl_err": 0, "tone_err": 0, "seg_err": 0, "exact": 0, "ref": 0, "per_err": 0, "untokenized": 0,
           "class_err": 0, "espeak_class_err": 0}
    cats: dict[str, list[int]] = {}
    shown = 0
    for (i, text, py, cat), h in zip(rows, hyp):
        gold = gold_syllables(py)
        gs = "".join(g for g, _ in gold)
        hs = h.replace(" ", "")
        d, _ = align(list(unicodedata.normalize("NFD", gs)), list(unicodedata.normalize("NFD", hs)))
        tot["ref"] += len(unicodedata.normalize("NFD", gs))
        tot["per_err"] += d
        tot["exact"] += gs == hs
        toks = tokenize(h, inv)
        if toks is None:
            tot["untokenized"] += 1
            toks = []
        tot["syl"] += len(gold)
        e_syl, _ = align([g for g, _ in gold], [t for t, _ in toks])
        e_tone, _ = align([str(t) for _, t in gold], [str(t) for _, t in toks])
        strip = lambda s: re.sub(r"[˥˧˨˩˦]", "", s)  # noqa: E731
        e_seg, _ = align([strip(g) for g, _ in gold], [strip(t) for t, _ in toks])
        e_cls, _ = align([tone_class(t) for _, t in gold], [tone_class(t) for _, t in toks])
        tot["syl_err"] += e_syl
        tot["tone_err"] += e_tone
        tot["seg_err"] += e_seg
        tot["class_err"] += e_cls
        c = cats.setdefault(cat, [0, 0])
        c[0] += len(gold)
        c[1] += e_syl
        if oracle is not None:
            ref = re.sub(r"\([a-z-]+\)", "", oracle.phonemize(text, "cmn"))
            e_esp, _ = align([tone_class(t) for _, t in gold], espeak_classes(ref))
            tot["espeak_class_err"] += e_esp
        if e_syl and shown < args.show:
            shown += 1
            print(f"{i}\t{text}\n   gold {gs}\n   got  {hs}")
    n = tot["syl"]
    res = {
        "set": f"gold/cmn/gold.tsv ({args.split})",
        "sentences": len(rows),
        "syllables": n,
        "syllable_error_rate": tot["syl_err"] / n,
        "tone_error_rate": tot["tone_err"] / n,
        "segment_error_rate_without_tone": tot["seg_err"] / n,
        "tone_class_error_rate": tot["class_err"] / n,
        "sentence_exact": tot["exact"] / len(rows),
        "per": tot["per_err"] / tot["ref"],
        "untokenized_sentences": tot["untokenized"],
        "by_category": {k: {"syllables": v[0], "syllable_error_rate": v[1] / v[0]} for k, v in sorted(cats.items())},
    }
    if oracle is not None:
        res["espeak_ng"] = {"version": oracle.version(), "tone_class_error_rate": tot["espeak_class_err"] / n}
    print(json.dumps(res, ensure_ascii=False, indent=1))
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / f"cmn_gold_{args.split}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
