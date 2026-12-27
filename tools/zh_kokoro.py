#!/usr/bin/env python3
"""Build data/sources/cmn/kokoro.tsv: the words and characters that Kokoro's
Chinese voices were trained to hear differently from the `cmn` pack.

Kokoro-82M's Chinese voices were trained on misaki's Chinese front end, which
reads every word with pypinyin, by itself: no neutral tone where the
dictionary form has a full tone (朋友 peng2 you3), 一 and 不 mostly unchanged
(一些 yi1 xie1), 儿 as a syllable of its own. The pack's own readings are the
spoken forms (peng2 you5, yi4 xie1, r5). This script lists every word of the
pack's dictionary and every character whose pypinyin reading is not the
pack's, with the pypinyin reading; `tools/lexgen` compiles the list into the
pack, and the `kokoro` profile reads those words from it.

    pip install pypinyin==0.56.0
    python tools/zh_kokoro.py

pypinyin (https://github.com/mozillazg/pypinyin, MIT) is run as a library on
the words; nothing of it is copied but the readings that differ.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "data" / "sources" / "cmn"
MIN_FREQ = 4  # as tools/lexgen/src/zh.rs
HAN = re.compile(r"^[一-鿿]+$")
READING = re.compile(r"^(?:[a-zê]{1,6})[1-5]$")
# Syllables the profile can write (crates/uccharan/src/zh/mod.rs, misaki_syllable).
FINALS = {
    "a", "ai", "an", "ang", "ao", "e", "ê", "ei", "en", "eng", "er", "i", "ia", "ian", "iang", "iao", "ie", "in",
    "ing", "iong", "iu", "o", "ong", "ou", "u", "ua", "uai", "uan", "uang", "ue", "ui", "un", "uo", "v", "ve", "van", "vn",
}  # fmt: skip
INITIALS = ("zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r", "z", "c", "s", "y", "w", "")
WHOLE = {"o", "m", "n", "ng", "hm", "hng", "yo", "lo"}


def writable(reading: str) -> bool:
    if not READING.match(reading):
        return False
    syl = reading[:-1]
    if syl in WHOLE:
        return True
    return any(syl.startswith(i) and syl[len(i) :] in FINALS for i in INITIALS)


def rows(name: str):
    for line in (SRC / name).open(encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        yield line.rstrip("\n").split("\t")


def main() -> None:
    from pypinyin import Style, lazy_pinyin

    alone, inside = {}, {}
    for r in rows("chars.tsv"):
        alone[r[0]] = r[1]
        inside[r[0]] = r[2] if len(r) > 2 and r[2] else r[1]
    out: dict[str, str] = {}
    skipped = 0

    def consider(word: str, pack: list[str]) -> None:
        nonlocal skipped
        ours = lazy_pinyin(word, style=Style.TONE3, neutral_tone_with_five=True)
        if ours == pack:
            return
        if len(ours) != len(word) or not all(writable(x) for x in ours):
            skipped += 1
            return
        out[word] = " ".join(ours)

    for r in rows("words.tsv"):
        word, freq = r[0], int(r[1])
        reading = r[2] if len(r) > 2 and r[2] else ""
        if not HAN.match(word) or len(word) > 32 or (freq < MIN_FREQ and not reading):
            continue
        if reading:
            pack = reading.split(" ")
        elif len(word) == 1:
            pack = [alone.get(word, "")]
        else:
            pack = [inside.get(c, "") for c in word]
        consider(word, pack)
    for c, r in alone.items():
        if HAN.match(c) and c not in out:
            consider(c, [r])
    with (SRC / "kokoro.tsv").open("w", encoding="utf-8", newline="\n") as f:
        f.write(
            "# Written by tools/zh_kokoro.py: the words of words.tsv and the characters of chars.tsv that\n"
            "# pypinyin 0.56.0 (MIT), the reader inside misaki's Chinese front end, reads differently from\n"
            "# the pack, with its reading. For the `kokoro` profile only; see DATA_LICENSES.md.\n"
            "# word<TAB>reading\n"
        )
        for w in sorted(out):
            f.write(f"{w}\t{out[w]}\n")
    print(f"{len(out)} entries, {skipped} left out (a reading the profile cannot write)", file=sys.stderr)


if __name__ == "__main__":
    main()
