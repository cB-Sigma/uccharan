#!/usr/bin/env python3
"""Words right in Assamese, Gujarati, Marathi and Punjabi, whose improved mode is rules.

    python3 tools/eval/indic_rules_check.py --cache DIR --out tools/eval/results

Uses the WikiPron lists of `wikipron_audit.py` (Wiktionary, CC BY-SA; downloaded
to DIR, not stored here). The rules were tuned on two thirds of the words; the
figures are for the other third (`held_out`). Two scores: every sign as Wiktionary
writes it, and with differences of notation set aside (length, dental and
centralisation signs, ʃ ʂ ɕ, ʋ v w, vowel quality of short and long pairs, the
superscript vowel after a final consonant, the glides of Assamese diphthongs). For Punjabi, also whether a word has
the right tone: high, low or none.
"""
import argparse
import hashlib
import json
import pathlib
import re
import subprocess
import unicodedata

import wikipron_audit as audit

ROOT = pathlib.Path(__file__).resolve().parents[2]
CLI = ROOT / "target/release/uccharan"
SAME = [
    ("tɕ", "c"), ("dʑ", "ɟ"), ("tʃ", "c"), ("dʒ", "ɟ"), ("ɕ", "ʃ"), ("ʂ", "ʃ"), ("dz", "z"),
    ("ʱ", "ʰ"), ("ɦ", "h"), ("ʋ", "v"), ("w", "v"), ("ʌ", "ə"), ("ɐ", "ə"), ("ɑ", "a"), ("ɹ", "r"),
    ("ɾ", "r"), ("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"), ("ɔ", "o"),
]  # fmt: skip
TONE = "[˥˦˧˨˩]+|[\u0300\u0301]"


def held_out(word):
    return int(hashlib.sha256(word.encode()).hexdigest(), 16) % 3 == 0


def plain(ipa, lang):
    s = unicodedata.normalize("NFD", ipa).replace("ə\u0306", "")
    s = re.sub("[ˈˌ.ːˑᵊ\u0361\u032a\u0306\u0308\u0329\u032f]|" + TONE, "", s)
    for a, b in SAME:
        s = s.replace(a, b)
    if lang == "as":  # diphthongs: oj, ow or oɪ, oʊ
        s = s.replace("j", "i").replace("v", "u")
    return re.sub(r"(.)\1+", r"\1", s)


def tone(ipa):
    m = re.findall(TONE, unicodedata.normalize("NFD", ipa))
    return "" if not m else "high" if m[0][-1] in "˥˦\u0301" else "low"


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--cache", type=pathlib.Path, required=True)
    a.add_argument("--out", type=pathlib.Path)
    a = a.parse_args()
    result = {"words": "held out: SHA-256 of the word divisible by 3; the rules were tuned on the others"}
    for lang in ("as", "gu", "mr", "pa"):
        said = {}
        for line in (a.cache / f"{audit.LISTS[lang]}.tsv").read_text(encoding="utf-8").splitlines():
            word, _, ipa = line.partition("\t")
            if ipa and len(word) > 1 and not re.search("[ -]", word) and held_out(word):
                said.setdefault(word, []).append(ipa.replace(" ", ""))
        row = {"held_out": len(said)}
        for mode, extra in (("compatible", []), ("improved", ["--improved"])):
            got = subprocess.run(
                [CLI, "--lang", lang, "--normalize", "off", *extra],
                input="\n".join(said) + "\n", text=True, capture_output=True, check=True,
            ).stdout.split("\n")  # fmt: skip
            score = audit.score([audit.sounds(g) for g in got[: len(said)]], [[audit.sounds(p) for p in v] for v in said.values()])
            pairs = list(zip(got, said.values()))
            pct = lambda n: round(100 * n / len(said), 1)  # noqa: E731
            row[mode] = {
                "words_right_as_written_pct": score["words_right_pct"],
                "words_right_pct": pct(sum(plain(g, lang) in [plain(p, lang) for p in v] for g, v in pairs)),
            }
            if lang == "pa":
                toned = [(g, v) for g, v in pairs if any(tone(p) for p in v)]
                row[mode]["tone_right_pct"] = pct(sum(tone(g) in map(tone, v) for g, v in pairs))
                row[mode]["toned_words"] = len(toned)
                row[mode]["toned_words_marked"] = sum(bool(tone(g)) for g, _ in toned)
        result[lang] = row
        print(lang, row)
    if a.out:
        (a.out / "indic_rules_check.json").write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
