#!/usr/bin/env python3
"""Compares Norwegian, Swedish and Danish with the NST pronunciation lexicons.

    python3 -I tools/eval/nst_check.py --nst DIR --out tools/eval/results

DIR holds the unpacked lexicons (nor030224NST.pron, swe030224NST.pron,
dan030224NST.pron) of Nordisk Språkteknologi, public domain (CC0), from the
National Library of Norway: https://www.nb.no/sprakbanken/en/resource-catalogue/
(oai-nb-no-sbr-23, -22 and -26). They are not stored here.

Two sets per language: every 40th word of the lexicon, and the words of
`tools/eval/data/<lang>_dev.tsv` as often as they occur. Stress, length and the
differences of notation listed in `norm` are left out. For Norwegian, improved
mode was made from this lexicon, so its figures show coverage, not how it
reads new words.
"""

import argparse
import collections
import json
import pathlib
import re
import subprocess
import unicodedata
import zlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
CLI = ROOT / "target/release/uccharan"
FILES = {"nb": "nor030224NST.pron", "sv": "swe030224NST.pron", "da": "dan030224NST.pron"}


V = {
    "nb": {
        "A:": "ɑː",
        "A": "ɑ",
        "{:": "æː",
        "{": "æ",
        "E": "ɛ",
        "e:": "eː",
        "e": "e",
        "I": "ɪ",
        "i:": "iː",
        "i": "i",
        "O": "ɔ",
        "o:": "oː",
        "o": "o",
        "U": "ʊ",
        "u0": "ʉ",
        "u:": "uː",
        "u": "u",
        "}:": "ʉː",
        "}": "ʉ",
        "Y": "ʏ",
        "y:": "yː",
        "y": "y",
        "2:": "øː",
        "2": "ø",
        "9": "œ",
        "9:": "œː",
        "@": "ə",
    },
    "sv": {
        "A:": "ɑː",
        "a": "a",
        "a:": "aː",
        "{:": "æː",
        "{": "æ",
        "E": "ɛ",
        "E:": "ɛː",
        "e:": "eː",
        "e": "ɛ",
        "I": "ɪ",
        "i:": "iː",
        "i": "i",
        "O": "ɔ",
        "o:": "oː",
        "o": "o",
        "U": "ʊ",
        "u0": "ɵ",
        "u:": "uː",
        "u": "u",
        "}:": "ʉː",
        "}": "ʉ",
        "Y": "ʏ",
        "y:": "yː",
        "y": "y",
        "2:": "øː",
        "2": "ø",
        "9": "œ",
        "9:": "œː",
        "@": "ə",
    },
    "da": {
        "A:": "ɑː",
        "A": "ɑ",
        "a": "a",
        "a:": "aː",
        "E": "ɛ",
        "E:": "ɛː",
        "e:": "eː",
        "e": "e",
        "I": "ɪ",
        "i:": "iː",
        "i": "i",
        "O": "ɔ",
        "O:": "ɔː",
        "o:": "oː",
        "o": "o",
        "Q": "ɒ",
        "Q:": "ɒː",
        "u:": "uː",
        "u": "u",
        "y:": "yː",
        "y": "y",
        "2:": "øː",
        "2": "ø",
        "9": "œ",
        "9:": "œː",
        "@": "ə",
        "6": "ɐ",
    },
}
C = {
    "C": "ç",
    "S": "ʃ",
    "x\\": "ɧ",
    "s`": "ʂ",
    "t`": "ʈ",
    "d`": "ɖ",
    "n`": "ɳ",
    "l`": "ɭ",
    "N": "ŋ",
    "g": "ɡ",
    "R": "ʁ",
    "D": "ð",
    "n=": "ən",
    "l=": "əl",
    "n`=": "ən",
    "l`=": "əl",
    "m=": "əm",
    "'": "",
    "h": "h",
}
SEG = re.compile(r"u0|x\\|[nl]`?=|[a-z]`|[A-Za-z{}@0-9]:|.")


def ipa(L, t):
    out = ""
    st = ""
    for s in SEG.findall(t.replace("*", "").replace('""', '"')):
        if s == '"':
            st = "ˈ"
        elif s == "%":
            st = "ˌ"
        elif s in "$ ":
            continue
        elif s == "?":
            if L != "da":
                return None
            out += "ˀ"
        elif s in V[L]:
            v = V[L][s]
            if L == "da" and s == "6" and (st or not out):
                v = "ʌ"
            out += st + v
            st = ""
        elif s in C:
            x = C[s]
            out += (st if x[:1] == "ə" else "") + x
            st = "" if x[:1] == "ə" else st
        elif re.fullmatch("[a-z]", s):
            out += s
        else:
            return None
    return None if st else out


MAP = {
    "nb": [
        ("ɾ", "r"),
        ("ʂ", "rs"),
        ("ʃk", "rsk"),
        ("ʈ", "rt"),
        ("ɖ", "rd"),
        ("ɳ", "rn"),
        ("ɭ", "rl"),
        ("ʏ", "y"),
        ("ɪ", "i"),
        ("ʊ", "u"),
        ("ɔ", "o"),
        ("ɑ", "a"),
        ("ɛ", "e"),
        ("ʋ", "v"),
    ],
    "sv": [
        ("ɾ", "r"),
        ("ʂ", "rs"),
        ("ʈ", "rt"),
        ("ɖ", "rd"),
        ("ɳ", "rn"),
        ("ɭ", "rl"),
        ("ʏ", "y"),
        ("ɪ", "i"),
        ("ʊ", "u"),
        ("ɔ", "o"),
        ("ɑ", "a"),
        ("ɛ", "e"),
        ("ʋ", "v"),
        ("ɵ", "ʉ"),
        ("ɕ", "s"),
        ("ç", "s"),
    ],
    "da": [
        ("ʁ", "r"),
        ("ɾ", "r"),
        ("ɐ̯", "r"),
        ("ɐ", "ɔ"),
        ("ʋ", "v"),
        ("ɪ", "i"),
        ("ʊ", "u"),
        ("ɑ", "a"),
        ("ε", "ɛ"),
        ("ʌ", "ɔ"),
        ("ɒ", "ɔ"),
    ],
}


def norm(L, s):
    s = re.sub(r"[ˈˌːˑˀ?ʔ‿\s]", "", s)
    s = unicodedata.normalize("NFD", s).replace("ε", "ɛ")
    if L != "da":
        s = s.replace("ʂʈ", "rst").replace("ʃt", "rst").replace("ʃk", "rsk")
    for a, b in MAP[L]:
        s = s.replace(unicodedata.normalize("NFD", a), b)
    if L == "sv":
        s = s.replace("ə", "e").replace("sx", "ɧ")
    if L == "da":
        for a, b in ("pb", "td", "kɡ"):
            s = s.replace(a, b)
        s = re.sub("(?<=.)(ər|ɔr)(?=.?$)", "ɔ", s)
        s = re.sub("r(?=[^aeiouyøœɔɛə]|$)", "", s).replace("w", "v").replace("j", "i")
    return re.sub(r"(.)\1+", r"\1", re.sub("[\u0300-\u036f]", "", s))


def ed(a, b):
    p = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        q = [i]
        for j, y in enumerate(b, 1):
            q.append(min(p[j] + 1, q[-1] + 1, p[j - 1] + (x != y)))
        p = q
    return p[-1]


def lexicon(lang, path):
    """The checked words of a lexicon (lower case, not abbreviations)."""
    out = {}
    with open(path, encoding="latin1") as f:
        for line in f:
            c = line.rstrip("\r\n").split(";")
            if len(c) < 30 or not c[11] or c[0] != c[0].lower() or c[0] in out:
                continue
            if lang != "da" and (c[7] or c[9] or "LEX" not in c[5]):
                continue
            if lang == "nb" and c[6] not in ("NOR", ""):
                continue
            if re.fullmatch("[a-zæøåäöéèüàóòôê]{2,}", c[0]):
                said = ipa(lang, c[11])
                if said:
                    out[c[0]] = said
    return out


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--nst", type=pathlib.Path, required=True)
    a.add_argument("--out", type=pathlib.Path)
    a = a.parse_args()
    result = {}
    for lang, name in FILES.items():
        words = lexicon(lang, next(p for p in a.nst.rglob(name) if p.is_file()))
        text = (ROOT / f"tools/eval/data/{lang}_dev.tsv").read_text(encoding="utf-8").lower()
        running = collections.Counter(
            w for line in text.splitlines() for w in re.findall(r"\w+", line.split("\t", 1)[1]) if w in words
        )
        every = collections.Counter(w for w in words if zlib.crc32(w.encode()) % 40 == 0)
        result[lang] = {}
        for label, test in (("lexicon_words", every), ("running_text", running)):
            row = {"words": sum(test.values())}
            for mode, extra in (("compatible", []), ("improved", ["--improved"])):
                said = subprocess.run(
                    [CLI, "--lang", lang, "--normalize", "off", *extra],
                    input="\n".join(test) + "\n",
                    text=True,
                    capture_output=True,
                    check=True,
                ).stdout.split("\n")
                wrong = total = right = 0
                for (w, k), got in zip(test.items(), said):
                    want = norm(lang, words[w])
                    d = ed(norm(lang, got), want)
                    wrong += k * d
                    total += k * len(want)
                    right += k * (d == 0)
                row[mode] = {
                    "sounds_wrong_pct": round(100 * wrong / total, 1),
                    "words_right_pct": round(100 * right / row["words"], 1),
                }
            result[lang][label] = row
            print(lang, label, row)
    if a.out:
        (a.out / "nst_check.json").write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
