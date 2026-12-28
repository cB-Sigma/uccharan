#!/usr/bin/env python3
"""Makes data/sources/nb/lexicon.tsv from the NST pronunciation lexicon.

    python3 -I tools/nst_nb.py nor030224NST.pron

The lexicon (Nordisk Språkteknologi, public domain, CC0) is at
https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-23/ .
Kept: the words of its reference word lists whose transcription a person made
or checked, and any word of `words.tsv` it has. Column 3 is `1` for the words
of `words.tsv` (words that occur in running text), which the pack lists when
its model misses them; the others only teach the model. The two Norwegian word
tones are not kept: both are written as the main stress.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
VOWELS = {
    "A:": "ɑː", "A": "ɑ", "{:": "æː", "{": "æ", "E": "ɛ", "e:": "eː", "e": "e",
    "I": "ɪ", "i:": "iː", "i": "i", "O": "ɔ", "o:": "oː", "o": "o", "U": "ʊ",
    "u0": "ʉ", "u:": "uː", "u": "u", "}:": "ʉː", "}": "ʉ", "Y": "ʏ", "y:": "yː",
    "y": "y", "2:": "øː", "2": "ø", "9": "œ", "9:": "œː", "@": "ə",
    "n=": "ən", "l=": "əl", "m=": "əm", "n`=": "ən", "l`=": "əl",
}
CONSONANTS = {
    "C": "ç", "S": "ʃ", "s`": "ʂ", "t`": "ʈ", "d`": "ɖ", "n`": "ɳ", "l`": "ɭ",
    "N": "ŋ", "g": "ɡ",
}
SYMBOL = re.compile(r"u0|[nl]`=|[nlm]=|[a-z]`|[A-Za-z{}@0-9]:|.")
# Lists of the lexicon that are ordinary words, not only generated forms.
LISTS = {"ref_dic", "no_13K", "new_freq_list_10K_IBM", "spd_no", "dictatest_no", "asrtest_no"}


def ipa(sampa: str) -> "str | None":
    out, stress = "", ""
    for s in SYMBOL.findall(sampa.replace("*", "").replace('""', '"')):
        if s == '"':
            stress = "ˈ"
        elif s == "%":
            stress = "ˌ"
        elif s == "$":
            continue
        elif s in VOWELS:
            out += stress + VOWELS[s]
            stress = ""
        elif s in CONSONANTS:
            out += CONSONANTS[s]
        elif re.fullmatch("[a-z]", s):
            out += s
        else:
            return None
    # A long vowel followed by a double consonant sign does not occur; a
    # word without a main stress is a fragment.
    return out if "ˈ" in out and not stress else None


def main() -> None:
    source = pathlib.Path(sys.argv[1])
    seen = set()
    for line in (ROOT / "data/sources/nb/words.tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            seen.add(line.split("\t")[0].lower())
    best: "dict[str, tuple[int, str]]" = {}
    with source.open(encoding="latin1") as f:
        for line in f:
            c = line.rstrip("\r\n").split(";")
            if len(c) < 33 or not c[11] or c[7] or c[9] or c[6] not in ("NOR", ""):
                continue
            word = c[0].lower()
            if not re.fullmatch("[a-zæøåéèêóòôüöä]{2,}", word):
                continue
            checked = "LEX" in c[5].split("|")
            listed = word in seen
            lists = {x for f in c[28:33] for x in f.split("|")}
            if not (listed or (checked and lists & LISTS)):
                continue
            # Ordinary words before names, checked before generated.
            rank = 2 * (c[0] != word) + (not checked)
            reading = ipa(c[11])
            if reading and (word not in best or rank < best[word][0]):
                best[word] = (rank, reading)
    out = ROOT / "data/sources/nb/lexicon.tsv"
    head = (
        "# Norwegian Bokmål words and how they are said: word, reading, 1 = occurs in words.tsv.\n"
        "# From the NST pronunciation lexicon for Norwegian Bokmål (Nordisk Språkteknologi; National\n"
        "# Library of Norway, Språkbanken; public domain, CC0 1.0), converted by tools/nst_nb.py.\n"
    )
    rows = [f"{w}\t{r}\t{int(w in seen)}\n" for w, (_, r) in sorted(best.items())]
    out.write_text(head + "".join(rows), encoding="utf-8")
    print(f"{len(rows)} words, {sum(r.endswith('1' + chr(10)) for r in rows)} from running text")


main()
