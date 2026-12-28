#!/usr/bin/env python3
"""Where is uccharan wrong? Every language against Wiktionary's pronunciations.

The agreement figures in docs/evaluation.md compare with espeak-ng, so they do
not show a mistake that both make. This compares with WikiPron's lists of
Wiktionary pronunciations instead (https://github.com/CUNY-CL/wikipron,
CC BY-SA; downloaded to --cache, never stored here).

The two write sounds differently, so for each of uccharan's symbols the symbol
that Wiktionary most often has in its place counts as right. What is left is
where uccharan does not follow its own usual correspondence: a wrong, missing
or extra sound, and also detail that only one side writes. It is a way to find
languages to look at, not a score to compare languages by. Stress, tone and
length are ignored. ``extra``/``missing``: words with more or fewer vowels than
Wiktionary has, the mark of a wrong inherent vowel.

    python tools/eval/wikipron_audit.py --cache /tmp/wikipron --out tools/eval/results
"""

from __future__ import annotations

import argparse
import collections
import json
import random
import re
import subprocess
import unicodedata
import urllib.request
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
URL = "https://raw.githubusercontent.com/CUNY-CL/wikipron/master/data/scrape/tsv/"
LISTS = {
    "as": "asm_beng_broad",
    "bn": "ben_beng_rarh_broad",
    "gu": "guj_gujr_broad",
    "hi": "hin_deva_broad",
    "kn": "kan_knda_broad",
    "ml": "mal_mlym_broad",
    "mr": "mar_deva_broad",
    "ne": "nep_deva_narrow",
    "pa": "pan_guru_broad",
    "sa": "san_deva_broad",
    "ta": "tam_taml_broad",
    "te": "tel_telu_broad",
    "si": "sin_sinh_broad",
    "ur": "urd_arab_broad",
    "sd": "snd_arab_broad",
    "ks": "kas_arab_broad",
    "fa": "fas_arab_broad",
    "ar": "ara_arab_broad",
    "he": "heb_hebr_broad",
    "th": "tha_thai_broad",
    "vi": "vie_latn_hanoi_narrow",
    "vi-vn-x-south": "vie_latn_saigon_narrow",
    "ko": "kor_hang_narrow",
    "ja": "jpn_hira_narrow",
    "cmn": "cmn_hani_standard_broad",
    "yue": "yue_hani_standard_broad",
    "de": "deu_latn_broad",
    "fr": "fra_latn_broad",
    "es": "spa_latn_ca_broad",
    "it": "ita_latn_broad",
    "pt": "por_latn_po_broad",
    "pt-br": "por_latn_bz_broad",
    "nl": "nld_latn_broad",
    "pl": "pol_latn_broad",
    "cs": "ces_latn_narrow",
    "sk": "slk_latn_broad",
    "sl": "slv_latn_broad",
    "sr": "hbs_cyrl_broad",
    "hr": "hbs_latn_broad",
    "ro": "ron_latn_broad",
    "hu": "hun_latn_narrow",
    "fi": "fin_latn_broad",
    "et": "est_latn_broad",
    "lv": "lav_latn_narrow",
    "lt": "lit_latn_narrow",
    "is": "isl_latn_broad",
    "sv": "swe_latn_broad",
    "da": "dan_latn_broad",
    "nb": "nob_latn_broad",
    "ca": "cat_latn_narrow",
    "el": "ell_grek_broad",
    "ru": "rus_cyrl_narrow",
    "uk": "ukr_cyrl_narrow",
    "tr": "tur_latn_broad",
    "kk": "kaz_cyrl_narrow",
    "ka": "kat_geor_narrow",
    "cy": "cym_latn_nw_broad",
    "lb": "ltz_latn_broad",
    "id": "ind_latn_broad",
    "ms": "msa_latn_broad",
    "tl": "tgl_latn_broad",
    "sw": "swa_latn_broad",
    "en-us": "eng_latn_us_broad",
    "en-gb": "eng_latn_uk_broad"
}
VOWELS = set("aeiouyæøœɶɑɒɐɔəɘɛɜɞɤɨɪɯɵʉʊʌʏɚɝ")
IGNORED = re.compile("[ˈˌ.\u0361\u035c ()|‿ː:ˑ˥˦˧˨˩⁰¹²³⁴⁵ꜜꜛʰʱʲʷˠˤʼⁿ-]")


def sounds(ipa: str) -> list[str]:
    s = IGNORED.sub("", unicodedata.normalize("NFD", ipa))
    return [c for c in s.replace("g", "ɡ") if not unicodedata.combining(c)]


def align(a: list[str], b: list[str], cost) -> list[tuple[str, str]]:
    n, m = len(a), len(b)
    d = [[0.0] * (m + 1) for _ in range(n + 1)]
    for i in range(1, n + 1):
        d[i][0] = d[i - 1][0] + cost(a[i - 1], "")
    for j in range(1, m + 1):
        d[0][j] = d[0][j - 1] + cost("", b[j - 1])
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            d[i][j] = min(d[i - 1][j - 1] + cost(a[i - 1], b[j - 1]), d[i - 1][j] + cost(a[i - 1], ""), d[i][j - 1] + cost("", b[j - 1]))
    i, j, out = n, m, []
    while i or j:
        if i and j and abs(d[i][j] - d[i - 1][j - 1] - cost(a[i - 1], b[j - 1])) < 1e-9:
            i, j = i - 1, j - 1
            out.append((a[i], b[j]))
        elif i and abs(d[i][j] - d[i - 1][j] - cost(a[i - 1], "")) < 1e-9:
            i -= 1
            out.append((a[i], ""))
        else:
            j -= 1
            out.append(("", b[j]))
    return out[::-1]


def coster(usual: dict[str, str] | None):
    def cost(x: str, y: str) -> float:
        if (x and usual is not None and usual.get(x) == y) or (usual is None and x == y):
            return 0
        if not x or not y:
            return 1
        return 0.7 if (x in VOWELS) == (y in VOWELS) else 1.6

    return cost


def score(ours: list[list[str]], refs: list[list[list[str]]]) -> dict:
    pairs = [(o, r) for o, r in zip(ours, refs) if o]
    cost = coster(None)
    for _ in range(3):
        seen: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
        for o, rs in pairs:
            for x, y in min((align(o, r, cost) for r in rs), key=lambda al: sum(cost(*p) for p in al)):
                if x:
                    seen[x][y] += 1
        cost = coster({x: c.most_common(1)[0][0] for x, c in seen.items()})
    wrong = total = right = extra = missing = 0
    kinds: collections.Counter = collections.Counter()
    for o, rs in pairs:
        best = min((align(o, r, cost) for r in rs), key=lambda al: sum(cost(*p) > 0 for p in al))
        bad = [p for p in best if cost(*p) > 0]
        kinds.update(bad)
        wrong += len(bad)
        total += sum(1 for p in best if p[1])
        right += not bad
        mine = sum(c in VOWELS for c in o)
        counts = [sum(c in VOWELS for c in r) for r in rs]
        extra += mine > max(counts)
        missing += mine < min(counts)
    n = max(len(pairs), 1)
    return {
        "words": len(pairs),
        "sound_errors_pct": round(100 * wrong / max(total, 1), 1),
        "words_right_pct": round(100 * right / n, 1),
        "extra_vowel_pct": round(100 * extra / n, 1),
        "missing_vowel_pct": round(100 * missing / n, 1),
        "most_common": [f"{a or '-'}>{b or '-'} {k}" for (a, b), k in kinds.most_common(4)],
    }


def audit(job: tuple[str, str, int, str]) -> tuple[str, dict]:
    lang, cache, size, binary = job
    path = Path(cache) / f"{LISTS[lang]}.tsv"
    if not path.exists():
        urllib.request.urlretrieve(URL + path.name, path)
    words: dict[str, list[list[str]]] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        w, _, ipa = line.partition("\t")
        if ipa and len(w) > 1 and not re.search("[ -]", w) and (lang in ("de", "lb") or not w[0].isupper()):
            words.setdefault(w, []).append(sounds(ipa))
    sample = random.Random(5).sample(list(words), min(size, len(words)))
    out = {"list": LISTS[lang]}
    for mode, extra in (("compatible", []), ("improved", ["--improved"])):
        run = subprocess.run([binary, "--lang", lang, "--normalize", "off", *extra], input="\n".join(sample) + "\n", text=True, capture_output=True)
        lines = run.stdout.split("\n")
        if len(lines) < len(sample):
            return lang, {"error": run.stderr.strip()[:200]}
        out[mode] = score([sounds(x) for x in lines[: len(sample)]], [words[w] for w in sample])
    return lang, out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--cache", type=Path, required=True, help="directory for the downloaded lists (keep it out of the repository)")
    ap.add_argument("--lang", action="append", choices=sorted(LISTS))
    ap.add_argument("--words", type=int, default=1500)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--uccharan-bin", default=str(ROOT / "target/release/uccharan"))
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    jobs = [(lang, str(args.cache), args.words, args.uccharan_bin) for lang in args.lang or LISTS]
    with ProcessPoolExecutor(args.jobs) as pool:
        result = dict(pool.map(audit, jobs))
    ranked = sorted(result, key=lambda k: -result[k].get("improved", {}).get("sound_errors_pct", 0))
    print(f"{'':14}   compatible            improved")
    print(f"{'':14} errors extra missing   errors extra missing")
    for lang in ranked:
        r = result[lang]
        if "error" in r:
            print(f"{lang:14} {r['error']}")
            continue
        cells = [f"{r[m]['sound_errors_pct']:6} {r[m]['extra_vowel_pct']:5} {r[m]['missing_vowel_pct']:7}" for m in ("compatible", "improved")]
        print(f"{lang:14} {cells[0]}   {cells[1]}   {', '.join(r['improved']['most_common'])}")
    if args.out:
        (args.out / "wikipron_audit.json").write_text(json.dumps({k: result[k] for k in ranked}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
