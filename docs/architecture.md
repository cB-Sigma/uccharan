# Architecture

uccharan is one Rust crate with no runtime dependencies, plus thin bindings.

```
text ──► segment ──► normalise ──► route per word ──► words ──► clause pass ──► render
         text.rs     norm.rs       lib.rs             en/, hi/   en/, hi/        profile.rs
```

| Stage | Module | What it does |
| --- | --- | --- |
| Segment | `text.rs` | Splits text into clauses and chunks, keeps the clause terminator (`. , ; : ! ?`, danda), decides whether a dot ends a sentence or belongs to an abbreviation, classifies characters by script. No regular expressions; a hand-written scanner. |
| Normalise | `norm.rs` | Turns numbers, money, dates, times, units, ordinals, ranges, fractions, telephone-style digit strings, abbreviations, initialisms and symbols into words, in English or Hindi. Three styles: `Natural`, `EspeakLike` (the reference's own readings, used when measuring agreement), `Off`. |
| Route | `lib.rs` | Each word goes to the front end of its script: Devanagari to Hindi, Latin to English (the request's accent, or British English inside Hindi text, as the reference does). With the `hinglish` option, romanised Hindi words are first rewritten in Devanagari (`hi/roman.rs`). |
| Arabic words | `ar/` | Completes the short-vowel marks of a word (written marks, a list of frequent words, rules), or reads it as written in compatible mode; pausal forms, wasla and stress. With a diacritisation model pack loaded, sentences get their marks from it first (see "Model packs"). Numbers, money, dates and times are read by `ar/norm.rs` for both the phonemiser and normalise-only mode. |
| Mandarin words | `zh/` | Numbers, dates, times and money into characters and Chinese punctuation into clause signs (`zh/norm.rs`, `zh::prepare`); then, per clause, segmentation along the most probable path through the `cmn` pack's dictionary (`zh/dict.rs`, read in place), word and character readings, context rules, 一/不 and third-tone sandhi, erhua, and pinyin to IPA with tone letters (`zh/pinyin.rs`). Compatible mode instead matches the reference voice's words longest first and takes its readings from the pack's lexicon. |
| Cantonese words | `zh/` | The same stages from the `yue` pack (rime-cantonese's words with their readings and changed tones; simplified and variant characters looked up by their standard traditional forms), Cantonese context rules (changed tones after 阿 and before 哋, particles), Jyutping to IPA with Chao tone letters (`zh/jyutping.rs`); numbers, money (蚊 毫 仙) and times (點半) in Cantonese (`zh/norm.rs`). Compatible mode as Mandarin's, with the reference voice's number stretches. |
| Hebrew words | `he/` | Reads pointed text as written; gives unpointed words their points from a list of frequent words (also after prefixes) or rules; vowel letters, shva, dagesh, furtive patah, geresh, stress. With a diacritisation model pack loaded, sentences get their points from it first. Numbers, money, dates and times by `he/norm.rs`. |
| Thai words | `th/` | Numbers, money, dates, times and abbreviations into Thai words (`th/norm.rs`); then each run of Thai letters cut into words along the cheapest path through the `th` pack's dictionary (`th/dict.rs`, read in place; syllable by syllable without it), each word cut into syllables along the reading with the fewest unwritten vowels, and each syllable read by the tone rules (consonant class, tone mark, live or dead syllable, vowel length) into IPA with tone letters. Respellings in the pack cover the words the rules cannot read. |
| English words | `en/mod.rs` | Lexicon lookup → morphology (plural, possessive, -ed, -ing, -ly, -er, -est, -ness …) → compound splitting → letter-to-sound tables → spelling out. Homographs are chosen by a part-of-speech hint from the previous word (compatible) or by clause-wide cues (`en/improve.rs`, improved). |
| English clause pass | `en/mod.rs`, `en/fw.rs` | Function words get their weak or strong form and stress level from a hand-written table; a few pairs fuse into one word as the reference prints them ("of the" → `ʌvðə`); "the" before a vowel, flapped "it/at", linking r. |
| Hindi words | `hi/mod.rs` | Devanagari → underlying sounds (conjuncts, nukta letters, anusvara, chandrabindu, visarga), gemination, weight-based stress, inherent-vowel deletion, allophones, then symbols. Two deletion algorithms: the compatible one reproduces the reference's stress-driven behaviour; the improved one is the standard right-to-left V C _ C V rule with morpheme seams. |
| Japanese | `ja/` | Splits a clause into words with the `ja` dictionary pack (a lattice of dictionary and unknown words, searched for the cheapest path with the dictionary's connection costs), reads numbers with their counters (`ja/num.rs`), groups words into phrases with an accent, and writes the dictionary's kana in the reference voice's symbols, broad IPA, or misaki's symbols for the Kokoro profile (`ja/kana.rs`). |
| Kokoro English | `kokoro.rs` | A port of misaki's English G2P (lookup in misaki's gold and silver dictionaries, stress, suffixes, numbers, sub-word splitting) with a rule-based tagger instead of spaCy. Used for the `kokoro` profile for English; misaki 0.9.4's dictionaries are compiled in (`kokoro-en-*.ucd`, `embed-kokoro` feature) and can be replaced with `Phonemizer::load_misaki`. |
| Render | `profile.rs` | Pure functions from the analysed sentences to each consumer's shape: one IPA string, Piper sentence strings and ids, sherpa-onnx codepoint lists, Kokoro tokens and ids, Kitten and Matcha ids. |

## The analysed form

`Phonemizer::analyze` returns `Vec<Sentence>`; a sentence has clauses; a clause has words and a
terminator; a word carries its source text, its phonemes in espeak-style IPA (stress marks placed
immediately before the stressed vowel), the language whose rules produced it, and whether it is
glued to the previous word. Every profile is rendered from this one structure, so adding a profile
never touches the linguistic code.

## Language data

`crates/uccharan/data/*.ucd` (English, Hindi and the Kokoro dictionaries, compiled into the
library) and `crates/uccharan-data/data/*.ucd` (the word tables of the other languages: packs
found at first use, see `packs.rs`, or compiled in through the `uccharan-data` crate with the
`bundle` feature) are small read-only images (`data.rs`):

- a lexicon (`LEX3`, `lex3/`): the sorted word → pronunciation table in blocks of 16 words, read in
  place. A range coder writes every letter of a word after the letters before it, and every phoneme
  after the letters it stands for, with fixed frequencies for each such context, so a block can be
  read without the others. Which letter a phoneme stands for is not stored: writer and reader follow
  the word with the same small table of scores. A lookup is a binary search over six-byte block
  fences, then the keys of one block up to the word and the pronunciations of half a block at most.
  Everything is integer arithmetic, and the tables (some milliseconds to read) are read when the
  language is first used. Entries that the letter-to-sound tables reproduce exactly are left out;
  the build checks that every word still comes out identical. The older `LEX2` section (`lex2.rs`,
  Huffman codes without contexts) is still read, and written where it is the smaller one;
- a set of the left-out words (`KNWN`, `known.rs`: a Golomb-coded set, about 1 false hit in 1 024),
  so that morphology and the name path still know them as words;
- letter-to-sound tables for English (`LTS2`): for each letter and a window of neighbouring
  letters, the phoneme string that letter most often produced in the lexicon. Eight window shapes
  from 4+4 letters down to the bare letter; an entry is stored only when the narrower windows would
  predict something else. Each table is a hash table with 16-bit fingerprints. Counted from the
  CMUdict-derived lexicon, not learned from another phonemizer;
- the name-origin classifier for English (`NAMC`: character-trigram log-odds, `names.rs`);
- metadata (language, format version, source).

The images are built by `tools/lexgen` from `data/sources` and are reproducible byte for byte.
English is about 0.5 MB per accent; Hindi is 3 KB because Hindi is almost entirely rules. Lookups
go through a small per-thread cache of recent answers (4 096 words).

By default the Rust crate and the C library compile every image in (`embed-*` cargo features).
The Python wheel carries en-US and Hindi and fetches the other packs on first use
(`uccharan.packs`); WebAssembly fetches every pack on demand. Without the features the
application loads packs at run time with `Phonemizer::load` or, on a shared phonemizer,
`Phonemizer::load_pack`.

## Romanised text

`translit.rs` (with `translit/`) writes romanised words in the script of an Indian language
before any of the above runs: see [transliteration.md](transliteration.md). Its data is a
separate kind of pack (`xlit-<lang>.ucd`, the same container with other sections: n-gram
tables, a spelling lexicon, hashed word and word-pair counts), loaded with
`Phonemizer::load_pack` into its own slot and never compiled in. It uses the Hindi and
English front ends and the sound-alike matcher's phoneme distance to compare how a romanised
word and a native-script candidate sound. The packs are built by `lexgen xlit`.

## The Japanese dictionary pack

`ja.ucd` is a `.ucd` image like a word table, read by `ja/dict.rs`: its `LEX3` section maps each
surface form to its dictionary entries (context id, word cost, accent type, accent chain rule,
pronunciation in katakana), behind a `BLM1` key filter. The entries have a model of their own
(`lex3/words.rs`): a pronunciation is written character by character of the word, which makes the
kana nearly certain. `jmat` is the connection-cost matrix (costs divided by 8), each row as its
differences from the most similar row before it; `jpos` the parts of speech of the context ids,
`JCHN` the accent chain rules, `JUNK` the unknown-word classes. The matrix is expanded once, at
first use, into 3.8 MB of 16-bit costs (about 100 ms with the rest of the pack). The pack is built by `lexgen ja` from the
Open JTalk dictionary (`tools/ja_dict.py`); it is a pack and not compiled in, so the WebAssembly
core carries only the code (about 80 KB).

## Packed tables

The word tables of Mandarin, Cantonese and Thai are searched by prefix, many times a sentence, so
they are not read from a `LEX3` section. They are stored packed with the same coder
(`lex3/packed.rs`; the section's tag in lower case) and opened at their first use, which gives back
the same bytes: about 55 ms for Mandarin, 30 ms for Cantonese and 20 ms for Thai on a server core.

The rule files of all languages are built in as one packed file (`texts.bin`, `squeeze.rs`), and a
language's files are unpacked when it is first used.

## Model packs

Some languages need a step that rules do poorly and a small neural network does well. Arabic is
the first: it is usually written without its short vowels, so كتب can be *kataba*, *kutiba* or
*kutub*, and the reading needs the marks restored first (diacritisation). Persian, Hebrew, Urdu
and others have the same gap. The mechanism is generic, so that those languages add weights and
not machinery.

**Format.** A model pack is the same `.ucd` container as the word tables (`data.rs`), with
`kind=model` in its `META` section and two more sections (`model/mod.rs`):

| Section | Content |
| --- | --- |
| `META` | `kind=model`, `task` (`diacritise`), `language` (the tag it serves), `arch` (the architecture), its hyper-parameters (`d_model`, `heads`, `blocks`), `numeral` (the symbol digits become), and where the weights came from and under which licence |
| `VOCB` | the model's symbol tables, one entry per line (`table`, id, code points): for a diacritiser `input` (letters, spaces, punctuation), `hint` (marks already written) and `target` (the classes it predicts) |
| `TNSR` | named tensors: name, type (32-bit or 16-bit float), shape, offset and length, then the data, little-endian and 4-byte aligned |

**Run-time.** Each architecture is written out by hand in Rust (`model/nn.rs`: dense layers,
layer normalisation, 1-D convolutions, bidirectional GRUs, LSTMs, multi-head attention;
`model/sarf.rs` and `model/nakdimon.rs`: one network each). There is no ONNX runtime, no `tract`, no BLAS and no `unsafe`: code that
compile anywhere the library does, WebAssembly included (about 1,000 lines). A loaded pack is checked against the
shapes the architecture expects, so a malformed pack is an error and not a panic. The weights are
expanded to 32-bit floats at load time (4.6 MB in memory for libtashkeel's Arabic model).

**Packaging.** The code is behind the `models` cargo feature, off by default: the crate's default
build, the C library and the WebAssembly core (under 3 MB) do not grow, and without the feature
`load_pack` refuses a model pack with an error that names the feature. The Python wheel turns it
on. The weights are never compiled in, and none are published: a model pack is a file you build
(below) and load from its path with `Phonemizer::load_pack`,
`uccharan.load_pack("/path/to/diac-ar.ucd")` or `--pack FILE`. Asking for `diac-ar` or `diac-he`
by name fails with a message that says how to build it.

**Use.** A loaded diacritiser is a slot per language in the `Phonemizer`, like the transliteration
packs. `analyze` gives text in that language its marks before segmentation (as the Arabic Piper
voices run libtashkeel before espeak-ng); the language's reader then reads what is written. Marks
the user wrote are kept, and the model sees them as hints. `Phonemizer::diacritise` returns the
marked text and `has_diacritiser` says whether a model is loaded. Everything is additive: with no
pack loaded, output is exactly the rule layer's.

**Adding a model.** Convert the weights with a script in `tools/model_packs/` that also
re-implements the forward pass in NumPy and checks it against the original runtime (the Arabic
one agrees with onnxruntime to 10⁻⁶ in probability and in every predicted class); reuse an
architecture by giving its tensors the expected names, or add one next to `sarf.rs` and a match
arm in `diacritise.rs`; record the source, licence and training data of the weights in
`DATA_LICENSES.md`, and measure the task (diacritic and word error rates on held-out text) and its
effect on the language's agreement and gold sets. A pack is published (added to `data/packs/`,
with `tools/packs.py` run) only when the licence of its weights *and* of their training text
allows it. `crates/uccharan/tests/model_packs.rs` builds tiny packs of both architectures, so the
engine is tested without a published pack.

**Packs you can build.** Two converters are kept, though their packs are not published because
the licence of the models' training text is unclear (see `DATA_LICENSES.md`):

    python tools/model_packs/libtashkeel.py /path/to/libtashkeel --out diac-ar.ucd
    python tools/model_packs/nakdimon.py /path/to/Nakdimon.onnx --out diac-he.ucd

The Arabic pack, `diac-ar`, is libtashkeel's trained "Sarf" model (MIT): 1.16 M parameters, 2.3 MB
as 16-bit floats, about 11 ms for a sentence of 40 letters on one core. Its accuracy is in
[evaluation.md](evaluation.md).

The Hebrew pack, `diac-he`, is Nakdimon (Gershuni and Pinter, 2022; MIT): a character embedding,
two bidirectional LSTMs of 400 units summed, a dense layer and three classifiers per character
(vowel point, dagesh, shin/sin dot); 5.3 M parameters, 10.6 MB as 16-bit floats, about 24 ms for a
sentence on one core. It reads every character (letters, punctuation, digits as one symbol, other
characters as another), and a word written with points keeps them all. Piper's Hebrew phonemiser
runs the same weights, so compatible mode with the pack reads what the Hebrew Piper voice heard in
training.

## Threads and memory

`Phonemizer` is immutable after construction and `Sync`: any number of threads can call it through
a shared reference with no locks and no per-thread state. (The transliterator keeps two caches behind
locks inside its pack: the words it has decided and the phonemes it has compared.) `render_batch` splits a slice of texts
over scoped threads. There is no global state anywhere, which is the main structural difference
from the reference library, whose API is a single global voice.

## Bindings

| Binding | Where | Notes |
| --- | --- | --- |
| C | `crates/uccharan-capi` | `cdylib` + `staticlib`, header written by cbindgen (`include/uccharan.h`). The only `unsafe` in the project. |
| Python | `bindings/python` | PyO3, abi3 (one wheel per platform for Python ≥ 3.9), releases the GIL in batch calls. Typed wrapper in `python/uccharan/__init__.py`; `uccharan.compat.EspeakBackend` mimics the common uses of `phonemizer`'s class. |
| WebAssembly | `bindings/wasm` | wasm-bindgen; the core carries no language data, the JavaScript wrapper fetches `data/<lang>.ucd` on first use. Works in browsers and in Node ≥ 18. |

## What is deliberately not here

- No neural model in the core. Out-of-lexicon English words go through the letter-to-sound
  tables. Neural models are optional packs run by the `models` feature (see "Model packs"); the
  core reads every language without them.
- No regular-expression engine, no ICU, no allocator tricks: the WebAssembly core is about 410 KiB.
- No SSML, no prosody prediction, no audio.
