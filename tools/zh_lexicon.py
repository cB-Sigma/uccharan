#!/usr/bin/env python3
"""Build the Mandarin source lists that the `cmn` pack is compiled from.

    python tools/zh_lexicon.py --dl DIR            # chars.tsv, words.tsv
    python tools/zh_lexicon.py --dl DIR --compat   # also compat.tsv (needs espeak-ng)

DIR holds the downloaded inputs (none of them is kept in the repository):

* ``jieba_dict.txt``: jieba's dictionary (github.com/fxsjy/jieba, MIT): words
  with their corpus frequencies, the segmentation dictionary;
* ``Unihan_Readings.txt``, ``Unihan_Variants.txt``: the Unicode Han Database
  (Unicode License v3): the readings of each character (kHanyuPinlu with
  frequencies, kMandarin, kTGHZ2013, kXHC1983, kHanyuPinyin) and the
  simplified forms of traditional characters;
* ``rawdict8.txt``: the Android Open Source Project's PinyinIME word list
  ``rawdict_utf16_65105_freq.txt`` (Apache-2.0) converted to UTF-8: words
  with their pinyin without tones.

Outputs, in data/sources/cmn:

* ``chars.tsv``: each character, its reading alone, its reading inside words
  (numeric tones; 5 is the neutral tone) and its simplified form;
* ``words.tsv``: each jieba word, its frequency, and its reading where that
  is not the characters' readings inside words; the reading comes from the
  hand-written ``readings.tsv``, else the AOSP syllables with the tone of
  Unihan's reading of that syllable, else the longest AOSP words inside it;
* ``compat.tsv`` (``--compat``): how espeak-ng 1.52 (voice cmn, run as a black
  box through tools/oracle) reads each character and the jieba words it reads
  as one word, for compatible mode.

Tone sandhi is left to the run-time; 一 and 不 inside a word get their
changed tone here.
"""

from __future__ import annotations

import argparse
import collections
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data" / "sources" / "cmn"
TONEMARK = {"̄": 1, "́": 2, "̌": 3, "̀": 4}
PARTICLES = set("的了着么吗呢吧啊们呀哪啦嘛哟喽咯罢")
HAN = re.compile(r"^[〇一-鿿]+$")


def numeric(py: str) -> str:
    s = unicodedata.normalize("NFD", py)
    tone, out = 5, ""
    for c in s:
        if c in TONEMARK:
            tone = TONEMARK[c]
        elif c == "̈":
            out += ":"
        else:
            out += c
    return out.replace("u:", "v") + str(tone)


def load_unihan(d: Path):
    pinlu, mand, other = {}, {}, collections.defaultdict(list)
    for line in (d / "Unihan_Readings.txt").open(encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        cp, field, val = line.rstrip("\n").split("\t")
        ch = chr(int(cp[2:], 16))
        if field == "kHanyuPinlu":
            pinlu[ch] = [(numeric(m.group(1)), int(m.group(2))) for m in re.finditer(r"(\S+?)\((\d+)\)", val)]
        elif field == "kMandarin":
            mand[ch] = [numeric(x) for x in val.split()]
        elif field in ("kTGHZ2013", "kXHC1983", "kHanyuPinyin"):
            for item in val.split():
                for r in item.split(":", 1)[1].split(","):
                    other[ch].append((field, numeric(r)))
    simp, trad = {}, {}
    for line in (d / "Unihan_Variants.txt").open(encoding="utf-8"):
        p = line.rstrip("\n").split("\t")
        if len(p) == 3 and p[1] == "kTraditionalVariant":
            a = chr(int(p[0][2:], 16))
            b = [chr(int(x[2:], 16)) for x in p[2].split() if chr(int(x[2:], 16)) != a]
            if b and ord(b[0]) < 0x10000:
                trad[a] = b[0]
        if len(p) == 3 and p[1] == "kSimplifiedVariant":
            a = chr(int(p[0][2:], 16))
            b = [chr(int(x[2:], 16)) for x in p[2].split()]
            if a not in b and len(b[0]) == 1 and ord(b[0]) < 0x10000:
                simp[a] = b[0]
    return pinlu, mand, other, simp, trad


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--dl", type=Path, required=True)
    ap.add_argument("--compat", action="store_true")
    ap.add_argument("--min-freq", type=int, default=3)
    args = ap.parse_args()
    pinlu, mand, other, simp, trad = load_unihan(args.dl)
    # Common traditional forms that Unihan links to their simplified form
    # through another variant only.
    for a, b in ("裡里", "爲为", "麼么", "着着", "於于", "綫线", "衆众", "群群", "峯峰", "啟启", "敎教", "眞真"):
        if a != b:
            simp.setdefault(a, b)

    def ordered(ch: str) -> list[str]:
        seen: list[str] = []
        for r, _ in sorted(pinlu.get(ch, []), key=lambda x: -x[1]):
            if r.endswith("5") and ch not in PARTICLES:
                continue
            if r not in seen:
                seen.append(r)
        for r in mand.get(ch, []):
            if r not in seen:
                seen.append(r)
        for f in ("kTGHZ2013", "kXHC1983", "kHanyuPinyin"):
            for ff, r in other.get(ch, []):
                if ff == f and r not in seen and not r.endswith("5"):
                    seen.append(r)
        return seen

    # Hand-written readings.
    words_hand: dict[str, list[str]] = {}
    alone: dict[str, str] = {}
    inside: dict[str, str] = {}
    not_erhua: set[str] = set()
    for line in (OUT / "readings.tsv").open(encoding="utf-8"):
        line = line.rstrip("\n")
        if not line or line.startswith("#"):
            continue
        if line.startswith("-"):
            not_erhua.add(line[1:])
            continue
        k, v = line.split("\t")
        if k.startswith("!"):
            alone.setdefault(k[1:], v)
        elif k.startswith("@"):
            inside.setdefault(k[1:], v)
        else:
            if len(v.split()) != len(k):
                raise SystemExit(f"readings.tsv: {k}: {len(k)} characters, {len(v.split())} syllables")
            words_hand.setdefault(k, v.split())

    aosp_word: dict[str, tuple[float, list[str]]] = {}
    aosp_char: dict[str, list[tuple[float, str]]] = collections.defaultdict(list)
    for line in (args.dl / "rawdict8.txt").open(encoding="utf-8"):
        p = line.lstrip("﻿").split()
        w, f, py = p[0], float(p[1]), p[3:]
        if len(w) == 1:
            aosp_char[w].append((f, py[0]))
        elif len(py) == len(w) and (w not in aosp_word or aosp_word[w][0] < f):
            aosp_word[w] = (f, py)

    # Characters: every character of the CJK Unified Ideographs block with a reading.
    chars: dict[str, tuple[str, str]] = {}
    for cp in [0x3007, *range(0x4E00, 0xA000)]:
        ch = chr(cp)
        o = ordered(ch)
        if not o:
            continue
        a = alone.get(ch) or o[0]
        if ch in PARTICLES and ch not in alone:
            a = next((r for r in o if r.endswith("5")), a)
        i = inside.get(ch) or next((r for r in o if not r.endswith("5")), o[0])
        chars[ch] = (a, i)
    chars["〇"] = ("ling2", "ling2")

    def base(ch: str) -> str:
        return simp.get(ch, ch)

    def inside_reading(ch: str) -> str | None:
        c = chars.get(ch) or chars.get(base(ch))
        return c[1] if c else None

    def recover(ch: str, toneless: str) -> str | None:
        """The toned reading of `ch` with this syllable."""
        d = inside_reading(ch)
        if d and d[:-1] == toneless:
            return d
        for r in ordered(ch) or ordered(base(ch)):
            if r[:-1] == toneless:
                return r
        return None

    def from_aosp(w: str) -> list[str] | None:
        if w in aosp_word:
            out = []
            for ch, tl in zip(w, aosp_word[w][1]):
                if tl == "er" and ch == "儿" and len(w) > 1 and w not in not_erhua:
                    out.append("r5")
                    continue
                r = recover(ch, tl)
                if r is None:
                    return None
                out.append(r)
            return out
        return None

    def reading(w: str) -> list[str] | None:
        if w in words_hand:
            return words_hand[w]
        if len(w) == 1:
            c = chars.get(w) or chars.get(base(w))
            return [c[0]] if c else None
        r = from_aosp(w)
        if r:
            return r
        out: list[str] = []
        i = 0
        while i < len(w):
            for j in range(min(len(w), i + 8), i + 1, -1):
                sub = words_hand.get(w[i:j]) or from_aosp(w[i:j])
                if sub:
                    out += sub
                    i = j
                    break
            else:
                if w[i] == "儿" and i > 0 and i + 1 == len(w) and w not in not_erhua:
                    out.append("r5")
                    i += 1
                    continue
                r1 = inside_reading(w[i])
                if r1 is None:
                    return None
                # 得 ends a word as the neutral particle (长得, 跑得).
                if w[i] == "得" and i + 1 == len(w):
                    r1 = "de5"
                out.append(r1)
                i += 1
        return out

    def sandhi_yi_bu(w: str, r: list[str]) -> list[str]:
        """一 and 不 inside a word: yí/bú before the fourth tone, yì before the
        others; 一 keeps yī last, after 第, and before or after another numeral."""
        nums = set("零〇一二三四五六七八九十两百千万亿")
        r = list(r)
        for k, ch in enumerate(w):
            if k + 1 >= len(w) or r[k] not in ("yi1", "bu4") or ch not in "一不":
                continue
            nxt = r[k + 1]
            if nxt.endswith("5") or nxt == "r5":
                continue
            if ch == "一":
                if (k > 0 and w[k - 1] in nums | {"第"}) or w[k + 1] in nums - set("百千万亿"):
                    continue
                r[k] = "yi2" if nxt.endswith("4") else "yi4"
            elif ch == "不" and nxt.endswith("4"):
                r[k] = "bu2"
        return r

    words: list[tuple[str, int, str]] = []
    seen: set[str] = set()
    for line in (args.dl / "jieba_dict.txt").open(encoding="utf-8"):
        p = line.split()
        w, f = p[0], int(p[1])
        if f < args.min_freq or not HAN.match(w) or w in seen:
            continue
        seen.add(w)
        r = reading(w)
        if r is None:
            continue
        r = sandhi_yi_bu(w, r)
        default = [inside_reading(c) for c in w]
        if len(w) == 1:
            default = [chars.get(w, ("", ""))[0]]
        words.append((w, f, "" if r == default else " ".join(r)))
    # Hand-written words that jieba lacks: segmentation words of a low frequency.
    for w, r in words_hand.items():
        if w not in seen and HAN.match(w):
            seen.add(w)
            # A hand-written word wins over its parts (a frequency of about
            # a common word).
            words.append((w, 300, " ".join(r)))
    words.sort(key=lambda x: x[0])

    head = (
        "# Written by tools/zh_lexicon.py from the Unicode Han Database (Unicode License v3),\n"
        "# the AOSP PinyinIME word list (Apache-2.0) and readings.tsv; see DATA_LICENSES.md.\n"
    )
    with (OUT / "chars.tsv").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(head + "# character<TAB>reading alone<TAB>reading inside words<TAB>simplified form\n")
        for ch in sorted(set(chars) | set(simp)):
            a, i = chars.get(ch) or chars.get(simp.get(ch, ""), ("", ""))
            if not a:
                continue
            s = simp.get(ch, "")
            fh.write(f"{ch}\t{a}\t{'' if i == a else i}\t{s}\n")
    with (OUT / "words.tsv").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# Written by tools/zh_lexicon.py: the words of jieba's dictionary (MIT) with their\n"
            "# frequencies, and their readings where these are not the characters' readings inside\n"
            "# words (AOSP PinyinIME word list, Apache-2.0; Unihan, Unicode License v3; readings.tsv).\n"
            "# word<TAB>frequency<TAB>reading\n"
        )
        for w, f, r in words:
            fh.write(f"{w}\t{f}\t{r}\n" if r else f"{w}\t{f}\n")
    print(f"chars.tsv: {len(chars)} characters; words.tsv: {len(words)} words, "
          f"{sum(1 for x in words if x[2])} with a reading of their own")

    if args.compat:
        sys.path.insert(0, str(ROOT / "tools" / "oracle"))
        import espeak_oracle  # type: ignore[import-not-found]

        o = espeak_oracle.find_oracle()
        ver = o.version()
        flags = re.compile(r"\([a-z-]+\)")

        def read(text: str) -> str:
            return " ".join(flags.sub("", o.phonemize(text, "cmn")).split())

        rows = []
        alone: dict[str, str] = {}
        for ch in sorted(set(chars) | set(simp)):
            ipa = read(ch)
            if ipa and " " not in ipa:
                rows.append((ch, ipa))
                alone[ch] = ipa
        units = 0
        for w, _, _ in words:
            if len(w) < 2:
                continue
            # The word as written, and in traditional characters where the
            # reference reads that differently.
            forms = [w]
            t = "".join(trad.get(c, c) for c in w)
            if t != w:
                forms.append(t)
            first = None
            for k, f in enumerate(forms):
                raw = o.phonemize(f, "cmn")
                ipa = read(f)
                if not ipa:
                    continue
                # Words it reads in several pieces are kept only where a
                # piece falls back to English (erhua spellings: 哪儿).
                if " " in ipa and not flags.search(raw):
                    continue
                if k > 0 and ipa == first:
                    continue
                first = first or ipa
                rows.append((f, ipa))
                units += 1
        with (OUT / "compat.tsv").open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(
                f"# How espeak-ng {ver} (voice cmn, library API, run as a black box) reads each character\n"
                "# alone, and the words of words.tsv (also written in traditional characters) that it reads as one\n"
                "# word, or in pieces with an English fallback: compatible mode only. Language-switch flags\n"
                "# left out.\n"
                "# key<TAB>reading\n"
            )
            for k, v in rows:
                fh.write(f"{k}\t{v}\n")
        print(f"compat.tsv: {len(rows) - units} characters, {units} words (espeak-ng {ver})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
