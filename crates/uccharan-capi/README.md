# uccharan-capi

**Phonemiser, text normaliser, transliterator and pronunciation engine** for text-to-speech and
speech recognition: 73 languages (English, Hindi, twenty-four more South Asian languages,
twenty-nine European ones, Persian, Arabic, Hebrew, Indonesian, Malay, Swahili,
Vietnamese, Korean, Mandarin, Cantonese, Tagalog, Thai, Japanese, Georgian, Kazakh, Welsh and Luxembourgish), in Rust, Python, JavaScript and C. Apache-2.0.
([what it does](https://github.com/cB-Sigma/uccharan#readme) ·
[measurements](https://github.com/cB-Sigma/uccharan/blob/main/docs/evaluation.md))

C ABI for [uccharan](https://github.com/cB-Sigma/uccharan): a shared and a static library plus
`include/uccharan.h`.

```c
#include "uccharan.h"

UccharanPhonemizer *p = uccharan_new();
char *ipa = uccharan_phonemize(p, "Hello, world.", "en-us", "espeak-ipa", 0);   /* "həlˈoʊ, wˈɜːld." */
char *cps = uccharan_phonemize(p, "नमस्ते", "hi", "sherpa-onnx", 0);              /* "110 601 …" */
char *many = uccharan_phonemize_lines(p, "one\ntwo\nthree", "en-us", "piper", 0, 0); /* all cores */
char *spoken = uccharan_normalize(p, "Rs. 250 on 3/4/2024", "en-us", NULL);     /* JSON: text and spans */
uccharan_string_free(ipa); uccharan_string_free(cps); uccharan_string_free(many); uccharan_string_free(spoken);
uccharan_free(p);
```

Also in the header: `uccharan_transliterate` (romanised text into native script),
`uccharan_phonemize_wordlists` and `uccharan_wordlist_convert` (pronunciation word lists),
`uccharan_sound_index_new` and `uccharan_match_terms` (sound-alike matching); structured results
are JSON strings.

Build: `cargo build --release -p uccharan-capi` → `target/release/libuccharan.{so,dylib,a}` /
`uccharan.dll`. A handle may be shared between threads. Every returned string must be released with
`uccharan_string_free`. Flags: `UCCHARAN_IMPROVED`, `UCCHARAN_HINGLISH`,
`UCCHARAN_NORMALIZE_ESPEAK`, `UCCHARAN_NORMALIZE_OFF`, `UCCHARAN_NO_PUNCTUATION`.

English and Hindi are compiled in. The word tables of the other languages (`de.ucd`, `fr.ucd`,
`ur.ucd` …, attached to each GitHub release) are read at a language's first use from the directory
named by `UCCHARAN_DATA_DIR` or from `~/.cache/uccharan/<version>/`, and checked against SHA-256
sums compiled into the library. When a table is missing, the call returns NULL and
`uccharan_last_error()` names the pack, its URL and where the file is looked for; a language is
never read without its table. `uccharan_ensure(p, "de")` does the check ahead of time. Build with
`--features bundle` to compile every table in, with `--features download` to fetch a missing table
from the release on first use (`UCCHARAN_OFFLINE=1` forbids it), or load a file yourself with
`uccharan_load_pack`. The transliteration packs (`xlit-*.ucd`)
and Wiktionary packs (`wikipron-*.ucd`) are CC BY-SA 4.0 and never compiled in; load one with
`uccharan_load_pack`.

## Android and iOS

Each [release](https://github.com/cB-Sigma/uccharan/releases) has the library built for phones,
with English, Hindi and the Kokoro English data compiled in as on the desktop.

**Android** (`uccharan-android-<version>.zip`): `jniLibs/<ABI>/libuccharan.so` for `arm64-v8a`,
`armeabi-v7a` and `x86_64` (16 KB pages, Android 7.0 and later; it needs only the system's libc,
libm and libdl), `lib/<ABI>/libuccharan.a` for static linking, and `include/uccharan.h`. Copy
`jniLibs` into `app/src/main/`, and call the functions from your JNI code (link it with
`-luccharan`) or from Kotlin through JNA.

**iOS** (`uccharan-ios-<version>.zip`): `Uccharan.xcframework`, a static library for devices and
for the simulator on Apple silicon and Intel Macs (iOS 13 and later), with the header and a module
map. Add it to the target in Xcode, then `import Uccharan` in Swift and call the C functions.

A phone has no `UCCHARAN_DATA_DIR` to speak of: ship the word tables you need (`fr.ucd`, `cmn.ucd`
… from the same release) in the app's assets or bundle, read each into memory and pass the bytes
to `uccharan_load_pack` before the language's first use. To build them yourself:
`tools/mobile/build-android.sh` (with `ANDROID_NDK_HOME` set) and `tools/mobile/build-ios.sh` (on a
Mac with Xcode).

## Licence

Licence: Apache-2.0. Includes data from the CMU Pronouncing Dictionary (BSD-2-Clause) and misaki (Apache-2.0); see NOTICE.
The optional `wikipron-*` and `xlit-*` packs are CC BY-SA 4.0; they are separate downloads and are not part of this package.
