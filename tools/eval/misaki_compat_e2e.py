#!/usr/bin/env python3
"""Listen-free check of `uccharan.compat.misaki` through Kokoro-82M: the same
held-out sentences synthesised by `kokoro.KPipeline` once with misaki's
espeak-ng classes and once with uccharan's, both transcribed by the same
Whisper model; word error rates against the written sentence.

English sentences are taken from those where misaki needs its fallback (so the
fallback actually matters); the other languages are those Kokoro reads through
`EspeakG2P`. Needs kokoro, misaki[en], faster-whisper and jiwer; the models are
downloaded from Hugging Face on first use. Audio is not kept.

    python tools/eval/misaki_compat_e2e.py --asr faster-whisper:Systran/faster-whisper-base --n 20 --out tools/eval/results
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

from e2e_tts_asr import make_asr, normalise, pick_sentences
from misaki_compat_eval import machine

VOICES = {"a": ("en-us", "af_heart"), "b": ("en-gb", "bf_emma"), "e": ("es", "ef_dora"), "f": ("fr", "ff_siwis"),
          "h": ("hi", "hf_alpha"), "i": ("it", "if_sara"), "p": ("pt-br", "pf_dora")}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--asr", required=True, help="faster-whisper:<model> or whisper-onnx:<prefix>")
    ap.add_argument("--langs", default="a,b,e,f,h,i,p")
    ap.add_argument("--n", type=int, default=20)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    import jiwer
    import torch
    from importlib.metadata import version
    from kokoro import KModel, KPipeline
    from misaki import espeak

    from uccharan.compat.misaki import UccharanFallback, UccharanG2P

    torch.set_num_threads(2)
    model = KModel(repo_id="hexgrad/Kokoro-82M").eval()
    res: dict = {"machine": machine(), "kokoro": version("kokoro"),
                 "misaki": version("misaki"), "torch": version("torch"), "asr": args.asr, "languages": []}
    for code in args.langs.split(","):
        lang, voice = VOICES[code]
        pipe = KPipeline(lang_code=code, repo_id="hexgrad/Kokoro-82M", model=False)
        pack = pipe.load_voice(voice)
        asr = make_asr(args.asr, lang)
        if code in "ab":
            ref_g2p = pipe.g2p
            ours_g2p = type(ref_g2p)(trf=False, british=code == "b", fallback=UccharanFallback(british=code == "b"), unk="")
            used: list[str] = []
            inner = ref_g2p.fallback

            def recording(tok, inner=inner):
                used.append(tok.text)
                return inner(tok)

            ref_g2p.fallback = recording
            rows = []
            for i, t in pick_sentences(lang, 3000):
                used.clear()
                ref_g2p(t)
                if used:
                    rows.append((i, t))
                if len(rows) == args.n:
                    break
            ref_g2p.fallback = inner
            g2ps = {"espeak": lambda t: ref_g2p(t)[0], "uccharan": lambda t: ours_g2p(t)[0]}
        else:
            ref = espeak.EspeakG2P(language=pipe.g2p.language)
            ours = UccharanG2P(language=pipe.g2p.language)
            rows = pick_sentences(lang, args.n)
            g2ps = {"espeak": lambda t: ref(t)[0], "uccharan": lambda t: ours(t)[0]}
        refs = [normalise(t, lang) for _, t in rows]
        out: dict = {"language": lang, "voice": voice, "sentences": len(rows)}
        phonemes = {}
        for name, g2p in g2ps.items():
            hyps = []
            phonemes[name] = [g2p(t)[:510] for _, t in rows]
            t0 = time.perf_counter()
            for ps in phonemes[name]:
                with torch.no_grad():
                    audio = KPipeline.infer(model, ps, pack).audio.numpy()
                hyps.append(normalise(asr(audio, 24000), lang))
            out[f"wer_{name}"] = jiwer.wer(refs, hyps)
            out[f"seconds_{name}"] = time.perf_counter() - t0
        out["identical_phonemes"] = sum(a == b for a, b in zip(phonemes["espeak"], phonemes["uccharan"]))
        res["languages"].append(out)
        print(json.dumps(out, ensure_ascii=False))
    if args.out:
        args.out.mkdir(parents=True, exist_ok=True)
        (args.out / "misaki_compat_e2e.json").write_text(json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
