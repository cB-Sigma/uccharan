#!/usr/bin/env python3
"""Write data/sources/th/words.tsv, the source of the Thai segmentation
dictionary in the `th` pack, from two word lists of the PyThaiNLP project
(both released under CC0-1.0, see its corpus/corpus_license.md):

* words_th.txt: the Thai word list;
* tnc_freq.txt: words and their frequencies in the Thai National Corpus.

    python tools/th_lexicon.py WORDS_TH.TXT TNC_FREQ.TXT

Rows are ``word<TAB>frequency`` (empty when the corpus list does not have
the word), sorted. Only words written in Thai letters alone are kept (no
spaces, full stops or other scripts); corpus words not in the word list are
added when they occur at least MIN_FREQ times. Single letters (but ณ) and
malformed entries are left out.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
THAI = re.compile(r"^[ก-๎]+$")
MIN_FREQ = 20


def main() -> None:
    words_path, freq_path = Path(sys.argv[1]), Path(sys.argv[2])
    freq: dict[str, int] = {}
    for line in freq_path.read_text(encoding="utf-8").splitlines():
        parts = line.split("\t")
        if len(parts) == 2 and THAI.match(parts[0]) and parts[1].isdigit():
            freq[parts[0]] = freq.get(parts[0], 0) + int(parts[1])
    words = {w.strip() for w in words_path.read_text(encoding="utf-8").splitlines()}
    words = {w for w in words if THAI.match(w)}
    words |= {w for w, f in freq.items() if f >= MIN_FREQ}
    # Single letters are not words (ณ "at" is); a word does not start with a
    # sign of the letter before it, nor end with a vowel written before its
    # consonant.
    joins = re.compile(r"^[\u0e30-\u0e3a\u0e45\u0e47-\u0e4e]|[\u0e40-\u0e44]$")
    words = {w for w in words if (len(w) > 1 or w == "ณ") and not joins.search(w)}
    out = ROOT / "data" / "sources" / "th" / "words.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    total = sum(freq.values())
    with out.open("w", encoding="utf-8") as fh:
        fh.write("# Thai segmentation dictionary: PyThaiNLP words_th.txt and the Thai National Corpus\n")
        fh.write("# frequencies of PyThaiNLP tnc_freq.txt (both CC0-1.0); written by tools/th_lexicon.py.\n")
        fh.write(f"# total\t{total}\n")
        for w in sorted(words):
            f = freq.get(w)
            fh.write(f"{w}\t{f if f else ''}\n")
    print(f"{out}: {len(words)} words, {sum(1 for w in words if w in freq)} with a frequency")


if __name__ == "__main__":
    main()
