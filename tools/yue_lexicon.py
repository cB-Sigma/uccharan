#!/usr/bin/env python3
"""Build the Cantonese source lists that the `yue` pack is compiled from.

    python tools/yue_lexicon.py --rime DIR --upstream DIR --unihan DIR [--compat]

Inputs (downloaded by hand, never committed):

* ``--rime``: a checkout of rime-cantonese (https://github.com/rime/rime-cantonese,
  CC BY 4.0 for the files used here): ``jyut6ping3.chars.dict.yaml`` (each
  character's Jyutping readings with their relative frequency),
  ``jyut6ping3.words.dict.yaml`` (words with their readings as said, changed
  tones included) and ``essay-cantonese.txt`` (word frequencies).
  ``jyut6ping3.maps.dict.yaml`` (ODbL) and ``jyut6ping3.phrase.dict.yaml`` are
  not used.
* ``--upstream``: a checkout of rime-cantonese-upstream
  (https://github.com/CanCLID/rime-cantonese-upstream, CC BY 4.0): ``char.csv``
  ranks each character's readings (預設, 常用, 罕見, 棄用) and marks literary
  and colloquial ones.
* ``--hkcancor`` (optional, with ``--compat``): the Hong Kong Cantonese Corpus
  (CC BY 4.0, as shipped in PyCantonese), whose words and word pairs are
  probed as well.
* ``--unihan``: ``Unihan_Readings.txt`` (kCantonese, for characters the rime
  lists lack) and ``Unihan_Variants.txt`` (simplified, traditional and
  semantic variants), Unicode License v3.

Outputs, in data/sources/yue (same formats as data/sources/cmn):

* ``chars.tsv``: character, reading alone, reading inside words (when it
  differs), the form the dictionary is keyed by (when it differs: the
  traditional form of a simplified character, the standard form of a
  variant such as 為 → 爲 or 裡 → 裏);
* ``words.tsv``: the dictionary words with their frequencies and, where it is
  not their characters' readings inside words, their reading;
* ``compat.tsv`` (``--compat``): how espeak-ng 1.52 (voice yue, run as a
  black box through tools/oracle) reads each character alone, and the words of
  words.tsv and of the frequency list that it reads as one word.

``readings.tsv`` (written by hand) overrides: ``word<TAB>reading``,
``!c<TAB>reading`` (character c standing alone), ``@c<TAB>reading`` (c inside
words that have no reading of their own).
"""

from __future__ import annotations

import argparse
import collections
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "data" / "sources" / "yue"
SYL = re.compile(r"^(?:[bpmfdtnlgkhwzcsj]|ng|gw|kw)?(?:aa|a|e|i|o|u|oe|eo|yu)?(?:i|u|m|n|ng|p|t|k)?[1-6]$")
RANK = {"預設": 0, "常用": 1, "": 2, "罕見": 3, "棄用": 4}


def bmp(s: str) -> bool:
    return all(ord(c) < 0x10000 for c in s)


def yaml_rows(path: Path):
    body = False
    for line in path.open(encoding="utf-8"):
        line = line.rstrip("\n")
        if line == "...":
            body = True
            continue
        if not body or not line or line.startswith("#"):
            continue
        yield line.split("\t")


def valid(reading: str) -> bool:
    return all(SYL.match(s) for s in reading.split())


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--rime", type=Path, required=True)
    ap.add_argument("--upstream", type=Path, required=True)
    ap.add_argument("--unihan", type=Path, required=True)
    ap.add_argument("--compat", action="store_true")
    ap.add_argument("--hkcancor", type=Path, help="HKCanCor .cha files (CC BY 4.0): more words to probe")
    args = ap.parse_args()

    # Frequencies.
    freq: dict[str, int] = {}
    for line in (args.rime / "essay-cantonese.txt").open(encoding="utf-8"):
        p = line.rstrip("\n").split("\t")
        if len(p) == 2 and p[1].isdigit():
            freq[p[0]] = max(freq.get(p[0], 0), int(p[1]))

    # How often each character occurs in the frequency list's words.
    cfreq: collections.Counter = collections.Counter()
    for w, f in freq.items():
        for c in w:
            cfreq[c] += f

    # Character readings: rime's list ranked by upstream's rank, then by
    # rime's weight (no weight: the main reading).
    rank: dict[tuple[str, str], int] = {}
    with (args.upstream / "char.csv").open(encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            rank[(row["char"], row["jyutping"])] = RANK.get(row["pron_rank"], 2)
    cands: dict[str, list[tuple[int, float, int, str]]] = collections.defaultdict(list)
    for k, row in enumerate(yaml_rows(args.rime / "jyut6ping3.chars.dict.yaml")):
        ch, r = row[0], row[1]
        if len(ch) != 1 or not bmp(ch) or not valid(r) or " " in r:
            continue
        w = float(row[2].rstrip("%")) if len(row) > 2 and row[2].endswith("%") else 100.0
        cands[ch].append((rank.get((ch, r), 2), -w, k, r))
    readings: dict[str, list[str]] = {ch: [r for *_, r in sorted(v)] for ch, v in cands.items()}
    unihan: dict[str, list[str]] = {}
    for line in (args.unihan / "Unihan_Readings.txt").open(encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        cp, field, val = line.rstrip("\n").split("\t")
        if field == "kCantonese":
            ch = chr(int(cp[2:], 16))
            rs = [r for r in val.split() if valid(r) and " " not in r]
            if rs and bmp(ch):
                unihan[ch] = rs
    for ch, rs in unihan.items():
        readings.setdefault(ch, rs)

    # Variants: the form the dictionary (rime's standard forms) is keyed by.
    trad: dict[str, list[str]] = {}
    semantic: dict[str, list[str]] = collections.defaultdict(list)
    for line in (args.unihan / "Unihan_Variants.txt").open(encoding="utf-8"):
        p = line.rstrip("\n").split("\t")
        if len(p) != 3:
            continue
        a = chr(int(p[0][2:], 16))
        vs = [chr(int(x.split("<")[0][2:], 16)) for x in p[2].split()]
        if p[1] == "kTraditionalVariant":
            trad[a] = vs
        elif p[1] in ("kSemanticVariant", "kZVariant", "kSpecializedSemanticVariant"):
            semantic[a].extend(v for v in vs if v != a)
    key: dict[str, str] = {}
    variant: set[str] = set()
    for ch in set(readings) | set(trad):
        f = cfreq.get(ch, 0)
        best = None
        ts = [t for t in trad.get(ch, []) if bmp(t)]
        if ts and ch not in ts:
            # A simplified character: its most frequent traditional form.
            best = max(ts, key=lambda t: cfreq.get(t, 0))
        else:
            # A variant much rarer in the frequency list than another form
            # with the same readings (為 → 爲, 裡 → 裏, 啟 → 啓).
            for v in semantic.get(ch, []):
                if not bmp(v) or cfreq.get(v, 0) < 20 * max(f, 1) or cfreq.get(v, 0) < 1000:
                    continue
                if ch in readings and v in readings and readings[ch][0] != readings[v][0]:
                    continue
                if best is None or cfreq.get(v, 0) > cfreq.get(best, 0):
                    best = v
            if best:
                variant.add(ch)
        if best and best != ch:
            key[ch] = best
    for ch, k in key.items():
        if ch not in readings and k in readings:
            readings[ch] = readings[k]

    # Hand-written readings.
    words_hand: dict[str, list[str]] = {}
    alone_hand: dict[str, str] = {}
    inside_hand: dict[str, str] = {}
    for line in (OUT / "readings.tsv").open(encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        w, r = line.rstrip("\n").split("\t")[:2]
        if not valid(r):
            raise SystemExit(f"readings.tsv: bad reading {r!r}")
        if w.startswith("!"):
            alone_hand[w[1:]] = r
        elif w.startswith("@"):
            inside_hand[w[1:]] = r
        else:
            if len(r.split()) != len(w):
                raise SystemExit(f"readings.tsv: {w}: reading length")
            words_hand[w] = r.split()

    # Dictionary words: rime's words; of a word with several readings the one
    # whose syllables are the characters' best-ranked readings.
    # Of a word listed with a literary and a colloquial reading, the
    # colloquial one (the -eng -ek and -aang -aak finals: 成日 seng4 jat6).
    colloquial = re.compile(r"(eng|ek|aang|aak)[1-6]$")

    def score(w: str, r: list[str]) -> int:
        s = 0
        for c, x in zip(w, r):
            rs = readings.get(key.get(c, c), [])
            s += rs.index(x) if x in rs else 9
            s -= 20 if colloquial.search(x) else 0
        return s

    wread: dict[str, list[str]] = {}
    for row in yaml_rows(args.rime / "jyut6ping3.words.dict.yaml"):
        if len(row) < 2:
            continue
        w, r = row[0], row[1].split()
        if len(w) < 2 or len(w) > 32 or not bmp(w) or len(r) != len(w) or not valid(row[1]):
            continue
        if w not in wread or score(w, r) < score(w, wread[w]):
            wread[w] = r
    wread.update(words_hand)

    # Reading alone, and inside words when words mostly read it otherwise.
    alone: dict[str, str] = {}
    for ch, rs in readings.items():
        alone[ch] = alone_hand.get(ch, rs[0])
    usage: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    for w, r in wread.items():
        f = freq.get(w, 1)
        for c, x in zip(w, r):
            usage[c][x] += f
    inside: dict[str, str] = {}
    for ch in alone:
        if ch in inside_hand:
            inside[ch] = inside_hand[ch]
            continue
        u = usage.get(key.get(ch, ch))
        if u:
            top, n = u.most_common(1)[0]
            if top != alone[ch] and n > 0.6 * sum(u.values()) and n >= 1000 and top in readings.get(ch, []):
                inside[ch] = top

    def inside_of(c: str) -> str | None:
        k = key.get(c, c)
        return inside.get(k, alone.get(k)) if k in alone else inside.get(c, alone.get(c))

    OUT.mkdir(parents=True, exist_ok=True)
    with (OUT / "chars.tsv").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# Written by tools/yue_lexicon.py from rime-cantonese and rime-cantonese-upstream (CC BY 4.0),\n"
            "# the Unicode Han Database (Unicode License v3) and readings.tsv; see DATA_LICENSES.md.\n"
            "# character<TAB>reading alone<TAB>reading inside words<TAB>form the dictionary is keyed by\n"
        )
        for ch in sorted(alone):
            ins = inside.get(ch, "")
            fh.write(f"{ch}\t{alone[ch]}\t{ins if ins != alone[ch] else ''}\t{key.get(ch, '')}\n")

    rows = []
    singles = set()
    for ch in alone:
        if ch in freq and ch not in key:
            rows.append((ch, freq[ch], ""))
            singles.add(ch)
    for w, r in wread.items():
        own = any(x != inside_of(c) for c, x in zip(w, r))
        rows.append((w, freq.get(w, 1), " ".join(r) if own else ""))
    rows.sort()
    with (OUT / "words.tsv").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# Written by tools/yue_lexicon.py: the words of rime-cantonese's word list (CC BY 4.0) and\n"
            "# the characters of its frequency list, with their frequencies (essay-cantonese.txt; 1 when\n"
            "# absent), and their readings where these are not the characters' readings inside words\n"
            "# (rime-cantonese; readings.tsv).\n"
            "# word<TAB>frequency<TAB>reading\n"
        )
        for w, f, r in rows:
            fh.write(f"{w}\t{f}\t{r}\n" if r else f"{w}\t{f}\n")
    print(f"chars.tsv: {len(alone)} characters ({len(key)} keyed by another form, {len(inside)} read "
          f"otherwise inside words); words.tsv: {len(rows)} entries, {sum(1 for x in rows if x[2])} "
          f"with a reading of their own")

    if args.compat:
        sys.path.insert(0, str(ROOT / "tools" / "oracle"))
        import espeak_oracle  # type: ignore[import-not-found]

        o = espeak_oracle.find_oracle()
        ver = o.version()
        flags = re.compile(r"\([a-z-]+\)")

        def read(text: str) -> tuple[str, str]:
            raw = o.phonemize(text, "yue")
            return raw, " ".join(flags.sub("", raw).split())

        out = []
        for ch in sorted(alone):
            raw, ipa = read(ch)
            if ipa and " " not in ipa and not flags.search(raw):
                out.append((ch, ipa))
        nchars = len(out)
        # Words written in the dictionary's forms and in the variant forms of
        # Hong Kong text (為, 裡), and the frequency list's entries.
        hk: dict[str, str] = {}
        for ch, k in key.items():
            if ch in variant:
                if k not in hk or freq.get(ch, 0) > freq.get(hk[k], 0):
                    hk[k] = ch
        probe = set(w for w in wread if len(w) >= 2)
        probe |= {w for w in freq if 2 <= len(w) <= 8 and bmp(w)}
        # rime-cantonese-upstream's phrases and fixed expressions, and the
        # words of HKCanCor with the word after each (word pairs the voice
        # reads as one: 睇吓, 得喇).
        for name in ("phrase_fragment.csv", "fixed_expressions.csv"):
            with (args.upstream / name).open(encoding="utf-8") as fh:
                for row in csv.DictReader(fh):
                    w = row["char"]
                    if 2 <= len(w) <= 8 and bmp(w) and all("\u3400" <= c <= "\u9fff" for c in w):
                        probe.add(w)
        if args.hkcancor:
            for f in sorted(args.hkcancor.glob("*.cha")):
                for line in f.open(encoding="utf-8"):
                    if not line.startswith("*"):
                        continue
                    toks = [t for t in line.split("\t", 1)[-1].split()
                            if all("\u3400" <= c <= "\u9fff" for c in t)]
                    for k, t in enumerate(toks):
                        for w in (t, t + (toks[k + 1] if k + 1 < len(toks) else "")):
                            if 2 <= len(w) <= 8 and bmp(w):
                                probe.add(w)
        seen = set()
        for w in sorted(probe):
            forms = [w]
            v = "".join(hk.get(c, c) for c in w)
            if v != w:
                forms.append(v)
            for f in forms:
                if f in seen:
                    continue
                seen.add(f)
                raw, ipa = read(f)
                if ipa and " " not in ipa and not flags.search(raw):
                    out.append((f, ipa))
        # The voice's readings of the digits and number words inside a number
        # (=三: 3 inside a number; also 萬, said as baak maan).
        def nth(text: str, k: int) -> str:
            return read(text)[1].replace("ˈ", "").replace("ˌ", "").split()[k]

        numbers = [(f"={c}", nth(str(d), 0)) for d, c in enumerate("零一二三四五六七八九")]
        numbers += [("=十", nth("10", 0)), ("=百", nth("100", 1)), ("=千", nth("1000", 1)),
                    ("=萬", nth("10000", 1)), ("=億", nth("10000000", 1))]
        out += numbers
        with (OUT / "compat.tsv").open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(
                f"# How espeak-ng {ver} (voice yue, library API, run as a black box) reads each character\n"
                "# alone, and the words of words.tsv and of the frequency list (also in the variant forms of\n"
                "# Hong Kong text) that it reads as one word, and (=c) its readings of the digits and number\n"
                "# words inside a number: compatible mode only.\n"
                "# key<TAB>reading\n"
            )
            for k, v in out:
                fh.write(f"{k}\t{v}\n")
        print(f"compat.tsv: {nchars} characters, {len(out) - nchars - len(numbers)} words, "
              f"{len(numbers)} number words (espeak-ng {ver})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
