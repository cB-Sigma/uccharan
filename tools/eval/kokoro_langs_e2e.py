#!/usr/bin/env python3
"""Listen-free check of the `kokoro` profile through Kokoro-82M, for the
languages other than English and Japanese: the same held-out sentences
synthesised once from misaki's phonemes (the front end the voices were trained
on) and once from `uccharan.phonemize(text, lang, "kokoro")`, both transcribed
by the same Whisper model; error rates against the written sentence (words;
characters for Mandarin, which has no spaces).

Needs kokoro 0.9.4, misaki 0.9.4 with its espeak-ng and Chinese dependencies,
faster-whisper and jiwer; the models are downloaded from Hugging Face on first
use. Audio is not kept.

    python tools/eval/kokoro_langs_e2e.py --asr faster-whisper:Systran/faster-whisper-large-v3 --n 30 --out tools/eval/results
"""

from __future__ import annotations

import argparse
import gc
import json
import time
from pathlib import Path

from e2e_tts_asr import make_asr, normalise, pick_sentences
from kokoro_langs_eval import traditional
from misaki_compat_eval import machine

# Kokoro lang_code → (uccharan language, voice, Whisper language)
VOICES = {
    "e": ("es", "ef_dora", "es"),
    "f": ("fr", "ff_siwis", "fr"),
    "h": ("hi", "hf_alpha", "hi"),
    "i": ("it", "if_sara", "it"),
    "p": ("pt-br", "pf_dora", "pt"),
    "z": ("cmn", "zf_xiaoxiao", "zh"),
}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--asr", required=True, help="faster-whisper:<model> or whisper-onnx:<prefix>")
    ap.add_argument("--langs", default="e,f,h,i,p,z")
    ap.add_argument("--n", type=int, default=30)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    from importlib.metadata import version

    import jiwer
    import torch
    from kokoro import KModel, KPipeline

    import uccharan

    torch.set_num_threads(4)
    model = KModel(repo_id="hexgrad/Kokoro-82M").eval()
    res: dict = {"machine": machine(), "uccharan": uccharan.__version__, "kokoro": version("kokoro"), "misaki": version("misaki"),
                 "torch": version("torch"), "asr": args.asr, "languages": []}  # fmt: skip
    for code in args.langs.split(","):
        lang, voice, heard = VOICES[code]
        pipe = KPipeline(lang_code=code, repo_id="hexgrad/Kokoro-82M", model=False)
        pack = pipe.load_voice(voice)
        asr = make_asr(args.asr, heard)
        if lang == "cmn":
            # Simplified characters only: Whisper writes them, and misaki reads
            # traditional text character by character.
            trad = traditional()
            rows = [r for r in pick_sentences(lang, 100000) if not trad.intersection(r[1])][: args.n]
            clean = lambda t: normalise(t, lang).replace(" ", "")  # noqa: E731
            rate = jiwer.cer
        else:
            rows = pick_sentences(lang, args.n)
            clean = lambda t: normalise(t, lang)  # noqa: E731
            rate = jiwer.wer
        g2ps = {"misaki": lambda t: pipe.g2p(t)[0], "uccharan": lambda t: uccharan.phonemize(t, lang, "kokoro", normalize="espeak")}
        refs = [clean(t) for _, t in rows]
        out: dict = {"language": lang, "voice": voice, "sentences": len(rows), "unit": "characters" if lang == "cmn" else "words"}
        phonemes = {}
        for name, g2p in g2ps.items():
            hyps = []
            phonemes[name] = [g2p(t)[:510] for _, t in rows]
            t0 = time.perf_counter()
            for ps in phonemes[name]:
                with torch.no_grad():
                    audio = KPipeline.infer(model, ps, pack).audio.numpy()
                hyps.append(clean(asr(audio, 24000)))
            out[f"error_rate_{name}"] = round(rate(refs, hyps), 4)
            out[f"seconds_{name}"] = round(time.perf_counter() - t0, 1)
        out["identical_phonemes"] = sum(a == b for a, b in zip(phonemes["misaki"], phonemes["uccharan"]))
        res["languages"].append(out)
        # A large recogniser per language adds up: let this one go before the next is loaded.
        del asr
        gc.collect()
        print(json.dumps(out, ensure_ascii=False), flush=True)
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / "kokoro_langs_e2e.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
