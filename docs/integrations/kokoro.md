# Kokoro

Kokoro-82M takes ids from a 114-symbol vocabulary, wrapped in the pad id 0. Its English voices were
trained on the output of **misaki**; its Hindi voices on espeak-ng's `hi` output passed through a
short published mapping. uccharan has a front end for each.

## English: the Kokoro English front end

`crates/uccharan/src/kokoro.rs` is a port of misaki's English G2P (misaki 0.9.4, Apache-2.0): the
same dictionary lookup (gold, then silver), stress rules, suffix rules, number reading, sub-word
splitting and context rules. Two pieces differ:

- spaCy's tagger is replaced by a small rule-based tagger that decides only what misaki's
  dictionary looks at (about 790 words have different pronunciations by part of speech);
- words outside misaki's dictionaries, which misaki sends to espeak-ng, are read by uccharan's own
  rules and mapped to misaki's phone set.

misaki 0.9.4's US and British dictionaries are **built in** (about 3 MB each; the npm package
fetches them on first use). Upstream does not document their original sources; uccharan relies on
misaki's Apache-2.0 licence statement (see `DATA_LICENSES.md`).

```python
import uccharan

tokens = uccharan.phonemize("I read the book yesterday.", "en-us", "kokoro")   # 'ˌI ɹˈɛd ðə bˈʊk jˈɛstəɹdˌA.'
ids = uccharan.kokoro_ids(tokens)            # [0, …, 0]
```

```sh
uccharan -l en-us -p kokoro "I read the book yesterday."
```

```js
import { phonemize } from "uccharan";
await phonemize("I read the book yesterday.", { profile: "kokoro" });   // fetches data/kokoro-en-us.ucd once
```

To use a different copy of the dictionaries (say, a newer misaki release), load it before the first
Kokoro request: `uccharan.load_misaki(path)` (default: an installed `misaki` package),
`uccharan --misaki DIR`, `loadMisaki(lang, gold, silver)` in JavaScript, or
`uccharan_load_misaki(p, "en-us", gold_json, silver_json)` in C.

Measured against misaki itself (3 000 held-out sentences; [evaluation](../evaluation.md#6-kokoro)):
94.9 % of en-US sentences give the identical token string, words in misaki's dictionaries agree
99.96 % of the time, part-of-speech-dependent words 98.5 %, words misaki sends to espeak-ng 75 %.
Through a real Kokoro voice the speech-recognition word error rate is the same as with misaki.

A build without the dictionaries (Rust: no `embed-kokoro` feature) falls back to converting
uccharan's espeak-style English to Kokoro symbols, a different convention (69.5 % of frequent words
equal misaki's entry).

## Hindi

uccharan's compatible Hindi through the published espeak → Kokoro mapping. On 3 000 held-out
sentences it equals the reference-through-mapping string for 98.8 % of sentences (token error rate
0.13 %); every token is in the vocabulary.

```python
tokens = uccharan.phonemize("नमस्ते दुनिया, आप कैसे हैं?", "hi", "kokoro")
```

## Without espeak-ng

Kokoro's own `KPipeline` calls espeak-ng (GPL, through misaki and `phonemizer-fork`) in two places:
`misaki.espeak.EspeakFallback` reads English words that are not in misaki's dictionaries, and
`misaki.espeak.EspeakG2P` is the whole front end for the languages Kokoro reads through espeak-ng
(`e` Spanish, `f` French, `h` Hindi, `i` Italian, `p` Brazilian Portuguese in kokoro 0.9.4).
`uccharan.compat.misaki` has a stand-in for each, with the same constructor arguments, call and
return value, written in misaki's symbols: `UccharanFallback(british=False)` (`fallback(token)` →
`(phonemes, 2)`) and `UccharanG2P(language="es")` (`g2p(text)` → `(phonemes, None)`). They run
uccharan's compatible mode and apply misaki's own espeak → misaki / espeak → Kokoro replacement
tables (Apache-2.0, credited in `NOTICE`). Importing the module imports neither misaki nor kokoro.

Kokoro has no constructor argument for its G2P, so either register the stand-ins before the
pipeline is built:

```python
from uccharan.compat import misaki as ucc_misaki

ucc_misaki.install()   # misaki.espeak now resolves to uccharan's classes; espeak-ng is never loaded
from kokoro import KPipeline

pipeline = KPipeline(lang_code="e", repo_id="hexgrad/Kokoro-82M")
for result in pipeline("¡Hola, mundo!", voice="ef_dora"):
    audio = result.audio
```

or switch a pipeline that already exists (espeak-ng was loaded when it was built, but is not used
afterwards):

```python
pipeline = ucc_misaki.use_uccharan(KPipeline(lang_code="a", repo_id="hexgrad/Kokoro-82M"))
```

`install()` puts a small module in place of `misaki.espeak` if that has not been imported yet, or
replaces its two classes if it has; `use_uccharan()` sets `pipeline.g2p.fallback` for `a`/`b` and
replaces `pipeline.g2p` when it is an `EspeakG2P`, and leaves Japanese and Chinese pipelines alone.
Both only touch names that kokoro 0.9.4 and misaki 0.9.4 use; tested with kokoro 0.9.4, misaki
0.9.4, Python 3.12.

### Installing without phonemizer-fork and espeakng-loader

`pip install kokoro` still installs `phonemizer-fork` and `espeakng-loader` (a bundled espeak-ng),
because kokoro depends on `misaki[en]`. The helpers above never import them, so they can be left
out by installing kokoro and misaki without their dependencies and adding the rest by hand
(checked in a fresh Python 3.12 environment: neither package is installed, the pipelines for
`a`, `b`, `e`, `f`, `h`, `i` and `p` produce phonemes and a Spanish line is synthesised):

```sh
pip install --no-deps "kokoro==0.9.4" "misaki==0.9.4"
pip install uccharan torch huggingface-hub loguru numpy transformers attrs addict regex num2words spacy
# misaki's English tagger (misaki.en.G2P downloads it itself on first use otherwise)
pip install "en_core_web_sm @ https://github.com/explosion/spacy-models/releases/download/en_core_web_sm-3.8.0/en_core_web_sm-3.8.0-py3-none-any.whl"
```

`uccharan.compat.misaki` is new after uccharan 1.1.0: until the next release, install uccharan
from this repository.

`attrs` is imported by kokoro but not declared by it (it normally arrives with phonemizer-fork);
`spacy-curated-transformers` is needed only for `KPipeline(..., trf=True)`.
Japanese (`misaki[ja]`) and Chinese (`misaki[zh]`) need their own extras as usual; they do not use
espeak-ng. With `misaki` older or newer than 0.9.4 the replacement tables may differ from that
release's.

### Agreement with the espeak-ng path

```sh
python tools/eval/misaki_compat_eval.py --set heldout --out tools/eval/results
python tools/eval/misaki_compat_e2e.py --asr faster-whisper:base --n 20 --out tools/eval/results
```

Measured on 2026-11-29 on an Intel Xeon @ 2.10 GHz (4 logical CPUs, no GPU, shared with other work),
Python 3.12.13, uccharan 1.1.0 (this tree), misaki 0.9.4, phonemizer-fork 3.3.2, espeak-ng 1.52.0 as
bundled by espeakng-loader 0.2.4 (the yardstick, run only to compare outputs). Tuning used the
development sets only.

English, every token misaki sends to its fallback (words outside its gold and silver
dictionaries), read by `EspeakFallback` and by `UccharanFallback`:

| Accent | Tokens from | Distinct tokens | Identical | Identical, weighted by use | Identical ignoring stress | ms per token espeak / uccharan |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| en-US | 3 000 held-out sentences | 132 (376 uses) | 53.8 % | **75.0 %** | 56.1 % | 0.079 / 0.039 |
| en-US | out-of-lexicon list (`en_words_oov`) | 583 | 30.5 % | 30.5 % | 34.3 % | 0.076 / 0.049 |
| en-GB | 3 000 held-out sentences | 143 (387 uses) | 53.8 % | **73.6 %** | 56.6 % | 0.051 / 0.023 |
| en-GB | out-of-lexicon list | 574 | 28.2 % | 28.2 % | 32.6 % | 0.049 / 0.029 |

Whole sentences through `misaki.en.G2P` with one fallback or the other are identical for 97.1 %
(en-US) and 96.7 % (en-GB) of the 3 000 held-out sentences, and 72.7 % / 69.9 % of those that
need the fallback at all. The words that differ are mostly foreign names, where espeak-ng's
English spelling rules and uccharan's guess differently (*Ichiro*, *Khalifa*, *Rodrigo*); the
out-of-lexicon list is made of such words. misaki runs its fallback on single tokens, so the
time is dominated by misaki itself (2.1 ms per sentence either way).

Other languages, 1 012 held-out FLORES-200 sentences each (Hindi: 3 000 Tatoeba sentences), the
whole `EspeakG2P` string against the `UccharanG2P` string; token error = edit distance over the
NFD symbols / reference length, stress marks, spaces and punctuation included:

| Language | Token error | ignoring stress | Identical sentences | ms per sentence espeak / uccharan |
| --- | ---: | ---: | ---: | ---: |
| Spanish (`es`) | **0.46 %** | 0.29 % | 68.5 % | 0.25 / 0.18 |
| French (`fr-fr`) | **0.53 %** | 0.44 % | 67.4 % | 0.42 / 0.18 |
| Hindi (`hi`) | **0.11 %** | 0.09 % | 99.1 % | 0.08 / 0.03 |
| Italian (`it`) | **0.46 %** | 0.30 % | 74.5 % | 0.42 / 0.26 |
| Brazilian Portuguese (`pt-br`) | **0.51 %** | 0.26 % | 64.7 % | 0.36 / 0.17 |

These are compatible mode's own differences from espeak-ng (stress, open and close e and o,
French liaison) plus a few from the mapping: espeak-ng's tie marks (which decide whether, say,
Italian *ss* becomes Kokoro's `S`) are reconstructed from each language's phoneme inventory, and
uccharan does not mark English loanwords in French and Italian text as espeak-ng does.

Through Kokoro-82M (kokoro 0.9.4 with torch 2.15 on the CPU, 20 held-out sentences per language
without digits, English ones chosen among those that need the fallback), transcribed by Whisper
base (faster-whisper, int8); word error rate against the written text:

| Language, voice | Identical phoneme strings | WER, espeak-ng path | WER, uccharan |
| --- | ---: | ---: | ---: |
| en-US, `af_heart` | 17 / 20 | 9.4 % | 9.9 % |
| en-GB, `bf_emma` | 15 / 20 | 11.0 % | 10.4 % |
| Spanish, `ef_dora` | 17 / 20 | 5.2 % | 6.4 % |
| French, `ff_siwis` | 15 / 20 | 13.3 % | 13.3 % |
| Italian, `if_sara` | 16 / 20 | 9.2 % | 7.0 % |
| Brazilian Portuguese, `pf_dora` | 15 / 20 | 7.1 % | 7.7 % |

Twenty sentences are a smoke test, not a significance test: the differences are a few words
either way. Hindi was run too (20 of 20 phoneme strings identical) but Whisper base does not
write the Hindi voice's speech in Devanagari, so its WER (near 100 % both ways) says nothing.

## Through sherpa-onnx

sherpa-onnx's Kokoro models take `phoneme_codepoints` in the model's own alphabet:

```python
config.phoneme_codepoints = [[ord(c) for c in uccharan.phonemize(text, "en-us", "kokoro")]]
```

This is the path used for the end-to-end measurements (`tools/eval/kokoro_e2e.py`).
