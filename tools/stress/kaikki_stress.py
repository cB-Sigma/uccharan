#!/usr/bin/env python3
"""Extract the stressed spellings of Russian or Ukrainian word forms from a
kaikki.org dump of English Wiktionary (CC BY-SA 4.0), for the optional stress
packs (``uccharan-lexgen stress``).

The dump is read from standard input, so it never has to be stored:

    curl -s https://kaikki.org/dictionary/Russian/kaikki.org-dictionary-Russian.jsonl \\
        | python3 -I tools/stress/kaikki_stress.py ru > ru_forms.tsv
    cargo run --release -p uccharan-lexgen -- stress ru ru_forms.tsv

Output: ``plain<TAB>stressed<TAB>count`` for every headword and inflected form
(the tables of each entry) that carries a stress mark (U+0301) or, in
Russian, ё; ``count`` is the number of entries that list the pair. Forms in
the pre-1918 Russian spelling, romanisations, several-word forms and the
table labels of the dump are left out; secondary stress marks (U+0300) are
dropped.
"""

from __future__ import annotations

import collections
import json
import re
import sys
import unicodedata

ACUTE, GRAVE = "́", "̀"
LETTERS = {
    "ru": (re.compile(r"^[а-яё́̀-]+$"), re.compile(r"[ѣіѳѵ]|ъ$|ъ-")),
    "uk": (re.compile(r"^[а-щьюяєіїґ'́̀-]+$"), re.compile(r"[ѣѳѵыэъё]")),
}
SKIP_TAGS = {"romanization", "inflection-template", "table-tags", "class"}


def main() -> int:
    lang = sys.argv[1]
    ok, old = LETTERS[lang]
    pairs: collections.Counter = collections.Counter()
    for line in sys.stdin:
        try:
            d = json.loads(line)
        except ValueError:
            continue
        forms = [d.get("word", "")]
        forms += [f.get("form", "") for f in d.get("forms") or [] if not SKIP_TAGS & set(f.get("tags") or [])]
        seen = set()
        for f in forms:
            f = unicodedata.normalize("NFC", f.strip()).lower().replace("’", "'").replace("ʼ", "'")
            if not f or not ok.match(f) or old.search(f) or f in seen:
                continue
            seen.add(f)
            f = f.replace(GRAVE, "")
            if ACUTE in f or "ё" in f:
                pairs[(f.replace(ACUTE, ""), f)] += 1
    out = sys.stdout
    for (plain, stressed), n in sorted(pairs.items()):
        out.write(f"{plain}\t{stressed}\t{n}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
