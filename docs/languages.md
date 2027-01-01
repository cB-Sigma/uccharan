# Languages

uccharan phonemises 73 language tags. English (US and British) and Hindi have hand-built front
ends with their own lexicons, and Arabic, Hebrew, Korean, Mandarin, Cantonese and Thai have their own readers; the others run on two shared engines, one for Brahmic and
Perso-Arabic scripts and one for alphabets (Latin-script languages, Greek, Russian and Kazakh
in Cyrillic, and Georgian), each driven by a short language file of letters, rewrite rules, exceptions and number
words (`crates/uccharan/lang/*.lang`; see [adding-a-language.md](adding-a-language.md)).

## Agreement and speed

Compatible mode is measured against espeak-ng 1.52.0, called through its library API, on
held-out sentences that were never used to write rules or build tables. The phoneme error rate
(PER) is the edit distance between the two outputs over the length of the reference, stress marks
included; "without digits" leaves out the sentences that contain digits. Method, breakdowns and
development-set figures are in [evaluation.md](evaluation.md); the numbers come from
`tools/eval/results/agreement_<tag>_heldout.json`.

Speed is uccharan's speed divided by espeak-ng's on the held-out sentences, one thread, both
called as shared libraries from one process on a shared 4-vCPU machine. Plain figures compare the
median (p50) time per sentence: for English and Hindi over 3 000 sentences, best of 11 rounds;
for the other South Asian languages over 500 sentences, measured once. Figures marked † compare
throughput in words per second with `tools/bench/compare.py --rounds 15 --threads 1` and are the
lower of two runs; they were taken after the word-table models got a faster run-time in 0.4.0.
Runs on that machine differ by about ±10 %.

| Language | Tag | espeak-ng voice compared with | Held-out text | Phoneme error rate | Without digits | Speed against espeak-ng | Open voices trained on these phonemes |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| English (US) | `en-us` | `en-us` | 3,000 sentences | 1.16 % | — | 5.3× | Piper `en_US`, Kokoro (via the misaki port), Kitten TTS, Matcha-TTS |
| English (British, RP) | `en-gb` | `en-gb` | 3,000 sentences | 1.39 % | — | 5.2× | Piper `en_GB`, Kokoro |
| Hindi, and Hindi + English | `hi` | `hi` | 3,000 sentences | 0.09 % | — | 2.8× | Piper `hi_IN`, Kokoro |
| Bengali | `bn` | `bn` | Tatoeba, 2,000 sentences | 0.37 % | — | 2.0× | Piper `bn_BD`, Mimic-3 `bn` |
| Marathi | `mr` | `mr` | Tatoeba, 2,000 sentences | 0.27 % | — | 3.2× | Piper `mr_IN` |
| Telugu | `te` | `te` | FLORES-200, 1,012 sentences | 0.87 % | 0.52 % | 3.0× | Piper `te_IN` (3) |
| Kannada | `kn` | `kn` | FLORES-200, 1,012 sentences | 1.58 % | 0.50 % | 2.4× | MMS / SYSPIN (character input) |
| Malayalam | `ml` | `ml` | FLORES-200, 1,012 sentences | 2.01 % | 0.97 % | 2.6× | Piper `ml_IN` (2) |
| Nepali | `ne` | `ne` | FLORES-200, 1,012 sentences | 2.67 % | 2.32 % | 15× | Piper `ne_NP` (3), Mimic-3 `ne` |
| Tamil | `ta` | `ta` | FLORES-200, 1,012 sentences | 4.09 % | 2.83 % | 37× | Piper `ta_IN` (2, community) |
| Gujarati | `gu` | `gu` | FLORES-200, 1,012 sentences | 2.41 % | 2.04 % | 3.8× | Mimic-3 `gu` |
| Assamese | `as` | `as` | Tatoeba, 2,000 sentences | 7.21 % | — | 2.2× | MMS (character input) |
| Punjabi (Gurmukhi) | `pa` | `pa` | FLORES-200, 1,012 sentences | 0.41 % | 0.22 % | 3.8× | MMS (character input) |
| Odia | `or` | `or` | FLORES-200, 1,012 sentences | 0.50 % | 0.28 % | 2.4× | MMS (character input) |
| Sinhala | `si` | `si` | FLORES-200, 1,012 sentences | 0.86 % | 0.24 % | 2.3× | MMS (character input) |
| Konkani | `kok` | `kok` | Sangraha, 1,000 sentences | 0.20 % | 0.13 % | 5.1× | none |
| Urdu | `ur` | `ur` | FLORES-200, 1,012 sentences | 1.44 % | 1.16 % | 4.0× | Piper `ur_PK` (2) |
| Sindhi | `sd` | `sd` | FLORES-200, 1,012 sentences | 1.30 % | 0.70 % | 2.2× | none |
| Sanskrit | `sa` | `hi` ‡ | FLORES-200, 1,012 sentences | 0.64 % | 0.43 % | 4.2× | none |
| Bhojpuri | `bho` | `hi` ‡ | FLORES-200, 1,012 sentences | 0.51 % | 0.33 % | 3.3× | SYSPIN (character input) |
| Maithili | `mai` | `hi` ‡ | FLORES-200, 1,012 sentences | 0.46 % | 0.29 % | 3.0× | MMS, SYSPIN (character input) |
| Magahi | `mag` | `hi` ‡ | FLORES-200, 1,012 sentences | 0.40 % | 0.23 % | 2.8× | MMS (character input) |
| Dogri | `doi` | `hi` ‡ | IndicCorp v2, 2,000 sentences | 1.40 % | 1.35 % | 1.9× § | none |
| Bodo | `brx` | `hi` ‡ | IndicCorp v2, 2,000 sentences | 0.37 % | 0.32 % | 2.3× § | none |
| Santali (Ol Chiki) | `sat` | none ¶ | IndicCorp v2, 2,000 sentences | — ¶ | — | — ¶ | none |
| Manipuri (Meetei Mayek, Bengali script) | `mni` | none ◊ | IndicCorp v2, 2,000 sentences | — ◊ | — | — ◊ | none |
| Kashmiri (Perso-Arabic, Devanagari) | `ks` | none ※ | IndicCorp v2, 1,678 sentences | — ※ | — | — ※ | none |
| Persian (Iran) | `fa` | `fa` | Tatoeba, 2,000 sentences; FLORES-200, 1,012 sentences | 1.04 %; 1.44 % | 1.03 %; 1.14 % | 16× ⁑ | Piper `fa_IR` (6) |
| Spanish | `es` | `es` | FLORES-200, 1,012 sentences | 0.54 % | 0.32 % | 2.3× † | Piper `es_ES` (5), Kokoro `ef_dora`, `em_alex`, `em_santa` |
| German | `de` | `de` | FLORES-200, 1,012 sentences | 0.95 % | 0.77 % | 5.8× † | Piper `de_DE` (11) |
| Dutch | `nl` | `nl` | FLORES-200, 1,012 sentences | 1.69 % | 1.32 % | 3.2× † | Piper `nl_NL`, `nl_BE` (11) |
| French | `fr` | `fr` | FLORES-200, 1,012 sentences | 0.63 % | 0.54 % | 5.9× † | Piper `fr_FR` (7), Kokoro `ff_siwis` |
| French (Belgium) | `fr-be` | `fr-be` | FLORES-200, 1,012 sentences ✦ | 0.63 % | 0.54 % | 5.9× † | none |
| French (Switzerland) | `fr-ch` | `fr-ch` | FLORES-200, 1,012 sentences ✦ | 0.62 % | 0.54 % | 5.9× † | none |
| Italian | `it` | `it` | FLORES-200, 1,012 sentences | 0.53 % | 0.37 % | 4.6× † | Piper `it_IT` (4), Kokoro `if_sara`, `im_nicola` |
| Portuguese (Brazil) | `pt-br` | `pt-br` | FLORES-200, 1,012 sentences | 0.61 % | 0.40 % | 5.1× † | Piper `pt_BR` (4), Kokoro `pf_dora`, `pm_alex`, `pm_santa` |
| Portuguese (Portugal) | `pt` | `pt` | FLORES-200, 1,012 sentences | 0.84 % | 0.60 % | 5.2× † | Piper `pt_PT` (1) |
| Polish | `pl` | `pl` | FLORES-200, 1,012 sentences | 1.12 % | 0.92 % | 3.1× † | Piper `pl_PL` (5) |
| Turkish | `tr` | `tr` | FLORES-200, 1,012 sentences | 0.68 % | 0.47 % | 2.7× † | Piper `tr_TR` (1) |
| Czech | `cs` | `cs` | FLORES-200, 1,012 sentences | 1.31 % | 1.07 % | 1.8× † | Piper `cs_CZ` (3) |
| Swedish | `sv` | `sv` | FLORES-200, 1,012 sentences | 1.32 % | 0.83 % | 3.7× † | Piper `sv_SE` (3) |
| Catalan | `ca` | `ca` | FLORES-200, 1,012 sentences | 1.44 % | 1.10 % | 4.9× † | Piper `ca_ES` (3) |
| Romanian | `ro` | `ro` | FLORES-200, 1,012 sentences | 0.96 % | 0.86 % | 3.3× † | Piper `ro_RO` (1) |
| Hungarian | `hu` | `hu` | FLORES-200, 1,012 sentences | 1.34 % | 0.95 % | 13.1× † | Piper `hu_HU` (3) |
| Finnish | `fi` | `fi` | FLORES-200, 1,012 sentences | 1.36 % | 1.08 % | 1.7× † | Piper `fi_FI` (2) |
| Norwegian Bokmål | `nb` | `nb` | FLORES-200, 1,012 sentences | 0.96 % | 0.46 % | 2.3× † | Piper `no_NO` (2) |
| Danish | `da` | `da` | FLORES-200, 1,012 sentences | 1.95 % | 1.49 % | 27.1× † | Piper `da_DK` (1) |
| Greek | `el` | `el` | FLORES-200, 1,012 sentences | 0.99 % ‖ | 0.78 % | 3.1× ‖ | Piper `el_GR` (3) |
| Indonesian | `id` | `id` ♢ | FLORES-200, 1,012 sentences | 0.83 % | 0.55 % | 2.0× ♢ | Piper `id_ID` (1) |
| Malay | `ms` | `ms` ♢ | FLORES-200, 1,012 sentences | 2.97 % | 2.09 % | 1.8× ♢ | none |
| Russian ⁂ | `ru` | `ru` | Tatoeba, 2,000 sentences | 5.69 % (1.59 % with the stress pack) | 5.65 % (1.57 %) | 2.1× (1.7×) | Piper `ru_RU` (4: denis, dmitri, irina, ruslan) |
| Swahili | `sw` | `sw` ♢ | FLORES-200, 1,012 sentences | 0.79 % | 0.34 % | 2.0× ♢ | Piper `sw_CD` (1) |
| Latvian | `lv` | `lv` | FLORES-200, 1,012 sentences | 1.98 % | 1.43 % | 3.7× | Piper `lv_LV` (aivars) |
| Lithuanian | `lt` | `lt` | FLORES-200, 1,012 sentences | 1.12 % | 0.98 % | 1.8× | none in bolo; Piper `lt_LT` (ingute, reginute1) use Piper's own Lithuanian phonemiser, not espeak-ng |
| Estonian | `et` | `et` | FLORES-200, 1,012 sentences | 5.09 % | 4.94 % | 1.8× | Piper `et_EE` (news, 4 speakers) |
| Icelandic | `is` | `is` | FLORES-200, 1,012 sentences | 2.46 % | 1.73 % | 1.9× | Piper `is_IS` (bui in bolo; salka, steinn, ugla upstream) |
| Georgian (Mkhedruli) | `ka` | `ka` ⊕ | Tatoeba, 2,000 sentences; FLORES-200, 1,012 sentences | 0.13 %; 0.41 % | 0.14 %; 0.24 % | 1.5× ⊕ | Piper `ka_GE` (natia) |
| Kazakh (Cyrillic) | `kk` | `kk` ⊕ | Tatoeba, 2,000 sentences; FLORES-200, 1,012 sentences | 0.25 %; 0.39 % | 0.25 %; 0.30 % | 1.3× ⊕ | Piper `kk_KZ` (issai, iseke, raya) |
| Welsh | `cy` | `cy` ⊕ | Tatoeba, 861 sentences; FLORES-200, 1,012 sentences | 1.02 %; 1.52 % | 0.88 %; 1.42 % | 1.4× ⊕ | Piper `cy_GB` (bu_tts, gwryw_gogleddol) |
| Luxembourgish | `lb` | `lb` ⊕ | FLORES-200, 1,012 sentences | 15.68 % | 14.40 % | 1.8× ⊕ | Piper `lb_LU` (marylux) |
| Arabic (Modern Standard), fully marked text | `ar` | `ar` ✧ | ClArTTS, 1,000 sentences | 0.49 % | 0.49 % | 2.6× ✧ | Piper `ar_JO` (kareem, 2) |
| Arabic, text as written (mostly unmarked) | `ar` | `ar` ✧ | Tatoeba, 2,000 sentences | 31.0 % ✧ | 31.1 % | 2.6× ✧ | |
| Vietnamese (Northern) | `vi` | `vi` | FLORES-200, 1,012 sentences | 1.39 % ‖ | 1.17 % | 3.1× ‖ | Piper `vi_VN` (3) |
| Vietnamese (Southern) | `vi-vn-x-south` | `vi-vn-x-south` | FLORES-200, 1,012 sentences ✦ | 1.48 % ‖ | 1.24 % | 2.8× ‖ | none |
| Ukrainian ⁂ | `uk` | `uk` | Tatoeba, 2,000 sentences | 5.14 % | 5.07 % | 1.1× | Piper `uk_UA` (lada, mykyta, oleksa, tetiana; `ukrainian_tts` reads letters, not phonemes) |
| Serbian | `sr` | `sr` | Tatoeba, 2,000 sentences (84 % Cyrillic, 16 % Latin) | 0.09 % | 0.06 % | 1.5× † | Piper `sr_RS` (serbski_institut, 2 speakers) |
| Croatian | `hr` | `hr` | Tatoeba, 2,000 sentences | 0.17 % | 0.13 % | 1.6× † | none (no Piper or other open voice found for Croatian) |
| Bosnian | `bs` | `bs` | Tatoeba, 856 sentences (all of Tatoeba's held-out half) | 0.13 % | 0.12 % | 1.5× † | none (no Piper or other open voice found for Bosnian) |
| Slovak | `sk` | `sk` | Tatoeba, 2,000 sentences | 0.46 % | 0.21 % | 1.35× † | Piper `sk_SK` (lili) |
| Slovenian | `sl` | `sl` | Tatoeba, 1,727 sentences (all of its held-out half) | 0.72 % | 0.68 % | 1.27× † | Piper `sl_SI` (artur) |
| Korean (Hangul) | `ko` | `ko` ❖ | Tatoeba, 2,000 sentences; FLORES-200, 1,012 sentences | 0.13 %; 0.45 % | 0.13 %; 0.35 % | 2.6× ❖ | Piper `ko_KR` (kss), Kitten TTS 2 Mini (3 Korean voices) |
| Mandarin Chinese (simplified and traditional characters) | `cmn` (`zh`) | `cmn` ✧ | Tatoeba, 2,000 sentences | 0.41 % | 0.37 % | 2.7× ✧ | Piper `zh_CN` (huayan); Kokoro `zf_*`, `zm_*` (through the `kokoro` profile, which writes misaki's Chinese phonemes) |
| Cantonese (traditional and simplified characters) | `yue` (`zh-hk`) | `yue` ✧ | Tatoeba, 2,000 sentences | 0.26 % | 0.26 % | 1.8× ✧ | none (no open voice reads espeak-ng's `yue` phonemes; see below) |
| Tagalog (Filipino) | `tl` | none ✱ | Tatoeba, 2,000 sentences; FLORES-200, 1,012 sentences | — ✱ | — | — ✱ | none |
| Hebrew, text as written (unpointed), rule layer | `he` | none ⌘ | Tatoeba, 2,000 sentences | 15.4 % ⌘ | — | 1.4× ⌘ | Piper `he_IL` (saspeech) |
| Hebrew, with a `diac-he` pack you build (not published) | `he` | none ⌘ | Tatoeba, 2,000 sentences | 3.46 % ⌘ | — | | |
| Thai | `th` | `th` ⊛ | Tatoeba, 2,000 sentences; FLORES-200, 1,012 sentences | 87.5 % ⊛ | 87.4 % | 2.3× ⊛ | none (MMS reads letters) |

✧ Mandarin: espeak-ng 1.52.0 (library API, `espeakng-loader` wheel); the system espeak-ng 1.51
of the measuring machine reads most characters through its English voice and was not used. 91.1 %
of the held-out sentences come out identical; most of the rest is a word the reference reads as
one that uccharan reads character by character (its word grouping is learnt from its readings of
the dictionary's words alone, see below) and its digits. Speed: `tools/bench/compare.py --rounds 5
--threads 1` on a shared 4-vCPU Linux machine busy with other builds
([`compare_cmn_linux.json`](../tools/bench/results/compare_cmn_linux.json)): 18.7 µs per sentence
at the median against 50.4 µs, throughput 3.7×. espeak-ng's Mandarin writes tones 1 and 4 with the
same symbol (`5`) and has no third-tone sandhi; compatible mode keeps that, as the Piper voice was
trained on it. Improved mode is measured on a gold set instead (below).

⊕ Georgian: espeak-ng 1.52.0 (library API, `espeakng-loader` wheel 0.2.4). Speed:
`tools/bench/compare.py --langs ka,es --rounds 3 --threads 1` on a shared 4-vCPU Linux machine
(Intel Xeon 2.1 GHz, load about 3 from other agents' builds;
[`compare_ka.json`](../tools/bench/results/compare_ka.json)): 9.5 µs per sentence at the median
against 14.2 µs, throughput 1.5× (2.1× with the batch call), Spanish 2.1× in the same run. Welsh: `tools/bench/compare.py --langs cy,es --rounds 3 --threads 1` (load about 2;
[`compare_cy.json`](../tools/bench/results/compare_cy.json)): 9.6 µs per sentence at the median
against 14.6 µs, throughput 1.4× (2.6× with the batch call); Spanish 2.1× in the same run. Luxembourgish: `tools/bench/compare.py --langs lb,es --rounds 3 --threads 1`
(load about 1; [`compare_lb.json`](../tools/bench/results/compare_lb.json)): 31.6 µs per sentence at
the median against 58.2 µs, throughput 1.8×; Spanish 1.9× in the same run.
espeak-ng's Georgian voice is one of its cheapest (254 k words per second), so the margin is
smaller than in other languages. Kazakh: the same library and machine,
`tools/bench/compare.py --langs kk,ka,es --rounds 3 --threads 1` (load about 3.5;
[`compare_kk.json`](../tools/bench/results/compare_kk.json)): 11.8 µs per sentence at the median
against 14.7 µs, throughput 1.3× (1.7× with the batch call); Georgian 1.4× and Spanish 1.8× in
the same run.

✧ Cantonese: espeak-ng 1.52.0 (library API, `espeakng-loader` wheel). 88.6 % of the held-out
sentences come out identical; on the 1,590 sentences without Latin letters or digits the PER is
0.07 %. Most of the rest is English words (the reference reads them with its `en` voice,
uccharan with its British RP one: `a` against `æ`) and numbers. Speed: `tools/bench/compare.py
--threads 1` on a shared 4-vCPU Linux machine busy with other builds (load 4.7)
([`compare_yue_linux.json`](../tools/bench/results/compare_yue_linux.json)): 53.8 µs per sentence
at the median against 96.9 µs, throughput 1.8×. The Tatoeba Cantonese sentences are long (4.5
times the bytes of the Mandarin set), and espeak-ng's Cantonese reads them mostly character by
character, which is cheap for it too.

❖ Korean: espeak-ng 1.52.0 (library API, as installed by the `espeakng-loader` wheel). The
remaining disagreement on the news sentences is almost all in English words, which the reference
reads with its `en` voice and uccharan with its British (RP) one; on the FLORES-200 sentences
without Latin letters (816 of the 1,012) the PER is 0.02 %. Speed: throughput on one thread,
`tools/bench/compare.py --rounds 15 --threads 1`, a shared 4-vCPU Linux machine busy with other
builds ([`compare_ko.json`](../tools/bench/results/compare_ko.json)): 6.9 µs per sentence at the
median against 17.5 µs. The Korean voices bolo lists that read espeak-ng phonemes are Kitten TTS 2
Mini's (its Korean front end runs espeak-ng `ko` through misaki's conversion); the Piper voice
`ko_KR-kss-medium` (espeak voice `ko`, piper 1.5.0) reads the same phonemes. The server voices with
Korean (Chatterbox, Qwen3-TTS, LFM, Zonos) take text, not phonemes.

✱ Tagalog: espeak-ng 1.51 has no Tagalog voice (nor 1.52), so both modes give uccharan's reading,
checked on hand-written gold sets: improved-mode words 30 of 30 (dev) and 28 of 30 (test),
normalise-only rows 20 of 20 (dev) and 19 of 19 (held-out). None of the voices bolo lists reads
phonemes for Tagalog: the server voices with Tagalog (VoxCPM2, MOSS-TTS) and the cloud ones take
text, which the normaliser serves; Piper, Kokoro and Kitten have no Tagalog voice, and MMS-TTS's
Tagalog model, which reads letters, is not in bolo's list. Speed (`tools/bench/compare.py --langs tl
--rounds 15 --threads 1`, uccharan alone, a shared 4-vCPU Linux machine busy with other builds;
[`compare_tl.json`](../tools/bench/results/compare_tl.json)): 12.3 µs per sentence at the median
on the 2,000 held-out Tatoeba sentences, 0.39 million words per second on one thread.
| Japanese ⧫ | `ja` | `ja` (reads kana only) | Tatoeba, 2,000 sentences | 0.34 % ⧫ | — | 1.4× ⧫ | Kokoro `jf_alpha`, `jf_gongitsune`, `jf_nezumi`, `jf_tebukuro`, `jm_kumo` (through the `kokoro` profile); no Piper voice |

⧫ espeak-ng's Japanese voice reads kana only (a kanji is "Chinese letter"), so the reference reads
uccharan's own kana of each sentence, phrase by phrase: the figure is the agreement of the kana
layer (phonemes, stress marks and word boundaries) with the voice, measured with espeak-ng
**1.51**. The readings themselves are measured against hand-checked furigana instead (see
[Japanese](#japanese)); speed is uccharan on the text as written against espeak-ng on the kana.

⌘ Hebrew is measured against **Piper's Hebrew phonemiser** (piper1-gpl 1.6, `phoneme_type:
hebrew`), not espeak-ng: the only Piper Hebrew voice, `he_IL-saspeech-medium`, was trained on its
output, which is Nakdimon's points read by a rule-based reader. espeak-ng 1.51's Hebrew voice (`he`)
says the points as English letter names and leaves out the vowels of the words it does not list
(PER 48.8 % against Piper's phonemiser on the same sentences, 61.5 % against uccharan); no voice
learned it. The phonemiser was only run as a black box. Speed: throughput on one thread of the rule
layer against espeak-ng 1.51's `he` voice, `tools/bench/compare.py`, shared 4-vCPU Linux machine
([`compare_he_linux.json`](../tools/bench/results/compare_he_linux.json)); with a model pack
(not published; see [Hebrew](#hebrew)), diacritisation takes about 24 ms per sentence on one core.
⊛ Thai: espeak-ng's voice `th` (1.51, and 1.52.0, which reads it the same) reads Thai letter by
letter: it says vowels written before their consonant out of order, does not give tones from the
spelling, and runs words together (คุณชอบที่นี่ khˌu2na2chaʔˈaɜba2ths ns). No open voice was trained
on its phonemes: bolo lists MMS-TTS's Thai model, which reads letters, and server voices that take
text. So Thai is in `Lang::no_reference` and both modes give uccharan's reading; the agreement
figures say how far that is from the reference, not how good either is: PER 87.5 % on the 2,000
held-out Tatoeba sentences, 53.8 % on the 1,964 without digits or Latin letters once tone, stress
and length notation are folded away (`ʰ` as h). Quality is measured on hand-written gold sets
instead: improved-mode words 30 of 30 (dev) and 29 of 30 (test), against 0 for espeak-ng;
normalise-only rows 19 of 19 dev and 19 of 19 held-out. Speed (`tools/bench/compare.py --langs th
--rounds 15 --threads 1`, a shared 4-vCPU Linux machine busy with other builds, espeak-ng 1.51;
[`compare_th.json`](../tools/bench/results/compare_th.json)): 13.9 µs per sentence at the median
against 32.4 µs, throughput 2.2×; start-up with the pack is 6.8 ms against 6.0 ms.

‖ Greek and Vietnamese were measured against espeak-ng **1.51** (the system library of a shared
4-vCPU Linux container), not 1.52.0 as the other rows, with letter rules alone (neither has a word
table). Speed: throughput on one thread, `tools/bench/compare.py --rounds 15 --threads 1`, on that
container while other builds were running; Spanish in the same runs gave 2.0× (2.3× in its row)
([`compare_el_linux.json`](../tools/bench/results/compare_el_linux.json),
[`compare_vi_linux.json`](../tools/bench/results/compare_vi_linux.json)). The Southern Vietnamese
voice is scored on the same FLORES-200 sentences as the Northern one.

✦ The Belgian and Swiss French voices are scored on the French sentences; they differ from the
French reading only in the numbers 70–99 (septante, huitante, nonante). Their speed is the French
voice's: in one run on a busy machine French 4.5×, `fr-be` 4.5×, `fr-ch` 5.2×.

♢ Indonesian, Malay and Swahili are measured against espeak-ng **1.51** (the version installed on the
measuring machine; the rows without a mark used 1.52.0). Speed is throughput in words per second
on one thread with `tools/bench/compare.py --rounds 15 --threads 1`, the lower of two runs, on a
shared 4-vCPU Linux machine (Intel Xeon, 2.1 GHz) that was busy with other builds at the time
([`compare_id.json`](../tools/bench/results/compare_id.json),
[`compare_ms.json`](../tools/bench/results/compare_ms.json),
[`compare_sw.json`](../tools/bench/results/compare_sw.json)): Indonesian 32 µs per sentence at the
median against espeak-ng's 67 µs, Malay 41 µs against 74 µs, Swahili 28 µs against 59 µs. No open voice is trained on
espeak-ng's Malay; the Malay row says how close compatible mode is to that voice all the same.

‡ espeak-ng has no voice for Sanskrit, Bhojpuri, Maithili, Magahi, Dogri or Bodo; text in them is read
with its Hindi voice, and compatible mode is measured against that reading.

§ Measured on a Windows 11 laptop (500 held-out sentences, p50, best of 5 rounds,
[`compare_doi_windows.json`](../tools/bench/results/compare_doi_windows.json)); in the same run
Magahi gave 2.3× and Hindi 1.8×, against 2.8× each on the machine of the other rows. Bodo:
[`compare_brx_windows.json`](../tools/bench/results/compare_brx_windows.json), same method; in that
run Dogri gave 1.9× and Hindi 1.8×.

¶ espeak-ng cannot read Ol Chiki (it says the code point of each letter, under every voice), so
Santali has no reference reading: both modes give uccharan's Santali reading, checked on a
hand-written gold set instead (held-out half: 100 % of 100 words, sentence PER 0.00 %; see the
notes below for what that does and does not show). Speed, same laptop and method as §: 16.7 µs per
sentence at the median, 0.72 million words per second, one thread
([`compare_sat_windows.json`](../tools/bench/results/compare_sat_windows.json)); in that run Bodo
took 20.4 µs (2.4× espeak-ng) and Hindi 10.8 µs (1.8×).

◊ Manipuri: espeak-ng has no Meitei voice and cannot read Meetei Mayek, and its Bengali voice reads
Bengali-script Meitei as Bengali, so both modes give uccharan's reading, checked on a gold set
(held-out half: 92.2 % of 193 Meetei Mayek words, 95.2 % of 83 Bengali-script words against 28.9 %
for the Bengali voice). Speed, same laptop and method as §: 14.2 µs per sentence at the median, 0.55
million words per second, one thread
([`compare_mni_windows.json`](../tools/bench/results/compare_mni_windows.json)); in that run Bodo
took 20.3 µs (2.4× espeak-ng) and Hindi 11.1 µs (1.8×).

※ Kashmiri: espeak-ng has no Kashmiri voice, and its Urdu and Hindi voices read Kashmiri as Urdu and
Hindi, so both modes give uccharan's reading, checked on a gold set (held-out half: 95.8 % of 455
Perso-Arabic words, 92.6 % of 190 Devanagari words, 100 % of 37 numerals; the Urdu voice gets 27.9 %
of the Perso-Arabic words). Speed, same laptop and method as §: 15.0 µs per sentence at the median,
0.68 million words per second, one thread
([`compare_ks_windows.json`](../tools/bench/results/compare_ks_windows.json)); in that run Bodo
took 20.1 µs (2.4× espeak-ng) and Hindi 10.9 µs (1.8×).

⁑ Persian: measured on a shared 4-vCPU Linux virtual machine that was busy with other builds (load
average about 5), 500 held-out Tatoeba sentences, p50 of one call per sentence, best of 5 rounds
([`compare_fa.json`](../tools/bench/results/compare_fa.json)): 14.3 µs against espeak-ng's 227 µs,
0.45 million words per second against 26.5 thousand; in the same run Urdu gave 4.8× on its
FLORES text, against 4.0× in the table.

⁂ Russian: the first figure is the library as shipped, the one in brackets with the optional stress
pack `stress-ru` (CC BY-SA 4.0, Wiktionary). Ukrainian's compatible mode stresses as the reference voice does
and does not use its pack (`stress-uk`, improved mode only). Speed measured on a shared 4-vCPU Linux VM
([`compare_ru_linux.json`](../tools/bench/results/compare_ru_linux.json)), throughput on one
thread; see the notes below and [evaluation.md](evaluation.md#russian).

✧ Arabic is usually written without its short vowels, and espeak-ng reads a word it does not
know without them (ذهبت: ðhbt): the 31.0 % on text as written is mostly vowels uccharan's rule
layer adds and espeak-ng leaves out. That reading is not what the Arabic voices were trained on:
the Piper `ar_JO` voices learned espeak-ng's reading of fully marked text (their transcripts are
marked, and Piper marks unmarked text with libtashkeel before espeak-ng reads it). Against that
reference, the 1,000 held-out ClArTTS sentences with their marks removed are read at 26.3 % PER by
the rule layer and 9.4 % with a `diac-ar` model pack built from libtashkeel's weights (not
published; see [Arabic](#arabic)); espeak-ng's own reading of the
unmarked sentences is 36.2 % from it. Speed: 8.5 µs against 22.5 µs per sentence (p50, 2,000
Tatoeba sentences, espeak-ng 1.51 on a shared 4-vCPU Linux machine,
[`compare_ar_linux.json`](../tools/bench/results/compare_ar_linux.json)); such a model pack adds
about 11 ms per sentence of 40 letters.

How to read it:

- **Tatoeba and FLORES-200 rows are not comparable.** FLORES-200 is longer news text with many
  numbers and names; Tatoeba is short everyday sentences.
- **Words outside the word tables are where the errors are.** The sixteen European languages
  after Spanish use a word table plus a letter-to-sound model, both made by running espeak-ng
  1.52.0 over word lists from Tatoeba and the Leipzig Corpora Collection. On the held-out text,
  words outside those lists are wrong far more often than listed ones: from 2.0 % (Hungarian)
  and 9.2 % (Czech) to 49.0 % (European Portuguese) and 62.3 % (Danish) of such words. Each
  language's figures are in the notes below.
- **Assamese (7.21 %), Tamil (4.09 %) and Nepali (2.67 %) are furthest from espeak-ng**; the
  reasons are in the language notes.
- **Czech and Finnish are the slowest** against espeak-ng (1.8× and 1.7×): their texts have many
  distinct word forms, and each new form goes through the letter-to-sound model.
- **Voices.** End to end (voice plus speech recogniser, 200 to 500 held-out sentences per voice)
  the word error rate with uccharan's phonemes is within the confidence interval of espeak-ng's
  for the voices tried: Piper `amy-low` 1.56 % → 1.59 %, `lessac-medium` 1.56 % → 1.47 %,
  `alba-medium` 2.64 % → 2.53 %, `hi_IN-rohan-medium` 11.61 % → 11.71 %, `es_ES-davefx-medium`
  3.43 % → 3.20 %, `de_DE-thorsten-medium` 5.61 % → 5.79 %, `fr_FR-siwis-medium` 5.18 % →
  4.90 %, `it_IT-paola-medium` 5.68 % → 5.90 % (Whisper large-v3), and three Kokoro
  speakers. That is eight Piper voices (English, Hindi, Spanish, German, French, Italian) and one
  Kokoro speaker each for American English, British English and Hindi; no voice of the other
  languages has been run end to end
  ([details](evaluation.md#2-end-to-end-real-voices-real-speech-recognition)).

## Notes on the languages

FLORES-200 sentences are longer news-style text with many numbers, so their rates are not
comparable with the Tatoeba rows. Most of the remaining disagreement in Telugu, Kannada and
Malayalam is in numbers, which espeak-ng reads from its own word lists. Assamese is a first version: espeak-ng spells out
letter by letter every word written with a separate nukta code point (which is how normalised text
writes য়), and the letter names are only partly reproduced. Tamil (stop voicing
depends on the word's origin: uccharan has a hand-written list of Sanskrit and foreign loan stems
that keep a voiced initial, and marks the compound element படு and prefix முன்; the rest of the gap
is numbers and secondary stress) and Nepali (stress on
many word-final long vowels) are the furthest from espeak-ng among the Indic languages. End-to-end tests with voices of these languages have not been run yet.

Punjabi, Odia, Sinhala and Konkani follow the espeak-ng voices closely, including their quirks:
Punjabi's `+` tone mark after a word-initial voiced aspirate, Odia's spelled-out words with ୱ, the
1.52 library's word break after a Sinhala ZWJ conjunct, and the Konkani voice's reading of every
vowel sign by its name. Improved mode drops those quirks: Punjabi gets vowel length, a low tone mark
and ɽ; Odia keeps ୱ as w, ଳ as ɭ and the dental/retroflex distinction; Sinhala joins ZWJ conjuncts;
Konkani is read as an ordinary Indic language. **Sanskrit** has no espeak-ng voice: compatible mode
is the Hindi voice's reading (as for Bhojpuri), and improved mode reads Sanskrit as Sanskrit: every
short a pronounced, the classical stress rule (heavy penult, else heavy antepenult, else the fourth
syllable from the end), visarga echoing the vowel before it at the end of a word, and Sanskrit
number words.

**Magahi** (`mag`) is read like Bhojpuri and Maithili: compatible mode is the Hindi voice's
reading; improved mode adds Magahi's own rules to the shared Bihari ones (no ʃ ʂ ɳ, verb endings
in -əi such as हलई hələi and गेलय ɡeːləi, a said final short ि ु, मे for में); numbers in digits
take the Magahi words (दू, छव, एगारह). On a held-out
Magahi gold set (270 words, 73 sentences) improved mode gets 98.5 % of words right against
64.4 % for the Hindi voice, and sentence PER 0.71 % against 7.67 %.

**Dogri** (`doi`, Devanagari) has no espeak-ng voice (1.52.0 has none); as for
Sanskrit, compatible mode is the Hindi voice's reading (a word written with the
apostrophe of a lost h, कि’यां, is read as one word, as the voice reads it), and improved mode reads
Dogri from its own language file. Dogri is tonal, like Punjabi: historic voiced aspirates and h
are no longer said as such and leave a tone. uccharan writes the tone as its Punjabi does, a grave
accent for low tone and an acute for high tone on the vowel: a word-initial voiced aspirate is
voiceless and unaspirated with low tone on the next vowel (घर kˈʌ̀ɾ, भाशा pˈàːʃaː); an h before a
vowel is lost with low tone on it (ज्हार ɟˈàːɾ, म्हीना mˈìːnaː, हत्थ ˈʌ̀tʰː); a voiced aspirate
inside the word stays voiced but loses its aspiration, and it or a lost h after a vowel — written
ह् (साह्ब), with an apostrophe (कि’यां, र’लाया; some text has ऱ there) or with the avagraha (रपेऽ,
also typed as a Latin S) — gives high tone to a stressed vowel before it (साह्ब sˈáːb, त्रीह् tɾˈíː,
सिद्धा sˈɪ́dːaː), otherwise low tone to a stressed vowel after it (बधाई bədˈàːiː). This follows Ved
Kumari Ghai's description of Dogri tone (Ghai 1991, *Studies in Phonetics and Phonology, with
special reference to Dogri*; her account of the devoicing of initial voiced aspirates); the
Wikipedia and Wiktionary articles on Dogri, after U. S. Bahri (2001, *Dogri: Phonology and
Grammatical Sketch*), call the tone after a vowel low-rising rather than high, and that has not been
settled here. The rest of the inventory follows Bahri: ऐ औ are ɛː ɔː, ष is ʃ, क़ ख़ ग़ are k kʰ ɡ;
inherent-vowel deletion is the Hindi type, a doubled consonant is long. Numbers: 0–30, the tens,
सौ, ज्हार (1000) and the ordinals पैह्ला, दूआ, त्रीया, चौथा, -मां from Bahri (2002, in E. Chan's
numeral tables); the other numbers below 100 are formed like the Punjabi ones in Dogri spelling and
have not been checked by a Dogri speaker; रपेऽ, मिंट, प्रतिशत and the month names from Unicode CLDR.
Improved mode and normalise-only mode read 12मीं, 5मां, 1ला as ordinals (पैह्ला, बारांमीं),
10:30 as दस बजियै त्रीह् मिंट, ₹25 as पंजी रपेऽ. Romanised Dogri (`hinglish=True`, and
`transliterate(..., "doi")`, which has no pack) goes through the romanised-Hindi path after a short
list of common Dogri words (`tusen kiyan ho` → तुसें कि’यां हो).

Held-out text: 2,000 sentences of Dogri from AI4Bharat's IndicCorp v2 (CC0; FLORES-200 and
Tatoeba have no Dogri), lines in Hindi left out. Most of the remaining disagreement with the
Hindi voice is in what uccharan's Hindi reading does not reproduce of the voice: ऎ, a chandrabindu
on ई (नेईँ), a slash read as English *slash*, abbreviations such as डॉ., hyphenated compounds.
A hand-written gold set ([tools/eval/gold/doi](../tools/eval/gold/doi): 115 words, 35 sentences,
split by a hash before the rules were run on it) measures improved mode; held-out half:

| Held-out | Hindi-voice fallback (espeak-ng `hi`) | uccharan compatible | **uccharan improved** |
| --- | ---: | ---: | ---: |
| Dogri words (70), exact | 44.3 % | 44.3 % | **97.1 %** |
| Dogri sentences (15): PER / identical | 13.03 % / 6.7 % | 13.03 % / 6.7 % | **0.43 % / 86.7 %** |

The gold set encodes the descriptions named above as written down for this project, so it shows
that improved mode implements them, not that a Dogri speaker would accept every form.

**Bodo** (`brx`, also `bodo`, `boro`; Devanagari, the official script since 1975) is a
Tibeto-Burman language with no espeak-ng voice (1.52.0 has none); as for Sanskrit and Dogri,
compatible mode is the Hindi voice's reading (a word written with an apostrophe inside it, कर’ना,
is read as one word, as the voice reads it), and improved mode reads Bodo from its own language
file, `lang/brx.lang`. Its spelling differs from Hindi's in ways the Hindi reading cannot see:

- ओ ो (and ऒ ॊ, which the Bodo Sahitya Sabha prefers) write the vowel ɯ, not o: बोलो bˈɯlɯ, मोसा
  mˈɯsa; ै ौ are ɯi ɯu (दै dˈɯi, मोसौ mˈɯsɯu); vowel length is not distinctive (ई ऊ = इ उ);
- the inherent vowel is ɔ. A bare consonant at the end of a word or before another consonant has
  no vowel, as in Hindi (मोनथाय mˈɯntʰai, जोनोम zˈɯnɯm), except in the first syllable (गसंना
  ɡˈɔsɔŋna); where the vowel is said all the same, Bodo writes an apostrophe after the consonant
  (गोजौ कमा: बर’ bˈɔrɔ, दख’ना dˈɔkʰɔna, लाथिख’), which improved mode reads as ɔ in any of its forms
  (`'`, `’`, `ʼ`). A closing quotation mark right after a consonant is read the same way;
- ं is always ŋ (सुबुं sˈubuŋ, संख्रि sˈɔŋkʰri), and a bare consonant before it keeps its vowel;
  य and व after a vowel and before a consonant or the end of the word close a diphthong (थाखाय
  tʰˈakʰai, दाव dˈau, मायरं mˈairɔŋ);
- the consonants are those of Bodo: ख थ फ kʰ tʰ pʰ, ज z, स s, र r; the Indo-Aryan letters of
  loanwords are read with Bodo sounds (घ झ ढ ध भ as ɡ z d d b, च छ श ष as s, ट ठ ड ण as t tʰ d n, ड़ as
  r: भारत bˈarɔt).

Sources: the phoneme inventory of P. C. Bhattacharya (1977, *A Descriptive Analysis of the Boro
Language*) as given by Priyankoo Sarmah (2004, *Some Aspects of the Tonal Phonology of Bodo*, M.Phil.
thesis, CIEFL Hyderabad) and the Wikipedia article "Boro language (India)"; the Government of India's
Unicode document L2/08-197 (2008, *Representation of Bodo, Dogri and Maithili languages in Unicode
Standard*) for ो = ɯ and the apostrophe; and the first article of the Universal Declaration of
Human Rights in Bodo Devanagari and in the older Latin orthography (quoted in the Wikipedia article)
for ै, ं and the bare consonants.

**Tone.** Bodo has two lexical tones, high and low (Burling 1959; Joseph and Burling 2001; Sarmah
2004, who shows from recordings that the third and fourth tones of Bhattacharya 1977 are not
distinct, and that a word carries one tone, on its last syllable). Bodo Devanagari does not write
tone, so improved mode does not say it: its output has no tone marks, and minimal pairs such as
Wikipedia's *ja* "eat" (high) and "be" (low) come out the same. L2/08-197 and Wiktionary call the
apostrophe a tone mark of the short o; in running text it stands after the first and middle
syllables too (क’कराझार, बिसायख’थि), which in Sarmah's account carry no lexical tone, so uccharan
reads it as the vowel it shows and not as a tone. A Bodo tone dictionary would be needed to say
tone; none with an open licence was found.

**Numbers.** Improved mode and normalise-only mode read numbers in Bodo words: the native numerals
for the units, tens, hundreds and thousands (से नै थाम ब्रै बा द’ स्नि दाइन गु, जि 10, जिसे 11,
नैजि 20, नैजिबा 25, जौसे 100, नै जौ 200, रोजासे 1000, नै रोजा 2000), and the Indo-Aryan लाख and कौटि
for 10^5 and 10^7 (से लाख, बा कौटि). This follows the numerals of the Wikipedia article and how Bodo
text writes them (IndicCorp v2: नैजिसे, नैरोजा नैजिसे, द’जिदाइन
रोजा, से लाख रां); the corpus uses लाख and कौटि, not a native word, above the thousands. Zero is
लाथिख’ (Wiktionary). Ordinals take -थि (1थि सेथि, 21थि नैजिसेथि, as in Bodo text), ₹25 is नैजिबा
रां, 10:30 जि रिंगा थामजि मिनिट (रिंगा and मिनिट as in Bodo text; the word order has not been
checked by a Bodo speaker), percent प्रतिशत, the decimal point पइन्ट, and the month names come from
Unicode CLDR (`brx.xml`). Bodo also counts with classifiers (मोनसे "one thing", सासे "one person");
numbers written with digits are read without one. Compatible mode reads numbers in Hindi, as the
reference voice does.

**Romanised Bodo** follows the older Latin orthography (w for ɯ, o for the inherent vowel, ng for
ŋ), not romanised Hindi, so it has its own rules (`crates/uccharan/src/brx.rs`): a list of 32
common words that are also English words or have irregular spellings (`ang` आं, `arw` आरो, `boro`
बर’, `raw` राव, `man` मान), then a letter converter for the other words that the English lexicon
does not know (`jwnwm` जोनोम, `dokhona` दख’ना, `kokrajhar` कक्राझार). `transliterate(..., "brx")` (no
pack) and the `hinglish` option use it: `ang boro raw bungw` → आं बर’ राव बुङो. The list holds the
words of the first article of the Declaration, so that sentence is no test of the converter; there
is no romanised Bodo test set, so this is not measured.

Held-out text: 2,000 sentences of Bodo from AI4Bharat's IndicCorp v2 (CC0; Tatoeba has too few and
FLORES-200 itself has no Bodo), lines in Hindi left out, and as a second held-out set the 1,012
FLORES-200 `devtest` sentences in Bodo from Google's IndicGenBench (Flores-IN, CC BY-SA 4.0):
compatible mode against the Hindi voice gives PER 0.37 % (0.32 % without stress) on the first and
0.48 % (0.35 %) on the second. Bodo Wikipedia exists only in the Wikimedia Incubator (`Wp/brx`,
189 pages; `bxr` is Buryat) and is not used. A hand-written gold set
([tools/eval/gold/brx](../tools/eval/gold/brx): 150 words and 35 sentences, split by a hash before
the rules were run on it; words from Wiktionary, L2/08-197, the Wikipedia numerals, CLDR and
IndicCorp v2; the Declaration sentence with its pronunciation from the Latin version, the others
from IndicCorp v2 lines outside the evaluation sets) measures improved mode; held-out half:

| Held-out | Hindi-voice fallback (espeak-ng `hi`) | uccharan compatible | **uccharan improved** |
| --- | ---: | ---: | ---: |
| Bodo words (79), exact | 2.5 % | 2.5 % | **98.7 %** |
| Bodo sentences (16): PER / identical | 52.91 % / 0.0 % | 52.91 % / 0.0 % | **0.44 % / 87.5 %** |

The Hindi voice scores so low because it reads Bodo with Hindi's vowels (ə for ɔ, oː for ɯ) and
consonants (ɟ for z). The gold set writes down the descriptions named above for this project, so it
shows that improved mode implements them, not that a Bodo speaker would accept every form; the
remaining held-out word error is ककबरक (Kokborok), where the Hindi-type deletion keeps a vowel the
word does not have.

**Santali** (`sat`, also `santali`, `sat-olck`; Ol Chiki, U+1C50–U+1C7F) is a Munda
(Austroasiatic) language written in its own alphabet, Ol Chiki, which writes every vowel as a
letter and has no inherent vowel and no virama. espeak-ng 1.52.0 has no Santali voice and cannot
read the script at all: under every voice it says the code point of each letter (for ᱥ, U+1C65,
`-v hi` says "akshar ek si chhah panch", `-v en` "letter 1c65"). No voice was trained on that, so there
is nothing for compatible mode to reproduce, and comparing with it would measure nothing: **both
modes give the same reading**, uccharan's Santali rules (`lang/sat.lang`, read by the Brahmic
engine with every consonant marked as having no vowel of its own), and the language-switch flag is
`(sat)`. The reading:

- vowels ᱚ ᱟ ᱤ ᱩ ᱮ ᱳ = ɔ a i u e o; with ᱹ (gaahlaa ttuddaag) ᱟᱹ = ə and ᱮᱹ = ɛ (ᱯᱟᱹᱨᱥᱤ pərsˈi, ᱨᱮᱹᱞ
  rˈɛl); ᱚᱹ, whose contrast with ᱚ is marginal, is ɔ; ᱸ (mu ttuddag) nasalises the vowel before it
  (ᱦᱚᱸ hɔ̃, ᱛᱟᱦᱮᱸ tahˈẽ), ᱺ (mu-gaahlaa ttuddaag) is both marks (ᱥᱟᱺᱜᱤᱧ sə̃ɡˈiɲ), ᱻ (relaa)
  lengthens the vowel (ᱨᱮᱻᱞ rˈeːl);
- the four glottal letters ᱜ ᱡ ᱫ ᱵ are voiced stops ɡ ɟ d b before a vowel (ᱜᱚ ɡˈɔ) and checked
  stops at the end of a word: glottalised and unreleased, written k̚ʔ c̚ʔ t̚ʔ p̚ʔ (ᱢᱤᱫ mˈit̚ʔ, ᱟᱡᱟᱜ
  aɟˈak̚ʔ); ᱼ (phaarkaa) keeps the checked value before a vowel (ᱢᱮᱱᱟᱜᱼᱟ menˈak̚ʔa, ᱜᱼᱚ k̚ʔˈɔ), ᱽ
  (ahad) gives the voiced value where the checked one would be read (ᱨᱟᱡᱽ rˈaɟ, ᱜᱷᱟᱨᱚᱸᱡᱽ ɡʱarˈɔ̃ɟ,
  ᱜᱤᱫᱽᱨᱟᱹ ɡidrˈə). Before another consonant the sources leave the value open (Zide: checked "at
  certain word-internal preconsonantal junctures"); uccharan reads a glottal letter as checked
  before a voiceless consonant (ᱢᱤᱫᱴᱟᱹᱝ mit̚ʔʈˈəŋ, ᱦᱤᱥᱟᱹᱵᱛᱮ) and voiced before a voiced one (ᱜᱤᱫᱨᱟᱹ
  ɡidrˈə, ᱰᱤᱜᱨᱤ), which is how Ol Chiki text spells these words. A loanword whose voiced stop
  stands before a voiceless consonant without ᱽ (ᱟᱹᱵᱠᱷᱟᱡᱤᱭᱟᱹᱱ "Abkhazian") is therefore read checked;
- ᱷ after a consonant writes aspiration (ᱞᱮᱠᱷᱟ lekʰˈa, ᱵᱷᱟᱨᱚᱛ bʱarˈɔt: the voiced aspirates are
  breathy ɡʱ ɟʱ dʱ ɖʱ bʱ ɽʱ), and after a vowel or at the start of a word it is h;
- the other consonants are ᱛ ᱠ ᱪ ᱯ ᱴ t k c p ʈ, ᱰ ɖ, ᱝ ᱢ ᱱ ᱧ ᱬ ŋ m n ɲ ɳ, ᱥ ᱦ s h, ᱨ ᱲ r ɽ, ᱞ l;
  ᱭ ᱣ are j w before a vowel and close a diphthong after one (ᱠᱟᱱᱟᱭ kanˈai, ᱵᱮᱱᱟᱣ benˈau), and ᱶ is
  the nasal glide w̃ (ᱱᱚᱶᱟ nɔw̃ˈa), ũ after a vowel (ᱥᱟᱶ sˈaũ);
- primary stress is on the second syllable (Santali is "strongly second-syllable prominent in
  uninflected disyllables", Anderson and Horo 2021); the particles and postpositions ᱫᱚ ᱨᱮ ᱛᱮ
  ᱠᱷᱚᱱ ᱠᱚ ᱜᱮ ᱟᱨ ᱦᱚᱸ ᱥᱮ are unstressed. Loanwords that keep their own stress are not told apart;
- written habits: a full stop typed for ᱹ, which it resembles (ᱟ.ᱲᱟ for ᱟᱹᱲᱟ), and a hyphen typed
  for ᱼ (ᱢᱮᱱᱟᱜ-ᱟ) are read as the marks; ᱻ after a glottal letter, a common slip for ᱼ, is read as
  ᱼ; ᱾ and ᱿ end a sentence. Marks after a letter that does not take them are not said.

Sources: Michael Everson, *Final proposal to encode the Ol Chiki script in the UCS* (ISO/IEC
JTC1/SC2/WG2 N2984R, Unicode L2/05-243R, 2005, after Norman Zide 1996, "Scripts for Munda
languages", and Raghunath Murmu's *Ranar*) for the letter values and the marks; Arun Ghosh,
"Santali" (in G. D. S. Anderson, ed., *The Munda Languages*, Routledge 2008, pp. 11–98) and Lukas
Neukom, *Santali* (LINCOM 2001), as summarised in the Wikipedia articles "Santali language" and
"Ol Chiki script", for the phonemes and the checked stops (Sebeok 1943 and Ghosh 2008 treat them
as allophones of p t c k in the coda); Gregory D. S. Anderson and Luke Horo (2021), "Towards a
prosodic typology of the Kherwarian languages: Santali of Assam" (JSEALS Special Publication 8),
for the stress. Not modelled: vowel harmony and the vowel differences between dialects, which
Ol Chiki does not write (the Wikipedia transcription of the numerals has ɛ where the spelling has
ᱮ: pɛ, arɛ, ɡɛl), and the deletion of a second vowel in words of three syllables (Wikipedia's
/hapaɽam/ → [hapˈɽám]); every letter keeps its value.

**Numbers.** Both modes, and normalise-only mode, read numbers written with ASCII or Ol Chiki
digits (᱐–᱙) in Santali words: the units ᱢᱤᱫ ᱵᱟᱨ ᱯᱮ ᱯᱩᱱ ᱢᱚᱬᱮ ᱛᱩᱨᱩᱭ ᱮᱭᱟᱭ ᱤᱨᱟᱹᱞ ᱟᱨᱮ, ᱜᱮᱞ 10, 11–19
as ᱜᱮᱞ and the unit (ᱜᱮᱞ ᱢᱤᱫ), the tens as a unit and ᱜᱮᱞ (25 ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ), ᱥᱟᱭ for hundreds
(ᱢᱤᱫ ᱥᱟᱭ), and the borrowed ᱦᱟᱡᱟᱨ, ᱞᱟᱠᱷ and ᱠᱳᱴᱤ above (2021 ᱵᱟᱨ ᱦᱟᱡᱟᱨ ᱵᱟᱨ ᱜᱮᱞ ᱢᱤᱫ). This follows
the numerals of the Wikipedia article and how Santali text in IndicCorp v2 writes numbers (ᱯᱮ ᱜᱮᱞ
ᱛᱩᱨᱩᱭ 36, ᱵᱟᱨ ᱜᱮᱞ ᱯᱮ 23, ᱢᱤᱫ ᱦᱟᱡᱟᱨ, ᱵᱟᱨ ᱞᱟᱠᱷ); the same text also writes ᱯᱚᱱ for 4 and ᱢᱚᱲᱮ for 5,
and counts thousands as "ten hundreds" (ᱢᱤᱫ ᱜᱮᱞ ᱥᱟᱭ 1000), which uccharan does not. The twenty
ᱤᱥᱤ is not used for numbers written with digits. Zero is ᱡᱤᱨᱳ, the decimal point ᱯᱚᱭᱮᱱᱴ, minus
ᱢᱤᱱᱟᱥ, per cent ᱥᱟᱭ ᱠᱟᱲᱟ and ₹ ᱴᱟᱠᱟ after the amount (all as in the same text); month names come
from Unicode CLDR (`sat.xml`). There are no ordinals and no clock times: the corpus gives no
settled written form for either. As for the other Indic scripts, a date written with native digits
(᱑᱕/᱐᱘/᱒᱐᱒᱔) is read number by number, not as a date.

**Romanised Santali** follows the Santali Latin alphabet (Bodding 1930: ạ for ə, k' c' t' p' for
the checked stops, ṭ ḍ ṇ ṛ, ñ ṅ, a tilde for a nasal vowel) and its casual ASCII form, with rules of
its own (`crates/uccharan/src/sat.rs`), written in Ol Chiki: a list of 25 common words (`johar`
ᱡᱚᱦᱟᱨ, `inj` ᱤᱧ, `disom` ᱫᱤᱥᱚᱢ, `do` ᱫᱚ, `santali` ᱥᱟᱱᱛᱟᱲᱤ, `menak'a` ᱢᱮᱱᱟᱜᱼᱟ), then a letter
converter: c = ᱪ, j = ᱡ, y = ᱭ, o = ᱚ (ō ô = ᱳ), ng = ᱝ (ᱝᱜ before a vowel), h after a stop = ᱷ;
k' c' t' p', and k c t p at the end of a word (a final stop of a Santali word is checked), are
ᱜ ᱡ ᱫ ᱵ, with ᱼ before a vowel; g j d b where ᱜ ᱡ ᱫ ᱵ would be read checked take ᱽ (`raj` ᱨᱟᱡᱽ).
`transliterate(..., "sat")` (no pack) and the `hinglish` option use it; a clause is rewritten only
when it has one of 17 distinctive listed words or a letter that only the Santali alphabet uses, so
English text is left alone, and English words stay in Latin letters (there is no Ol Chiki
respelling of English). `johar inj disom do santali kana` → ᱡᱚᱦᱟᱨ ᱤᱧ ᱫᱤᱥᱚᱢ ᱫᱚ ᱥᱟᱱᱛᱟᱲᱤ ᱠᱟᱱᱟ. Casual
romanisation does not mark ə, ɛ, ɔ against o, or the checked stops consistently, so the converter
guesses there; there is no romanised Santali test set, and this is not measured.

**Other scripts.** Santali is also written in Bengali, Odia, Devanagari and Latin script. uccharan
reads Santali only in Ol Chiki (and romanised as above): a Bengali, Odia or Devanagari word in a
`sat` request is read by that script's language (Bengali, Odia, Hindi), not as Santali. Those
spellings follow each script's own conventions and mark the checked stops and ə differently from
writer to writer, and all the text available for testing (IndicCorp v2, IndicGenBench, Santali
Wikipedia, Tatoeba) is in Ol Chiki.

Held-out text: 2,000 sentences of Santali from AI4Bharat's IndicCorp v2 (CC0; in Ol Chiki; lines
with wiki markup left out), and three more held-out sets, never used for the rules: the 1,012
FLORES-200 `devtest` sentences in Santali from Google's IndicGenBench (Flores-IN, CC BY-SA 4.0),
500 sentences from random articles of the Santali Wikipedia (sat.wikipedia.org, CC BY-SA 4.0;
none of them in the IndicCorp text) and 1,000 Tatoeba sentences (CC BY 2.0 FR). With no reference
reading they cannot give a phoneme error rate; `tools/eval/sat_check.py` measures what can be
measured without one:

| Held-out set | Ol Chiki words | read to Santali phonemes | marks not said (per 1,000 Ol Chiki characters) |
| --- | ---: | ---: | ---: |
| IndicCorp v2, 2,000 sentences | 25,262 | 100.00 % | 1.47 |
| IndicGenBench Flores-IN, 1,012 sentences | 23,935 | 100.00 % | 1.53 |
| Santali Wikipedia, 500 sentences | 7,197 | 100.00 % | 0.36 |
| Tatoeba, 1,000 sentences | 4,865 | 100.00 % | 0.29 |

"Read" means a non-empty pronunciation made only of the phonemes above; the marks not said are
mostly ᱹ after ᱤ or a consonant and ᱼ ᱽ after other letters, typing slips the rules leave out. This
shows the rules cover the text, not that the readings are right. That is what the hand-written
gold set checks ([tools/eval/gold/sat](../tools/eval/gold/sat): 164 words and 35 sentences, split
by a hash before the rules were run on it; words from the Ol Chiki descriptions, the Wikipedia
numerals, CLDR and IndicCorp v2; the first article of the Declaration as quoted in the Wikipedia
article and 33 IndicCorp v2 lines outside all the evaluation sets). Held-out half:

| Held-out | espeak-ng | uccharan (both modes) |
| --- | ---: | ---: |
| Santali words (100), exact | — (reads code points) | **100.0 %** |
| Santali sentences (16): PER / identical | — | **0.00 % / 100.0 %** |

Development half: 63 of 64 words (the loanword ᱟᱹᱵᱠᱷᱟᱡᱤᱭᱟᱹᱱ, read with a checked p̚ʔ before kʰ),
sentence PER 0.00 %. The perfect held-out score is not a measure of how Santali sounds: Ol Chiki
is a phonemic alphabet, the gold set was written by applying the published letter values by hand,
and the rules apply the same values, so the score shows that the rules implement the description
without slips. What the description leaves out (vowel harmony, dialect vowels, loanword stress
and voicing) is in neither. No Santali voice or speech recogniser has been tried.

Speed: there is no espeak-ng reading to time against. On the Windows 11 laptop of the § rows
(500 held-out IndicCorp v2 sentences, one thread, best of 5 rounds,
[`compare_sat_windows.json`](../tools/bench/results/compare_sat_windows.json)) uccharan takes
16.7 µs per sentence at the median (p99 38.4 µs), 0.72 million words per second; in the same run
Bodo took 20.4 µs (2.4× espeak-ng's speed) and Hindi 10.8 µs (1.8×).

**Manipuri** (`mni`, also `manipuri`, `meitei`, `meetei`, `mni-mtei`, `mni-beng`) is Meitei
(Meeteilon), a Tibeto-Burman language with two lexical tones, written in two scripts: **Meetei
Mayek** (U+ABC0–U+ABFF, extensions U+AAE0–U+AAFF), its own Brahmic-type script, official since the
2000s, and the **Bengali script**, long the usual one and still common. uccharan reads both.
espeak-ng 1.52.0 has no Meitei voice (its `bpy` voice is Bishnupriya Manipuri, an Indo-Aryan
language) and cannot read Meetei Mayek (it says each letter's code point), so **both modes give the
same reading** (`Lang::no_reference`) and the language-switch flag is `(mni)`. Its Bengali voice can
read Bengali-script Meitei, but as Bengali (inherent ɔ, Bengali vowels and finals, ৱ spelt out by
name): a compatible mode reproducing it would reproduce another language, so there is none; the gold
set below shows how far it is.

Meetei Mayek is read by `lang/mni.lang` (Brahmic engine, `block = abc0`):

- a consonant letter carries the inherent vowel ɐ (written ə in much recent work, said [ɐ]);
  ꯥ ꯤ ꯨ ꯦ ꯣ = a i u e o, and ꯩ ꯧ, /ɐj/ /ɐw/, are said [ej] [ow], written ei ou (ꯃꯤꯇꯩꯂꯣꯟ miteilon);
  ꯑ carries the vowel signs, ꯏ ꯎ are i u;
- the lonsum letters ꯛ ꯜ ꯝ ꯞ ꯟ ꯠ ꯡ write k l m p n t ŋ closing a syllable, ꯢ a closing i; apun iyek
  ꯭ kills a vowel inside a cluster (ꯀ꯭ꯂꯥꯁ klas) and is ignored after a lonsum letter; ꯪ (nung) is ŋ;
- the consonants ꯀ ꯈ ꯒ ꯘ ꯉ = k kʰ ɡ ɡʱ ŋ, ꯆ ꯖ ꯓ = tʃ dʒ dʒʱ, ꯇ ꯊ ꯗ ꯙ ꯅ = t tʰ d dʱ n, ꯄ ꯐ ꯕ ꯚ ꯃ
  = p pʰ b bʱ m, ꯌ ꯔ ꯂ ꯋ = j ɾ l w, ꯁ ꯍ = s h; the extension letters for Sanskrit and Pali sounds
  keep their Unicode values;
- ꯏ ꯎ ꯌ after a vowel sign and before a consonant or the end of a word close a diphthong (ꯂꯥꯏ lai,
  ꯆꯥꯎꯕ tʃaubɐ, ꯃꯈꯣꯌ mɐkʰoi), and ꯏ ꯎ right after a consonant letter make ꯩ ꯧ with its vowel (ꯄꯨꯔꯀꯏ
  puɾɐkei); elsewhere they are vowels (ꯃꯤꯑꯣꯏ mioi, ꯉꯥꯡꯏ ŋaŋi);
- a word-final consonant letter keeps ɐ after the consonants of the suffixes -bɐ -nɐ -pɐ -dɐ -ɡɐ -mɐ
  -tɐ -kɐ (ꯂꯩꯕ leibɐ, ꯑꯁꯤꯗ ɐsidɐ) and has none after the others, which end loanwords (ꯃꯅꯤꯄꯨꯔ
  mɐnipuɾ; Wiktionary has mɐnipuɾɐ for this one);
- no stress marks (`stress = none`): Meitei is a tone language, and the sources give no stress
  accent to mark. The tones (two, some say three) are written in neither script, so they are not
  read; lum iyek ꯬, a heavy-tone mark the proposal encodes but text rarely uses (76 times in
  IndicCorp v2), is skipped. The proposal also notes that modern spelling sometimes tells words apart
  by tone with or without ꯥ; uccharan reads ꯥ as a there.

Two things neither script writes are made explicit first (`mni::prepare`): a stem ending in a
consonant is often spelt without a lonsum letter or hasanta before a suffix (ꯃꯇꯃꯗꯥ, মতমদা
mɐtɐmdɐ, ꯇꯃꯅꯥ tɐmnɐ), so a k t p m n ŋ l letter without a vowel sign, after a vowel and before a
consonant that has one, closes the syllable (right to left; not after ꯑ: ꯑꯃꯁꯨꯡ ɐmɐsuŋ, and not at
the start of a number word after a ten: ꯇꯔꯥꯃꯔꯤ); and many writers spell the suffix vowel ɐ at the
end of a word with ꯥ or া (ꯂꯥꯎꯕꯥ, লৈবা), so after ꯅ, after ꯕ ꯗ ꯒ following a vowel or voiced
consonant, and after ꯄ ꯇ ꯀ following ꯛ ꯠ ꯞ (the suffixes alternate p t k / b d ɡ), a final ꯥ of a
longer word is ɐ (laubɐ, leibɐ), except in six listed words with a final a (ꯀꯅꯥ "who", ꯃꯄꯥ "father").
Both are guesses about morphology the spelling hides: ꯁꯅꯥꯃꯍꯤ (Sanamahi) is read with a closed
syllable it does not have.

**Bengali script.** Bengali-script Meitei is written in Meetei Mayek letter for letter
(`mni::bengali_to_meetei`) and then read the same way, so the two scripts give the same reading of
the same word (লৈবাক অমসুং = ꯂꯩꯕꯥꯛ ꯑꯃꯁꯨꯡ). The correspondences follow how Bengali-script Meitei is
spelt: a final consonant without a vowel sign closes the syllable (মতম mɐtɐm, থবক tʰɐbɐk; শহর gets ꯁꯍꯔ꯭
with apun iyek, as র has no lonsum form); hasanta before a consonant is a lonsum letter (মহাক্না
ꯃꯍꯥꯛꯅꯥ), except before র য ৱ, ব after a stop (খ্বাই kʰwai) and ল at the start of a word, which make a
cluster; শ ষ স are s, ছ is tʃ, the retroflex letters are the dental ones, ড় ঢ় are ɾ, য য় are j, ৱ is
w, ং is ŋ, ৎ is t; Bengali digits are digits. This is not how the Bengali or Assamese readers read
the script: only a request for `mni` goes this way, and Bengali and Assamese text read exactly as
before (byte-identical output on their 8,000 development and held-out sentences, both modes, three
profiles). A Bengali-script word in a request for another language is read as Bengali.

Sources: Michael Everson, *Proposal for encoding the Meitei Mayek script in the BMP of the UCS*
(ISO/IEC JTC1/SC2/WG2 N3206R2, Unicode L2/07-005R2, 2007) and the Irish and US national bodies'
*Proposed Encoding for Meetei Mayek Block* (N3473, L2/08-232, 2008) for the letters, the lonsum
letters, apun iyek and lum iyek; Shobhana L. Chelliah, *A Grammar of Meithei* (Mouton de Gruyter,
1997) and D. N. S. Bhat and M. S. Ningomba, *Manipuri Grammar* (LINCOM, 1997), as summarised in the
Wikipedia articles "Meitei language" and "Meitei script", for the phonemes, the [ɐ] and the
diphthongs, the tones and the voicing of suffixes; English Wiktionary's Manipuri entries for the
pronunciation of final letters. Not modelled: tone; the dissimilation of aspirates and the velar
deletion that Wikipedia describes (they are mostly written); a and ɐ in closed syllables where the
spelling does not show them (ꯂꯝꯕꯤ lambi); clusters in loanwords written without apun iyek (ꯙꯔꯃ,
Wiktionary dʱɐɾmɐ, is read dʱɐɾɐmɐ).

**Numbers.** Both modes, and normalise-only mode, read numbers written with ASCII, Meetei Mayek
(꯰–꯹) or Bengali digits in Meitei words, as Meetei Mayek text spells them (IndicCorp v2, whose number
articles spell out 1–999; the units, tens, 100 and 1000 as the Wikipedia article lists them): the
units ꯑꯃꯥ ꯑꯅꯤ ꯑꯍꯨꯝ ꯃꯔꯤ ꯃꯉꯥ ꯇꯔꯨꯛ ꯇꯔꯦꯠ ꯅꯤꯄꯥꯟ ꯃꯥꯄꯟ, ꯇꯔꯥ 10, ꯀꯨꯟ 20, ꯀꯨꯟꯊ꯭ꯔꯥ 30, ꯅꯤꯐꯨ 40, ꯌꯥꯡꯈꯩ 50,
ꯍꯨꯝꯐꯨ 60, ꯍꯨꯝꯐꯨꯇꯔꯥ 70, ꯃꯔꯤꯐꯨ 80, ꯃꯔꯤꯐꯨꯇꯔꯥ 90 (scores of twenty), a unit glued to its ten (ꯀꯨꯟꯃꯉꯥ 25,
1–3 as ꯃꯊꯣꯏ ꯅꯤꯊꯣꯏ ꯍꯨꯝꯊꯣꯏ: ꯀꯨꯟꯃꯊꯣꯏ 21; 11 and 13 as ꯇꯔꯥꯃꯥꯊꯣꯏ ꯇꯔꯥꯍꯨꯝꯗꯣꯏ), the hundreds ꯆꯥ- with
the unit (ꯆꯥꯝꯃꯥ 100, ꯆꯥꯅꯤ 200, ꯆꯥꯝꯉꯥ 500) and -ꯒ ꯁꯨꯞꯅ before the rest (ꯆꯥꯅꯤꯒ ꯁꯨꯞꯅ ꯑꯃꯥ 201); above,
the scale word before its count, as the text writes it (`scale-first`: ꯂꯤꯁꯤꯡ ꯑꯅꯤ 2000, ꯂꯥꯈ ꯇꯔꯥ,
ꯀ꯭ꯔꯣꯔ). Zero ꯐꯨꯟ (Wiktionary), point ꯄꯣꯏꯟꯇ and the rupee ꯂꯨꯄꯥ after the amount (Meitei text often
puts it first; uccharan does not); minus and per cent are the English loans ꯃꯥꯏꯅꯁ ꯄꯔꯁꯦꯟꯇ, as no
Meitei word was found in the sources; months as IndicCorp v2 spells them, in CLDR's day-month-year
order. In normalise-only mode, text written in Bengali script gets the same words in Bengali script
(`mni::meetei_to_bengali`: অমা 25 → অমা কুন্মঙা, as Bengali-script Meitei writes অমা অনি তরা লিশিং).
No ordinals or clock times.

**Romanised Meitei** (`eina nangbu nungsi`) is written in Meetei Mayek through the `hinglish` option
and `transliterate(..., "mni")` without a pack ([transliteration](transliteration.md#manipuri)).

Held-out text: 2,000 IndicCorp v2 sentences (CC0; Meetei Mayek; lines with wiki markup left out),
370 sentences from random articles of the Manipuri Wikipedia (mni.wikipedia.org, CC BY-SA 4.0, in
Meetei Mayek; none in the IndicCorp text; the 300 random articles the builder fetches gave 370
sentences), and, in Bengali script, the 1,012 FLORES-200 `devtest` sentences of IndicGenBench
(Flores-IN, CC BY-SA 4.0), whose `dev` split is the Bengali-script development set. FLORES+ also has
Manipuri in both scripts (`mni_Beng`, `mni_Mtei`) but is gated; Tatoeba has eleven Manipuri
sentences (used in the gold set). With no reference reading, `tools/eval/mni_check.py` checks
coverage: every word of every set is read (100.00 %), and 71.4 % of the Bengali-script word tokens
of the held-out IndicGenBench set are read the same as a Meetei Mayek word that occurs in IndicCorp
v2. The gold set ([tools/eval/gold/mni](../tools/eval/gold/mni)): Wiktionary pronunciations for
375 Meetei Mayek words and 150 of their Bengali-script spellings, 36 numerals, 33 sentences
transcribed by hand; held-out half:

| Held-out | espeak-ng `bn` | uccharan (both modes) |
| --- | ---: | ---: |
| Meetei Mayek words (193), exact | — (reads code points) | **92.2 %** |
| Bengali-script words (83), exact | 28.9 % | **95.2 %** |
| Meetei Mayek sentences (10): PER | — | **1.25 %** |
| Bengali-script sentences (9): PER | 23.32 % | **0.52 %** |

Details and the development half in [evaluation.md](evaluation.md). No Meitei voice or speech
recogniser has been tried.

Speed: there is no espeak-ng reading to time against. On the Windows 11 laptop of the § rows (500
held-out IndicCorp v2 sentences, Meetei Mayek, one thread, best of 5 rounds,
[`compare_mni_windows.json`](../tools/bench/results/compare_mni_windows.json)) uccharan takes 14.2 µs
per sentence at the median (p99 44.9 µs), 0.55 million words per second; in the same run Bodo took
20.3 µs (2.4× espeak-ng's speed) and Hindi 11.1 µs (1.8×).

**Kashmiri** (`ks`, also `kashmiri`, `koshur`, `kas`, `ks-arab`, `ks-deva`) is written mainly in
the **Perso-Arabic script**, in the official orthography of the Jammu and Kashmir Academy of Art,
Culture and Languages, which, unlike Urdu's, writes nearly every vowel, and also in **Devanagari**
(the Kashmiri Devanagari proposals of 2002 and 2009, with signs Unicode added for it). uccharan reads
both. espeak-ng 1.52.0 has no Kashmiri voice, and its Urdu and Hindi voices read Kashmiri as Urdu
and Hindi (the Urdu voice names the Kashmiri vowel marks as letters), so there is no reference
reading to be compatible with: **both modes give the same reading** (`Lang::no_reference`) and the
language-switch flag is `(ks)`.

The Perso-Arabic orthography (the vowel and consonant tables of the Wikipedia article "Kashmiri
language", after the Kashmiri dictionary of the J&K Academy): َ ِ ُ for a i u, ٔ (hamza above) for
ə, ٕ (hamza below) for ɨ, ٟ for ɨː; ا for aː (آ at the start), ٲ for əː; وٗ for uː, و for oː, ۆ (or
وٚ) for o, ۄ for ɔ, ۄا for ɔː; یٖ for iː inside a word and ی at its end, ی for eː inside a word and ے
at its end, یٚ ےٚ ێ for e; a vowel at the start of a word sits on alif (اَ اِ اُ أ إ ٳ آ ٲ, اوٗ او اۆ
اۄ, ایٖ ای ایٚ اے); ؠ marks a palatalised consonant, ʲ at the end of a word (ہوٗنؠ huːnʲ) and ʲa inside
it (لؠوان lʲaʋaːn), as does اؠ at the start (ʲa); ٛ on ر ی و marks the second consonant of a cluster
(درٛۆگ droɡ; یٛ after a consonant is ʲ: بیٛور bʲoːr), on ن the nasal of the vowel before it; ں is a
nasal; ھ after a consonant aspirates it (pʰ tʰ ʈʰ tʃʰ tsʰ kʰ); ژ is ts; ث ص are s, ذ ز ض ظ z, ط t,
ح h; ع is silent (a vowel on it is said, after a consonant it is aː). The language file
(`lang/ks.lang`, `block = 0600`) does not read the letters directly: `ks::explicit` first writes
each vowel as one sign or vowel letter, so that every consonant is followed by its vowel sign or a
virama. What the tables leave open was settled from the development half of the Wiktionary gold set
and the IndicCorp v2 development sentences:

- a consonant without a vowel mark, in a word that writes its vowel marks, has no vowel (پَمپوش
  pampoːʃ, لۄکچار lɔktʃaːr); a word that writes none (names, loanwords, casual text: کربلا, شہر) is
  read with the inherent a and the Urdu-type deletion of the Hindi engine, ی inside it being eː in
  the first syllable and iː after it, as in Urdu; a marked word that leaves out a vowel the reader
  supplies gets a: before a second consonant at its start (ہنزِ hanzi, not before r y w), before ن
  with ٛ (منٛز manz), and when it would have no vowel at all (پرٛتھ pratʰ);
- a word-final ہ after a vowel mark carries it and is silent (سُہ su, تہٕ tɨ, یہِ ji, زِنٛدَہ zinda),
  as the orthography writes final vowels and as Kashmiri Wikipedia uses it; after a vowel letter it
  is h (داہ daːh, دۄہ dɔh); after a consonant without a mark it is a (اَداکارہ adaːkaːra); ہہ is h
  (بَہہ bah); the numbers ten and twenty to thirty keep h after the mark (دٔہ dəh, وُہ wuh, پٕنٛژٕہ
  pɨntsɨh, ترٕٛہ trɨh), as Wiktionary has them;
- ن with ٛ: after a long vowel a nasal vowel (پانٛژھ pãːtsʰ, سونٛتھ sõːtʰ), after a short one a nasal
  consonant before t d ts tʃ dʒ s z ʃ (اَنٛدَر andar, مَنٛز manz) and a nasal vowel before the others
  (زَنٛگ zãɡ, بۄنٛوار bɔ̃ʋaːr). Wiktionary has both readings for several of these words (أنٛز ə̃z,
  أنٛزرَن ənzran; اَنٛگریٖزی aŋɡriːziː and ãɡriːziː); the rule follows its majority;
- writing habits: zabar before alif (آسَان) and zer before ye (آبأدِی) are aː and iː, أ after a
  consonant is ٲ, ۅ is ۄ, ۍ is ؠ, Arabic kaf, ye and he are the Kashmiri letters; و and ی after a
  vowel are consonants (نَو naw, آے aːj), و between a consonant and a vowel too (تَجویٖز tadʒʋiːz);
- stress (not written): on the leftmost non-final syllable with a long vowel, else the leftmost
  non-final closed syllable, else the first (new option `stress = left-heavy`; Morén 2000, "The
  puzzle of Kashmiri stress", *Phonology* 17); the gold sets ignore stress.

Twenty frequent function words that Kashmiri Wikipedia text also writes without their marks are read
as their marked spelling (`ks::UNMARKED`: چھ as چھِ, its commoner marked form, تہ as تہٕ, منز as
مَنٛز). Not modelled: the alternations of the morphology (vowel lowering before the plural, the
palatalisation and affrication before -i), which the orthography writes; words spelled with some
vowel marks left out where none of the rules above applies (کأشر is read kəːʃr);
the free variants x ~ kʰ, q ~ k, f ~ pʰ, ɣ ~ ɡ of loanwords are read as written.

**Devanagari.** Kashmiri Devanagari is written in Perso-Arabic script (`ks::devanagari_to_arabic`)
and then read the same way, so the same word reads the same in both scripts (कॉशुर = کٲشُر kəːʃur,
सबॖज़ = سَبٕز sabɨz). Both proposals are taken: ॅ ऺ (ॲ ॳ) for ə, ॉ ऻ (ऑ ॴ) for əː, ॖ ॗ (ॶ ॷ) for ɨ ɨː,
ॆ (ऎ ऄ) for e, ॊ (ऒ) for o, ॏ (ॵ) for ɔ, ौ for ɔː, ्य after a consonant for palatalisation (आशन्य
aːʃanʲ), ्व with the inherent vowel for ɔ (श्वंग ʃɔ̃ɡ, as in the 2002 proposal), च़ छ़ for ts tsʰ, ज़
for z; a consonant without a sign keeps the inherent a except at the end of a word and in V C _ C V
(Hindi-type deletion, right to left: मासटर maːsʈar, पदमान padmaːn). Wiktionary's Devanagari
spellings are not all of one system (some write ॊ for ɔ and ॉ for ə), which is most of the
Devanagari errors below. Only a request for `ks` goes this way: Devanagari text in a request for
Hindi or any other language, and Urdu and Sindhi text, read exactly as before (byte-identical output
on all their sentence sets, both modes, three profiles, and romanised input).

Sources: the Wikipedia article "Kashmiri language" (CC BY-SA 4.0; the phonemes after Koul and Wali
2006, the Perso-Arabic, Devanagari and Sharada tables after the J&K Academy's Kashmiri dictionary and
the 2002 and 2009 Devanagari proposals); Unicode's Arabic and Devanagari charts for the Kashmiri
letters and marks (U+0620, U+0672, U+0673, U+065A–U+065F, U+06C4, U+06C6, U+06CE; U+093A, U+093B,
U+094F, U+0956, U+0957, U+0973–U+0977); English Wiktionary's Kashmiri entries (CC BY-SA 4.0) for what
the tables leave open; Morén (2000) for stress.

**Numbers.** Both modes, and normalise-only mode, read numbers written with ASCII, Extended
Arabic-Indic (۰–۹), Arabic-Indic or Devanagari digits in Kashmiri words, as Wiktionary's Kashmiri
cardinal numbers spell them: the 100 words 0–99 (اَکھ زٕ ترٛےٚ ژور پانٛژھ, داہ 10, وُہ 20, پٕنٛژٕہ 25,
ترٕٛہ 30, پَنٛژاہ 50, نَمہٕ نَمَتھ 99), the hundreds as a count and ہَتھ (زٕ ہَتھ 200) with شَتھ after 8 and 9
(ٲٹھ شَتھ, نَو شَتھ), اَکھ ساس 1000 and زٕ ساس 2000, لَچھ, کَرور (Indian grouping). The rupee is CLDR's
رۄپَے after the amount, per cent فیصَد as Kashmiri Wikipedia writes it, the decimal point the English
word (پۄیِنٹ, as Bodo, Santali and Manipuri do; no Kashmiri word for it is in these sources); dates
with CLDR's month names (`common/main/ks.xml`, with the vowel marks it leaves out added: اَگَست,
سَتَمبَر) in day-month-year order (15/08/2024 پَنٛداہ اَگَست زٕ ساس ژۆوُہ). In normalise-only mode, text
written in Devanagari gets the same words in Devanagari (`ks::arabic_to_devanagari`, 2009 signs:
कॉशुर 25 → कॉशुर पॖंच़ॖह). No ordinals, clock times or minus.

**Romanised Kashmiri** (`koshur chhu akh zabaan`) is written in Perso-Arabic script through the
`hinglish` option and `transliterate(..., "ks")` without a pack
([transliteration](transliteration.md#kashmiri)).

Held-out text: 1,678 IndicCorp v2 sentences (AI4Bharat, CC0; the `ks.txt` file is Perso-Arabic
Kashmiri Wikipedia-like text; lines with Urdu function words or wiki markup left out; all the
held-out half of the hash, 3,409 usable sentences in all) and 500 sentences from random articles of
the Kashmiri Wikipedia (ks.wikipedia.org, CC BY-SA 4.0, none in the IndicCorp text). FLORES+ has
Kashmiri in both scripts (`kas_Arab`, `kas_Deva`) but is gated, IndicGenBench has no Kashmiri, and
Tatoeba has fewer than 50 Kashmiri sentences, so there is no Devanagari sentence set. With no
reference reading, `tools/eval/ks_check.py` checks coverage: every word of every set is read to a
pronunciation with a vowel, made of Kashmiri phonemes (100.00 %; 75 % of the IndicCorp words and
57 % of the Wikipedia words are written with vowel marks). The gold set
([tools/eval/gold/ks](../tools/eval/gold/ks)): Wiktionary pronunciations for 902 Perso-Arabic words,
370 Devanagari spellings of Wiktionary entries and 72 numerals, and 42 sentences transcribed by hand
(32 IndicCorp v2 lines outside the sentence sets and 10 of them written in Devanagari); held-out half:

| Held-out | espeak-ng `ur` / `hi` (other languages) | uccharan (both modes) |
| --- | ---: | ---: |
| Perso-Arabic words (455), exact | 27.9 % (`ur`) | **95.8 %** |
| Devanagari words (190), exact | 30.5 % (`hi`) | **92.6 %** |
| Numerals (37), exact | 24.3 % (`ur`) | **100.0 %** |
| Perso-Arabic sentences (12): PER | 289.7 % (`ur`) | **0.18 %** |
| Devanagari sentences (6): PER | 182.2 % (`hi`) | **0.00 %** |

Details and the development half in [evaluation.md](evaluation.md). No Kashmiri voice or speech
recogniser has been tried.

Speed: there is no espeak-ng reading to time against. On the Windows 11 laptop of the § rows (500
held-out IndicCorp v2 sentences, one thread, best of 5 rounds,
[`compare_ks_windows.json`](../tools/bench/results/compare_ks_windows.json)) uccharan takes 15.0 µs
per sentence at the median (p99 47.1 µs), 0.68 million words per second; in the same run Bodo took
20.1 µs (2.4× espeak-ng's speed) and Hindi 10.9 µs (1.8×).

**German, Dutch and French** (`de`, `nl`, `fr`) run on the same Latin-script engine as Spanish,
each with letter rules and a **word table** (`de.ucd` 16 k entries, 373 KB; `nl.ucd` 12 k, 242 KB;
`fr.ucd` 12 k, 181 KB; compiled in by the `embed-de`, `embed-nl` and `embed-fr` features, fetched
on demand in the browser). The tables were made by running espeak-ng 1.52.0 over the words of
Tatoeba and Leipzig Corpora Collection sentences (139 k German, 80 k Dutch and 100 k French
words), alone and in running text, so they also hold what a word does inside a clause: German
and Dutch words that lose their stress there, French liaison consonants (`les amis` → `le-z amˈi`,
`les livres` → `le- lˈivʁ`). Each table also carries a small **letter-to-sound model** trained on
the whole word list (back-off tables over letter contexts, with the stress placed by the
language's own stress rule); it reads the words the table does not list, and the table keeps only
the words that the model and the rules get wrong. Held-out sentences are FLORES-200, not part of
those word lists; the rows above count every word, and words outside the word lists are wrong far
more often (German 47 % of 811 such words, Dutch 55 % of 803, French 32 % of 330, mostly the
stress of long compounds and names) than listed words (German 0.1 %, Dutch 1.8 %, French 1.6 %).
Numbers follow each voice: German units before tens (`ˈaɪn ʊnttsvˈantsɪç`), Dutch one-word tens
and years counted in hundreds, French one-word readings stressed on the last word.

**Italian, Portuguese (Brazil and Portugal), Polish, Turkish, Czech, Swedish, Catalan, Romanian,
Hungarian, Finnish, Norwegian Bokmål and Danish** are built the same way: a word table with a
letter-to-sound model and its exceptions (feature `embed-<tag>`, 46 KB to 660 KB each), number words
and letter names with the voice's readings, a list of words without stress inside a clause, and
rules for what happens between words: Portuguese final s, r and unstressed vowels before the next
word (`os amigos` → `ʊz ˌæmˈiɡʊs`; not before digits or h), Polish and Czech voicing of a final
consonant before the next word's first, Czech prepositions said as one word with the next
(`na stole` → `nˈastole`), Catalan spirants, voiced finals and nasal place, Finnish final n. Their
letter rules are short and only read words when the table is not loaded. Words outside the word
lists: Italian 31.6 % wrong, Brazilian Portuguese 41.0 %, European Portuguese 49.0 %, Polish 29.8 %,
Turkish 22.0 %, Czech 9.2 %, Swedish 32.3 %, Catalan 40.3 %, Romanian 48.2 %, Hungarian 2.0 %,
Finnish 24.2 %, Norwegian 15.3 %, Danish 68.1 %. Hungarian has, besides, a list of 2.4 k
words that carry only secondary stress at the end of a clause (`város`, `volt`, `is`), as the voice
reads them, and number words with one stress per group of three digits. Roman numerals and
capitals follow each voice in compatible mode: cardinals in Spanish, Portuguese, Catalan, Czech
and Romanian, "römisch vierzehn" in German, "quatorze romain" in French, ordinals in Italian and
Danish, and letters in Dutch, Polish, Turkish, Swedish, Hungarian, Finnish and Norwegian; improved
mode reads the numeral as a number in every language (an ordinal in Italian and Danish). Capitals
of two or three letters are spelled, longer ones with a vowel are read as a word. Known gaps:
Danish stress of unlisted words, Roman numerals above 49 outside Portuguese.

**Greek** (`el`, also `el-gr`, `ell`, `gre`; Modern Greek in the monotonic Greek alphabet) runs on
the Latin-script engine with the new script `Greek`, from letter rules alone, written from Arvaniti
(2007, "Greek phonetics: the state of the art"), Holton, Mackridge, Philippaki-Warburton and
Spyropoulos (2012, *Greek: A Comprehensive Grammar*, ch. 1 and 4) and the Wikipedia pages
"Help:IPA/Greek" and "Modern Greek phonology"; espeak-ng was only run on the development sentences
to compare. Stress is where the tonos is written (a word in capitals without one: the
penultimate), with the voice's secondary stresses on alternate syllables; digraphs αι ει οι υι ου,
αυ ευ ηυ as av/af, ev/ef, iv/if by the next sound, μπ ντ γκ as b d ɡ (ŋɡ inside a word), τσ τζ, a
diaeresis or a tonos on the first vowel keeping two vowels apart (ευρωπαϊκή, τσάι), final ς; κ γ χ
are palatal (c j ç) before a front vowel and γι κι χι before a vowel are one palatal sound.
Synizesis is lexical in Greek; the rules make it where it is regular: after γ κ χ, in -εια and
-ειο (διάρκεια ðiˈarca), in μια, πιο, πια, after λ ν σ δ after the stress (χρόνια xrˈoɲa) and
after λ ν σ π before a stressed vowel (χιλιάδες çiʎˈaðes); improved mode also makes it before the
stressed vowel of the last syllable after any consonant (παιδιά peðʝˈa, καρδιά) and after t and p
after the stress (σπίτια spˈitça). Across words inside a clause: s is voiced before a voiced
consonant (της μητέρας), a final n takes the place of a following p t k and voices it (στην Πάτρα
stim bˈatra), an unstressed final a is dropped before another a (να αλλάξει n alˈaksi), as the
voice does. Improved mode writes the palatal fricative ʝ (the voice writes j), ɟ for γκ before a
front vowel, z for s before a voiced consonant inside a word (κόσμος kˈozmos), one s for σσ, και
as ce, and reads capitals with a vowel as a word (ΗΠΑ ˈipa; the voice spells them). Numbers follow
the voice's own number words (σαράντα πέντε as one word sarˌandapˈente, -κόσια with ʂ, έντεκα
ˈenðeka), with the counts before χιλιάδες in the feminine (τρεις χιλιάδες, διακόσιες χιλιάδες,
είκοσι μία χιλιάδες) and neuter elsewhere; ordinals 1ος 1η 1ο, the decimal comma, € $ £, dates
with the month in the genitive and clock times in improved and normalise-only mode, and common
abbreviations in full (κ.λπ., π.χ., δηλ.; see [normalize.md](normalize.md)). Polytonic letters are
read as their monotonic forms, and letters typed as a base letter with a combining accent are
composed first (this also helps Vietnamese and every Latin-script language). Latin-script words in
Greek text are read by English, as the voice switches to English for them.

Held-out text: the 1,012 FLORES-200 devtest sentences; PER 0.99 % (0.83 % without stress, 0.78 %
on the 808 sentences without digits, 58.8 % identical sentences; development set 1.09 %). What is
left: the voice's lexical synizesis (it says ίδια ˈiðja but ίδιο ˈiðiˌo, νησιά nisjˈa but παιδιά
pˌeðiˈa), its diphthongs in προηγούμενη and βοηθώ, English words, ό,τι read letter by letter, and
the voice's dictionary readings of a few words. Improved mode on a hand-written gold set
([tools/eval/gold/improved/el_test.tsv](../tools/eval/gold/improved/el_test.tsv), 40 words, scored
once): 95.0 % against 85.0 % for the reference (failures: ποιος with synizesis of οι, γυμνάσιο
without it). Voices trained on espeak-ng `el` output: Piper `el_GR-rapunzelina-low` (the 130-symbol
map), `el_GR-rapunzelina-medium` and `el_GR-joy-medium`; every symbol uccharan writes for Greek is
in their maps (the cedilla of ç after NFD decomposition only in the two medium voices', as with
espeak-ng's own output).

**Indonesian** (`id`, also `id-id`, `ind`, `indonesian`) is written in a near-phonemic Latin
spelling, so its letter rules are short (`crates/uccharan/lang/id.lang`, written from Soderberg &
Olson 2008, "Indonesian", *JIPA* 38(2), Sneddon et al. 2010 and Cohn 1989; not from espeak-ng).
What the spelling leaves open is the e: the schwa (pepet, *besar*) and the mid vowel é (taling,
*meja*) are both written e. **Improved mode** reads e as ə and takes é from a word list written
for uccharan (`crates/uccharan/lang/id-ms-words.lang`, about 250 words and their forms with the
prefixes and suffixes listed in the language file: *mejanya*, *kedesaan*), plus é in a last
syllable closed by k, h, t, s, l, p or ng (*pendek*, *oleh*, *karet*, *model*) and in a final open
syllable (*sore*, *tempe*). Stress falls on the penult, on the last syllable when the penult has
ə (*besar* bəsˈar, *bekerja* bəkərdʒˈa); final k and k before a consonant are ʔ (*bapak*
bˈapaʔ); ai and au are diphthongs at the end of a word only (*pantai*, but *baik*, *laut*).
**Compatible mode** follows the Piper voice `id_ID-news_tts-medium`, trained on espeak-ng's `id`
voice: e is ɛ when stressed (primary or secondary) and ə when not, the e of a prefix-like first
syllable is an unstressed ə (*mereka*, *pengetahuan*), sy is ç, ai is a diphthong before a
consonant (*lain*), o before r is ɔ, and a schwa in the penult gives the stress to the syllable
before (*dikenal* dˈikənal) or after (*telah* təlˈah), as the voice does; a short
`[respell.compat]` list holds frequent words whose first e the voice says as ə (*telah*,
*perang*, *kenal*) and the numerals *empat* and *enam* (ˈəmpat). Pre-1972 spellings in names (dj,
tj, sj, oe) are read as their modern letters. Numbers: *satu … sembilan*, *sepuluh*, *sebelas*,
*dua belas*, *dua puluh*, *seratus*, *seribu*, *sejuta*, *semiliar*, *triliun*; the comma is
the decimal sign and the full stop groups thousands. Improved mode and normalise-only mode read
**Rp** before an amount (also *Rp15.000,-*) as *… rupiah* after it, ordinals with **ke-**
(*ke-3* ketiga, *ke-21* kedua puluh satu, *ke-1* pertama), clock times with a colon or a full stop
(*pukul 10.30* sepuluh tiga puluh), dates with CLDR month names, and abbreviations of the
language (*dll.* dan lain-lain, *Jl.* Jalan, *km* kilometer; the full stop of a listed
abbreviation does not end the sentence). Held-out FLORES-200: PER 0.83 %, 0.55 % without the
sentences with digits; most of what remains is stress and e quality in words the voice knows
from its own list (*orang* ˈoraŋ beside ˈɔraŋ, *persen*), symbols the voice names (*/* garis
miring) and English words. Improved mode: 30 of 30 hand-written test words (the reference voice
6 of 30; `tools/eval/gold/improved/id_test.tsv`). Normalise-only mode: 19 of 19 held-out rows of
`tools/eval/gold/norm/id.tsv`.

**Malay** (`ms`, also `ms-my`, `msa`, `zsm`, `may`, `malay`; standard Malaysian Malay) shares
Indonesian's spelling, most of its rules and the é word list (`crates/uccharan/lang/ms.lang` and
`id-ms-words.lang`; written from Clynes & Deterding 2011, "Standard Malay (Brunei)", *JIPA* 41(2),
Asmah Haji Omar 2008 and the Wikipedia pages "Malay phonology" and "Help:IPA/Malay"; not from
espeak-ng). What differs is kept in the Malay file: the common Malaysian pronunciation says a
word-final a as ə (*saya* sˈajə, *kereta*) and i and u in a closed last syllable as e and o
(*pukul* pˈukol, *kecil* kətʃˈel, *duit*); final k is ʔ in both modes; *rendah* has the schwa where
Indonesian has é (that word is in `id.lang`, not in the shared list); numbers say *lapan* (8),
*kosong* (0), *bilion* and *trilion*; the decimal sign is the full stop and the comma groups
thousands (*3.5* tiga perpuluhan lima, *2,400* dua ribu empat ratus), *peratus* for %, **RM**
before an amount as *… ringgit* after it, with *sen* for the cents (*RM12.50* dua belas ringgit
lima puluh sen); month names *Mac*, *Jun*, *Julai*, *Ogos*, *Disember*; letter names as in English
(*DPR* di pi ar), as the reference voice says them; abbreviations *En.* Encik, *Pn.* Puan, *Sdn.
Bhd.*, *dll.*, *yg*, *dgn*. **Compatible mode** follows espeak-ng's `ms` voice: e is a schwa that
takes stress like any vowel (*besar* bˈəsar), the a of a stem before -kan, -lah, -nya and -pun is ə
(*digunakan* dˌiɡunˈəkan, *adalah* adˌəlah), r after e and before a consonant is ɾr (*pertama*,
not in ber-), o before r is ɔ. Two decisions keep the meaning right where the voice gets it wrong:
the voice reads a comma between digits as the decimal sign (*2,400* "dua perpuluhan empat kosong
kosong") where Malaysian text writes thousands so, and uccharan reads *dua ribu empat ratus* in
both modes; this is most of the gap with digits (5.9 % on held-out sentences with digits, 2.1 %
without). The rest: words the voice reads as English (*internet*, *media*, *New Zealand*), its
own exceptions (*orang* ˈoraŋ, *kebanyakan*, *sebahagian*), and its ɾr, which it uses in only
some words. No open voice is trained on espeak-ng's Malay (none in Piper's voice list; bolo has
none), so compatible mode has no voice to serve yet. Improved mode: stress on the last syllable
when the penult has ə; 30 of 30 hand-written test words (`tools/eval/gold/improved/ms_test.tsv`;
the reference 17 of 30). Normalise-only mode: 15 of 15 held-out rows of `tools/eval/gold/norm/ms.tsv`.

**Russian** (`ru`, also `rus`, `ru-ru`; espeak voice `ru`) is read by the alphabetic engine with a
reader of its own (`crates/uccharan/src/cyr.rs`, option `reader = ru`), because the stress is not
written and decides the vowels. The stress comes, in order, from a stress mark in the text
(`моло́ко`) or a ё, the language file's list of 1.4 k frequent words (`[stress]`, which writes out the 0.7 k the later steps would stress otherwise; written for this
project, with respellings such as что = што, конечно = конешно, used also when the word has its stress marked, and names written with a capital:
`Тому` the dative of Tom, against `тому` in `тому назад`), the optional stress pack, endings that
fix the stress (`-ация`, `-ение`, `-ировать`; inflectional endings leave it on the stem), and a
default. The pack (`uccharan.load_pack("stress-ru")`, `loadStress("ru")` in JavaScript, `--pack
stress-ru.ucd` on the command line; 2.7 MB) holds the stressed vowel of 929 k word forms from
English Wiktionary's inflection tables and restores ё where the text writes е (`еще` → ещё). It is
CC BY-SA 4.0, so it is not part of the Apache-2.0 packages and is never fetched by itself. The
letters are then read with аканье and иканье (unstressed о а [ɐ] before the stress and at the
start of a word, [ə] elsewhere; е я [ɪ]), ж ш ц always hard and ч щ always soft, palatalisation
before е ё и ю я and ь, final devoicing, voicing assimilation inside the word and, in improved
mode, from a clitic to the next word (`из дома` [ɪz], `к другу` [ɡ]), soft assimilation (`здесь`
[zʲdʲ]), the simplified clusters (`солнце`, `здравствуйте`, `праздник`, `счастье`), г as [v] in
-ого/-его (not in `много`, `дорого`), -тся/-ться as [tsə], and г before к as [x] (`легко`).
Compatible mode prints this in the symbols of espeak-ng 1.52's Russian voice (ɭ for hard л, ʃ ʒ,
tʃʲ, ɕ, y for ы, ʌ for unstressed о, its ɑ for stressed а, its reduced clitics). Improved mode uses
the IPA of the descriptions (ɫ, ʂ ʐ, tɕ, ɕː, ɨ, ɐ ə ɪ ʊ) and leaves more function words without
stress. Numbers follow Unicode CLDR's rules for Russian (`lang/numbers/ord-ru.txt`): gender and
case of тысяча and миллион (две тысячи, двадцать одна тысяча), ordinals written with a hyphen
(`1-й`, `21-го`), dates (`5 мая 2024 года` пятое мая две тысячи двадцать четвёртого года; a
number before a month name or before года, году, год is an ordinal), clock times, `₽ ₴ $ € £ ¥ ₹
¢` with the noun agreeing with the amount (21 рубль, 3 рубля, 5 рублей), decimals with a comma
(три запятая пять), and abbreviations (`т. е.`, `и т. д.`, `т. п.`, `руб.`, `тыс.`, `млн`, …) in
improved and normalise-only mode. Known gaps: without the pack about one word in seven differs
from espeak-ng (mostly stress of words outside the list); homographs (за́мок, замо́к) take the
more frequent reading; loanwords with a hard consonant before е (`кафе`, `компьютер`) are read
soft; espeak-ng's own stresses and secondary stresses are not copied.

**Swahili** (`sw`, also `sw-ke`, `sw-tz`, `sw-cd`, `swa`, `swh`, `swahili`, `kiswahili`) has a
phonemic spelling (`crates/uccharan/lang/sw.lang`, written from the Wikipedia pages "Swahili
phonology" and "Help:IPA/Swahili", Polomé 1967 and Mohammed 2001; not from espeak-ng): five vowels,
ch sh ny ng' dh th gh kh as tʃ ʃ ɲ ŋ ð θ ɣ x, ng as ŋɡ, j as ɟ (as the reference voice writes it),
the prenasalised stops mb nd nj nz, and stress on the penult, where a syllabic nasal counts as a
syllable (*mtu* ˈm̩tu, *nchi* ˈn̩tʃi). Compatible mode, as the Piper voice `sw_CD-lanfrica-medium`
(espeak-ng voice `sw`) was trained: an initial m before a consonant is syllabic only when one vowel
follows (*mtu*, *mji*, not *mtoto*), w after ny and nj is u (*kunywa*), function words unstressed
(*ya*, *na*, *wa*, *kwa*, *ni*) or with secondary stress (*katika*, *kama*, *ili*), and number words
joined as the voice says them (*ishirini na tano* as one word). Improved mode makes every initial m
before a consonant other than b and w syllabic (*mtoto* m̩tˈoto, *mzee*, *mvua*; *mbwa* ˈm̩bwa).
Numbers are the counting forms with the scale word first (*mia mbili*, *elfu tatu*, *milioni
nne*), *na* before the units (*mia moja na moja*, *ishirini na tano*), *nukta* for the decimal
point, *asilimia* before the number for %; the shilling written KSh, TSh, USh or Sh before the
amount stays before it (*KSh 1,500* shilingi elfu moja mia tano), as do units (*5 km* kilomita
tano); clock times written with a colon are said in Swahili time, the hour counted from six
o'clock (*9:30* saa tatu na nusu, *7:15* saa moja na robo, *14:00* saa nane); dates as *tarehe
kumi na saba Agosti …*; *n.k.* na kadhalika, *k.m.* kwa mfano, *Bw.*, *Bi.*, *Dkt.* Decisions:
10,000 is *elfu kumi* and a million *milioni moja* (the reference says *kumi elfu* and *laki
moja*, the latter a hundred thousand); numbers do not agree with the noun class (*watu wawili* is
read from *watu 2* as *watu mbili*); a minus sign is said (*hasi*) in improved mode only, as the
reference voice leaves it out.
Held-out FLORES-200: PER 0.79 %, 0.34 % without digits (most of the rest: the number readings
above and the reference's English words). Improved mode: 30 of 30 hand-written test words (the
reference 29 of 30). Normalise-only mode: 15 of 17 held-out rows of `tools/eval/gold/norm/sw.tsv`
(*Sh. 200*, whose full stop ends the sentence before the amount, and *-5*, which the compatible
normalise-only reading leaves without its minus).

**Icelandic** (`is`, also `is-is`, `isl`, `ice`, `icelandic`; espeak voice `is`, as the Piper voices
`is_IS-bui-medium` (in bolo), `-salka-`, `-steinn-` and `-ugla-medium` were trained) is read by
letter rules (`crates/uccharan/lang/is.lang`, written from the Wikipedia pages "Icelandic
phonology", "Icelandic orthography" and "Help:IPA/Icelandic", Árnason 2011 and Einarsson 1945; not
from espeak-ng): stress on the first syllable, its vowel long before at most one consonant (or
before p t k s + j v r, or another vowel); á aʊ, é jɛ, í ý i, ó oʊ, ú u, æ aɪ, au øy, ei ey eɪ,
u ʏ (written y, as the voices write it), the vowels before ng and nk (*ganga* ɡˈaʊŋɡa, *lengur*);
p t k aspirated only at the start of a word (b d ɡ elsewhere), preaspiration of pp tt kk and of p
t k before l m n (*ekki* ˈɛhɟɪ, *vatn*), ll as tl or dl, nn after a long vowel or diphthong as dn
(*einn* ˈeɪdn), rn as rdn, voiceless sonorants before p t k and a final l (*til* tˈɪːl#, *fólk*;
the reference writes # after them, improved mode l̥ n̥ m̥ r̥), hv kʋ, hj ç, hl hn hr, k and g
palatal before a front vowel (*kemur* cˈɛːmyr, *geta*), f ʋ between vowels and b before l and n,
g ɣ between vowels and x at the end, the long -leg- (*líklega*), and secondary stress on the third
syllable, diphthongs counted once. Compatible mode keeps the reference's epenthetic ə before r
after a consonant (*frá* fərˈaʊː) and ɾr between vowels; improved mode leaves both out. Numbers:
compatible mode as the voice (masculine counting forms, *eitt hundrað*, *tvö þúsund*, *ein
milljón*, tens and units joined by *og*); improved and normalise-only mode by rules written after
CLDR's with its errors corrected (*sjö*, *milljón*, *hundruð*, og only before the last element:
*124* eitt hundrað tuttugu og fjórir, *1200* eitt þúsund og tvö hundruð), ordinals written for
uccharan with a full stop (*3. maí* þriðji maí), dates in CLDR's order with the year in the
neuter, krónur (`kr`, `ISK`), evrur, dollarar and pund in the amount's form and gender (*1 kr.* ein
króna, *21 €* tuttugu og ein evra). Held-out FLORES-200: PER 2.46 %, 1.73 % without digits; most of
the rest is the reference's long vowels and voiceless marks in compounds (*jafnvel*
jˈabhn#ʋɛːl#). Improved mode: 28 of 30 hand-written test words (the reference 20 of 30).

**Estonian** (`et`, also `et-ee`, `est`, `ekk`, `estonian`; espeak voice `et`, as the Piper voice
`et_EE-news-medium` was trained) is read by letter rules (`crates/uccharan/lang/et.lang`, written
from the Wikipedia pages "Estonian phonology", "Estonian orthography" and "Help:IPA/Estonian", Erelt
(ed.) 2003 and Asu and Teras 2009; not from espeak-ng): stress on the first syllable, õ ä ö ü as ɵ
æ ø y (ɵ as the voices write õ), double letters long. Estonian has three quantity degrees; the
spelling tells short from long and overlong but not long from overlong, and the voices know only
the reference's marks for them, so both modes write those: an overlong vowel in a stressed
monosyllable before a lenis consonant (*saab* sˈaaːb, improved mode sˈaːːb), a long single p t k
after a long vowel or a diphthong (*näiteks* nˈæitːeks, *saata*), and in compatible mode the lax
vowel the reference writes for the half-long second syllable of a Q1 word (*oma* ˈomɑ, *nagu*
nˈaɡʊ). Compatible mode also keeps the reference's ^ on s t d at the start of the second syllable
before i (*käsi* kˈæs^ɪ), its palatal l and n there (*kuni* kˈuɲɪ), its secondary stress (on the
syllable before -da, -ta, -ne and -takse in long words, on the third syllable unless the word ends
in a short closed syllable, on a first syllable au or eu before a stressed loanword vowel:
*kasutada* kˈasʊtˌada, *euroopa* ˌeurˈoːpːa), loanword stress on a long vowel after a short first
syllable (*ameerika* amˈeːrika) and its numbers (*kaks kümmend* with the unit joined, *kakssada*,
*tuhat* unstressed after its count). Improved mode writes the second-syllable vowels plainly and
leaves out the ^ and the palatal l and n, which the standard descriptions do not give these words.
Numbers in improved and normalise-only mode by the CLDR rules (*sada*, *tuhat* for one hundred and
one thousand), ordinals written for uccharan (CLDR has none) with a full stop (*3. mai* kolmas mai)
and in the case of *aastal*, *aasta* (*2024. aastal* kahe tuhande kahekümne neljandal aastal),
dates in CLDR's order, the euro, dollar, pound and yen after the amount (*1 €* üks euro, *5 €* viis
eurot). Held-out FLORES-200: PER 5.09 % (2.65 % without stress), above the other European
languages: more than half of the errors are the reference's secondary stress, placed by its own
word list in ways the rules above only approach, the rest mostly its palatal marks and quantity
marks on words outside the rules. Improved mode: 27 of 30 hand-written test words (the reference
13 of 30).

**Lithuanian** (`lt`, also `lt-lt`, `lit`, `lithuanian`; espeak voice `lt`) is read by letter rules
(`crates/uccharan/lang/lt.lang`, written from the Wikipedia pages "Lithuanian phonology",
"Lithuanian orthography", "Lithuanian accentuation" and "Help:IPA/Lithuanian", Ambrazas et al.
1997 and Mathiassen 1996; not from espeak-ng): ą ę į ų y ū long, ė a long close e, o long; a
consonant palatalised before a front vowel and before an i that only marks palatalisation
(*kurią* kˈurʲaː, *žmonių* ʒmˈoːnʲʲuː), ia after a soft consonant an open e (*tačiau*
tatɕˈeu), voicing assimilation and final devoicing. The stress is free and not written. Compatible
mode places it as the reference voice does: on the penultimate syllable (each diphthong and ė
counted once), with 61 listed words stressed elsewhere (`[respell]`, from comparing outputs on the
development sentences), and keeps the voice's notation (ʂ and ɕ for soft s and š, ɭ, stressed
short i ɪ, eˈɪ for a stressed ei before another syllable) and its numbers (tens and units as one
word, *dvidešimtvienas*; *tūkstantis*, *tūkstančiai*, *tūkstančių* by the count, new `scale-agree
baltic`). Improved mode writes the standard notation (sʲ, ʃʲ, lʲ, eː, æː) and the standard stress
of 75 frequent words written by hand (`[respell.improved]`: *dažnaĩ*, *vandeñs*, *dienà*,
*žmonių̃*), a stressed final -uo (*vanduõ*, *ruduõ*) and the syllable before -cija and -zija
(*informãcija*); other words keep the penultimate stress, so most improved-mode errors are stress.
No open word list with Lithuanian stress was bundled: the accented forms of Wiktionary
(CC BY-SA) would have to be a separate pack, and were not built. Numbers in improved and
normalise-only mode by the CLDR rules (cases and genders, the scale word by the count:
*15000* penkiolika tūkstančių), ordinals with a suffix (*3-iasis* trečias) and before *m.* and
*d.* (*2024 m. kovo 15 d.* du tūkstančiai dvidešimt ketvirtų metų kovo penkioliktą dieną), dates
in CLDR's order, the euro, dollar, pound and yen in the amount's form (*21 €* dvidešimt vienas
euras, *5 €* penki eurai, *10 €* dešimt eurų). Held-out FLORES-200: PER 1.12 %, 0.98 % without
digits. Improved mode: 14 of 30 hand-written test words (the reference 8 of 30).

**Latvian** (`lv`, also `lv-lv`, `lav`, `lvs`, `latvian`; espeak voice `lv`, as the Piper voice
`lv_LV-aivars-medium` was trained) is read by letter rules (`crates/uccharan/lang/lv.lang`,
written from the Wikipedia pages "Latvian phonology", "Latvian orthography" and
"Help:IPA/Latvian", Nau 1998 and Prauliņš 2012; not from espeak-ng): stress on the first syllable,
the macron vowels long (*māja* mˈaːja), ķ ģ ļ ņ as c ɟ ʎ ɲ, c č dz dž as t͡s t͡ʃ dz dʒ, n velar
before k and g, o as uo in native words (*ļoti* ʎˈuoti) and as o or oː in loanword clusters
(*sporta*, *problēma*, *reģiona*). The open and closed e and the syllable tones are not written:
ē is open before a back vowel with no palatal consonant between (*varētu* ʋˈaræːtu), every other e
and ē is closed, and a short list of stems has the open vowel (*cilvēks*, *bērns*, *zeme*,
*ūdens*); tones are not marked. Compatible mode keeps the reference voice's habits, found by
comparing outputs on the development sentences: l doubled before a voiced consonant followed by a
vowel or sonorant (*kalna* kˈallna), n velar before d (*gandrīz* ɡˈaŋdriːz), m and l between
consonants syllabic (*pirms* pˈirm̩s), z before n and v written z- (*uzvarēt* ˈuz-ʋareːt), the
long ā before k lengthened again (*vairāk* ʋˈairaːːk), about 130 function words without stress
or with secondary stress inside a clause, and its number readings (*simts*, *divi simti*,
*tūkstotis*, *divi tūkstoši*; "5." before a lower-case word an ordinal, *piektais*). Improved mode
drops those habits (*kalna* kˈalna, *gandrīz* ɡˈandriːz, *uzvarēt* ˈuzʋareːt) and spells numbers
with the CLDR rules (*divsimt*, *tūkstoš deviņsimt*), ordinals in the case of the word after them
(*1998. gadā* tūkstoš deviņsimt deviņdesmit astotajā gadā, *3. vietā* trešajā vietā, *1.
janvārī* pirmajā janvārī), dates in CLDR's order (*15.03.2024* divtūkstoš divdesmit ceturtā gada
piecpadsmitais marts), the euro, dollar, pound and yen after the amount in its form (*21 $*
divdesmit viens dolārs, *10 $* desmit dolāru, *1 £* viena mārciņa). Held-out FLORES-200: PER
1.98 %, 1.43 % without digits; most of the rest is the open e of words outside the list and the
reference's readings of loanwords and names. Improved mode: 28 of 30 hand-written test words (the
reference 27 of 30).

**Tagalog (Filipino)** (`tl`, also `tgl`, `fil`, `tl-ph`, `fil-ph`, `tagalog`, `filipino`) is read
by `crates/uccharan/lang/tl.lang`, written from Schachter and Otanes, *Tagalog Reference Grammar*
(1972), the Komisyon sa Wikang Filipino's *Ortograpiyang Pambansa* (2013) and the Wikipedia pages
"Tagalog phonology" and "Help:IPA/Tagalog"; espeak-ng has no Tagalog voice, so there is nothing to
be compatible with and both modes read the same (`Lang::no_reference`). The spelling is close to
phonemic: a ɛ i o u, ng as ŋ (*ngayon* ŋajˈon), r as ɾ, y and w as glides (*bahay* bˈahaj),
ts as tʃ (*tsinelas*), dy as dʒ (*dyip*). What the spelling leaves out is stress (on the penult or
on the last syllable) and a glottal stop after a final vowel. The dictionary spelling writes them
with accent marks, which are read when they are typed: á stress (*akó*), à a final glottal stop
after a stressed penult (*batà* bˈataʔ), â stress and a final glottal stop (*hindî* hindˈiʔ). Text
is rarely typed with them, so a list of about 290 frequent words written for uccharan gives the
marked spelling of every word whose stress is final or that ends in a glottal stop (pronouns,
question words, particles, the numbers, common nouns, adjectives and verb forms: *ako* akˈo,
*wala* walˈaʔ, *maganda* maɡandˈa); a word written with 'y, 't or the linker -ng keeps its
stress (*ako'y*, *dalawampu't*, *isang*), as do words after *pinaka-* and *napaka-*. Other words
take the penult. Two vowels next to each other are two syllables with a glottal stop between them
(*tao* tˈaʔo, *kain* kˈaʔin, *doon* doʔˈon), as is a vowel after a hyphen that follows a consonant
(*mag-aral* maɡʔˈaɾal, *araw-araw*; the language-file option `hyphen-glottal`); i and u before
another vowel in names and loanwords glide into it (*Maria* maɾˈija). No glottal stop is written
before a vowel at the start of a word. *ng* is naŋ, *mga* maŋa, and the particles (*ang*, *ng*,
*sa*, *si*, *ay*, *na*, *pa*, *po*, *ko*, *mo*, …) are unstressed. Names in Spanish spelling are
read as Filipinos say them (c, qu, j, ll, ñ, z: *Jose* hosˈɛ, *Quezon* kˈɛson), with final stress
where Spanish has it (*Rizal*, *Miguel*). English words in Taglish text are read by American
English (Philippine English follows it): a word the English lexicon knows and whose spelling has
something Tagalog spelling does not write (th, sh, ph, ck, ee, ou, a doubled consonant, y after a
consonant, c f j q v x z in a word not shaped like a Spanish one) — *Jonathan*, *switch*,
*computer*, but not *teatro*, *Tokyo* or *Teresa*. Acronyms are spelled with the English letter
names of the Filipino alphabet.
Numbers (`crates/uccharan/src/tl.rs`): Filipinos count in two systems, and uccharan says each
where most speakers do. Counting numbers, ordinals, percentages, decimals, years and dates are in
Tagalog (*isa*, *dalawampu't isa*, *apat na raan*, *isang libo limang daan at dalawampu't lima*),
with the linker before a word the number counts (*3 aso* tatlong aso, *6 na tao* anim na tao; not
before a particle, a month name, a year after *noong* or *ng*, or a number after a capitalised
word such as *Type 1*); ordinals with ika- (*ika-3* ikatlo, *ika-25* ikadalawampu't lima, *ika-1*
una). Money and clock times are in the Spanish-derived numbers: *₱50* singkuwenta pesos, *₱12.50*
dose pesos at singkuwenta sentimos, *₱1* isang piso; from a thousand pesos on, Tagalog (*₱1,250*
isang libo dalawang daan at limampung piso), which is how large amounts are usually said; *3:30*
alas tres y medya, *1:00* ala una, *10:15* alas diyes kinse, with the time of day from a 24-hour
time or AM/PM (*14:00* alas dos ng hapon, *7:45 PM* alas siyete kuwarenta'y singko ng gabi).
Dates written with digits are month/day/year, as in the Philippines (a first number above 12 is
the day): *12/25/2024* ikadalawampu't lima ng Disyembre dalawang libo at dalawampu't apat. The
colloquial a- dates (*a-singko ng Mayo*) are not used.

**Georgian** (`ka`, also `ka-ge`, `kat`, `geo`, `georgian`; espeak voice `ka`, as the Piper
voice `ka_GE-natia-medium` was trained) runs on the alphabetic engine with the new script
`Georgian` (Mkhedruli U+10D0–U+10FF, Mtavruli capitals U+1C90–U+1CBF read as Mkhedruli, and the
older Asomtavruli and Nuskhuri). The letter rules (`crates/uccharan/lang/ka.lang`) were written
from Shosted and Chikovani (2006, "Standard Georgian", *JIPA* 36(2)), Aronson (1990, *Georgian: A
Reading Grammar*), Hewitt (1995) and the Wikipedia pages "Georgian phonology" and
"Help:IPA/Georgian"; espeak-ng was only run on the development sentences to compare. The spelling
is one letter per sound; the stops and affricates come in three series, voiced (ბ დ გ ძ ჯ),
aspirated (ფ თ ქ ც ჩ) and ejective (პ ტ კ წ ჭ ყ). Compatible mode writes them as the reference
voice does: aspirates with ʰ but ჩ as plain tʃ, ejectives as plain stops and ჭ as c (*წყალი*
tsqˈali, *ჭამა* cˈama). Improved mode writes the ejectives with ʼ, ჩ as tʃʰ and ხ ღ as the uvular χ
ʁ (*წყალი* tsʼqʼˈali, *ჭიქა* tʃʼˈikʰa, *ღვინო* ʁvˈino). Stress is weak; descriptions put it on the
first syllable or on the antepenult of longer words, and both modes follow the voice: primary
stress on the first syllable and secondary stress on every other syllable after it, never on the
last (*გაერთიანებული* ɡˈaertʰˌianˌebuli). Consonant clusters are read as written (*მკვლევარი*
mkvlˈevari); compatible mode adds the reference voice's short ə after an r that starts a word or
follows a consonant when two consonants follow it (*გრძნობა* ɡrədznˈoba, but *გრძელი* ɡrdzˈeli).
Numbers are vigesimal from 20 to 99 (*ოცდაერთი* 21, *ორმოცი* 40, *ოთხმოცდაცხრამეტი* 99), with the
reference voice's stress on each part of 21-99 and its unaspirated ც in ორმოც, სამოც, ოთხმოც;
hundreds and thousands lose their final ი when more follows (*ას ერთი* 101, *ათას ცხრაას* 1900).
Roman numerals of two letters or more in Georgian text (*XXI საუკუნე*) are read as Georgian
numbers: compatible mode says the reference voice's მესამე and the cardinal, improved mode the
ordinal (*ოცდამეერთე საუკუნე*); single letters stay English letters, as in the voice. Improved and
normalise-only mode read the decimal comma and space-grouped thousands of Georgian writing (the
reference voice reads a full stop as the decimal sign and a comma as a thousands separator).
Held-out text: Tatoeba, 2,000 sentences, PER 0.13 % (99.7 % identical); FLORES-200 devtest,
1,012 sentences, 0.41 % (0.24 % without digits). Improved mode: 30 of 30 hand-written test words
(the reference 11 of 30: no ejectives). Every symbol uccharan writes for the held-out sentences
in compatible mode is in the Piper voice's phoneme map; the ejective mark ʼ of improved mode is not
(improved mode is not meant for that voice).

**Kazakh** (`kk`, also `kk-kz`, `kaz`, `kazakh`; Cyrillic; espeak voice `kk`, as the Piper voices
`kk_KZ-issai-high`, `kk_KZ-iseke-x_low` and `kk_KZ-raya-x_low` were trained) is read by letter
rules on the alphabetic engine (`crates/uccharan/lang/kk.lang`, with `src/kk.rs`), written from
McCollum and Chen (2021, "Kazakh", *JIPA* 51(2)), Muhamedowa (2016, *Kazakh: A Comprehensive
Grammar*) and the Wikipedia pages "Kazakh phonology" and "Help:IPA/Kazakh"; espeak-ng was only run
on the development sentences and on probe words to compare. **Compatible mode** keeps the
reference voice's letters: у is always w, и is əj, ы an ə that never takes stress, ғ ʀ, ү u, л l
before е і ә and ɫ elsewhere; its stress falls on the vowel before the first ə of the word, or on
the last vowel when there is none (*машина* mˈɑʃəjnɑ, *балалар* bɑɫɑɫˈɑɾ), and a word whose first
vowel is ə has none (*қызмет* qəzmet; new stress option `before-unstressable`). Its number words are
its own (бір with r, екі jˈekɪ, 11-99 and the hundreds as one word with each part stressed,
1000 бір мың, a full stop read *және* and the decimals digit by digit, *%* in English), a case
ending after digits is read glued (*5-ке* bˈeskˈe), and a word typed with Latin letters among the
Cyrillic ones (*тiлiн* with a Latin i, common in Tatoeba) is one word with the Latin letters said by
their English names (təˈaɪɫəˈaɪnə), as the voice does. **Improved mode** reads у as ʊw or ɪw and
и as əj or ɪj by the word's harmony (*су* sʊw, *келу* kelˈɪw, *тиын* təjˈən, *киім* kɪjˈɪm), ғ as ʁ,
ү as ʏ, initial е о ө with their glides (*ел* jˈel, *оқу* woqˈʊw), l and ɫ by harmony, the stress on
the last syllable (ə included: *қызмет* qəzmˈet); Latin letters typed in a Cyrillic word are read as
the Cyrillic letters they stand for, and words with letters only Russian loanwords use (ё ц щ ъ ь
э ф в ч: *компьютер*, *футбол*) are read by the Russian rules, as Kazakh speakers say them; the
reference voice reads them letter by letter (*компьютер* kompʔjutˈeɾ). Numbers in improved and
normalise-only mode follow CLDR (*жиырма бір*, *бір мың тоғыз жүз тоқсан тоғыз*), ordinals with
the harmony of each number word (*5-ші* бесінші, *6-шы* алтыншы, *40-шы* қырқыншы), Roman numerals
before a word as ordinals (*XXI ғасыр* жиырма бірінші ғасыр), and a case or plural ending after
digits in the form the number word asks for (*5-ке* беске, *10-нан* оннан, *2024-тен* … жиырма
төрттен, *6-ға* алтыға, also when the text writes another form of the ending); the decimal comma
(*3,5* үш бүтін оннан бес), ₸ with tiyn, clock times, dates (*15.03.2024* екі мың жиырма төрт жылғы
он бес наурыз). The Latin alphabet of 2021 is not read: the reference voice and its Piper voices
read Latin letters as English, and it would need its own letter rules (left for later). Held-out: Tatoeba, 2,000 sentences, PER 0.25 % (97.5 %
identical); FLORES-200 devtest, 0.39 % (0.30 % without digits). Improved mode: 29 of 30
hand-written test words (the reference 15 of 30; failing: *су*, read with the front ɪw because
the word has no other vowel). Every symbol uccharan writes for the held-out sentences in compatible
mode is in the Piper voices' 130-symbol phoneme map.

**Welsh** (`cy`, also `cy-gb`, `cym`, `wel`, `welsh`; espeak voice `cy`, as the Piper voices
`cy_GB-bu_tts-medium` and `cy_GB-gwryw_gogleddol-medium` were trained) is read by letter rules
(`crates/uccharan/lang/cy.lang`) written from Hannahs (2013, *The Phonology of Welsh*), Ball and
Williams (2001, *Welsh Phonetics*) and the Wikipedia pages "Welsh phonology", "Welsh orthography"
and "Help:IPA/Welsh"; espeak-ng was only run on the development sentences and on probe words.
The digraphs ch dd ff ll ng ph rh th, f as v and si before a vowel as ʃ; w a vowel (ʊ, uː) and a
consonant before a vowel (*wedi*, *dweud*); y the clear vowel in the last syllable and the obscure
one elsewhere (*mynydd*), u the clear vowel; the diphthongs (*wy* uɨ, *ae* *au* aɨ, *ei* əɪ, *ew*
eʊ, *oe* ɔɨ, …); penultimate stress with an acute or circumflex taking it elsewhere, secondary
stress on alternate syllables before it; a stressed vowel long before one of b d g f ff dd th ch
s and a vowel or the end of the word, and at the end (*mab* mˈɑːb, *tad*, *ti*), u and i also
before n l r at the end and before n or l and a vowel (*un*, *hir*, *cinio*), short otherwise
(*pen*, *cwm*, *llyfr*). The article and the particles (y, yr, yn) are ə, pronouns are
unstressed inside a clause and stressed at its end, clitics written with an apostrophe (*ti'n*,
*mae'r*) are one word with their host. **Compatible mode** keeps the reference voice's notation: the
clear y and u written ø when short, the obscure y ʌ, a short i ɨ, rh hr, ch as ç after e and ɪ,
ə between gw and l or n (*gwlad* ɡwəlˈɑːd), its function-word readings, letter names and numbers.
**Improved mode** writes the clear vowel ɨ, the obscure one ə, rh r̥, ch χ, yw before a vowel ə and
w (*tywydd* tˈəwɨð). **Numbers are decimal** in both modes (*un deg un* 11, *dau ddeg* 20, *tri
deg* 30), the counting of Welsh schools, media and the reference voice; the traditional
vigesimal numbers (*un ar ddeg*, *ugain*, *deugain*) are not produced. Compatible mode reads them as
the voice does (*dau ddeg*, but also *tri ddeg*, *pum ddeg*; *dau gant*, *tri chant*, *pump cant*;
*dau mil*); improved and normalise-only mode write the mutations numbers cause in standard Welsh
(`lang/numbers/cy.txt`: *dau ddeg*, *dau gant*, *tri chant*, *chwe chant*, *dwy fil*, *tair mil*,
*pum*, *chwe* before a consonant) and the pound with *punt* mutated (*un bunt*, *dwy bunt*, *tair
punt*, *pum punt*; new option `currency-amount`); ordinals are the traditional ones (*1af* cyntaf,
*2il* ail, *21ain* unfed ar hugain), as Welsh has no decimal ordinals. Mutations elsewhere in the
text are read as written (they are spelled). Held-out: Tatoeba, 861 sentences, PER 1.02 % (87.0 %
identical); FLORES-200 devtest, 1.52 % (1.51 % after a fix for the Turkish İ found in the
Piper symbol check). Improved mode: 28 of 30 hand-written test words (the reference 17 of 30;
failing: *gwlad* with the voice's ə, *gwyn* read with the wy diphthong). Every symbol uccharan
writes for the held-out sentences is in the Piper voices' phoneme maps.

**Luxembourgish** (`lb`, also `lb-lu`, `ltz`, `luxembourgish`, `letzeburgesch`; espeak voice `lb`, as
the Piper voice `lb_LU-marylux-medium` was trained) is read by letter rules
(`crates/uccharan/lang/lb.lang`) written from Gilles and Trouvain (2013, "Luxembourgish", *JIPA*
43(1)), Schanen and Zimmer (2012, *Lëtzebuergesch Grammaire*), the official spelling rules and the
Wikipedia pages "Luxembourgish phonology", "Luxembourgish orthography" and "Help:IPA/Luxembourgish";
espeak-ng was only run on the development sentences and on probe words. Spelling marks length
(aa ee ii oo uu, a vowel before one consonant and a vowel), ä æ, é e, ë and e ə, the diphthongs ie
ue éi ei ai äi au ou eu (ie and ue before r as long iː uː, as the voice says them), ch ɕ after
front vowels and χ after back ones, sch ʃ, z and tz ts, w v, v f, s z before a vowel, final
devoicing, French loanwords with their nasal vowels. German shares much of this, but German's code
is a word table and letter-to-sound model trained on German, which does not read Luxembourgish
spelling, so the rules are Luxembourgish's own; what is reused is the German setup of the number
engine (ordinals with a full stop, dates with the day as an ordinal, the decimal comma). **The
Eifel rule** (the n-rule) is written in Luxembourgish spelling (*de Mann*, *den Hond*), so words
are read as written; it is applied inside numbers, where CLDR writes *an* everywhere:
*eenanzwanzeg*, *eenandrësseg*, *eenanachtzeg*, but *eenavéierzeg*, *zweeafofzeg*, *dräiasechzeg*
(`lang/numbers/lb.txt`). **Compatible mode** follows the reference voice's notation (ʦ, X, g at
the start of a word, ʒ and ʑ for g inside one, ʀ and ʁ, ɳ) and its penultimate stress, with a
secondary stress early in long words; **improved mode** stresses the first syllable of native words
and the last of French loanwords (*Universitéit*, *Informatioun*, *Restaurant*) and writes ts, χ, ɡ,
ŋ, ʁ, əɪ. **Numbers**: the reference voice drops parts of most numbers (13-19 come out as the unit,
21-99 as the unit, 40-90 as nothing, 2024 as *zwee dausend véier*); both modes say them in full,
compatible mode in the voice's forms (*eent honnert*, *eent dausend*), improved and normalise-only
mode as one word with the n-rule (*zweedausendvéieranzwanzeg*, *honnerteent*); the decimal comma
(*3,5* dräi Komma fënnef), *Prozent*, ordinals with a full stop in the masculine form (*3.*
drëtten), €, $ and £, clock times (*10:30* zéng Auer drësseg), dates. **Agreement is low**:
held-out FLORES-200 devtest PER 15.68 % (14.40 % without digits), against 0.5-2 % for the other
European languages. The reference voice is inconsistent in ways descriptions of the language do
not predict (an e read eː or ə in similar positions, *waren* vˈaːʀeːn but *maachen* mˈaːXən; its r
and length habits; its secondary stresses); the rules here follow the descriptions where the
voice's choices could not be stated as rules. Improved mode: 28 of 30 hand-written test words (the
reference 17 of 30; failing: the unstressed prefix ge- of *geschwënn*, *Universitéit*). Every
symbol uccharan writes for the held-out sentences is in the Piper voice's phoneme map.

**Thai** (`th`, also `tha`, `th-th`, `thai`) has its own front end (`crates/uccharan/src/th/`),
written for uccharan from the Wikipedia pages "Thai language", "Thai script", "Help:IPA/Thai" and
"Thai numerals" and Smyth, *Thai: An Essential Grammar* (2002); not from espeak-ng. Thai is
written without spaces between words: with the `th` pack loaded (PyThaiNLP's word list with Thai
National Corpus frequencies, CC0-1.0; 0.2 MB), a run of Thai letters is cut into words along the
cheapest path through the dictionary, never inside a cluster of a consonant and its signs;
without the pack every syllable is read as a word. Each word is cut into syllables along the
reading with the fewest unwritten vowels (a written vowel costs least, an unwritten o between two
consonants more, an unwritten a in an open syllable most, at the end of a word even more), and
each syllable is read by the rules of Thai spelling:
- consonant class (middle ก จ ด ต บ ป อ …, high ข ฉ ถ ผ ฝ ศ ษ ส ห …, low the rest), lent by ห
  before a low sonorant (*หมา*, *ใหม่*) and by อ before ย (*อยู่*, *อยาก*), and by a consonant with
  an unwritten a to a low sonorant after it (*ขนม* kʰa˨˩nˈom˩˩˦, *ตลาด*, *สวัสดี*);
- tone from the class, the tone mark (่ ้ ๊ ๋), whether the syllable is live (a long vowel or a
  sonorant at its end) or dead (a short vowel or a stop), and, for low consonants in dead
  syllables, the vowel's length;
- vowels written before, above, below and after the consonant, with their long and short forms
  (เ-ีย, เ-ือ, -ัว, เ-า, ไ- ใ-, -ำ, เ-ิ-, -็-), the unwritten o (*คน*, *รถ*) and ɔːn for a final ร
  (*นคร*), รร as a (*กรรม*);
- final consonants by class (k t p m n ŋ j w), letters under ์ silent (*จันทร์*, *ศาสตร์*), ร after
  a final stop silent at the end of a word with a written vowel (*บุตร*, *เพชร*);
- true clusters (กร กล กว ขร ขล ขว คร คล คว ตร ปร ปล พร พล) and false ones (ทร as s, จร ซร ศร
  สร without r: *ทราย*, *จริง*, *สร้าง*); ฤ as ri after ก ต ท ป ศ ส and rɯ elsewhere, ฦ; ๆ repeats
  the word before it; ไทย's final ย is silent; ำ typed as ํ and า, and แ as two เ, are read as
  written properly.
Words the rules cannot read, mostly Pali and Sanskrit ones whose final consonant also starts the
next syllable (*ราชการ* râat-cha-kaan, *มหาวิทยาลัย*), บริ- (*บริษัท*), irregular length (*น้ำ*)
and the month names, are respelled in the pack (123 words). The output is IPA with vowel length,
the tone as Chao letters at the end of each syllable (mid ˧, low ˨˩, falling ˥˩, high ˦˥, rising
˩˩˦), a glottal stop after a short vowel written with ะ at the end of a word, and the stress on
the last syllable of each word. Numbers (`th/norm.rs`): Thai or Arabic digits; number words with
ยี่ for a two in the tens and เอ็ด for a one in the units after a higher digit (*21* ยี่สิบเอ็ด,
*101* หนึ่งร้อยเอ็ด), หมื่น แสน ล้าน; decimals with จุด and the digits one by one; per cent with
เปอร์เซ็นต์; ฿ and บาท amounts with สตางค์ (*฿12.50* สิบสองบาทห้าสิบสตางค์); $ € £ ¥ ₹; dates
day/month/year with the month's name, the year read as written whether Buddhist (*2567*) or
Gregorian (*2024*); clock times in the formal 24-hour reading (*14:30* สิบสี่นาฬิกาสามสิบนาที,
*8.00 น.* แปดนาฬิกา), not the colloquial six-hour system (บ่ายสองโมงครึ่ง), which depends on the
time of day and the register; telephone numbers digit by digit; ranges with ถึง; the
abbreviations พ.ศ., ค.ศ., กม., กก., ดร., นพ., ผศ., รศ., จ., อ., ต., ถ., รพ., กทม., the abbreviated
months, and ฯลฯ. A full stop after Thai letters before another word is an abbreviation's, not
the end of a sentence (Thai does not end sentences with one). What it does not do: the reading of
a word that the dictionary does not split well (names and loanwords are read by the rules
syllable by syllable), compound words split into their parts (*สิบเอ็ด* as two words: the
phonemes are right, each part is stressed), and the tones of unstressed syllables in rapid speech.

**Bengali** (`bn`). The spelling does not say whether a consonant's inherent vowel is read ɔ, o or
not at all, nor whether এ is e or æ. Compatible mode guesses as the espeak-ng voice does, and is
often wrong (আপনি ˈapɔnˌi for *apni*, চলবে tʃˈɔlɔbˌe for *cholbe*); existing Piper voices were
trained on that, so it stays. **Improved mode** reads words with a letter-to-sound model and a list
of the words it misses (`crates/uccharan/src/spoken/bn.ucd`, 82 KB, built in: nothing to download), both
made by `tools/lexgen/src/spoken.rs` from Google's Bengali pronunciation dictionary (59,930 words,
standard language of Bangladesh, CC BY 4.0). Trained without every fifth word and scored on those
11,871 (`cargo run --release -p uccharan-lexgen -- spoken-eval bn`;
[`bn_dictionary.json`](../tools/eval/results/bn_dictionary.json)):

| | Words right | ɔ and o taken as one | Phoneme error rate |
| --- | ---: | ---: | ---: |
| compatible | 36.9 % | 51.8 % | 12.94 % |
| improved | **80.1 %** | 86.5 % | 2.99 % |

The shipped model is trained on every word, so words of the dictionary itself are right by
construction: 91 % of the words of the Tatoeba and FLORES test sentences are in it. The 80 % is
what to expect of the rest, names and rare words. Most of what is left is ɔ against o,
where speakers and dictionaries differ too. The nasal vowels (চাঁদ tʃˈãd) and the flap ɽ (বড় bˈɔɽo)
follow the spelling: the dictionary leaves both out, as many speakers in Bangladesh do. Of words with
two readings (verb forms such as করে kɔɾe, koɾe) the dictionary's first is given; the sentence is not
looked at. Stress is on the first syllable. No Bengali speaker has judged the output, and no voice has
been trained on it. The idea to look at this came from `Akib-Raihan-4`'s Bangla rules for
Chotu-TTS.

**Nepali** (`ne`). Compatible mode reads the inherent vowel at the end of most words, as the espeak-ng
voice does (घर ɡʰˈʌɾə). **Improved mode** reads them as speakers do (घर ɡʰˈʌɾ, बजार bˈʌdzaːɾ, पृथ्वी
pɾˈitʰbi), in the same way as Bengali: a model and the words it misses (`src/spoken/ne.ucd`, 40 KB,
built in) from Google's Nepali pronunciation dictionary (48,558 words, CC BY 4.0). A word with an
ending (-को, -हरू, -मा, -ले, -लाई) is read as the word and then the ending. On 9,645 words kept out of
training ([`ne_dictionary.json`](../tools/eval/results/ne_dictionary.json)) 85.9 % are right (41.2 % in
compatible mode), with 2.12 % of phonemes wrong (11.96 %); 74 % of the words of the FLORES test
sentences are in the dictionary itself. च ज are written ts dz, as Nepali says them, and the stress is
on the first syllable. No Nepali speaker has judged the output.

**Assamese, Gujarati, Marathi and Punjabi in improved mode** are read by rules; there is no open
pronunciation dictionary for them. Gujarati, Marathi and Punjabi drop the inherent vowel inside a
word where speakers do (ખાટલો kʰˈaːʈloː, not kʰaːʈˈʌloː; ਕਮਰਾ kˈʌmɾaː), and a nasal sign before a stop
is the nasal of that stop (आंबा ˈambaː, ગાંડું ɡˈaːɳɖũ). Besides:

- **Assamese** has its own consonants instead of Bengali's: চ and ছ are s, শ ষ স are x, there is one
  series of t and d, and ত or হ at the end of a word has no vowel after it (Mahanta 2012,
  "Assamese", *JIPA* 42).
- **Gujarati** ળ is ɭ, and ડ after a vowel is the flap ɽ (ઘોડો ɡʰˈoːɽoː).
- **Marathi** keeps the final vowel after two consonants (अंक ˈʌŋkə); a final अं is that vowel, not n
  (कसं kˈʌsə); the nasal before s, h, r, l and v is a glide (संरचना səʊɾˈʌcnaː). Whether च and ज are
  *ch*, *j* or *ts*, *dz* is not in the spelling: improved mode guesses, and is often wrong there.
- **Punjabi** has tones where it writes ਘ ਝ ਢ ਧ ਭ and ਹ inside a word: high on the vowel before
  (ਬਾਘ bˈáːɡ, ਸ਼ਹਿਰ ʃˈɛ́ːɾ), low on a stressed long vowel after (ਪੜ੍ਹਾਈ pəɽˈàːiː); ੱ is a double consonant
  everywhere (ਦੁੱਧ dˈʊ́dd). Of 65 held-out words with a tone in Wiktionary 59 get one.

Words right against Wiktionary, on words the rules were not tuned on, with differences of notation
set aside (`tools/eval/indic_rules_check.py`, which lists them;
[`indic_rules_check.json`](../tools/eval/results/indic_rules_check.json) also has the stricter score):

| | Words | compatible | improved |
| --- | ---: | ---: | ---: |
| Marathi | 1,355 | 72.8 % | **88.8 %** |
| Gujarati | 1,367 | 69.5 % | **86.6 %** |
| Assamese | 1,007 | 29.7 % | **84.1 %** |
| Punjabi | 429 | 52.2 % | **80.0 %** |

No speaker of these languages has judged the output.

**Norwegian and Danish in improved mode.** The espeak-ng voice reads the weak *-e* of Norwegian as
*a* (ikke ˌɪkːa) and *kj* as x. Improved mode reads Bokmål from the NST pronunciation lexicon of the
National Library of Norway (public domain): a model of 130,892 words, and the words of running text
that it misses, inside `nb.ucd`. Of 13,079 words kept out of training the model gets 71.2 % entirely
right, stress and length included, and 76.0 % with stress left out
([`nb_dictionary.json`](../tools/eval/results/nb_dictionary.json)). The two word tones are not
written. For Danish, improved mode only takes out the glottal stops that espeak-ng prints before
ordinary vowels (fotosyntese fˈʔotʔosˌʔyntʔesə); Danish stød is not written. How the three
Scandinavian languages compare with those lexicons is in [evaluation](evaluation.md).

**Vietnamese** (`vi`, also `vi-vn`, `vie`, `vietnamese`: the Northern, Hanoi standard; and
`vi-vn-x-south`, also `vi-south`: the Southern, Saigon variety) runs on the Latin-script engine from
letter rules alone (`lang/vi.lang`, and `lang/vi-vn-x-south.lang` read after it), written from Kirby
(2011, "Vietnamese (Hanoi Vietnamese)", *JIPA* 41), Thompson (1965, *A Vietnamese Grammar*; 1959,
"Saigon Phonemics") and the Wikipedia pages "Help:IPA/Vietnamese" and "Vietnamese phonology";
espeak-ng was only run on the development sentences to compare. A written word is one syllable:
the engine takes the tone mark off (new option `tones`) and the letter rules read the initial (b
c/k/q ch d đ g/gh gi h kh l m n ng/ngh nh p ph qu r s t th tr v x), the medial w (o before a ă e, u
before y ê ơ â), the nucleus (a ă â e ê i/y o ô ơ u ư and the diphthongs iê/yê/ia, uô/ua, ươ/ưa)
and the final (c ch m n ng nh p t, the glides i y o u); the tone is then written after the nucleus
as the voice writes it (ngang nothing, huyền 2, sắc ɜ, hỏi 4, ngã 5, nặng 6; 1 in âu and êu).
Every syllable is stressed; conjunctions, prepositions, aspect markers and classifiers have
secondary stress, as the voice gives them. A word that is not a Vietnamese syllable (Pakistan,
Canada) is read by English, as the voice switches to English for such words, and capitals of up
to three letters are spelled with the Vietnamese letter names. Compatible mode says numbers with the
voice's number words (ngàn for a thousand and không trăm after it even for 1000, mười một as one
word); improved and normalise-only mode with the rules of `lang/numbers/vi.txt` (Northern linh and
nghìn; mốt, tư and lăm after the tens; không trăm for an empty hundreds place: 1005 một nghìn không
trăm linh năm), and decimals with phẩy, phần trăm, đồng (₫, đ, VNĐ), $ and €, dates (ngày 15 tháng
tám năm …, ngày said unless the text has it) and clock times (10:30, 10h30: mười giờ ba mươi phút).
Improved mode writes Hanoi values after Kirby: ɓ ɗ, tʰ for th, c for ch and tr, ɨ for ư, iə for
iê, a final c as k, anh and ach with ɛ, and the tones as Chao tone letters after the nucleus
(ngang ˧, huyền ˨˩, sắc ˨˦, hỏi ˧˩˨, ngã ˧ˀ˥, nặng ˨˩ʔ). Letters typed with combining tone marks
are composed first.

The Southern variety is the Northern reading followed by the Southern sounds: v d gi ʝ (j in
improved mode), r ɣ (ɹ), tr retroflex ʈ (the voice writes c), final n and t after most vowels ŋ
and k (the voice writes kh), i and ê before n nh ch central (tin t̪ˈəŋ), the voice's ơi ôi ay au
(ə- ɔ- aːɪ aːʊ), u- for u; lẻ and ngàn in the number words (`lang/numbers/vi-south.txt`); in improved
mode the Southern tones (sắc ˧˥, hỏi and ngã ˨˩˦, nặng ˨˩˨). Profiles (`docs/profiles.md`) are
output shapes, not accents, so the variety is a language tag of its own, built like `fr-be` and
`fr-ch` on the base file; it is a first version, checked against the voice only, without a gold set.

Held-out text: the 1,012 FLORES-200 devtest sentences; PER 1.39 % (Northern; 1.17 % without
digits, 57.1 % identical sentences; development set 1.52 %) and 1.48 % (Southern; 1.24 %, 55.9 %;
development set 1.59 %). Almost all of what is left is foreign words: espeak-ng's English inside
Vietnamese differs from uccharan's British English (its a for æ, ɐ, unstressed i), and it decides
which names to read in English, spell or read as Vietnamese by its own lists (Google and Hooke
spelled, photon and Internet read as Vietnamese); and tone marks written in the old position (họa
read by the voice as o + a). Improved mode on a hand-written gold set
([tools/eval/gold/improved/vi_test.tsv](../tools/eval/gold/improved/vi_test.tsv), 40 words, scored
once): 95.0 % (failures: bưu, whose ưu the rules read as the voice does, iw; vẫn, a function word
with secondary stress). Voices trained on espeak-ng `vi` output: Piper `vi_VN-vais1000-medium`
(its map has the tone digits) and `vi_VN-25hours_single-low` and `vi_VN-vivos-x_low` (the 130-symbol
map, which has none of the digits 1-7: those voices were trained without the tone symbols other than
sắc's ɜ, and Piper drops them for them as it did in training); no voice was trained on
`vi-vn-x-south`.

*Tones as numbers.* `tone_numbers(ipa)` (Python; `toneNumbers` in JavaScript,
`uccharan::vi::tone_numbers` in Rust) rewrites improved-mode output with one symbol per tone, which is
easier to train a voice on: ngang 1, huyền 2, hỏi 3, ngã 4, sắc 5, nặng 6 (in the South hỏi and ngã
are both 3). After the syllable by default (`mˈaː6`), or before the vowel in place of the stress mark
(`place="vowel"`, `m6aː`).

**Ukrainian** (`uk`, also `ukr`, `uk-ua`; espeak voice `uk`) uses the same reader (`reader = uk`)
with the phonology of Ukrainian: no аканье (unstressed а [ɐ], е [e], и [ɪ]), г [ɦ] and ґ [ɡ], и
[ɪ] against і [i], ї [ji], є [je], the apostrophe before a j-vowel (п'ять, м'ясо), в as [ʋ] before a
vowel and [u̯] before a consonant or at the end (вовк, вчора), soft consonants before і є ю я and ь,
long soft consonants (життя, знання, зілля), regressive voicing without final devoicing (боротьба
[dʲb], дуб [b]), г before к т as [x] (легко, нігті), дц тц as [ts], and -ться as [tsʲːɐ]. The stress
comes from a stress mark in the text, the 0.8 k frequent words of `[stress]` (0.3 k written out, the rest left to the rules), the optional pack `stress-uk`
(361 k forms from Wiktionary, CC BY-SA 4.0, 1.1 MB) and endings. **Compatible mode** follows the
espeak-ng 1.52 voice the Piper `uk_UA` voices were trained on: its default stress on the second
syllable from the end (`compat-stress = penult`; its own word list is not copied), dental t̪, β for
в, iː for і, ɲ ʎ and j before я ю є, no vowel reduction but е before the stress. Numbers follow
CLDR's Ukrainian rules (`lang/numbers/ord-uk.txt`; двадцять одна тисяча, двадцять одна гривня),
with ordinals written with a hyphen (`1-й`, `21-го`, `3-тя`), dates (`5 травня 2024 року`
п'яте травня дві тисячі двадцять четвертого року), clock times, `₴ $ € £ ¥ ₽ ₹ ¢` and abbreviations
(`і т. д.`, `т. п.`, `грн`, `тис.`, `млн`) in improved and normalise-only mode. Known gaps: stress of
words outside the list without the pack, loanwords, and the words that espeak-ng's own list
stresses otherwise in compatible mode.

**Serbian** (`sr`, also `srp`, `sr-rs`, `sr-latn`, `sr-cyrl`, `sr-me`; espeak voice `sr`, as the
Piper `sr_RS` voice uses) is read in either alphabet: Cyrillic is read as the Latin spelling it
transliterates to letter for letter (`src/sh.rs`; љ lj, њ nj, џ dž, ђ đ, ћ ć), so both give the
same phonemes. The rules (`lang/sh.lang`, shared with Croatian and Bosnian, and `lang/sr.lang`) are
written from descriptions of the standard language: ʎ ɲ dʒ dʑ tɕ tʃ ʃ ʒ ts, regressive voicing
inside a word and across words in a clause (v devoiced but voicing nothing), the velar nasal before
k and g. Pitch accent and length are not written: improved mode stresses the first syllable, as
the Neo-Shtokavian accent mostly does, the syllable before -ija, -ika and -ički in loanwords
(istòrija, polìtika), -ura and -ista (kultùra, turìsta), and about 50 common words of
`[respell.improved]` after the first syllable (gospòdin, profèsor, razùmem, pedèset); it reads
syllabic r as r̩ (crn, prst, Srbija), h as x, and the clitics without stress. **Compatible mode**
follows the espeak-ng 1.52 voice: unstressed a ɐ, i ɪ, u ʊ, e ɛ except after a palatal or before j,
a as ɑ before r and j, secondary stress on the third syllable of longer words, x for h only at
the start of a word, and its habits for a few verb forms (ˌɪmɐ, nˌɪje, bˌɪlo). Numbers: CLDR's
Serbian rules (`lang/numbers/ord-sr.txt`: dve hiljade, dvadeset jedna marka), ordinals written
with a full stop (`21. maja` dvadeset prvog maja; a year after a month name as the feminine
genitive ordinal, godine understood), dates, clock times, `€ $ £ ¥ ₹ ¢`, `RSD`, `din.` and `KM`
before or after the amount, decimals with zarez, and abbreviations in both alphabets, in improved
and normalise-only mode; normalise-only mode writes the words in Cyrillic for a Cyrillic text.
Known gaps: the place of the stress in native words with a rising accent outside the list
(pšènica, rečènica), and length.

**Croatian** (`hr`, also `hrv`, `hr-hr`; espeak voice `hr`) shares Serbian's rules
(`lang/sh.lang`) and adds its own (`lang/hr.lang`): the ijekavian forms of the stress list
(ljepòta, razùmijem, ponedjèljak, Euròpa, milìjun, sveučìlište), tisuća and milijun, the kuna (`kn`,
`HRK`) and the Croatian month names (genitive in dates: dvanaesti svibnja). Compatible mode follows
espeak-ng 1.52's `hr` voice: æ for unstressed a, the tap ɾ before a vowel after a consonant or at
the start of a word, y as j next to a vowel in names, tko without stress, ts before ž as dʑ. CLDR's
Croatian rules (`lang/numbers/ord-hr.txt`) write "dvadeset i jedan" with i; the voice says the
digits without it. No open voice is known to be trained on the `hr` phonemes.

**Bosnian** (`bs`, also `bos`, `bs-ba`, `bs-latn`, `bs-cyrl`; espeak voice `bs`) is read in either
alphabet like Serbian, with Serbian's rules (`lang/sh.lang`) and its own (`lang/bs.lang`): the
ijekavian forms of the stress list with Evròpa, milìon and univerzìtet, hiljada, the
convertible mark (`KM`, `BAM`) and the month names januar … decembar (genitive in dates). espeak-ng
1.52 reads `bs` as it reads `hr` (æ, the tap), except that šta is unstressed and the thousands are
hiljada. CLDR's Bosnian number rules have no ordinals and cardinals that cannot be used (dve, no
plural of hiljada), so `lang/numbers/ord-bs.txt` is CLDR's Croatian file with hiljada and milion
(`tools/cldr_ordinals.py`). No open voice is known to be trained on the `bs` phonemes.

**Slovak** (`sk`, also `slk`, `slo`, `sk-sk`; espeak voice `sk`, as the Piper `sk_SK` voice uses),
`lang/sk.lang`, written from Kráľ's *Pravidlá slovenskej výslovnosti* and the JIPA illustration
of Slovak: initial stress, long vowels, ä as e, the diphthongs ie ia iu ô (improved mode i̯e i̯a
i̯u u̯o) and ou, d t n palatal before e i í ie and as ď ť ň, ľ, but hard in the demonstratives
(ten, tento, vtedy), in a prefix before i (odísť), in the adjective endings -é, -tej, -dej and in
loanword stems and endings (kritický, politika, prezident, štúdium, inteligentný), syllabic r l ŕ
ĺ, dz dž, regressive voicing and devoicing at the end of the clause; improved mode also voices a
final obstruent before a vowel or a sonorant of the next word (brat otca [brad otsa]) and reads v
at the end of a syllable as u̯ and h as ɦ. The rhythmic law is part of the spelling: the reading
keeps the length that is written, which already obeys it and marks its exceptions. **Compatible
mode** follows espeak-ng 1.52's voice: w for v at the end of a syllable, prepositions (na, po, pri,
bez, o, pod, so) said as one word with a next word of up to three syllables (new option
`fuse-max`), the first part of ie counted for the rhythm of secondary stress but never stressed,
dʑ for dz, and its hard consonants in some words. Numbers by CLDR's Slovak rules
(`lang/numbers/ord-sk.txt`, with tisíc unchanged after a count and the Czech-style plural `plural:
czech` in the rule engine), ordinals, dates, clock times, the euro and other currencies agreeing
with the amount (jedno euro, tri eurá, päť eur), abbreviations.

**Slovenian** (`sl`, also `slv`, `sl-si`, `slovene`; espeak voice `sl`, as the Piper `sl_SI` voice
uses), `lang/sl.lang`, written from the IPA Handbook's illustration of Slovene, Toporišič's
*Slovenska slovnica* and *Slovenski pravopis*. Neither the stress nor the quality of a stressed e
or o is written: the default is the second syllable from the end, long, with closed eː oː, and
`[respell.improved]` lists about 30 common words stressed elsewhere or with an open ɛː ɔː (otròk,
govorím, kakó, zeló, jêzik, sêstra). Unstressed e o are ɛ ɔ; ə in sem, before r between consonants
(vrt [ʋərt]) and for the fleeting e of -en, -er (teden, dober); l and v at the end of a syllable are
u̯ (improved) or w (compatible), v before a consonant at the start of a word u; regressive voicing
and final devoicing. **Compatible mode** follows espeak-ng 1.52's voice: the l-participle and words
in -aj, -oj stressed on the last syllable, an open ɔː when the next vowel is o (dobro, domov), the
prepositions v and z said with the next word keeping its stress (new option `fuse-keep`), h as h
before a consonant, its number words. Numbers by CLDR's Slovenian rules (`lang/numbers/ord-sl.txt`,
with the masculine cardinals for plain numbers and the units of the tens as written: enaindvajset),
the dual in the rule engine and in currency agreement (`plural: slovenian`, `plural slovenian`,
`currency-dual`: en evro, dva evra, trije evri, pet evrov), ordinals, dates, clock times,
abbreviations. Known gaps: the stress and vowel quality of words outside the list (pomóč, gospá,
jábolko), and tone, which the standard allows but does not need.

**Spanish** (`es`) is the first language on the Latin-script engine (`crates/uccharan/src/latin.rs`):
letter rules, the Spanish stress rule with written accents, secondary stress on alternate syllables,
two stresses on -mente adverbs, spirant b d g and nasal place across words inside a clause, Roman
numerals, acronyms spelled with Spanish letter names, and Spanish number words. Improved mode drops
the voice's open ɛ before n + consonant and its aɪ eɪ diphthong notation, and keeps d a stop after
l and n.

**Urdu and Sindhi** are written without most short vowels. uccharan reads them in two layers:
letter rules (each consonant carries a short vowel unless a vowel letter or mark follows, the
Hindi-type deletion, weight stress for Urdu and penultimate stress for Sindhi, and the consonant
pairs both voices say without a vowel), and a word table made from the 120,000 most frequent
Urdu and 61,000 most frequent Sindhi words of the AI4Bharat Sangraha corpus as espeak-ng's voices
read them in running text. The Urdu table holds the words the rules read differently (`ur.ucd`,
47 k entries, 543 KB). The Sindhi table (`sd.ucd`, 6.9 k entries, 120 KB) holds a model that
corrects the rules' reading of a word, sound by sound in its context, and the words that rules and
model together still get wrong. On the held-out sentences, words in the tables differ from
espeak-ng in 0.4 % (Urdu) and 0.9 % (Sindhi) of cases, other listed words in 0.9 % and 0.5 %, and
words outside the lists (about one word in thirty) in 48 % (Urdu) and 22 % (Sindhi; 30 % with the
rules alone). The same kind of model did not help Urdu (on the development sentences, words
outside the list went from 45.7 % wrong to 49.6 %: they are mostly foreign names, which the
rules already read as the voice's own rules do), so Urdu does not use one. Improved mode uses the same table,
reads ص and ظ as s and z, and reads the Urdu digits ۰–۹, which the espeak-ng voices skip. In the
browser the tables load with the language (`loadLanguage("ur")`).

**Persian** (`fa`, Iranian Persian) is written without most short vowels, like Urdu, but has
its own reference voice: espeak-ng's `fa`, the voice every Piper `fa_IR` voice was trained with
(amir, ganji, ganji_adabi, gyro, magnoliasis and reza_ibrahim; their configs name espeak voice `fa`,
and the symbols the voice writes, including its `q1` for ق and غ and its long marks, are all in
their phoneme tables). bolo-speech lists two of them, `fa_IR-amir-medium` and
`fa_IR-gyro-medium`, as sherpa-onnx voices that take uccharan's phonemes, and two Persian Pocket
TTS models (Cilla Mini and Lite) that read text. Compatible mode reads a word in two layers, as
for Sindhi: letter rules (`lang/fa.lang`: a consonant carries a short a unless a vowel letter or
mark follows, و and ی are vowels between consonants, a final ه after a consonant is eː,
penultimate stress) and a word table `fa.ucd` made from the 73,000 words that occur at least
twice in a Persian Wikipedia sample of the Leipzig Corpora Collection and in the HomoRich
sentences, as espeak-ng 1.52.0 reads them in running text: a model that corrects the rules'
reading sound by sound, and the 45,000 words that rules and model still read differently. Arabic
ي ك ى are read as Persian ی ک ی, the ZWNJ stays inside the word (کتاب‌ها is one word), numbers are
said with the reference's number words (bistˈopandʒ), and a full stop, comma, colon, semicolon,
question or exclamation mark written straight before a letter is said by its name, as the voice
says it (سلام.چطوری "salˈɑm nˈoqteː tʃetˈori"). On the held-out sentences the remaining
differences are mostly stress (53 % of the differing symbols) in words outside the list.

Improved mode (`src/fa.rs`) reads short vowels from a vowelled list of 36,765 words made from the
HomoRich G2P dataset (CC0), whose sentences come with a transcription that writes the ezafe; a
word not in the list is split into a listed stem and its affixes (the plural ها and های, the
comparative تر, ترین, the verbal prefixes می, نمی, ن, ب, the personal endings, the pronoun clitics
and the indefinite ی), and what is still unknown takes its vowels from the compatible reading.
Stress is put where Persian grammars put it: on the last syllable, the plural and comparative
included; not on personal endings, clitics, the copula or the ezafe (کتابم ketˈɑbam, کردند
kˈardand); on the verbal prefixes (می‌روم mˈiravam, نمی‌دانم nˈemidɑnam, نیامدند nˈajɑmadand);
prepositions and conjunctions unstressed. The ezafe (ketˈɑbe man, xɑnˈeje bozˈorɡ, ruje miz) is
added from two rates the list keeps for each word, how often it takes the ezafe before another
word of its clause and how often the word before it does, combined against the base rate; a written
ezafe (ۀ, هٔ) is always read, a word never seen with it (این, آن) never takes it, nor does a verb
or a word before a verb, preposition or conjunction; dates and the nouns that name a number take
it (دوازدهمِ مردادِ هزار و چهارصد و دو, ساعتِ ده). Numbers are said with CLDR's words, و between
them o. ق and غ are one sound, ɢ; long marks go. Not handled: homographs (کرد kard/kord, مرد
mard/mord), which need the sentence; Dari (`prs`) and Tajik (Cyrillic), which would need their own
vowel systems and word lists; a model that writes the short vowels (a diacritiser) would help the
words outside the list and could be added as an optional pack later.

**Bhojpuri and Maithili** have no espeak-ng voice; text in them given to espeak-ng is read with the
Hindi voice, so compatible mode reproduces that Hindi reading (the rows above measure it against
`espeak-ng -v hi`). Improved mode reads them as Bhojpuri and Maithili: ऐ औ as əi əu, vowel letters
इ उ after a vowel as vowels of their own, the avagraha (also typed as a Latin *s*: हs) as a
pronounced final ə, ड़ ढ़ as flaps, chandrabindu as a nasal vowel, the vowel before the past
suffix -ल- kept (रहलन ɾəhələn), unstressed copula and pronouns, Bhojpuri number words (दू, छव,
एगारह, पहिला), Kaithi script (U+11080–U+110CF) read as the Devanagari it transliterates to, and an
experimental romanised-Bhojpuri path (`--hinglish`). Bhojpuri has one sibilant (श ष are s), and
the second vowel of गइल and अउर may be written long (गईल, अऊर). Maithili says a word-final short
i or u of a native word before the consonant it is written after (अछि əicʰ, छथि cʰəitʰ, राति ɾaːit,
आँखि ãikʰ, मधु məudʰ, काल्हि kaːilh; learned words such as संस्कृति, शक्ति and स्थिति keep it in
place), reads नहि as nəi, श ष as s, व as b and क्ष as cʰ, makes ए ओ after a vowel a
short glide (कएल kəel), shortens e and o three syllables or more from the end (एकरा ekɾaː) and
holds the vowel of the avagraha (कऽ kəː); compatible mode keeps the reading of the letters as
written (अछि ˈʌcʰɪ). Sources and the points a native speaker should check are in
[docs/bhojpuri-maithili-review.md](bhojpuri-maithili-review.md). Hand-written gold sets, split before any work ([tools/eval/gold/bho](../tools/eval/gold/bho):
437 words, 153 sentences; [tools/eval/gold/mai](../tools/eval/gold/mai): 410 words, 134 of them with
Wiktionary's pronunciations via WikiPron, and 151 sentences), held-out halves:

| Held-out | Hindi-voice fallback (espeak-ng `hi`) | uccharan compatible | **uccharan improved** |
| --- | ---: | ---: | ---: |
| Bhojpuri words (224), exact | 62.9 % | 63.8 % | **96.4 %** |
| Bhojpuri sentences (82): PER / identical | 5.59 % / 28.0 % | 5.59 % / 28.0 % | **0.43 % / 91.5 %** |
| Maithili words (226), exact | 56.2 % | 54.0 % | **96.0 %** |
| — of which Wiktionary pronunciations | 62 % | 56 % | **90 %** |
| Maithili sentences (71): PER / identical | 12.55 % / 5.6 % | 12.61 % / 5.6 % | **0.36 % / 94.4 %** |

Apart from the Wiktionary items, the gold sets encode the grammars' descriptions as written down by
us, so they show that improved mode implements them, not that a native speaker would accept every
form. The first Maithili version showed why: it kept the final short i and u where they are written
(अछि əcʰɪ), its gold set said the same, and a native speaker corrected both (əicʰ). The hand-written
Maithili items were then rewritten to the corrected description, in both halves, so their held-out
half is no longer unseen; only the Wiktionary items are independent of the rules (119 of all 134
right, 110 before). Items to check with a native speaker are listed in
[docs/bhojpuri-maithili-review.md](bhojpuri-maithili-review.md).

### Arabic

**Arabic** (`ar`, also `ara`, `arb`, `ar-sa`, `arabic`; espeak voice `ar`) is Modern Standard
Arabic in the Arabic script, with or without its short-vowel marks (harakat). It has its own front
end, `crates/uccharan/src/ar/`, written from Ryding's *A Reference Grammar of Modern Standard
Arabic* (2005) and Holes's *Modern Arabic* (2004); espeak-ng was only run as a black box to
measure agreement and to see which habits compatible mode must keep. The Perso-Arabic handling of
Urdu, Sindhi and Kashmiri is shared where it applies (script detection, Arabic-Indic and Extended
Arabic-Indic digits, the Arabic comma, semicolon and question mark); Persian and Urdu letter forms
(ی ک ہ) are read as their Arabic letters.

The reading has two layers:

1. **Marks.** Written marks are kept: fatha, kasra, damma, the three tanwin, shadda (before or
   after the vowel), sukun, the superscript alif (هٰذَا), alif wasla (ٱ), hamza and madda as
   combining marks, presentation forms and the ﷲ ligature. A word missing marks gets them from a
   list of about 480 frequent words (pronouns, prepositions, particles, frequent verbs and nouns,
   months and days; `ar/words.txt`), then from rules: the article ال after و ف ب ك and لل, the lam
   assimilated to a sun letter (الشمس ʔaʃʃams) or kept with sukun before a moon letter; ا و ي ى
   as long vowels and the consonant before them as their onset, و and ي as diphthongs after a
   written fatha; hamza seats (إ i, أ a); ta marbuta (-a); tanwin with its alif; the plural و with
   its silent alif (كتبوا); a word-initial alif before two consonants as wasla with i (استخدام);
   and for the consonants left, syllables of the shape CV(C) with the vowel a, a final consonant
   without a vowel, CaCaC for a three-consonant word without the article (كتب katab), CaCC with it
   (الشمس), CaːCiC after a long a (طالب ṭaːlib). A diacritisation model pack replaces the rules
   for whole sentences. None is published (the licence of the text libtashkeel's model was trained
   on is unclear; see `DATA_LICENSES.md`), but you can build one from libtashkeel's weights with
   `tools/model_packs/libtashkeel.py` and load it from its path:
   `uccharan.load_pack("/path/to/diac-ar.ucd")` (Python), `--pack diac-ar.ucd` (command line, cargo
   feature `models`); see [architecture.md](architecture.md#model-packs).
2. **Reading.** Improved mode reads Modern Standard Arabic: emphatic consonants with ˤ, ج dʒ, خ x;
   **pausal forms** at the end of a clause (the final short vowel and the tanwin are not said, -an
   written with alif or alif maqsura is -aː, ta marbuta is -a: كِتَابٌ kitaːb, مَدْرَسَةٌ madrasa);
   **wasla** inside a clause (فِي الْبَيْتِ fiː lbajt); stress on a final superheavy syllable, else
   a heavy penult, else the antepenult, never on the article or a prefix. Compatible mode reads what
   espeak-ng's Arabic voice says for marked text, because that is what the voices learned: a letter
   without a mark has no vowel (a final ك without one is -ka), no pausal forms, the article said
   `ʔal` unless its lam carries sukun (then `al`), the lam written as a copy of the sun letter
   (التَّمْر ʔattːamr), long consonants written with ː for stops and doubled for the others, a
   diphthong as two vowels (يَوْمٌ jaumun), a vowel after ص ض ط ظ followed by `.`, the antepenult
   stressed with secondary stress two syllables away, and words written with ف ب ل ك س first
   read as prefix and rest, with secondary stress only unless the clause has no other stress.
   Unmarked words in compatible mode are completed by the same rule layer (or a model pack)
   and then read the same way, which is what a Piper Arabic voice hears.

**Voices.** bolo's catalogue has one phoneme-input Arabic voice, Piper `ar_JO-kareem` (`low` and
`medium`; espeak voice `ar`, the standard Piper symbol table of 159 symbols, which covers every
symbol uccharan writes for Arabic). Its training transcripts (github.com/AliMokhammad/arabicttstrain)
are fully marked, shadda before the vowel, and Piper's own runtime marks unmarked text with
libtashkeel before espeak-ng reads it, so it expects marked input; compatible mode with a
`diac-ar` pack built from libtashkeel's weights reproduces that pipeline. The other Arabic voices in bolo's catalogue (MMS,
Chatterbox, XTTS and the other server models) read text, not phonemes; normalise-only mode serves
them.

**Numbers** (`ar/numbers.rs`, `ar/norm.rs`), in Arabic, Arabic-Indic (٠–٩) and Extended
Arabic-Indic digits, with `.`, `٫` or a decimal comma, `,` or `٬` between groups: cardinals with
gender agreement (a following noun in -ة or -ات takes the feminine forms: ثلاث سيارات, ثلاثة كتب;
the counting form is masculine), the dual for 200, 2000, 2 million (مئتان, ألفان, مليونان), the
counted forms of thousand, million and billion (ثلاثة آلاف, أحد عشر ألفًا, مئة ألف), construct
before a noun; ordinals with the article (الـ5, القرن الـ21: الحادي والعشرون); decimals with
فاصلة; percent (بالمئة); money with the counted-noun forms of the unit and its hundredths (ر.س,
د.إ, ج.م, $, €, £, ₹: خمسون ريالا سعوديا, اثنا عشر دولارا وخمسون سنتا); dates with digits or
month names (Gregorian names of Egypt and the Gulf, their Levantine names, and the Hijri months
with هـ: الخامس عشر من مارس عام ألفين وأربعة وعشرين); clock times in the feminine ordinal with
الربع, الثلث, النصف, إلا ربعا (السابعة والربع مساء); years after عام and with م or هـ; units
(كم, م, سم, كغ, …); telephone numbers digit by digit; abbreviations (د. الدكتور, أ. الأستاذ, ق.م,
ص.ب, إلخ). Improved mode and normalise-only mode give them with their case endings (normalise-only
mode writes them without marks); compatible mode in pausal spelling, and with
`Normalize::EspeakLike` every number as a plain masculine cardinal (espeak-ng's own digit
readings come from its word list and are not reproduced).

**Measured.** Compatible mode on fully marked held-out text: 0.49 % PER (1,000 ClArTTS sentences),
5.36 % on the 104 marked Tatoeba sentences of the held-out half (much of it marked inconsistently).
Improved mode on the hand-written gold set (held-out half): 93.3 % of 45 words (100 % of the 25
marked ones, 84.2 % of 19 unmarked ones) and 3.74 % sentence PER, 1.35 % with a model pack built
from libtashkeel's weights; espeak-ng gets 48.9 % of the words (it reads no pausal forms).
Diacritisation with that pack:
12.8 % DER, 38.2 % WER on the ClArTTS held-out sentences (9.4 % and 22.2 % without case endings).
Details in [evaluation.md](evaluation.md#arabic).

**What is not there.** The rule layer cannot know case endings, the vowels inside a stem it has
not listed (يكتب jaktub, not jaktab) or which of several words an unmarked spelling is (من min or
man, ذهبت ðahabtu or ðahabat): where that matters, mark the text, or build a model pack and
read unmarked text with it.
Dialects are not covered. Compatible mode does not reproduce espeak-ng's word list (its stress and
reduced stress of listed words, its number words), only its rules for words it does not list.


### Mandarin

`cmn` (also `zh`, `zh-cn`, `zh-hans`, `zh-sg`, `zh-tw`, `zh-hant`, `zho`, `chi`): Mandarin in
simplified or traditional characters, read by its own front end (`crates/uccharan/src/zh/`) from
the `cmn` pack (0.8 MB, fetched on first use like the other word tables; nothing Mandarin is
compiled into the WebAssembly core but the reader). Traditional text is read with the
pronunciations of mainland Putonghua (its characters are looked up by their simplified forms);
Taiwanese Guoyu readings (垃圾 lèsè, 和 hàn) are not modelled.

- **Segmentation**: the most probable path through the words of jieba's dictionary (160 k words
  with their frequencies; MIT), as jieba does without its HMM for unknown words: a run no word covers
  is read character by character.
- **Readings**: a word's own reading where the pack has one (17 k words: polyphonic characters,
  lexical neutral tones, erhua), from the AOSP PinyinIME word list's syllables (Apache-2.0) with the
  tone of that syllable in the Unicode Han Database, and about 2,500 readings written for this
  project (`data/sources/cmn/readings.tsv`: 行 in 银行, 长 in 校长, 为 in 认为, 了 in 了解, the
  neutral tones of 东西, 朋友, 桌子, the reduplicated kinship terms); else each character's most
  frequent reading (Unihan `kHanyuPinlu`, then `kMandarin`), inside a word and alone. Context rules
  for one-character words: 只 after a numeral (zhī), 地 after an adverb (de), 长 before 大 得 出
  (zhǎng), 还 before 给 (huán), 里 after a noun (li), 得 after a pronoun (děi).
- **Tone sandhi** (improved mode): third tone before third tone inside a word (展览馆 zhán lán guǎn,
  but 小老虎 xiǎo láo hǔ) and between a one-syllable word and its neighbour (我很好 wǒ hén hǎo); 一
  and 不 (一定 yídìng, 一起 yìqǐ, 第一 dì yī, 不要 búyào, 看一看, 是不是); the half third tone ˨˩
  before another syllable of the clause.
- **Erhua**: a word read with the suffix r (一点儿, 玩儿, 哪儿) or a 儿 left alone after a word
  r-colours the syllable (`tjɐɚ`, `wɐɚ`); 女儿, 婴儿 and the like keep er.
- **Improved mode's symbols**: IPA with Chao tone letters after each syllable (˥ ˧˥ ˨˩˦ ˥˩, ˨˩ for
  the half third tone, none for the neutral tone), syllables of a word written together, no stress
  marks: 你好 `ni˧˥xau˨˩˦`, 中国 `ʈʂʊŋ˥kwo˧˥`, 学生 `ɕɥɛ˧˥ʂəŋ˥`.
- **Compatible mode** reproduces espeak-ng's `cmn` voice, which the Piper `zh_CN` voices were trained
  with: its reading of each character and of the words it reads as one (learnt from its output on
  the characters and on the dictionary's words, `data/sources/cmn/compat.tsv`), words matched left to
  right, longest first, 不 joined to a fourth tone, and its own number readings with
  `Normalize::EspeakLike` (groups of three digits with 千 and 万, 2,222 as 二 千 二百 二十二).
- **Without the pack** nothing is read (characters have no letters to fall back on); the pack is
  found like the other word tables (`ensure`, `UCCHARAN_DATA_DIR`, the cache, or `bundle`).
- **Not done yet**: a polyphone model for the readings no list has (g2pW); CC-CEDICT's readings
  (CC BY-SA, only possible as a separate pack); jieba's model for words that are in no dictionary,
  which decides some of the spaces in the `kokoro` profile. Cantonese is its own language, `yue` (below).
- **Kokoro.** The `kokoro` profile writes Mandarin as misaki's Chinese front end does (jieba's
  words, pypinyin's readings, IPA with tone arrows), which is what Kokoro-82M's Chinese voices
  were trained on: see [profiles](profiles.md#kokoro) and
  [the Kokoro guide](integrations/kokoro.md#mandarin).

Gold set (`tools/eval/zh_gold.py`, 160 hand-written sentences with polyphones, sandhi, neutral
tones, erhua, numbers and traditional characters; pinyin as said): held-out half, syllables
2.8 % wrong (tones 2.4 %, segments without tone 0.4 %), 88.8 % of sentences exact; on the tone
classes the reference can write (1 and 4 together, 2, 3, neutral) 2.4 % wrong against espeak-ng's
10.9 %.

### Cantonese

`yue` (also `yue-hk`, `zh-hk`, `zh-yue`, `zh-mo`, `yue-hant`, `yue-hans`, `cantonese`): Hong Kong
Cantonese in traditional characters (or simplified ones, read by their traditional forms), read
by the Mandarin front end (`crates/uccharan/src/zh/`: the same segmentation and tables, with
`jyutping.rs` for the sounds) from the `yue` pack (0.5 MB, fetched on first use like the other word
tables; the WebAssembly core gains 20 KB of reader and no table). Nothing comes from espeak-ng's
data or rules; it was only run as a black box.

- **Segmentation**: the most probable path through the words of rime-cantonese's word list (CC BY
  4.0, 103 k words, readings as said with their changed tones) with the frequencies of its
  `essay-cantonese.txt`. Simplified characters are looked up by their traditional forms (Unihan
  `kTraditionalVariant`, the most frequent form), and the variant forms of Hong Kong and Taiwan
  text by the standard forms of the list (為 → 爲, 裡 → 裏, 啟 → 啓: Unihan's semantic variants with
  the same reading and a much higher frequency).
- **Readings**: a word's own reading where the list has one; else each character's reading, ranked
  by rime-cantonese-upstream's `char.csv` (預設, 常用, 罕見) and the weights of
  `jyut6ping3.chars.dict.yaml` (Unihan `kCantonese` for characters the lists lack), inside a word
  the reading most words of the list give it. **Colloquial and literary readings**: where the list
  gives a word both (成日 seng4 / sing4, 生 saang1 / sang1) the colloquial one (the -eng -ek and
  -aang -aak finals) is taken; a character standing alone takes its colloquial reading (驚 geng1,
  聲 seng1, 平 peng4, 返 faan1, 使 sai2), and words keep theirs (學生 hok6 saang1, 生活 sang1 wut6,
  聽日 ting1 jat6). About 110 readings were written for this project
  (`data/sources/yue/readings.tsv`): sentence-final particles (嗎 maa3, 咪 mai6, 囉 lo1, 嘞 laak3),
  呢 ni1 "this" before a classifier, the resultative 到 dou2 (搵到, 聽唔到), the delimitative 下
  haa5 (睇下), 文 man2 in language names, 年 nin2 in 今年 and 出年.
- **Changed tones (變調)**: the list writes them in its words (銀包 ngan4 baau1, 舊年 gau6 nin2,
  廚房 cyu4 fong2, 電話 din6 waa2); rules add the high rising tone of a one-syllable name after 阿
  (阿陳 aa3 can2), of the second syllable of a reduplicated adjective before 哋 or 地 (紅紅哋 hung4
  hung2 dei2), 下 and 吓 after a one-syllable verb (haa5), and 只 after a numeral (zek3, for 隻).
- **Tones**: six (the nine traditional tones with the three entering tones of checked syllables
  -p -t -k written as tones 1, 3 and 6, as Jyutping does); improved mode writes Chao tone letters
  after each syllable: ˥ (55), ˧˥ (35), ˧ (33), ˨˩ (21), ˩˧ (13), ˨ (22), the same letter for a
  checked syllable of the same register; final stops unreleased (p̚ t̚ k̚), long aː against short ɐ,
  ɪŋ ɪk̚ ʊŋ ʊk̚, the syllabic nasals m̩ ŋ̍ (Help:IPA/Cantonese; Matthews and Yip 2011; Bauer and
  Benedict 1997), syllables of a word written together as in Mandarin's improved mode: 廣東話
  `kʷɔːŋ˧˥tʊŋ˥waː˧˥`, 食飯 `sɪk̚˨faːn˨`. Initial n- and ng- are kept (no n/l or ng/∅ merger).
- **Compatible mode** reproduces espeak-ng 1.52.0's `yue` voice the way Mandarin's does: its
  reading of each character and of the 4,000 words it reads as one (learnt from its output on the
  characters, on the list's and the frequency list's words and on HKCanCor's words and word pairs,
  `data/sources/yue/compat.tsv`), a syllabic ng said ŋ before ŋ (唔啱 `ŋ4 ŋˈaa1m`), and with
  `Normalize::EspeakLike` its number readings: numbers below ten thousand as one stretch (2,024 二
  千 二十 四), larger ones in stretches cut after the ten-thousands, which it says baak maan, and
  after 零 X 千; decimals digit by digit with no word for the point; stress on the last syllable of
  a stretch and on every other syllable from the first.
- **Voices**: espeak-ng has a `yue` voice, but no open voice trained on its phonemes is known:
  Piper has no Cantonese voice, and the Cantonese voices bolo-speech lists (CosyVoice, FireRedTTS,
  the cloud voices) read text, not phonemes. Compatible mode serves voices trained on espeak-ng's
  `yue` output; improved mode, voices trained on IPA or Jyutping-derived phonemes.
- **Not done yet**: a polyphone model for readings no list has; the n/l and ng/∅ mergers of
  younger speakers; Cantonese in other places (Guangzhou readings); Kokoro (no Cantonese voice).

Gold sets (`tools/eval/yue_gold.py`; Jyutping as said, written in improved mode's IPA by the same
notation):

| Set | Sentences | Syllables wrong | Tones wrong | Sentences exact | espeak-ng 1.52.0: syllables, tones wrong |
| --- | --- | --- | --- | --- | --- |
| Hand-written (`tools/eval/gold/yue/gold.tsv`), held-out half | 70 | 2.2 % | 1.9 % | 87.1 % | 15.1 %, 9.4 % |
| HKCanCor (recorded speech, CC BY 4.0), held-out half of the files | 4,226 | 5.9 % | 3.3 % | 58.8 % | 14.1 %, 9.6 % |

The hand-written set (140 sentences: polyphones, colloquial and literary readings, changed tones,
checked syllables, particles, numbers, simplified characters) was written for this project from
Matthews and Yip; the development half is at 0.7 %. HKCanCor transcribes speech of the 1990s with
its own character conventions (喇 for laa1, 哩 for ni1, 嚟 written 來 and 仲 written 重), which
make up about a quarter of the disagreement there.


**Hebrew** (`he`, also `heb`, `iw`, `he-il`, `hebrew`) is Modern Israeli Hebrew in the Hebrew
script, with or without its vowel points (niqqud). It has its own front end,
`crates/uccharan/src/he/`, written from Coffin and Bolozky's *A Reference Grammar of Modern Hebrew*
(2005), Glinert's *Modern Hebrew: An Essential Grammar* (2005), the Wikipedia articles "Modern
Hebrew phonology", "Help:IPA/Hebrew" and "Niqqud" and the Unicode Standard's description of the
Hebrew block. Nothing comes from espeak-ng or from Piper's phonemiser; both were only run as black
boxes.

The reading has two layers, as for Arabic:

1. **Points.** A pointed word is read as written: the vowel points (qamatz qatan written apart is
   o), hataf vowels, dagesh, the shin and sin dots, holam and shuruk written with ו, presentation
   forms (FB1D–FB4F); cantillation marks and meteg are ignored. An unpointed word gets its points
   from a hand-written list of about 830 frequent words (`data/sources/he/words.tsv`, in full spelling; the word table `he.ucd`, 8.5 KB, a pack like the other word tables), also
   after the prefixes ו ה ב כ ל מ ש and their combinations (וּ before ב מ פ and before a cluster,
   מֵ before a guttural, the doubled letter after the article, spirant ב כ פ after a prefix with
   shva), then from rules: ו and י between consonants are o and i, ה at the end is -a, ים and ות
   are -im and -ot, -ajim, the past-tense endings -ti and -nu, and the vowel a for the consonants
   left. Acronyms with gershayim are read as words (צה״ל *tsahal*, דו״ח *duaχ*) or from the list.
2. **Reading.** b/v, k/χ, p/f by dagesh; vowel letters that are not said; vocal and silent shva;
   the furtive patah of a final ח ע הּ (רוּחַ *ˈʁuaχ*); final forms; the geresh of loan sounds
   (ג׳ dʒ, ז׳ ʒ, צ׳ tʃ); the maqaf joins two words that are read apart.

**Improved mode** reads Modern Hebrew: ח and כ are χ, ר is ʁ, ע and א are a glottal stop only
between vowels, tsere before י is ej, ָיו is -av, a final הּ is not said. Shva is vocal (e) at the
start of a word after a sonorant or ב ו (the prefixes be-, ve-) and before a guttural or the same
consonant, but not in other initial clusters (סְפָרִים *sfaˈʁim*, שְׁמוֹנֶה *ʃmoˈne*); inside a
word it is vocal under the second of two shvas, before the same consonant and under a doubled
letter after a one-letter prefix. Stress is on the last syllable except in segolates (סֵפֶר
*ˈsefeʁ*, יוֹדַעַת *joˈdaʔat*), before a furtive patah, in -ajim (בַּיִת *ˈbajit*, יוֹמַיִים), before
the past-tense endings -ti, -ta, -nu and in -eha, -eχa, and where the list marks it (לָמָּה
*ˈlama*). With a `diac-he` pack loaded, improved mode keeps the list's reading for listed words
and takes the model's points for the others.

**Compatible mode** writes what Piper's Hebrew voice learned: every qamatz is a, the last syllable
of a word of three or more syllables is stressed and the first of a word of two unless it ends in a
vowel, shva is vocal at the start of a word, after a silent shva and under a letter with dagesh
(also at the end: אַתְּ *atˈe*), the furtive patah is read after its consonant (רוּחַ *ʁuχˈa*), א
and ע are a glottal stop only before a vowel written with ו, and g is the ASCII letter. Three habits
of that phonemiser are **not** copied, because they lose sounds: it drops the vowel of holam
written on a letter (לֹא is said as nothing, הַכֹּל *hakl*), says a final ה before punctuation as
h, and drops numbers. Most of the remaining disagreement on held-out text comes from these.

**Model pack (not published).** A `diac-he` pack (10.6 MB as 16-bit floats, 5.3 M parameters)
holds Nakdimon (Gershuni and Pinter, 2022): a character embedding, two bidirectional LSTMs of 400
units and three classifiers (vowel point, dagesh, shin/sin dot), the same weights Piper's Hebrew
phonemiser runs. uccharan does not publish it, because the Nakdimon corpus the model was trained
on has no licence (see `DATA_LICENSES.md`); build it with `tools/model_packs/nakdimon.py` and load
it from its path. uccharan runs it with its own Rust code (`model/nakdimon.rs`, an LSTM added to `model/nn.rs`); converted by
`tools/model_packs/nakdimon.py`, whose NumPy forward pass agrees with onnxruntime to 2·10⁻⁶ in
probability. On the 1,000 Tatoeba development sentences, 992 get exactly the points Piper's
onnxruntime model gives (the rest differ where 16-bit weights tip a close call).

| Held-out (Tatoeba, 2,000 sentences, unpointed) | PER against Piper's phonemiser | without stress | sentences identical |
| --- | ---: | ---: | ---: |
| uccharan compatible, rule layer | 15.37 % | 15.22 % | 8.8 % |
| uccharan compatible + a `diac-he` pack | 3.46 % | 2.99 % | 61.3 % |
| the reader alone (both read the pack's points) | 3.34 % | 2.87 % | 61.5 % |
| espeak-ng 1.51 `he` | 48.83 % | 42.76 % | 0.0 % |

The pack's own accuracy on Nakdimon's modern test set (`tests/new`, 1,670 lines, 92,719 letters,
held out from its training): 3.65 % of letters with a wrong point (vowel, dagesh or dot), 10.6 % of
words with one. Improved mode on the hand-written gold set (held-out half, 54 words and 13
sentences; stress scored, glottal stop not): 92.6 % of words, sentence PER 3.60 % with the rule
layer and 6.43 % with a pack (61.5 % of sentences exact with it, 46.2 % without); espeak-ng
reaches 20.4 % of words.

**Voices.** The Piper voice `he_IL-saspeech-medium` (rhasspy/piper-voices; SASPEECH, OpenSLR 134)
has `phoneme_type: hebrew` and needs Piper 1.6's Hebrew phonemiser, which is what compatible mode
follows; bolo can fetch it with `piper:he_IL-saspeech-medium`, and its `espeak.voice` is `he`, so a
pipeline that sends it espeak-ng's phonemes gets the wrong ones. Phonikud's voices
(`Phonikud/phonikud-tts-checkpoints`, `Phoonnx/vits-he_il-*-phonikud`) are trained on Phonikud's
phonemes, which mark stress and vocal shva from a larger model; they are not in bolo's catalogue and
uccharan does not target them.
### Japanese

**Japanese** (`ja`, also `jpn`, `ja-jp`, `japanese`; espeak voice `ja`) is read in kana and kanji,
with its own front end, `crates/uccharan/src/ja/`. Japanese is written without spaces and a kanji
has several readings (on and kun readings, voiced in compounds by rendaku: 人々 ひとびと, 本棚
ほんだな), so the words and their readings come from a dictionary, not from rules:

1. **Dictionary and segmentation** (`ja/dict.rs`). The `ja` pack (3.3 MB; BSD-3-Clause) is the
   dictionary of Open JTalk 1.11: NAIST-jdic's 487 k words with their part of speech, word cost,
   pronunciation in katakana and accent type, and its 1,377 × 1,377 connection-cost matrix. Each
   clause is read as a lattice of the dictionary words that start at each letter, plus MeCab-style
   unknown words for runs of kanji, kana and katakana, and the path of least word and connection
   cost wins (Viterbi). The full lattice was kept: a longest-match reader would need no matrix
   (0.9 MB of the pack) but cannot tell は the particle from は in はし, nor 日本 from the 日 of 日本語.
   The pack is fetched like a word table the first time Japanese is used (Python; Rust with the
   `download` feature) and is not in the npm package (pass its bytes to `loadLanguage("ja", bytes)`
   or serve it as `data/ja.ucd`). It is built by `tools/ja_dict.py`, which downloads the Open JTalk
   source release, checks its SHA-256 and runs `lexgen ja`; two readings the dictionary ranks below
   a rarer one are preferred by hand (`data/sources/ja/prefer.tsv`: 日本 にほん, 辺 へん). The
   UniDic-CSJ entries Open JTalk adds (302 k, mostly rare inflected forms and names) are left
   out: with them the pack is 11.4 MB and the readings of the dev set are unchanged (kana error
   rate 0.53 % either way).
2. **Kana to phonemes** (`ja/kana.rs`). The dictionary's pronunciation already has the long vowels
   (東京 トーキョー, 学生 ガクセー) and the particles は へ を as ワ エ オ; the volitional う after an
   o is lengthened (ましょう). Morae are read with the small kana (きゃ, ファ, ティ), the geminate ッ
   and the moraic nasal ン by what follows. **Compatible mode** writes what espeak-ng's `ja` voice
   says for that kana, found by running it as a black box: ä e̞ i o̞ ɯᵝ, ɽ, kʲ for きゃ, ン as ŋ n
   m ɴ or a nasal vowel ũ by the next sound, ッ as a doubled consonant (ʔ before a vowel), ー as the
   vowel written again (iː for i), primary stress on the second-last syllable and secondary stress
   on every other syllable from the first that is not next to it. Phrases (a content word with the
   particles and auxiliaries after it, compound nouns joined) are its words. **Improved mode**
   writes broad IPA after Vance 2008 (*The Sounds of Japanese*), Labrune 2012 (*The Phonology of
   Japanese*) and Wikipedia's Help:IPA/Japanese: a i ɯ e o, ː, ɕ tɕ ts, z ʑ between vowels and
   dz dʑ elsewhere, ɲ ç before i, ɸ, ɾ, ɰ, the moraic nasal by place (m n ŋ ɲ, ɰ̃ before a vowel,
   approximant or fricative, ɴ at the end), geminates, and devoiced high vowels between voiceless
   consonants and in です, ます at the end of a clause (学生 ɡakɯ̥seː, です desɯ̥).
3. **Pitch accent** (improved mode). The accent nucleus is written ꜜ after the accented mora
   (箸が haꜜɕiɡa, 橋が haɕiꜜɡa, 端が haɕiɡa): the first word's accent type, then the dictionary's
   accent chain rules for each word joined to the phrase (compounds: kept, on the first mora of
   the second part, on the last mora of the first, flat; particles and auxiliaries: kept, or moved
   to them after a flat or an accented word), in the notation of Open JTalk's dictionary. Numbers
   read by the normaliser carry no accent, and phrases are not split further into accent phrases
   (a long compound or a sentence-final particle may want its own).

**Numbers** (`ja/num.rs`), in ASCII or full-width digits and in kanji (三百二十, 二〇二四),
in every mode: cardinals into the 京 (10¹⁶) (300 さんびゃく, 600 ろっぴゃく, 3000 さんぜん, 8000 はっせん, 1000万
いっせんまん, 1兆 いっちょう), with the sound changes counters cause: 本 匹 杯 (1 いっぽん, 3 さんぼん,
6 ろっぽん, 8 はっぽん, 10 じゅっぽん, 100 ひゃっぽん, 1000 せんぼん), 分 and 歩 (いっぷん, さんぷん,
よんぷん), 個 回 か月 件 (いっこ, ろっかい), 階 軒 (さんがい), 冊 歳 点 頭 (いっさつ, はっさい), 人
(ひとり, ふたり, よにん, しちにん; 21人 にじゅういちにん), 日 (ついたち after a month, else いちにち;
ふつか … とおか, じゅうよっか, はつか, にじゅうよっか), 月 (しがつ, しちがつ, くがつ), 時 (よじ,
しちじ, くじ), 年 (よねん), 円 (よえん), 歳 (はたち), %, ページ and the other counters of `ja/num.rs`; ordinals with 第 (第1回
だいいっかい); decimals (3.14 さんてんいちよん); ¥ $ € £ before an amount and 円 after it (¥1,500
せんごひゃくえん); dates (2024年3月1日); clock times (10:30 じゅうじさんじゅっぷん, 4時 よじ);
telephone-style digit strings digit by digit. Normalise-only mode writes these numbers in hiragana
and leaves the rest of the text as written (kanji numerals included).

**Voices.** bolo's Japanese voices are Kokoro's (`jf_alpha`, `jf_gongitsune`, `jf_nezumi`,
`jf_tebukuro`, `jm_kumo`), which were trained on misaki's Japanese front end (kana from UniDic
through fugashi, written in misaki's own symbols); Kitten's Japanese takes the same symbols. The
`kokoro` profile writes those symbols (ɕ ʨ ʥ ʦ ʣ, ɯ, ɨ after a sibilant or palatal onset, kʲi,
βa for わ, ʔ for っ, ɴ m ŋ ɲ n for ん, ː, one group per dictionary word) from this dictionary's
readings; misaki's tokens come from UniDic, so the spaces between words can differ. espeak-ng's
`ja` voice has no open voice trained on it that bolo uses, and the official Piper voice list has no
`ja_JP` voice; compatible mode follows espeak-ng as the reference all the same.

**Measured** (held-out halves, never used for tuning; details in
[evaluation.md](evaluation.md#japanese)). Readings against the furigana Tatoeba members wrote or
reviewed: 0.79 % kana error rate, 92.7 % of 1,987 sentences exact. Compatible mode against
espeak-ng 1.51 reading the same kana: 0.34 % PER (0.32 % without stress), 98.4 % of 2,000
sentences identical. Improved mode on the hand-written gold set: 40 of 41 items (97.6 %). Speed:
1.4× espeak-ng on one thread (uccharan on the text, espeak-ng on its kana).

**What is not there.** Words the dictionary does not have are read by their kanji one at a time
(unknown names, new words), and the dictionary's choice between readings of the same spelling
(間 あいだ or ま, 他 ほか or た, 市場 しじょう or いちば) is right most of the time, not always. Pitch
accent is a first version (above). Kanji numerals are not rewritten in normalise-only mode.
