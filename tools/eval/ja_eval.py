#!/usr/bin/env python3
"""Japanese: readings against hand-checked furigana, and the kana layer
against the reference voice.

espeak-ng's Japanese voice reads kana only (it says "Chinese letter" for a
kanji), so the reference cannot read the sentences as written. Two things
are measured instead, on the sets of build_ja_sets.py:

* readings: uccharan's pronunciation of each sentence in kana (``-p kana``:
  the dictionary's words and readings and the number reader) against the
  reading of Tatoeba's member-written furigana. Both are compared in one
  spelling: hiragana, the long-vowel sign as the vowel before it, う after
  an o and い after an e as that vowel, the particles は へ を as わ え お,
  no punctuation or spaces. Kana error rate (edit distance / reference
  length) and exact sentences;
* compatible mode: the phonemes of uccharan's compatible mode for the
  sentence as written against espeak-ng reading uccharan's kana of it
  (phrases separated by spaces): the agreement of the kana layer (phonemes,
  stress marks, word boundaries) with the reference voice. PER with and
  without stress marks, exact sentences.

* improved mode, with ``--gold``: the hand-written gold set
  tools/eval/gold/ja/gold.tsv (readings, rendaku, counters, numbers,
  devoicing, the moraic nasal, geminates, particles, long vowels, and the
  accent nucleus), exact match per item.

    python tools/eval/ja_eval.py --set heldout --out tools/eval/results
    python tools/eval/ja_eval.py --gold
"""

from __future__ import annotations

import argparse
import json
import re
import unicodedata
from collections import Counter
from pathlib import Path

from common import align, load_oracle, nfd, run_uccharan, strip_stress

DATA = Path(__file__).resolve().parent / "data"
ROWS = "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん"
VOWEL_OF = {}
for row in ["あかさたなはまやらわがざだばぱぁゃゎ", "いきしちにひみりぎじぢびぴぃ", "うくすつぬふむゆるぐずづぶぷぅゅ", "えけせてねへめれげぜでべぺぇ", "おこそとのほもよろごぞどぼぽぉょを"]:
    for c in row:
        VOWEL_OF[c] = row[0]


def canon(s: str) -> str:
    s = unicodedata.normalize("NFKC", s)
    s = "".join(chr(ord(c) - 0x60) if "ァ" <= c <= "ヶ" else c for c in s)
    out = []
    for c in s:
        if not ("ぁ" <= c <= "ゖ" or c == "ー"):
            continue
        if c == "ー" and out:
            c = VOWEL_OF.get(out[-1], "")
        elif c == "う" and out and VOWEL_OF.get(out[-1]) in ("お", "う"):
            c = VOWEL_OF[out[-1]]
        elif c == "い" and out and VOWEL_OF.get(out[-1]) == "え":
            c = "え"
        c = {"は": "わ", "へ": "え", "を": "お", "づ": "ず", "ぢ": "じ"}.get(c, c)
        if c:
            out.append(c)
    return "".join(out)


def score_gold(show: bool) -> dict:
    rows = [line.split("\t") for line in (Path(__file__).resolve().parent / "gold/ja/gold.tsv").read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")]
    out = run_uccharan([r[1] for r in rows], "ja", normalize="natural", extra=("--improved",))
    res: dict = {}
    for (rid, text, want, cat, split), got in zip(rows, out):
        if cat != "accent":
            got = got.replace("ꜜ", "")
        ok = unicodedata.normalize("NFC", got.strip()) == unicodedata.normalize("NFC", want)
        for key in (split, f"{split}/{cat}"):
            r = res.setdefault(key, {"items": 0, "right": 0})
            r["items"] += 1
            r["right"] += ok
        if show and not ok:
            print(f"{rid} {split} {text}: want {want} got {got}")
    for r in res.values():
        r["accuracy"] = r["right"] / r["items"]
    return dict(sorted(res.items()))


def speed(texts: list[str], kana: list[str]) -> dict:
    """Sentences per second on one thread: uccharan's C library on the text as
    written, espeak-ng's library on uccharan's kana of it (it cannot read kanji)."""
    import sys
    import time

    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bench"))
    import compare  # type: ignore[import-not-found]

    lib = Path(__file__).resolve().parents[2] / "target/release/libuccharan.so"
    u = compare.Uccharan(str(lib))
    u.set_lang("ja")
    oracle = load_oracle()
    res = {"sentences": len(texts), "characters": sum(len(t) for t in texts)}
    for name, fn, lines in (
        ("uccharan", lambda t: u.call(t.encode()), texts),
        ("reference", (lambda t: oracle.phonemize(t, "ja")) if oracle else None, kana),
    ):
        if fn is None:
            continue
        for t in lines[:50]:
            fn(t)
        best = float("inf")
        for _ in range(3):
            t0 = time.perf_counter()
            for t in lines:
                fn(t)
            best = min(best, time.perf_counter() - t0)
        res[name] = {"seconds": best, "sentences_per_second": len(lines) / best}
    if "reference" in res:
        res["speedup"] = res["uccharan"]["sentences_per_second"] / res["reference"]["sentences_per_second"]
    return res


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--gold", action="store_true")
    ap.add_argument("--speed", action="store_true")
    ap.add_argument("--set", default="dev")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--show", type=int, default=0)
    args = ap.parse_args()
    if args.gold:
        g = score_gold(True)
        print(json.dumps(g, ensure_ascii=False, indent=1))
        if args.out:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / "gold_ja.json").write_text(json.dumps(g, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        return
    rows = [line.split("\t") for line in (DATA / f"ja_reading_{args.set}.tsv").read_text(encoding="utf-8").splitlines()]
    texts = [r[1] for r in rows]
    kana = run_uccharan(texts, "ja", "kana")
    if args.speed:
        sp = speed(texts, kana)
        sp["machine"] = "shared 4-vCPU Linux container (x86-64), other builds running"
        print(json.dumps(sp, indent=1))
        if args.out:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / "speed_ja.json").write_text(json.dumps(sp, indent=1) + "\n", encoding="utf-8")
        return
    tot = Counter()
    worst = []
    for (sid, text, gold), k in zip(rows, kana):
        if re.search(r"[A-Za-zＡ-Ｚａ-ｚ]", text):
            # Latin-script words are read by English, not in kana.
            tot["latin"] += 1
            continue
        g, h = canon(gold), canon(k)
        d, _ = align(list(g), list(h))
        tot["ref"] += len(g)
        tot["err"] += d
        tot["sent"] += 1
        tot["exact"] += d == 0
        if d:
            worst.append((d, sid, text, g, h))
    res = {
        "set": args.set,
        "sentences": len(texts),
        "readings": {
            "sentences": tot["sent"],
            "left_out_with_latin_letters": tot["latin"],
            "kana_error_rate": tot["err"] / tot["ref"],
            "exact_sentence": tot["exact"] / tot["sent"],
        },
    }
    oracle = load_oracle()
    if oracle is not None:
        ipa = run_uccharan(texts, "ja", normalize="natural")
        t2 = Counter()
        for k, h in zip(kana, ipa):
            ref = " ".join(re.sub(r"\([a-z-]+\)", "", oracle.phonemize(k, "ja")).split())
            r, hh = nfd(ref), nfd(h)
            d, _ = align(r, hh)
            t2["ref"] += len(r)
            t2["err"] += d
            t2["exact"] += d == 0
            rs, hs = nfd(strip_stress(ref)), nfd(strip_stress(h))
            ds, _ = align(rs, hs)
            t2["ref_ns"] += len(rs)
            t2["err_ns"] += ds
            if args.show and d and t2["shown"] < args.show:
                t2["shown"] += 1
                print("REF", ref)
                print("UCC", h)
        res["compatible_vs_reference"] = {
            "reference": f"espeak-ng {oracle.version()} voice ja, reading uccharan's kana",
            "per": t2["err"] / t2["ref"],
            "per_without_stress": t2["err_ns"] / t2["ref_ns"],
            "exact_sentence": t2["exact"] / len(texts),
        }
    worst.sort(reverse=True)
    for d, sid, text, g, h in worst[: args.show]:
        print(f"{sid} {d} {text}\n  gold {g}\n  ucc  {h}")
    print(json.dumps(res, ensure_ascii=False, indent=1))
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / f"agreement_ja_{args.set}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
