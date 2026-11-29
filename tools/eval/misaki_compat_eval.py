#!/usr/bin/env python3
"""Agreement and speed of `uccharan.compat.misaki` against misaki's espeak-ng
classes, which are run here only as a black-box yardstick.

* English: every token misaki 0.9.4 sends to its fallback (words outside its
  gold and silver dictionaries) while reading the held-out sentences and the
  out-of-lexicon word list, read by `EspeakFallback` and by `UccharanFallback`:
  exact-token agreement; also whole-sentence agreement of `misaki.en.G2P` with
  each fallback.
* Spanish, French, Hindi, Italian, Brazilian Portuguese (the languages Kokoro's
  `KPipeline` reads through `EspeakG2P`): token error rate (edit distance over
  the output symbols / reference length) and exact-sentence rate of
  `UccharanG2P` against `EspeakG2P` on the held-out sentences.
* Time per call for both.

Needs `misaki[en]` (with phonemizer-fork and espeakng-loader), spaCy's
`en_core_web_sm` and the uccharan wheel. Nothing of the reference output is
stored except aggregate numbers and a few differing examples.

    python tools/eval/misaki_compat_eval.py --set heldout --out tools/eval/results
"""

from __future__ import annotations

import argparse
import json
import platform
import time
import unicodedata
from collections import Counter
from pathlib import Path

from common import align, read_tsv

DATA = Path(__file__).resolve().parent / "data"
LANGS = {"es": "es", "fr-fr": "fr", "hi": "hi", "it": "it", "pt-br": "pt-br"}


def machine() -> str:
    cpu = platform.processor() or "unknown cpu"
    try:
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                cpu = line.split(":", 1)[1].strip()
                break
    except OSError:
        pass
    import os

    return f"{cpu}, {os.cpu_count()} logical CPUs, {platform.system()} {platform.release()}"


def symbols(s: str) -> list[str]:
    return list(unicodedata.normalize("NFD", " ".join(s.split())))


def english(accent: str, sets: str, limit: int, show: int) -> dict:
    from misaki import en, espeak  # type: ignore[import-not-found]

    from uccharan.compat.misaki import UccharanFallback

    british = accent == "en-gb"
    ref_fb = espeak.EspeakFallback(british=british)
    ours_fb = UccharanFallback(british=british)
    group = "sentences"
    calls: dict[str, Counter] = {"sentences": Counter(), "words": Counter()}

    class Recorder:
        def __call__(self, token):
            calls[group][token.text] += 1
            return ref_fb(token)

    g2p_ref = en.G2P(trf=False, british=british, fallback=Recorder(), unk="")
    g2p_ours = en.G2P(trf=False, british=british, fallback=ours_fb, unk="")
    sentences = [t for _, t in read_tsv(DATA / f"en_{sets}.tsv")]
    words = (DATA / "en_words_oov.txt").read_text(encoding="utf-8").split() if sets == "heldout" else []
    if limit:
        sentences, words = sentences[:limit], words[:limit]

    t_ref = t_ours = 0.0
    exact = with_fallback = with_fallback_exact = 0
    for s in sentences:
        before = sum(calls["sentences"].values())
        t0 = time.perf_counter()
        a, _ = g2p_ref(s)
        t1 = time.perf_counter()
        b, _ = g2p_ours(s)
        t2 = time.perf_counter()
        t_ref += t1 - t0
        t_ours += t2 - t1
        exact += a == b
        if sum(calls["sentences"].values()) > before:
            with_fallback += 1
            with_fallback_exact += a == b
    group = "words"
    for w in words:
        g2p_ref(w)

    class Tok:
        def __init__(self, text: str) -> None:
            self.text = text

    strip = lambda s: (s or "").replace("ˈ", "").replace("ˌ", "")  # noqa: E731
    res: dict = {"accent": accent}
    diffs = []
    for name, counts in calls.items():
        if not counts:
            continue
        toks = [Tok(w) for w in counts]
        t0 = time.perf_counter()
        ref = [ref_fb(t)[0] for t in toks]
        t1 = time.perf_counter()
        ours = [ours_fb(t)[0] for t in toks]
        t2 = time.perf_counter()
        n = [counts[t.text] for t in toks]
        same = [r == o for r, o in zip(ref, ours)]
        same_ns = [strip(r) == strip(o) for r, o in zip(ref, ours)]
        err = ref_len = 0
        for r, o in zip(ref, ours):
            err += align(symbols(r or ""), symbols(o or ""))[0]
            ref_len += len(symbols(r or ""))
        res[f"fallback_{name}"] = {
            "distinct_tokens": len(toks),
            "calls": sum(n),
            "exact_distinct": sum(same) / len(toks),
            "exact_calls": sum(k for k, x in zip(n, same) if x) / sum(n),
            "exact_distinct_ignoring_stress": sum(same_ns) / len(toks),
            "token_error_rate_distinct": err / max(1, ref_len),
            "ms_per_token_espeak": 1000 * (t1 - t0) / len(toks),
            "ms_per_token_uccharan": 1000 * (t2 - t1) / len(toks),
        }
        diffs += [(name, t.text, r, o) for t, r, o, x in zip(toks, ref, ours, same) if not x]
    res.update({
        "sentences": len(sentences),
        "sentences_exact": exact / max(1, len(sentences)),
        "sentences_with_fallback": with_fallback,
        "those_exact": with_fallback_exact / max(1, with_fallback),
        "ms_per_sentence_g2p_espeak_fallback": 1000 * t_ref / max(1, len(sentences)),
        "ms_per_sentence_g2p_uccharan_fallback": 1000 * t_ours / max(1, len(sentences)),
        "examples": diffs[:show],
    })
    return res


def other(language: str, sets: str, limit: int, show: int) -> dict:
    from misaki import espeak  # type: ignore[import-not-found]

    from uccharan.compat.misaki import UccharanG2P

    ref_g2p = espeak.EspeakG2P(language=language)
    ours_g2p = UccharanG2P(language=language)
    texts = [t for _, t in read_tsv(DATA / f"{LANGS[language]}_{sets}.tsv")]
    if limit:
        texts = texts[:limit]
    ours_g2p(texts[0])  # load the language data before timing
    t0 = time.perf_counter()
    ref = [ref_g2p(t)[0] for t in texts]
    t1 = time.perf_counter()
    ours = [ours_g2p(t)[0] for t in texts]
    t2 = time.perf_counter()
    err = ref_len = exact = 0
    nostress_err = 0
    confusions: Counter = Counter()
    for r, o in zip(ref, ours):
        d, ops = align(symbols(r), symbols(o))
        err += d
        ref_len += len(symbols(r))
        exact += d == 0
        nostress_err += sum(1 for op in ops if not all(c in "ˈˌ" for c in op[1] + op[2]))
        confusions.update(f"{op[1] or '∅'}→{op[2] or '∅'}" for op in ops)
    outside: Counter = Counter()
    try:
        from uccharan import _native

        for o in ours:
            outside.update(_native.unmapped(o, "kokoro"))
    except Exception:
        pass
    return {
        "language": language,
        "sentences": len(texts),
        "exact": exact / len(texts),
        "token_error_rate": err / ref_len,
        "token_error_rate_ignoring_stress": nostress_err / ref_len,
        "ms_per_sentence_espeak": 1000 * (t1 - t0) / len(texts),
        "ms_per_sentence_uccharan": 1000 * (t2 - t1) / len(texts),
        "top_differences": confusions.most_common(12),
        "examples": [(t, r, o) for t, r, o in zip(texts, ref, ours) if r != o][:show],
    }


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--set", default="heldout", help="heldout | dev")
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--only", help="comma-separated subset of en-us,en-gb,es,fr-fr,hi,it,pt-br")
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    from importlib.metadata import version

    import misaki.espeak  # noqa: F401  (points phonemizer at the espeak-ng that espeakng-loader ships)  # type: ignore[import-not-found]
    import uccharan
    from phonemizer.backend import EspeakBackend  # type: ignore[import-not-found]

    only = args.only.split(",") if args.only else ["en-us", "en-gb", *LANGS]
    res: dict = {
        "set": args.set,
        "machine": machine(),
        "python": platform.python_version(),
        "uccharan": uccharan.__version__,
        "misaki": version("misaki"),
        "phonemizer": version("phonemizer-fork"),
        "espeak_ng": ".".join(map(str, EspeakBackend.version())),
        "espeak_ng_library": "espeakng-loader " + version("espeakng-loader"),
        "english": [],
        "other": [],
    }
    for lang in only:
        if lang.startswith("en"):
            r = english(lang, args.set, args.limit, args.show)
            res["english"].append(r)
            for g in ("fallback_sentences", "fallback_words"):
                if g in r:
                    f = r[g]
                    print(f"{lang} {g}: {f['distinct_tokens']} distinct / {f['calls']} calls, exact {f['exact_distinct']:.1%} distinct, "
                          f"{f['exact_calls']:.1%} of calls (no stress {f['exact_distinct_ignoring_stress']:.1%}), TER {f['token_error_rate_distinct']:.2%}; "
                          f"{f['ms_per_token_espeak']:.3f} vs {f['ms_per_token_uccharan']:.3f} ms/token")
            print(f"{lang}: sentences exact {r['sentences_exact']:.1%}, with a fallback word {r['those_exact']:.1%} of {r['sentences_with_fallback']}; "
                  f"{r['ms_per_sentence_g2p_espeak_fallback']:.2f} vs {r['ms_per_sentence_g2p_uccharan_fallback']:.2f} ms/sentence (whole G2P)")
        else:
            r = other(lang, args.set, args.limit, args.show)
            res["other"].append(r)
            print(f"{lang}: TER {r['token_error_rate']:.2%} (no stress {r['token_error_rate_ignoring_stress']:.2%}), exact {r['exact']:.1%}; "
                  f"{r['ms_per_sentence_espeak']:.2f} vs {r['ms_per_sentence_uccharan']:.2f} ms/sentence; {r['top_differences'][:6]}")
        for ex in r["examples"]:
            print("   ", ex)
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        for part in ("english", "other"):
            for r in res[part]:
                r.pop("examples", None)
        (args.out / f"misaki_compat_{args.set}.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
