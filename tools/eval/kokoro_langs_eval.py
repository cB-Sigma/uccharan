#!/usr/bin/env python3
"""Agreement of the `kokoro` profile with misaki, the front end Kokoro-82M's
voices were trained on, for the languages other than English and Japanese.

* Spanish, French, Hindi, Italian, Brazilian Portuguese: misaki's `EspeakG2P`
  (espeak-ng through phonemizer, then misaki's replacement table), run here
  only as a black-box yardstick.
* Mandarin: misaki's `ZHG2P()` as kokoro 0.9.4 builds it for `lang_code="z"`
  with Kokoro-82M (jieba words, pypinyin readings, IPA with tone arrows).

Token error = edit distance over the NFD symbols that are in Kokoro's
vocabulary (what the model is given) / reference length, spaces and
punctuation included. Nothing of the reference output is stored except
aggregate numbers; `--show N` prints differing examples and is for the
development sets only.

Needs `misaki==0.9.4` with `phonemizer-fork`, `espeakng-loader`, `pypinyin`,
`jieba`, `cn2an`, `ordered_set`, and the uccharan wheel.

    python tools/eval/kokoro_langs_eval.py --set heldout --out tools/eval/results
"""

from __future__ import annotations

import argparse
import json
import time
import unicodedata
from collections import Counter
from pathlib import Path

from common import align, read_tsv

DATA = Path(__file__).resolve().parent / "data"
# uccharan language → misaki's espeak language name (None: misaki's Chinese front end).
LANGS = {"es": "es", "fr": "fr-fr", "hi": "hi", "it": "it", "pt-br": "pt-br", "cmn": None}


_IN_VOCAB: dict[str, bool] = {}


def symbols(s: str) -> list[str]:
    """The NFD symbols of `s` that are in Kokoro's vocabulary: what the model is given."""
    import uccharan

    out = []
    for c in unicodedata.normalize("NFD", s).replace("g", "ɡ"):
        if c not in _IN_VOCAB:
            _IN_VOCAB[c] = len(uccharan.kokoro_ids(c)) == 3
        if _IN_VOCAB[c]:
            out.append(c)
    return list(" ".join("".join(out).split()))


def reference(lang: str):
    name = LANGS[lang]
    if name is None:
        from misaki import zh  # type: ignore[import-not-found]

        g2p = zh.ZHG2P()
    else:
        from misaki import espeak  # type: ignore[import-not-found]

        g2p = espeak.EspeakG2P(language=name)
    return lambda text: g2p(text)[0]


def run(lang: str, which: str, limit: int, show: int, compat: bool) -> dict:
    import uccharan

    rows = read_tsv(DATA / f"{lang}_{which}.tsv")[:limit]
    texts = [t for _, t in rows]
    ref_fn = reference(lang)
    t0 = time.perf_counter()
    refs = [ref_fn(t) for t in texts]
    t_ref = time.perf_counter() - t0
    if compat:
        from uccharan.compat.misaki import UccharanG2P

        g = UccharanG2P(LANGS[lang])
        hyp_fn = lambda t: g(t)[0]  # noqa: E731
    else:
        hyp_fn = lambda t: uccharan.phonemize(t, lang, "kokoro")  # noqa: E731
    hyp_fn(texts[0])
    t0 = time.perf_counter()
    hyps = [hyp_fn(t) for t in texts]
    t_hyp = time.perf_counter() - t0
    errs = total = same = 0
    # Mandarin: without the spaces between words, and on the sentences written
    # in simplified characters only (the reference splits traditional text into
    # single characters, which uccharan reads as their simplified forms).
    ns_errs = ns_total = ns_same = 0
    simp_errs = simp_total = simp_same = simp_n = 0
    trad = traditional() if lang == "cmn" else set()
    ops: Counter = Counter()
    shown = 0
    for text, r, h in zip(texts, refs, hyps):
        rs, hs = symbols(r), symbols(h)
        d, script = align(rs, hs)
        errs += d
        total += len(rs)
        same += d == 0
        if lang == "cmn":
            d2, _ = align([c for c in rs if c != " "], [c for c in hs if c != " "])
            ns_errs += d2
            ns_total += sum(c != " " for c in rs)
            ns_same += d2 == 0
            if not trad.intersection(text):
                simp_n += 1
                simp_errs += d
                simp_total += len(rs)
                simp_same += d == 0
        for op in script:
            ops[op] += 1
        if d and shown < show:
            shown += 1
            print(f"  {text}\n    ref {' '.join(r.split())}\n    hyp {' '.join(h.split())}")
    if show:
        for (op, a, b), n in ops.most_common(25):
            print(f"  {n:5d} {op} {a!r} {b!r}")
    out = {
        "language": lang,
        "set": which,
        "sentences": len(texts),
        "token_error_rate": round(errs / max(total, 1), 5),
        "identical_sentences": round(same / max(len(texts), 1), 4),
        "ms_per_sentence_reference": round(1000 * t_ref / max(len(texts), 1), 3),
        "ms_per_sentence_uccharan": round(1000 * t_hyp / max(len(texts), 1), 3),
    }
    if lang == "cmn":
        out.update(
            {
                "token_error_rate_without_spaces": round(ns_errs / max(ns_total, 1), 5),
                "identical_sentences_without_spaces": round(ns_same / max(len(texts), 1), 4),
                "simplified_sentences": simp_n,
                "simplified_token_error_rate": round(simp_errs / max(simp_total, 1), 5),
                "simplified_identical_sentences": round(simp_same / max(simp_n, 1), 4),
            }
        )
    return out


def traditional() -> set[str]:
    """The characters that have a simplified form in the pack's character table."""
    out = set()
    path = DATA.parents[2] / "data" / "sources" / "cmn" / "chars.tsv"
    for line in path.open(encoding="utf-8"):
        f = line.rstrip("\n").split("\t")
        if not line.startswith("#") and len(f) > 3 and f[3]:
            out.add(f[0])
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--set", default="dev", choices=["dev", "heldout"])
    ap.add_argument("--lang", action="append", choices=sorted(LANGS))
    ap.add_argument("--limit", type=int, default=100000)
    ap.add_argument("--show", type=int, default=0, help="print differing examples (development sets only)")
    ap.add_argument("--compat", action="store_true", help="measure uccharan.compat.misaki.UccharanG2P instead of the profile")
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    if args.show and args.set != "dev":
        ap.error("--show is for the development sets")
    out = []
    for lang in args.lang or sorted(LANGS):
        if args.compat and LANGS[lang] is None:
            continue
        r = run(lang, args.set, args.limit, args.show, args.compat)
        out.append(r)
        print(
            f"{lang:6s} {r['set']:8s} n={r['sentences']:5d}  token error {100 * r['token_error_rate']:.2f} %  "
            f"identical {100 * r['identical_sentences']:.1f} %  "
            f"ms/sentence {r['ms_per_sentence_reference']:.2f} / {r['ms_per_sentence_uccharan']:.2f}"
        )
        if lang == "cmn":
            print(
                f"       without spaces: token error {100 * r['token_error_rate_without_spaces']:.2f} %, "
                f"identical {100 * r['identical_sentences_without_spaces']:.1f} %;  "
                f"simplified only (n={r['simplified_sentences']}): token error "
                f"{100 * r['simplified_token_error_rate']:.2f} %, identical {100 * r['simplified_identical_sentences']:.1f} %"
            )
    if args.out:
        import uccharan

        args.out.mkdir(parents=True, exist_ok=True)
        path = args.out / f"kokoro_langs_{args.set}.json"
        path.write_text(json.dumps({"uccharan": uccharan.__version__, "misaki": "0.9.4", "results": out}, indent=2) + "\n")
        print(f"wrote {path}")


if __name__ == "__main__":
    main()
