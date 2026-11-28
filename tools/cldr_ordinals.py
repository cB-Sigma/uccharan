#!/usr/bin/env python3
"""Write ``crates/uccharan/lang/numbers/ord-<lang>.txt``: the ordinal rule sets
of a language from Unicode CLDR's rule-based number formats
(``common/rbnf/<lang>.xml``, Unicode License v3), for the ordinal words of
normalise-only mode and improved mode (``uccharan::rbnf``, ``[ordinals]`` in
the language file).

    python tools/cldr_ordinals.py de:spellout-ordinal-r,spellout-ordinal-n ...

Kept: the named public sets and every set they use (cardinal sets
included). Left out: rules for negative numbers, fractions and numbers
written with digits (``-x``, ``x.x``, ``=#,##0=``), which the engine does
not read. Norwegian Bokmål reads ``no.xml``, Serbian ``sr_Latn.xml`` (the
language file reads the Latin spelling). A language in ``HEADER`` also gets
the words for the decimal sign, the minus sign and the percent sign, so that
the file serves as its number rule file too (``number-rules = yes``).
Bosnian: CLDR's ``bs.xml`` has cardinals only, so its ordinal sets are
Croatian's (``hr.xml``) with the Bosnian scale words (hiljada for tisuća,
milion for milijun), after its own cardinal sets.
"""

from __future__ import annotations

import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
URL = "https://raw.githubusercontent.com/unicode-org/cldr/main/common/rbnf/{}.xml"
FILE = {"nb": "no", "sr": "sr_Latn"}
# Languages whose plural "one" covers 21, 31, ... and "few" 22-24, ...
# (Russian, Ukrainian, Serbian, Croatian, Bosnian).
EAST_SLAVIC = {"ru", "uk", "sr", "hr", "bs"}
# point, minus and percent words (Pravopis / Hrvatski pravopis usage).
HEADER = {"sr": ("zarez", "minus", "posto"), "hr": ("zarez", "minus", "posto"), "bs": ("zarez", "minus", "posto")}


def sets_of(rules: str) -> dict[str, list[str]]:
    sets: dict[str, list[str]] = {}
    cur = None
    for line in rules.splitlines():
        line = line.strip()
        if not line:
            continue
        m = re.match(r"^(%%?[\w-]+):$", line)
        if m:
            cur = m.group(1)
            sets[cur] = []
        elif cur:
            sets[cur].append(line)
    return sets


def borrowed() -> dict[str, dict[str, list[str]]]:
    """Bosnian: the Croatian ordinal sets with the Bosnian scale words."""
    with urllib.request.urlopen(URL.format("hr"), timeout=60) as r:
        xml = r.read().decode("utf-8")
    hr = sets_of(re.search(r"<rbnfRules><!\[CDATA\[(.*?)\]\]></rbnfRules>", xml, re.S).group(1))
    swap = (("tisuć", "hiljad"), ("milijun", "milion"), ("bilijun", "bilion"))
    out: dict[str, list[str]] = {}
    for name, lines in hr.items():
        if "ordinal" in name or name in ("%%prefixconjoined", "%%cardinal-prefix-tens", "%%cardinal-prefix-hundreds"):
            new = []
            for ln in lines:
                for a, b in swap:
                    ln = ln.replace(a, b)
                new.append(ln)
            out[name] = new
    return out


BORROW: dict[str, dict[str, list[str]]] = {}


def main() -> int:
    if any(a.startswith("bs:") for a in sys.argv[1:]):
        BORROW["bs"] = borrowed()
    for arg in sys.argv[1:]:
        lang, names = arg.split(":")
        with urllib.request.urlopen(URL.format(FILE.get(lang, lang)), timeout=60) as r:
            xml = r.read().decode("utf-8")
        rules = re.search(r"<rbnfRules><!\[CDATA\[(.*?)\]\]></rbnfRules>", xml, re.S).group(1)
        sets = sets_of(rules)
        for name, lines in BORROW.get(lang, {}).items():
            # Rule sets the language's own file lacks (Bosnian ordinals).
            sets.setdefault(name, lines)
        want = ["%" + n for n in names.split(",")]
        keep: list[str] = []
        todo = list(want)
        while todo:
            s = todo.pop()
            if s in keep or s not in sets:
                continue
            keep.append(s)
            for line in sets[s]:
                todo.extend(re.findall(r"(%%?[\w-]+)", line.split(":", 1)[-1]))
        out = [
            f"# Ordinal number words of '{lang}': rule sets from Unicode CLDR",
            f"# common/rbnf/{FILE.get(lang, lang)}.xml (Unicode License v3, see NOTICE), written out by",
            "# tools/cldr_ordinals.py.",
        ]
        if lang in HEADER:
            out += [f"point: {HEADER[lang][0]}", f"minus: {HEADER[lang][1]}", f"percent: {HEADER[lang][2]}"]
        if lang in EAST_SLAVIC:
            # $(cardinal,one{…})$ takes the "one" form for 21, 31, … too.
            out.append("plural: east-slavic")
        for s in sorted(keep, key=lambda x: (x.startswith("%%"), x)):
            out.append(f"{s}:")
            for line in sets[s]:
                head = line.split(":", 1)[0]
                if head in ("-x", "x.x", "Inf", "NaN") or "#,##0" in line:
                    continue
                out.append(line)
        path = ROOT / "crates/uccharan/lang/numbers" / f"ord-{lang}.txt"
        path.write_text("\n".join(out) + "\n", encoding="utf-8")
        print(path, len(keep), "sets")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
