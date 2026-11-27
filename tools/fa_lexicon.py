#!/usr/bin/env python3
"""Build the two Persian word lists that `fa.ucd` is compiled from.

    python tools/fa_lexicon.py words SENTENCES.txt [...]    # data/sources/fa/words.tsv
    python tools/fa_lexicon.py lexicon HOMORICH.parquet     # data/sources/fa/lexicon.tsv

``words``: the reference phonemizer (espeak-ng, voice ``fa``, run as a black
box through tools/oracle) reads every sentence of the given files (one per
line: the Leipzig Corpora Collection sample ``pes_wikipedia_2021_300K``,
CC BY 4.0, and the sentences of HomoRich), the sentences whose words line up
one to one with its output give each word its readings, and the words seen at
least twice are written with their most frequent reading. Sentences of
tools/eval/data/fa_*.tsv are skipped.

``lexicon``: the HomoRich G2P dataset (huggingface.co/datasets/MahtaFetrat/
HomoRich-G2P-Persian, CC0 1.0; needs ``pyarrow``) gives sentences with a
phoneme transcription. 90 % of them (by a hash of the sentence; the rest is
held out for evaluation) are aligned word by word, the ezafe is split off
each word, and every word seen at least twice gets its most frequent reading
in uccharan's symbols, with how often it takes the ezafe before another word
of its clause and how often the word before it does.
"""

from __future__ import annotations

import collections
import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data" / "sources" / "fa"
LET = "ء-غف-ٰٕپچژکگیۀًٔ-ْ‌"
WORD = re.compile(f"[{LET}]+")
PLAIN = re.compile("^[" + LET + r"\s.،؛؟!:«»()\"]+$")
DIAC = re.compile("[ً-ٰٟـ]")
# HomoRich's phoneme letters in uccharan's symbols.
MAP = {"g": "ɡ", "A": "ɑ", "S": "ʃ", "C": "tʃ", "j": "dʒ", "y": "j", "Z": "ʒ", "?": "ʔ", "q": "ɢ"}


def persian(w: str) -> str:
    return w.replace("ي", "ی").replace("ك", "ک").replace("ى", "ی")


def held_out(sentence: str) -> bool:
    return int(hashlib.sha1(sentence.encode()).hexdigest(), 16) % 1000 >= 900


def words(files: list[str]) -> None:
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    import espeak_oracle  # type: ignore[import-not-found]

    oracle = espeak_oracle.find_oracle()
    avoid = set()
    for f in (ROOT / "tools" / "eval" / "data").glob("fa_*.tsv"):
        for line in f.read_text(encoding="utf-8").splitlines():
            avoid.add(" ".join(line.split("\t", 1)[1].split()))
    read: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    seen = set()
    for name in files:
        for g in Path(name).read_text(encoding="utf-8").splitlines():
            g = " ".join(g.split("\t")[-1].split())
            if not g or g in seen or g in avoid or not PLAIN.match(g):
                continue
            seen.add(g)
            p = oracle.phonemize(g, "fa")
            ws = [w for w in (persian(w.strip("‌")) for w in WORD.findall(g)) if w]
            ts = p.split()
            if "(" in p or len(ws) != len(ts):
                continue
            for w, t in zip(ws, ts):
                read[w][t] += 1
    rows = []
    for w, c in sorted(read.items(), key=lambda x: -sum(x[1].values())):
        best, _ = c.most_common(1)[0]
        if sum(c.values()) >= 2 and not any(ch.isdigit() and ch != "1" for ch in best):
            rows.append(f"{w}\t{best}\n")
    head = (
        f"# Persian words as espeak-ng {oracle.version()} (voice fa, library API) reads them in running text: the\n"
        "# words that occur at least twice in the Leipzig Corpora Collection sample pes_wikipedia_2021_300K\n"
        "# (CC BY 4.0) and the HomoRich G2P dataset sentences (CC0 1.0), each with its most frequent reading\n"
        "# inside sentences. The model learns to correct the reading of lang/fa.lang.\n#model 2\n"
    )
    (OUT / "words.tsv").write_text(head + "".join(rows), encoding="utf-8")
    print(f"words.tsv: {len(rows)} words")


def split_ezafe(w: str, p: str) -> tuple[str, bool]:
    """The reading of written word ``w`` without its ezafe, and whether it had one."""
    s = w.rstrip("ٔ")
    if not s:
        return p, False
    last = s[-1]
    if w.endswith("ٔ"):
        return (p[:-2], True) if p.endswith("ye") else (p, False)
    if last == "ه":
        if p.endswith("eye"):
            return p[:-2], True
        if p.endswith("he") and len(p) > 2:
            return p[:-1], True
        return p, False
    if last in "اوی":
        if last == "ی" and len(p) > 2 and p.endswith("ye") and p[-3] in "Auo":
            return p[:-1], True
        if p.endswith(("Aye", "uye", "oye")) and last in "او":
            return p[:-2], True
        if last == "ی" and p.endswith("iye"):
            return p[:-2], True
        if last == "ی" and len(p) > 2 and p.endswith("ye") and p[-3] not in "aeiouA":
            return p[:-1], True
        return p, False
    if p.endswith("e") and len(p) > 1 and p[-2] not in "aeiouA":
        return p[:-1], True
    return p, False


def lexicon(parquet: str) -> None:
    import pyarrow.parquet as pq  # type: ignore[import-not-found]

    t = pq.read_table(parquet).to_pydict()
    forms: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    ez = collections.defaultdict(lambda: [0, 0])
    before = collections.defaultdict(lambda: [0, 0])
    token = re.compile(r"[ء-غف-ٰٟپچژکگیۀـ‌]+|[^\s]")
    for g, p in zip(t["Grapheme"], t["Phoneme"]):
        g, p = " ".join((g or "").split()), " ".join((p or "").split())
        if held_out(g) or re.search("[0-9۰-۹٠-٩A-Za-z]", g):
            continue
        gw: list[str | None] = []
        for m in token.finditer(g):
            x = m.group(0)
            if WORD.search(x):
                x = DIAC.sub("", persian(x)).replace("ۀ", "هٔ").strip("‌")
                if x:
                    gw.append(x)
            else:
                gw.append(None)
        toks = p.split()
        if len([w for w in gw if w]) != len(toks):
            continue
        k = 0
        for i, w in enumerate(gw):
            if w is None:
                continue
            base, e = split_ezafe(w, toks[k])
            k += 1
            forms[w][base] += 1
            if i + 1 < len(gw) and gw[i + 1] is not None:
                ez[w][0 if e else 1] += 1
                before[gw[i + 1]][0 if e else 1] += 1
    ok = re.compile("^[aeiouɑbptdkɡɢʔfvszʃʒxhmnlrjʧʤ]+$")

    def tenths(a: int, b: int) -> str:
        return str(min(9, int(10 * a / (a + b)))) if a + b >= 3 else "-"

    rows = []
    for w in sorted(forms):
        c = forms[w]
        n = sum(c.values())
        best, bc = c.most_common(1)[0]
        best = "".join(MAP.get(ch, ch) for ch in best)
        if n < 2 or bc / n < 0.5 or not ok.match(best.replace("dʒ", "ʤ").replace("tʃ", "ʧ")):
            continue
        # A reading with more h than the word has ه and ح, or with a Latin
        # digraph the spelling does not explain, is a romanisation slip.
        if best.count("h") > sum(w.count(ch) for ch in "هحۀ"):
            continue
        wz = w.replace("‌", "")
        pairs = (("kh", "که"), ("sh", "سه"), ("ɡh", "گه"), ("ʃh", "شه"), ("zh", "زه"), ("ʒh", "ژه"))
        if any(r in best and lt not in wz for r, lt in pairs):
            continue
        # Hiatus as Persian says it: i before a vowel glides (kejfijat),
        # other vowels meet with a glottal stop (kardeʔam).
        best = re.sub("i(?=[aeoɑu])", "ij", best)
        best = re.sub("(?<=[aeoɑu])(?=[aeiouɑ])", "ʔ", best)
        rows.append(f"{w}\t{best}\t{tenths(*ez[w])}\t{tenths(*before[w])}\n")
    head = (OUT / "lexicon.tsv").read_text(encoding="utf-8").split("\n")
    head = "".join(line + "\n" for line in head if line.startswith("#"))
    (OUT / "lexicon.tsv").write_text(head + "".join(rows), encoding="utf-8")
    print(f"lexicon.tsv: {len(rows)} words")


def main() -> int:
    if len(sys.argv) < 3 or sys.argv[1] not in ("words", "lexicon"):
        print(__doc__, file=sys.stderr)
        return 2
    if sys.argv[1] == "words":
        words(sys.argv[2:])
    else:
        lexicon(sys.argv[2])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
