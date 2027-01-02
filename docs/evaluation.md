# Evaluation

Every number on this page comes from a run on the development machine (4 shared vCPUs, no GPU;
the machine was busy with other work, see "Speed") on 2026-11-13. The raw results are in
[`tools/eval/results`](../tools/eval/results) and [`tools/bench/results`](../tools/bench/results);
the commands to repeat each run are given in each section. The reference is espeak-ng **1.52.0**,
called through its library API (the path Piper and `phonemizer` use).

uccharan makes four separate claims, and each is measured separately:

1. **Compatible mode matches the reference** closely enough that existing voices work → agreement
   and end-to-end tests.
2. **Improved mode is more correct than the reference** → hand-curated gold sets.
3. **Both are faster than the reference** → benchmarks.
4. **The Kokoro English front end matches misaki**, the G2P Kokoro's English voices were trained
   on → section 6.

## 1. Agreement with the reference (compatible mode)

```sh
python tools/eval/run_eval.py --lang en-us --set heldout --words --out tools/eval/results
```

### Data

| Set | Source | Sentences | Used for tuning? |
| --- | --- | --- | --- |
| `en_dev`, `hi_dev` | Tatoeba (CC BY 2.0 FR) | 2 000 each | yes |
| `en_heldout`, `hi_heldout` | Tatoeba, disjoint ids | 3 000 each | **no** |
| `en_prose` | *The Adventures of Sherlock Holmes* (public domain) | 1 000 | **no** |

Words: `en_words_frequent` (5 000 frequent Tatoeba words in CMUdict), `en_words_rare` (3 000 CMUdict
words never seen in Tatoeba: mostly surnames and place names), `en_words_oov` (1 997 words not in
CMUdict), `hi_words_heldout` (3 096 distinct words of the Hindi held-out sentences).

### Metrics

Phoneme error rate (PER) = edit distance between the two NFD codepoint sequences divided by the
reference length; stress marks and spaces count as symbols. "Exact" = identical sentence. "Piper
shape" compares the per-sentence strings with clause punctuation that Piper feeds its voices.
Numbers are read in the reference's style for this comparison (`--normalize espeak`).

### Held-out results

| Language (voice) | Set | PER | PER without stress | Exact sentences | Piper-shape PER | Piper-shape exact |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| en-US (`en-us`) | Tatoeba held-out | **1.16 %** | 0.94 % | 76.8 % | 1.13 % | 76.7 % |
| en-US (`en-us`) | Sherlock Holmes | 1.40 % | 1.15 % | 49.3 % | 1.40 % | 48.0 % |
| en-GB (`en-gb-x-rp`) | Tatoeba held-out | **1.39 %** | 1.15 % | 72.5 % | 1.36 % | 72.4 % |
| en-GB (`en-gb-x-rp`) | Sherlock Holmes | 1.51 % | 1.25 % | 45.3 % | 1.51 % | 44.2 % |
| Hindi (`hi`) | Tatoeba held-out | **0.09 %** | 0.08 % | 99.1 % | 0.09 % | 99.0 % |

For comparison, the development sets (which the rules were tuned on) give en-US 1.16 %, en-GB 1.41 %,
Hindi 0.15 %: held-out and development agree, so the rules are not over-fitted to the development
sample.

**German, Dutch and French** (`de`, `nl`, `fr`; FLORES-200 devtest, 1,012 sentences each; development sets are FLORES dev). The first scoring, each done once with letter rules and larger word tables, gave PER 1.29 % (German; 1.30 % before two small fixes found on other data), 1.91 % (Dutch) and 0.98 % (French). A letter-to-sound model was then added to the word tables: back-off tables over letter contexts, trained on the full word lists (139 k German, 80 k Dutch, 100 k French words), with stress marks chosen so that the language's own stress rule gives the reference pattern. It reads words the table does not list, and the tables now keep only the words the model and the rules get wrong (`de.ucd` 54 k → 16 k entries, 748 → 357 KB; `nl.ucd` 41 k → 12 k, 512 → 231 KB; `fr.ucd` 24 k → 12 k, 225 → 170 KB). The model's settings were chosen on words held out of its own training list (every tenth word: German 62.1 → 69.0 % of those words right, Dutch 48.6 → 59.4 %, French 83.7 → 86.4 %), not on FLORES. The FLORES-200 held-out sentences were then scored again (one earlier variant of the model was also scored on them: German 1.10 %, Dutch 1.71 %, French 0.85 %), so these are not first scorings:

| | PER | Without stress | Identical sentences | Sentences without digits | Listed words wrong | Words outside the list wrong |
|---|---|---|---|---|---|---|
| German | **1.01 %** (was 1.29 %) | 0.57 % | 59.0 % | 0.82 % | 0.1 % of 16,360 | 46.7 % of 811 (was 53.8 %) |
| Dutch | **1.77 %** (was 1.91 %) | 1.11 % | 37.3 % | 1.39 % | 1.8 % of 18,370 | 54.7 % of 803 (was 60.4 %) |
| French | **0.85 %** (was 0.98 %) | 0.69 % | 57.2 % | 0.65 % | 1.6 % of 19,592 | 32.4 % of 330 (was 34.6 %) |

Speed against the same espeak-ng voices with the model in place (throughput on the held-out sentences, one thread, a busy machine): German 2.4×, Dutch 1.8×, French 2.8× at first; after the model's run-time was rewritten (same output on every development and held-out sentence) German 5.8×, Dutch 3.2×, French 5.9×. The tables also got a key filter of one byte per entry, so the files are 4 to 10 % larger than the sizes above (`de.ucd` 373 KB, `nl.ucd` 242 KB, `fr.ucd` 181 KB).

Known gaps: German and Dutch stress of long compounds and names outside the lists; Dutch final d before brackets and dashes, and "een" read as the numeral in some contexts; French liaison before h aspiré and before numbers, the stress of *sont* and *ont* before a participle, spaces as thousands separators (all four were worked on after 0.5.0: see "French gaps, Danish words, Catalan sandhi and spaced numbers" below).

**Thirteen more Latin-script languages** (FLORES-200 devtest, 1,012 sentences each, each scored once; the development half is FLORES dev; European Portuguese uses the same sentences as Brazilian Portuguese). Word groups are counted on the sentences whose words align with the reference's. Speed is throughput on one thread against the espeak-ng voice, measured after the run-time rewrite (before it: Turkish 0.9×, Czech 0.7×, Finnish 0.7×, Norwegian 0.9×, Polish 1.0×).

| language | voice | PER | without stress | without digits | identical sentences | in table | other listed | outside list (words) | speed |
|---|---|---|---|---|---|---|---|---|---|
| Italian | `it` | 0.53 % | 0.38 % | 0.37 % | 76.0 % | 0.5 % | 0.1 % | 31.6 % (503) | 4.6× |
| Portuguese (Brazil) | `pt-br` | 0.61 % | 0.38 % | 0.40 % | 61.8 % | 0.7 % | 0.8 % | 41.0 % (490) | 5.1× |
| Portuguese (Portugal) | `pt` | 0.84 % | 0.66 % | 0.60 % | 49.8 % | 1.5 % | 1.8 % | 49.0 % (484) | 5.2× |
| Polish | `pl` | 1.12 % | 0.83 % | 0.92 % | 36.7 % | 3.4 % | 2.6 % | 29.8 % (1058) | 3.1× |
| Turkish | `tr` | 0.68 % | 0.37 % | 0.47 % | 66.8 % | 0.1 % | 0.0 % | 22.0 % (1087) | 2.7× |
| Czech | `cs` | 1.31 % | 0.79 % | 1.07 % | 45.8 % | 1.1 % | 2.9 % | 9.2 % (501) | 1.8× |
| Swedish | `sv` | 1.32 % | 0.95 % | 0.83 % | 59.8 % | 0.1 % | 0.0 % | 32.3 % (1161) | 3.7× |
| Catalan | `ca` | 1.44 % | 1.30 % | 1.10 % | 32.2 % | 4.4 % | 2.3 % | 39.8 % (553) | 4.9× |
| Romanian | `ro` | 0.96 % | 0.40 % | 0.86 % | 51.7 % | 0.1 % | 0.0 % | 48.2 % (629) | 3.3× |
| Hungarian | `hu` | 1.34 % | 0.90 % | 0.95 % | 48.9 % | 1.9 % | 0.2 % | 2.0 % (1121) | 13.1× |
| Finnish | `fi` | 1.36 % | 1.06 % | 1.08 % | 30.3 % | 5.7 % | 4.5 % | 24.2 % (1938) | 1.7× |
| Norwegian Bokmål | `nb` | 0.96 % | 0.83 % | 0.46 % | 69.2 % | 1.3 % | 0.0 % | 15.3 % (1119) | 2.3× |
| Danish | `da` | 1.95 % | 1.23 % | 1.49 % | 43.2 % | 0.7 % | 0.4 % | 62.3 % (930) | 27.1× |

**Capitals, Roman numerals and single letters: all seventeen Latin-script languages scored again.**
After the scores above, four things were changed on the development sentences and on probes of the
reference voices, and every held-out half was then scored once more (a documented re-score: the
second for most languages, the third for German, Dutch, French and Hungarian). (1) A token in
capitals is spelled only when it has two or three letters or no vowel; longer capitals with a vowel
are read as a word (`NATO`, `COVID`), and a short one is spelled even when its letters make a word,
apart from a few small words per language. Finnish, Hungarian and Czech put the main stress of a
spelled abbreviation on its first letter; Turkish capital I is the dotless letter. (2) Roman
numerals follow each voice: cardinals up to 49 (Spanish, Catalan, Czech, Romanian; any value in
Portuguese), "römisch" + cardinal (German), cardinal + "romain" (French), ordinals (Italian,
Danish), letters like any abbreviation (Dutch, Polish, Turkish, Swedish, Hungarian, Finnish,
Norwegian). A fault that read `IV` as five and `IX` as ten in every language was fixed with it.
(3) Catalan: final s and ʃ are voiced before a word written with h and a vowel, ʃ and z before
voiced sounds, the conjunction *i* is a glide before a vowel; Spanish and Catalan read a single
consonant letter by its name. (4) Finnish tens after a hundred carry secondary stress
(`kˈolmesˌataː vˌiːsikymmentæ`).

| language | PER before | PER now | without digits | identical sentences |
|---|---|---|---|---|
| Spanish | 0.74 % | **0.55 %** | 0.32 % | 68.1 % |
| German | 1.01 % | **0.95 %** | 0.77 % | 59.3 % |
| Dutch | 1.77 % | **1.69 %** | 1.32 % | 37.8 % |
| French | 0.85 % | **0.79 %** | 0.59 % | 57.7 % |
| Italian | 0.66 % | **0.53 %** | 0.37 % | 76.0 % |
| Brazilian Portuguese | 0.67 % | **0.61 %** | 0.40 % | 61.8 % |
| European Portuguese | 0.89 % | **0.84 %** | 0.60 % | 49.8 % |
| Polish | 1.33 % | **1.19 %** | 0.92 % | 36.4 % |
| Turkish | 0.72 % | **0.68 %** | 0.47 % | 66.8 % |
| Czech | 1.40 % | **1.32 %** | 1.07 % | 45.2 % |
| Swedish | 1.51 % | **1.44 %** | 0.83 % | 59.1 % |
| Catalan | 1.86 % | **1.51 %** | 1.18 % | 29.2 % |
| Romanian | 1.00 % | **0.97 %** | 0.86 % | 51.7 % |
| Hungarian | 1.44 % | **1.37 %** | 0.95 % | 48.7 % |
| Finnish | 1.64 % | **1.57 %** | 1.08 % | 30.1 % |
| Norwegian | 1.11 % | **1.03 %** | 0.46 % | 68.7 % |
| Danish | 2.26 % | **2.22 %** | 1.78 % | 37.5 % |

The table of the thirteen languages above shows the numbers of the latest scoring (below) in every column. Words outside the
word lists are now wrong in: German 46.6 %, Dutch 53.7 %, French 31.6 %.

Hungarian was scored a second time. The first scoring gave PER 2.08 % (without digits 1.61 %, identical sentences 19.3 %; listed words outside the table 6.6 % wrong): the voice gives about 2,400 frequent words only secondary stress at the end of a clause, and reads numbers from 10,000 with one stress per group of three digits, 2,000 and 2,000,000 as one word. Both were added from the word list's clause-final readings and from number probes (development half 1.92 → 1.38 %), not from the held-out half.

**French gaps, Danish words, Catalan sandhi and spaced numbers: the Latin-script languages scored
again.** After the release of 0.5.0 the following was changed on the development sentences and on
probes of the reference voices (espeak-ng 1.52.0), and every held-out half was then scored once more
(a documented re-score; the first scoring of the Belgian and Swiss French voices). (1) French: in
compatible mode a word written with h first blocks liaison unless it is on a list of h-muet words
(the reference treats h as aspirated by default), and improved mode uses the h-aspiré words of the
usual dictionaries; number words keep or drop their final consonant by what follows (*six
enfants*, *six livres*, *neuf ans*); *ont* and *sont* lose their stress after a clitic pronoun
(*ils ont*, *n'en ont*, *y sont*); the voice reads *son* after *de* and *le* as the stressed noun;
`fr-be` and `fr-ch` voices (septante, huitante, nonante). (2) Numbers: compatible mode joins groups
of three digits only across an ordinary space, as the reference voices do; after a no-break or
thin space (U+00A0, U+2009, U+202F, common in news text) the groups are read as numbers of their
own, and a group with a leading zero as the voices read it (`000` "zero-zero zero"). Improved mode
joins groups across all of these spaces. (3) Danish: 13,600 more words (Leipzig Corpora Collection
`dan_news_2020_1M`, seen at least five times) were added to the word list and 41,000 rarer ones
only train the letter-to-sound model (`data/sources/da/train.tsv`); `da.ucd` grew from 490 to
658 KB. (4) Catalan: the conjunction *i* is a glide after a word written with a vowel last and
before a word written with a vowel or h first except *u*; *hi*, *ho*, *lo* and final unstressed i
and u become glides before a vowel; *o* is w between vowels; a final r is a tap before a vowel and
a trill after a stressed vowel before a consonant; p stays voiceless before l. Development PER:
French 0.80 → 0.63 %, Danish 2.21 → 1.94 %, Catalan 1.56 → 1.48 %, Spanish 0.63 → 0.62 %, Czech
1.30 → 1.29 %, the others unchanged.

| language | PER before | PER now | without stress | without digits | identical sentences |
|---|---|---|---|---|---|
| Spanish | 0.55 % | **0.54 %** | 0.43 % | 0.32 % | 68.3 % |
| French | 0.79 % | **0.63 %** | 0.54 % | 0.54 % | 64.7 % |
| French (Belgium), `fr-be` | — | **0.63 %** | 0.54 % | 0.54 % | 64.6 % |
| French (Switzerland), `fr-ch` | — | **0.62 %** | 0.53 % | 0.54 % | 64.6 % |
| Polish | 1.19 % | **1.12 %** | 0.83 % | 0.92 % | 36.7 % |
| Czech | 1.32 % | **1.31 %** | 0.79 % | 1.07 % | 45.8 % |
| Swedish | 1.44 % | **1.32 %** | 0.95 % | 0.83 % | 59.8 % |
| Catalan | 1.51 % | **1.44 %** | 1.30 % | 1.10 % | 32.2 % |
| Romanian | 0.97 % | **0.96 %** | 0.40 % | 0.86 % | 51.7 % |
| Hungarian | 1.37 % | **1.34 %** | 0.90 % | 0.95 % | 48.9 % |
| Finnish | 1.57 % | **1.36 %** | 1.06 % | 1.08 % | 30.3 % |
| Norwegian | 1.03 % | **0.96 %** | 0.83 % | 0.46 % | 69.2 % |
| Danish | 2.22 % | **1.95 %** | 1.23 % | 1.49 % | 43.2 % |

German, Dutch, Italian, both Portuguese voices and Turkish did not change. The `fr-be` and `fr-ch`
voices are scored on the French sentences (the Belgian and Swiss readings differ from the French
one only in 70–99). Words outside the word lists are now wrong in: French 31.5 % (333 words),
Catalan 39.8 % (553), Danish 62.3 % (930; was 68.1 % of 1,025).


**Spanish** (`es`, FLORES-200 devtest, 1,012 sentences, scored once): PER **0.74 %**, without
stress 0.57 %, identical sentences 66.3 %; sentences without digits 0.45 %. Development set (FLORES
dev, used for the rules): 0.73 %.

**Urdu and Sindhi** (FLORES-200 devtest, 1,012 sentences each; `python tools/eval/run_eval.py --lang
ur --set heldout`): PER **1.44 %** (Urdu) and **1.52 %** (Sindhi), without stress 1.08 % and 1.15 %,
identical sentences 56.1 % and 51.1 %. The word tables are built from corpus word lists (120 k Urdu,
61 k Sindhi words), not from FLORES, but they contain many held-out words, so word errors are
reported by group (aligned sentences only):

| Held-out words | Urdu: words / differ | Sindhi: words / differ |
| --- | ---: | ---: |
| in the word table | 13,517 / 0.4 % | 7,950 / 0.4 % |
| in the word lists, read by the letter rules | 8,296 / 0.9 % | 11,335 / 0.8 % |
| outside the word lists | 719 / 47.6 % | 895 / 29.8 % |

This is the second scoring of these held-out halves. The first (with 40 k / 20 k-word tables and the
earlier letter rules) gave PER 2.18 % and 2.79 %; its "outside the table" figure of 27 % counted
words with attached Arabic punctuation (گیا۔) as outside the table, so it is not comparable with the
last row. Development halves: Urdu 2.17 → 1.49 %, Sindhi 2.79 → 1.45 %.

**A correcting model for words outside the lists (Sindhi).** The word-table model of the
Latin-script languages reads spellings; Urdu and Sindhi spellings leave out most short vowels, and a
model on the spelling alone was worse than the letter rules (every tenth word of the lists held out
of training, whole word with stress: Urdu 41.6 % against 55.3 % for the rules, Sindhi 38.7 % against
70.4 %). A model that reads the rules' reading and corrects it was better on those words (Urdu
61.5 %, Sindhi 74.8 %). In running text (development sentences, words outside the lists) it helped
Sindhi (28.4 % wrong → 21.6 %; 19.4 % when a change of stress alone is not taken) and hurt Urdu
(45.7 % → 49.6 %; 47.0 % with that guard; with contexts seen at least 3 or 6 times 47.9 % and
48.2 %): Urdu's unlisted words are mostly foreign names, which the rules already read as the
voice's own rules do. So Sindhi uses the model and Urdu keeps its table of exceptions. The Sindhi
held-out half was scored a third time with it: PER **1.30 %** (was 1.52 %), without stress 0.90 %,
identical sentences 54.9 %, sentences without digits 0.70 %; words in the table 0.9 % wrong
(4,257), other listed words 0.5 % (15,028), words outside the list 21.9 % (895; was 29.8 %: 100
words fixed, 29 broken). Development half 1.45 → 1.23 %. `sd.ucd` 209 → 120 KB.

**Greek** (`el`; FLORES-200 devtest, 1,012 sentences, scored once; the rules were written on FLORES
dev). Reference: espeak-ng **1.51**, voice `el`, through its library (the system espeak-ng of the
measuring machine, a shared 4-vCPU Linux container; the other rows used 1.52.0). Greek has no word
table: letter rules only, written from grammars and phonetic descriptions (see
[languages.md](languages.md)). Development set while the rules were written: 5.69 % (first
version, no number words) → 1.09 %.

| set | PER | without stress | without digits | identical sentences | Piper-shape PER | speed |
|---|---|---|---|---|---|---|
| held-out | **0.99 %** | 0.83 % | 0.78 % (808) | 58.8 % | 0.98 % | 3.1× |
| development | 1.09 % | 0.95 % | 0.86 % (777) | 59.3 % | 1.09 % | |

Errors on the held-out set: stress 31 %, vowels 29 % (mostly synizesis the voice makes in some words
and not in others), consonants 21 %, word boundaries 7 % (English words, ό,τι, numbers the voice
joins). Speed: throughput on one thread against the same voice, `compare.py --rounds 15 --threads
1`, 294 k words/s against 96 k (p50 per sentence 75 µs against 236 µs); in the same run Spanish
gave 2.0× ([`compare_el_linux.json`](../tools/bench/results/compare_el_linux.json)).
**Persian** (`python tools/eval/run_eval.py --lang fa --set heldout`, and `--set flores`; the
reference is espeak-ng 1.52.0's `fa` voice through its library API, as installed by the
`espeakng-loader` wheel; the system espeak-ng of the measuring machine was 1.51, and was not used).
Two held-out sets, each scored once: 2,000 Tatoeba sentences (the held-out half of the hash; the
1,000 development sentences of the other half were the only ones the rules were tuned on), and the
1,012 sentences of FLORES-200 `devtest` (`fa_flores.tsv`, news text with numbers and names, never
used for tuning). The word table is built from corpus word lists (Leipzig `pes_wikipedia_2021_300K`
and the HomoRich sentences, 73 k words seen at least twice), from which the evaluation sentences
were removed, but many held-out words are in it.

| Set | PER | without stress | without digits | identical sentences | words differing (aligned sentences) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tatoeba held-out (2,000) | **1.04 %** | 0.58 % | 1.03 % | 87.1 % | 1.98 % of 13,795 |
| FLORES-200 devtest (1,012) | **1.44 %** | 0.85 % | 1.14 % | 53.4 % | 2.40 % of 19,247 |
| Tatoeba development (1,000) | 0.85 % | 0.46 % | — | 87.2 % | — |

Stress makes about half of the remaining differences (53 % and 50 % of the differing symbols), then
vowels (20 %, 21 %): words outside the list whose stress and short vowels the rules and the model
guess differently from the voice. Numbers follow the voice's number words (bistˈopandʒ, dˌivistˌo,
hezˌɑro), with some differences of secondary stress; dates and times are read piece by piece, as
the voice reads them, except that the voice says "slash" in English for `/`, which uccharan leaves
out (as for Urdu).

**Vietnamese** (`vi`, `vi-vn-x-south`; FLORES-200 devtest, 1,012 sentences, scored once each;
the rules were written on FLORES dev). Reference: espeak-ng **1.51**, voices `vi` and
`vi-vn-x-south`, through its library, on the machine of the Greek row. Letter rules only.
Development set while the rules were written: 3.80 % (first version) → 1.52 % (Northern), 1.81 % →
1.59 % (Southern).

| voice | set | PER | without stress | without digits | identical sentences | Piper-shape PER | speed |
|---|---|---|---|---|---|---|---|
| `vi` | held-out | **1.39 %** | 1.39 % | 1.17 % (813) | 57.1 % | 1.39 % | 3.1× |
| `vi` | development | 1.52 % | 1.49 % | 1.27 % (771) | 57.1 % | 1.52 % | |
| `vi-vn-x-south` | held-out | **1.48 %** | 1.49 % | 1.24 % (813) | 55.9 % | 1.47 % | 2.8× |
| `vi-vn-x-south` | development | 1.59 % | 1.58 % | 1.33 % (771) | 56.1 % | 1.59 % | |

The largest error classes on the held-out set are the voice's English inside Vietnamese text
(a for æ, ɐ for ə, i for unstressed ɪ: espeak-ng's English differs from uccharan's British English)
and its choice of which foreign names to read in English, spell or read as Vietnamese. Speed:
throughput on one thread, `compare.py --rounds 15 --threads 1`: 522 k words/s against 166 k
(Northern), 456 k against 164 k (Southern); Spanish 2.0× in the same run
([`compare_vi_linux.json`](../tools/bench/results/compare_vi_linux.json)). A first version read
4× slower than the voice: the test for foreign words decomposed the language's whole vowel list
for every word; it is computed once now.

### Breakdown

**By kind of edit** (share of all edit operations, held-out):

| | Vowel quality | Stress | Mixed / other | Consonant | Length | Word boundary | Schwa (hi) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| en-US | 40.9 % | 29.7 % | 14.9 % | 10.5 % | 2.2 % | 1.7 % | — |
| en-GB | 43.0 % | 28.1 % | 17.3 % | 9.3 % | 0.9 % | 1.4 % | — |
| Hindi | 16.1 % | 35.0 % | 10.5 % | 21.7 % | 3.5 % | 3.5 % | 9.1 % |

**By word class** (word-level disagreement in sentences whose word counts line up):

| | Function words (weak forms) | Content words in CMUdict | Words not in CMUdict |
| --- | ---: | ---: | ---: |
| en-US | 0.60 % of 9 063 | 5.0 % of 10 533 | 31.1 % of 196 |
| en-GB | 0.60 % of 9 063 | 6.2 % of 10 533 | 30.6 % of 196 |
| Hindi (all words) | — | 0.13 % of 18 139 | — |

**Numbers.** Sentences containing digits: en-US PER 3.6 % (31 sentences), en-GB 4.3 %, Hindi 3.1 %
(22 sentences), against 1.1 %, 1.3 % and 0.08 % for the rest. The reference's number readings have
many idiosyncrasies (digit grouping, "hundred" years, Hindi stress on number words) that are only
partly reproduced.

**Number formats, ordinals and dates (0.6.3).** Compatible mode was brought closer to the
reference voices on number formats: the word for a full stop between digits, Czech and Hungarian
"1.000", the digits after a decimal comma read as one number (Italian, Portuguese, Polish, Czech,
Turkish, Finnish, Catalan, Romanian), Hungarian *tized/század/ezred*, the German minus, the
Sinhala hundred, thousand and `%`, and the ordinals the voices read ("3." in Danish, Norwegian and
Hungarian; *1er*, *1º*, *1r*, *1e*, *1:a*). On 17 Latin probe phrases per language with 14 number
formats, 116 of 238 differed from the reference before and 54 after (most of the rest are stress
marks and the joining of words after the decimal sign). Development PER before → after (all
other languages unchanged): si 0.76 → 0.36 %, hu 1.22 → 1.06 %, nb 0.94 → 0.87 %, da 1.91 →
1.84 %, pt 0.88 → 0.83 %, pt-br 0.65 → 0.61 %, fi 1.12 → 1.09 %, fr / fr-be / fr-ch 0.62 →
0.60 %, ca 1.47 → 1.45 %, nl 1.62 → 1.60 %, cs 1.28 → 1.27 %, de 1.06 → 1.05 %, es 0.55 →
0.54 %, it 0.63 → 0.62 %, pl 1.12 → 1.11 %, ro 0.95 → 0.94 %, sv 1.27 → 1.26 %, tr 0.55 →
0.54 %; no language got worse. The changes touch numbers only, so the held-out halves were not
scored again. Dates stay as the voices read them in compatible mode (piece by piece); improved
mode and normalise-only mode read them with month names, and ordinals in full (tests in
`crates/uccharan/tests/numbers_dates.rs`). Konkani and Sinhala improved mode now read numbers as
their written words: the round trip of normalise-only mode through the phonemiser (improved)
differs by 0.6 % of phonemes in both (was 38.5 % and 13.5 %).

**Times, currency words and sentence ends (0.6.4).** A full stop before exactly two digits no
longer groups thousands ("10.30" is not *a thousand and thirty*): every reference voice reads it
as two numbers (with its word for the full stop), and compatible mode now does too. English
compatible mode reads "3rd-floor" as *third floor* and `€`/`¢` as *euros*/*cents*, as the
reference does. Development PER before → after (compatible mode; all other languages
unchanged): fi 1.09 → 1.02 %, nl 1.60 → 1.55 %, sv 1.26 → 1.23 %, de 1.05 → 1.03 %, da 1.84 →
1.82 %, tr 0.54 → 0.52 %, nb 0.87 → 0.86 %, es 0.54 → 0.53 %; no language got worse. Clock
times, the agreement of currency words with the amount and the cardinal before a full stop
that ends a sentence change improved mode and normalise-only mode only (tests in
`crates/uccharan/tests/numbers_dates.rs`).

**Word lists** (isolated words):

| List | PER | Exact | Exact ignoring stress | Stress pattern wrong |
| --- | ---: | ---: | ---: | ---: |
| en-US frequent, in CMUdict | 2.3 % | 89.8 % | 91.2 % | 3.2 % |
| en-US rare, in CMUdict | 18.0 % | 46.7 % | 49.0 % | 21.6 % |
| en-US not in CMUdict (1 997) | 19.1 % | 43.6 % | 47.8 % | 29.0 % |
| en-GB frequent | 2.6 % | 89.2 % | 90.5 % | 3.5 % |
| en-GB rare / not in CMUdict | 17.8 % / 18.7 % | 46.7 % / 44.5 % | 49.0 % / 49.1 % | 21.7 % / 29.5 % |
| Hindi held-out words | 0.23 % | 99.6 % | 99.6 % | 0.2 % |

Rare CMUdict words agree badly because the reference reads most of them (surnames, place names)
with its spelling rules while uccharan uses CMUdict's entry; which of the two is right varies.

### Top remaining error classes

1. **Unstressed vowel quality** (en): `ɪ` versus `ə` versus `ᵻ` in unstressed syllables
   (*mathematics*, *necessary*, *medicine*), `i`/`ɪ` in final *-y* and *-ies*. These follow the
   reference's spelling rules, which CMUdict-derived entries do not encode.
2. **Phrase-level stress**: which word in a clause keeps its primary stress, and secondary stress
   inside compounds (`ˌ` versus `ˈ` versus none). About 30 % of all English disagreements.
3. **Names and other words outside CMUdict**: the letter-to-sound tables get 44 % of such words
   exactly right in the reference's notation.
4. **Numbers** (all languages): readings of years, decimals and digit groups.
5. **Hindi**: stress on long compounds and a handful of loanwords; English words inside Hindi
   sentences (`en` voice quirks).

### Against Wiktionary: finding what espeak-ng also gets wrong

The figures above say how closely uccharan follows espeak-ng. They cannot show a mistake that both
make: Bengali agreed with espeak-ng on 99.6 % of sounds while reading a third of its words as
Bengalis say them. `tools/eval/wikipron_audit.py` compares with Wiktionary's pronunciations instead
([WikiPron](https://github.com/CUNY-CL/wikipron) lists, CC BY-SA, downloaded and not stored here;
up to 1,500 words per language; [`wikipron_audit.json`](../tools/eval/results/wikipron_audit.json)).

It finds languages to look at; it does not rank them. The two write sounds in different detail, and
only part of that is discounted: the unreleased finals of
Vietnamese and the tones of Mandarin put those languages near the top without being mistakes. The
clearest sign of a real one is words with **more vowels than Wiktionary has**, an inherent vowel read
where speakers drop it:

| Language | Extra vowel, compatible | Extra vowel, improved |
| --- | ---: | ---: |
| Nepali | 22.7 % | 2.6 % |
| Assamese | 21.7 % | 3.9 % |
| Punjabi | 20.4 % | 1.6 % |
| Gujarati | 16.3 % | 1.6 % |
| Bengali | 13.3 % | 2.1 % |
| Hindi | 8.4 % | 2.7 % |
| Marathi | 4.8 % | 1.3 % |

Compatible mode keeps the mistake on purpose, because existing voices were trained with it.

### Norwegian, Swedish and Danish against a national lexicon

Wiktionary could not say how good these three are, so `tools/eval/nst_check.py` compares them with
the NST pronunciation lexicons of the National Library of Norway (public domain). Stress, length and
known differences of notation are left out
([`nst_check.json`](../tools/eval/results/nst_check.json)). Share of sounds that differ in the words
of the FLORES development sentences:

| Language | compatible | improved |
| --- | ---: | ---: |
| Swedish | 1.9 % | 1.9 % |
| Danish | 9.7 % | 9.7 % |
| Norwegian | 13.9 % | 0.1 % |

Swedish is good. Most of what is counted against Danish is where *r* is written after a vowel, and
some is real (*en*, *nogle*, *tilbage*). Norwegian was wrong, and improved mode now reads from this
same lexicon: its 0.1 % shows that the words are covered, not how new words are read, for which see
[languages](languages.md).

## 2. End-to-end: real voices, real speech recognition

```sh
ASR_THREADS=4 python tools/eval/e2e_tts_asr.py --lang en-us --voice en_US-amy-low.onnx \
    --asr faster-whisper:Systran/faster-whisper-large-v3 --n 500 --out tools/eval/results
```

Held-out sentences (without digits, so that number reading does not dominate) are synthesised twice
through **sherpa-onnx 2.0.4** with `GenerationConfig.phoneme_codepoints`: once from the
reference's phonemes (rebuilt in Piper's shape), once from uccharan's. Both recordings are
transcribed by the same recogniser, Whisper large-v3 (faster-whisper, int8), and scored against
the text. When both phoneme streams are identical the audio is synthesised once and used for both.
The interval is a 95 % paired bootstrap over sentences of WER(uccharan) − WER(reference).

Run on 1.3.0, one run per voice:

| Voice | Identical phonemes | WER reference | WER uccharan | Difference [95 % CI] | Sentences better / worse |
| --- | ---: | ---: | ---: | ---: | ---: |
| `en_US-amy-low` | 383 / 500 | **1.56 %** | 1.59 % | +0.02 [−0.19, +0.27] | 7 / 6 |
| `en_US-lessac-medium` | 383 / 500 | 1.56 % | **1.47 %** | −0.09 [−0.32, +0.12] | 7 / 3 |
| `en_GB-alba-medium` | 352 / 500 | 2.64 % | **2.53 %** | −0.11 [−0.37, +0.11] | 11 / 7 |
| `hi_IN-rohan-medium` | 494 / 500 | **11.61 %** | 11.71 % | +0.09 [−0.06, +0.28] | 1 / 3 |
| `es_ES-davefx-medium` | 159 / 200 | 3.43 % | **3.20 %** | −0.23 [−0.53, +0.03] | 9 / 5 |
| `de_DE-thorsten-medium` | 136 / 200 | **5.61 %** | 5.79 % | +0.18 [−0.39, +0.80] | 16 / 20 |
| `fr_FR-siwis-medium` | 136 / 200 | 5.18 % | **4.90 %** | −0.29 [−0.78, +0.15] | 11 / 7 |
| `it_IT-paola-medium` | 159 / 200 | **5.68 %** | 5.90 % | +0.22 [−0.33, +0.82] | 7 / 11 |

Reading the table honestly:

- In every row the confidence interval contains zero, which is the claim:
  voices driven by uccharan are understood as well as when driven by the reference. "Better" is
  not claimed; the small negative differences are not significant.
- **The recogniser matters for the level, not for the comparison.** Up to 1.2.2 this table was
  made with small recognisers (Whisper base; for Hindi a Whisper tiny fine-tune), because the
  machine has no GPU. Those runs gave much higher word error rates for the same voices (2.9 % to
  7.5 % for English, 13 % for Spanish, 19 % for French, 21 % for German, 30 % for Italian), most
  of it the recogniser's own mistakes, and the same conclusion: no interval excluded zero. The
  Hindi fine-tune gave a lower figure (8.9 %) than large-v3 does (11.6 %). Those result files
  are kept in `tools/eval/results/small-recogniser/`.
- **Run-to-run variation.** Synthesis in sherpa-onnx's VITS is random (the same phonemes give
  different audio from run to run; checked), so repeated runs of the same build differ. During
  0.2.0, with Whisper base, three runs of amy-low on successive builds gave differences of +0.21
  (CI [−0.09, +0.52]), +0.30 (CI [+0.05, +0.57], a significant loss) and, after the last fixes,
  +0.02 (CI [−0.21, +0.25]). The fixes in between came from the sentences that came out worse
  (*beyond*, *realize*, *strength*, *deodorant*, *Mary's*, *n't have*); names such as *Gabor*,
  *Tatoeba* and *Skura*, which the reference reads by its spelling rules and uccharan by CMUdict
  or its letter-to-sound tables, still differ.
- **Spanish, German, French and Italian** use 200 held-out FLORES-200 sentences without digits
  each. Telugu, Marathi, Bengali and Urdu were not checked: Piper has no Marathi, Bengali or Urdu
  voice, and no Telugu run has been made with the larger recogniser.
- A human listening test was **not** done.

## 3. Profile conformance

```sh
python tools/eval/conformance.py --piper VOICE.onnx.json … --tokens en-us=tokens.txt … \
    --kokoro-tokens kokoro/tokens.txt --kitten-tokens kitten/tokens.txt --misaki-gold us_gold.json
```

| Check | Result |
| --- | --- |
| Piper id framing (`[^, _, p, _, …, $]`) against an independent implementation, 3 000 held-out texts per voice | identical for `en_US-amy-low`, `hi_IN-rohan-medium`, `en_US-lessac-medium` and `en_GB-alba-medium` |
| Symbols outside the voice's `phoneme_id_map` | `hi_IN-rohan-medium` (161 symbols): none. `en_US-amy-low` (130 symbols): U+0329 (syllabic mark) 47 times in 3 000 texts; the reference emits it 50 times on the same texts, so the gap is the voice's, not uccharan's. `en_US-lessac-medium` and `en_GB-alba-medium` (166-symbol maps): none. |
| Piper id sequence vs ids built from the reference (compatible mode, reference-style numbers) | amy-low: 76.7 % of texts identical, id error rate 0.76 %; rohan: 98.8 %, 0.09 % (0.2.0). lessac: 76.1 %, 0.78 %; alba: 72.0 %, 0.92 % (0.1.0 run; those two voices were not on the machine for 0.2.0) |
| sherpa-onnx `tokens.txt` coverage | same as the Piper maps above |
| Kokoro: all tokens inside the 114-symbol vocabulary, `[0, …, 0]` framing | yes for en-US, en-GB and Hindi |
| Kokoro Hindi vs reference through the published espeak → Kokoro mapping | 98.8 % of sentences identical, token error rate 0.13 % |
| Kokoro English vs the misaki dictionary (`us_gold.json` of misaki 0.9.4, 3 629 frequent words) | 99.5 % identical (99.5 % ignoring stress); full sentences against misaki itself in section 6 |
| Kitten 0.8: built-in table equals the model's `tokens.txt`, ids `[0, …, 10, 0]` | yes; no symbol outside the table |
| Kitten ids vs the `phonemizer`-package front end Kitten uses | 75.8 % of texts identical, id error rate 1.32 % |
| Matcha-TTS | table and framing unit-tested; no Matcha model was available, **untested** against a model |
| `phonemizer` compatibility shim vs `phonemizer` 3.6 `EspeakBackend`, 1 000 held-out utterances | identical output: en-US 76.9 % (with stress), 83.9 % (plain), 70.3 % (with tie); en-GB 73.0 %; Hindi 98.3 % |

## 4. Correctness: improved mode against hand-curated gold sets

```sh
python tools/eval/gold_eval.py --out tools/eval/results
```

The gold sets in [`tools/eval/gold`](../tools/eval/gold) were written by hand. Expected
pronunciations come from CMUdict variants, general dictionaries' accounts of how names are said, and
standard descriptions of Hindi phonology — never from a phonemizer. Number and abbreviation items
state only the words that should be *said*; each system is scored by reading both the text and the
spoken form and comparing its own phonemes. Each file documents its check.

Two groups:

- **Development gold sets** (348 items): written first and **used to build improved mode**. A high
  score here only shows the rules do what they were written to do.
- **Unseen gold sets** (128 items, `gold/unseen/`): written after improved mode was frozen and run
  once. These are the honest numbers.

### Unseen sets (the numbers to quote)

| Set | Items | Reference (espeak-ng 1.52) | uccharan compatible | uccharan default | **uccharan improved** |
| --- | ---: | ---: | ---: | ---: | ---: |
| English homographs in context | 40 | 62.5 % | 60.0 % | 60.0 % | **82.5 %** |
| English proper nouns | 20 | 60.0 % | 50.0 % | 50.0 % | **65.0 %** |
| English numbers, dates, units | 20 | 35.0 % | 30.0 % | **85.0 %** | **85.0 %** |
| Hindi schwa / nasal / nukta words | 36 | 61.1 % | 61.1 % | 61.1 % | **97.2 %** |
| Romanised Hindi (experimental) | 12 | 0 % | 0 % | 0 % | **58.3 %** |
| **All unseen** | 128 | 51.6 % | 48.4 % | 57.0 % | **82.0 %** |

"Compatible" uses reference-style number reading; "default" is the library default (compatible
phonology, natural numbers). These sets were run once for 0.1.0 (improved 80.5 %, proper nouns
55.0 %) and again for 0.2.0, whose names path (below) was built on a separate names set; the
proper-noun set was not used to build it.

Where the reference still does as well or better: some foreign names outside every list
(*Sinead*, *Ciaran*, *Wojciech*). Romanised Hindi is experimental and fails on spellings outside
its word list (*rehte*, *kripya*).

### Names, by origin

```sh
python tools/eval/names_eval.py --split heldout --out tools/eval/results
```

[`gold/names.tsv`](../tools/eval/gold/names.tsv) holds 380 personal names of many origins, each in
a short sentence. References are CMUdict's variants where the name is in CMUdict and hand-written
IPA from standard pronunciation otherwise. The check compares the consonant skeleton and the
primary-stressed vowel, with notational variants merged for every system alike. The set was written
before any names work and split in two: `dev` (208 names) was used to build the Indian-name path,
`heldout` (172 names) was not. The Indian names in it are kept out of the classifier's training
list.

Held-out half:

| Origin | Names | Reference (espeak-ng 1.52) | uccharan compatible | **uccharan improved** | improved + WikiPron pack |
| --- | ---: | ---: | ---: | ---: | ---: |
| Indian | 48 | 43.8 % | 50.0 % | **77.1 %** | 75.0 % |
| English | 52 | 84.6 % | 100 % | **100 %** | 100 % |
| European | 17 | 70.6 % | 88.2 % | **100 %** | 100 % |
| Hispanic | 19 | 52.6 % | 89.5 % | **89.5 %** | 89.5 % |
| Chinese | 12 | 58.3 % | 91.7 % | **91.7 %** | 91.7 % |
| Other East Asian | 10 | 50.0 % | 100 % | **100 %** | 100 % |
| Arabic, Persian, Turkish | 6 | 50.0 % | 100 % | **100 %** | 100 % |
| African | 8 | **50.0 %** | 37.5 % | 37.5 % | 37.5 % |
| **Names not in CMUdict** | 41 | 34.1 % | 19.5 % | **56.1 %** | 53.7 % |
| Names in CMUdict | 131 | 70.2 % | 99.2 % | 99.2 % | 99.2 % |
| **All held-out** | 172 | 61.6 % | 80.2 % | **89.0 %** | 88.4 % |

The last column loads the optional CC BY-SA WikiPron pack (`--pack data/packs/wikipron-en-us.ucd`;
see [DATA_LICENSES.md](../DATA_LICENSES.md)). It was run once on the held-out half after the pack
was built and checked on the development half (where it changed nothing: 92.8 % with and without).
Wiktionary has only 8 of the 41 held-out names that CMUdict lacks. On Indian names it fixed one
(*Pooja*) and broke two (*Nandini*, *Patil*: Wiktionary's English entries are anglicised, and the
stress uccharan transfers onto them landed elsewhere), so the pack costs one name overall and does
not help the African names (Wiktionary lists one of the eight). Its value is elsewhere: ordinary words outside CMUdict.

Read the rows with care: for names that are in CMUdict the reference pronunciation *is* CMUdict's,
and so is uccharan's lexicon, so 99 % there is expected rather than impressive. The fair comparison
is **names not in CMUdict: 56.1 % against 34.1 %**, and Indian names (77.1 % against 43.8 %).
African names are the one origin where the reference does better (4 against 3 of 8 — too few to
say much). The development half gives 92.8 % against 74.0 % overall and 90.3 % against 73.6 % on
Indian names.

### African names

```sh
python tools/eval/build_african_names.py        # expand the hand-written source into the gold set
python tools/eval/names_eval.py --gold tools/eval/gold/african_names.tsv --split heldout
```

[`gold/african_names.src`](../tools/eval/gold/african_names.src) lists 388 African first names,
surnames and place names from 37 languages with English-context pronunciations written by hand from
each language's published grammar (sources in the header of the generated `.tsv`). Names from
tone languages have no fixed English stress, so every syllable an English speaker may stress is
accepted, and each plain vowel letter may take either of its two usual English values. The set was
written before any African-names rules and split by a hash of the id (193 dev, 195 held-out).
Held-out: espeak-ng 45.6 %, uccharan compatible 41.5 %, uccharan improved 75.4 % (41.0 % before
the African-names rules, 70.8 % after the first round, 73.3 % after the North African work, 75.9 %
now). Per-language results are in
`tools/eval/results/african_names_heldout.json`.

Several groups of that set were too small to say anything (one to four names), and the Egyptian
names of the North African set trailed the reference, so three more sets were written by hand
before any work on them, split by hash and used for tuning on the development half only. The
held-out halves were first scored after one round of work; Tigrinya still trailed by one name
(59.3 % against 63.0 %), so its development half was grown by 40 names (marked `!` in the source:
always development), the reader was improved on development data only, and all held-out halves were
scored a second and final time. Second scoring:

```sh
python tools/eval/build_african_names.py --north-african   # 181 Maghrebi, Egyptian, Berber names
python tools/eval/build_african_names.py --egyptian        # 167 Egyptian names (second set)
python tools/eval/build_african_names.py --se-african      # 184 Chichewa, Shona, Tsonga, Tigrinya names
python tools/eval/names_eval.py --gold tools/eval/gold/egyptian_names.tsv --split heldout
```

| Held-out | n | espeak-ng 1.52 | compatible | improved | improved + WikiPron |
| --- | ---: | ---: | ---: | ---: | ---: |
| North African set | 100 | 40.0 % | 33.0 % | **66.0 %** | 64.0 % |
| Egyptian set | 85 | 56.5 % | 48.2 % | **69.4 %** | 69.4 % |
| Chichewa | 24 | 41.7 % | 20.8 % | **87.5 %** | 87.5 % |
| Shona | 26 | 42.3 % | 30.8 % | **73.1 %** | 73.1 % |
| Tsonga | 19 | 42.1 % | 10.5 % | **73.7 %** | 73.7 % |
| Tigrinya | 27 | 63.0 % | 55.6 % | **70.4 %** | 70.4 % |

Development halves (used for tuning): Egyptian 75.6 % against 59.8 %; Tigrinya (59 names after
growing) 69.5 % against 45.8 %; the whole Chichewa/Shona/Tsonga/Tigrinya development half 78.1 %
against 38.3 %. First scoring of the held-out halves, for the record: North African 67.0 %,
Egyptian 69.4 %, Chichewa/Shona/Tsonga/Tigrinya 72.9 % (Tigrinya 59.3 %). The gold notation of the two new sets writes a
double consonant once, as English speakers say it (fixed before tuning; it also changed the
reference's development score from 56.1 % to 59.8 %).

What changed in improved mode: a list of 1 508 Arabic given names in English transliteration
(Wikidata, CC0; names that misaki's dictionary of common English words lists are left out, as are
Western given names) is read with the Arabic reader even when CMUdict has the name with English
stress; Egyptian spellings (final *-y* after two consonants is i, *aw* is aʊ, *ee*/*oo* long,
*dh*/*bh* split in *Medhat*/*Sobhy*, a stressed *a* before two consonants is English short a);
words of the names of Eritrean and Ethiopian people on Wikidata (3 828 words, CC0; read with the
African reader when the word is outside the English lexicon and not more Indian-looking); Ethiopian
and Eritrean name elements (*gebre*, *wolde*, *habte*, *tesfa*, *berhan*, *haile*,
*tekle*, *kidane*, *mehret*, *tsega*, *alem*, *fikre*); Bantu onsets *nts*, *nkh*, *ndz*, *ts*,
*hw*, *kw*, *mn* and clusters *ndw*, *ngw*, *mph*, *tsw*; Tsonga *x* = ʃ and *rh*; final *-ai* as two
syllables. A doubled *k* in words outside the lexicon is now read like *ck* in both modes (the
letter-to-sound model had dropped it: *Mekki*); held-out agreement is unchanged. The general names
set's held-out half moved from 91.9 % to 91.3 %: one of the six Arabic/Persian/Turkish names is now
read differently from CMUdict (5 of 6 against espeak-ng's 3 of 6). The list keeps a CMUdict reading
when it already stresses the same syllable with the same consonants and a fitting vowel; leaving
every CMUdict name alone instead would cost 10 points on the Egyptian development half.

### Development sets (used for tuning)

| Set | Items | Reference | Compatible | Default | Improved |
| --- | ---: | ---: | ---: | ---: | ---: |
| English homographs | 71 | 63.4 % | 54.9 % | 54.9 % | 100 % |
| English proper nouns and brands | 50 | 62.0 % | 74.0 % | 74.0 % | 100 % |
| English numbers, money, units | 40 | 35.0 % | 35.0 % | 97.5 % | 97.5 % |
| English abbreviations and initialisms | 29 | 51.7 % | 93.1 % | 100 % | 100 % |
| Hindi schwa deletion | 36 | 52.8 % | 52.8 % | 52.8 % | 100 % |
| Hindi anusvara / chandrabindu | 30 | 63.3 % | 63.3 % | 63.3 % | 100 % |
| Hindi nukta consonants | 24 | 54.2 % | 54.2 % | 54.2 % | 100 % |
| Hindi numbers, money, abbreviations | 18 | 16.7 % | 66.7 % | 100 % | 100 % |
| English words in Hindi text stay in the Hindi phone set | 20 | 30.0 % | 20.0 % | 20.0 % | 100 % |
| Hindi words in English text | 10 | 100 % | 100 % | 100 % | 100 % |
| Romanised Hindi | 20 | 0 % | 0 % | 0 % | 100 % |
| **All development** | 348 | 50.3 % | 55.7 % | 65.2 % | 99.7 % |

### Spanish, German, French, Italian and Portuguese words (improved mode)

`tools/eval/gold/improved/<lang>_{dev,test}.tsv`: 25 words per file and language, written by hand
from the JIPA *Illustrations of the IPA* (Castilian Spanish: Martínez-Celdrán, Fernández-Planas &
Carrera-Sabaté 2003; German: Kohler 1990; French: Fougeron & Smith 1993; Italian: Rogers &
d'Arcangeli 2004; European Portuguese: Cruz-Ferreira 1995) and pronouncing dictionaries (Duden
Aussprachewörterbuch, Warnant, DiPI and DOP, Porto Editora); each file names its sources and
notation. The split was fixed when the files were written, before any improved-mode rule was
changed on them; the test files were scored once. Check `ipa`: the segments must equal an expected
form after notation-only normalisation (stress, tie bars and non-syllabic marks removed, a long
consonant counted as a double one, vowel length only in German), and the main stress must be on the
same vowel. `python tools/eval/gold_eval.py --improved dev|test` (results
`tools/eval/results/gold_improved_{dev,test}.json`).

Changes made on the development words, all following the sources above: Spanish final *d* as ð,
ɱ before f, s voiced before a voiced consonant, unstressed u before a vowel as w; German r as ʁ and
as ɐ after a long vowel, ɔʏ, *-dchen* with t, vowel length only under stress; French gn as ɲ (a new
`[spelling.improved]` section: the phonemes alone cannot tell *gagner* from *panier*), *jouent*
ʒu; Italian ɪ ʊ as j w before a vowel and i u elsewhere; European Portuguese final u, ɐj for *ei*,
ɾ in clusters, nasal vowels at the end of a word.

| language | reference (dev) | improved before (dev) | improved now (dev) | reference (test) | improved (test) |
|---|---|---|---|---|---|
| Spanish | 72 % | 84 % | **100 %** | 84 % | **96 %** |
| German | 36 % | 60 % | **96 %** | 44 % | **96 %** |
| French | 64 % | 80 % | **92 %** | 68 % | **88 %** |
| Italian | 84 % | 84 % | **92 %** | 88 % | **92 %** |
| Portuguese (Portugal) | 52 % | 52 % | **92 %** | 36 % | **72 %** |
| all | 61.6 % | 72.0 % | **94.4 %** | 64.0 % | **88.8 %** |

**Greek** (`el_{dev,test}.tsv`, 40 words each, written by hand from Arvaniti 2007, Holton et al.
2012 and Help:IPA/Greek before the improved rules were scored on them): development set 90 % → 100 %
(synizesis before the stressed last syllable and after t and p after the stress; μία stressed), the
reference 65 %; test set, scored once: improved **95.0 %**, the reference 85.0 %, compatible mode
82.5 %. The two test failures are lexical synizesis: ποιος (pços) read with two syllables, γυμνάσιο
read with one too few. Normalise-only mode on `tools/eval/gold/norm/el.tsv` (34 rows): held-out
17 of 17, development 16 of 17 (€5 is said "ευρώ πέντε" in the default compatible mode, as the
voice reads it; "πέντε ευρώ" in improved mode).

**Vietnamese** (`vi_{dev,test}.tsv`, 40 words each, written by hand from Kirby 2011, Thompson
1965 and Help:IPA/Vietnamese before the improved rules were scored on them; notation as in the
files: Chao tone letters after the nucleus). Development set 97.5 % → 100 % (mây: ây read as ə + j
in improved mode); test set, scored once: improved **95.0 %**; the reference and compatible mode
cannot score in this notation (tone digits). Failures: bưu (the rules read ưu as the voice does,
iw), vẫn (a function word, read with secondary stress). Normalise-only mode on
`tools/eval/gold/norm/vi.tsv` (32 rows): development 16 of 16, held-out 15 of 16 ($5 is said "đô
năm" in the default compatible mode, as the voice reads it).

What is still wrong on the test words: lexical vowel quality (French *soleil* sɔlɛj, Portuguese
*irmão*, *barco* read with an extra ə), French ɥ before a nasal vowel and before e (*juin*, *tuer*),
Italian *occhio* with i for j, Portuguese *quente* and *cinco* (nasal vowel before a stop), *azul*
with a final w, German *Garage* with a short a.

### Indonesian (compatible and improved mode)

Sentences: FLORES-200 (`ind_Latn`; dev for tuning, devtest held out, scored once per change of
the language). Reference: espeak-ng **1.51**, voice `id`, through its library API (the version on
the measuring machine). Improved-mode words: `tools/eval/gold/improved/id_{dev,test}.tsv`, 30
words each, written by hand from Soderberg & Olson (2008), Sneddon et al. (2010) and Cohn (1989)
before the rules were tuned; normalise-only rows: `tools/eval/gold/norm/id.tsv` (19 dev, 19
held-out), written the same way.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 0.80 % | 0.70 % | 0.53 % | 70.5 % |
| held-out (1,012 sentences) | **0.83 %** | 0.70 % | 0.55 % | 69.0 % |

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 40.0 % | 40.0 % | 100 % |
| words, test (30) | 20.0 % | 20.0 % | **100 %** |
| normalise-only rows, held-out (19) | | | **19 / 19** |

Speed (`tools/bench/compare.py --langs id --rounds 15 --threads 1`, shared 4-vCPU Linux machine,
Intel Xeon 2.1 GHz, under load from other builds; lower of two runs): 32 µs per sentence at the
median against 67 µs, 0.57 million words per second against 0.28 million, **2.0×**; start-up and
first call 1.3 ms against 5.4 ms.

### Malay (compatible and improved mode)

Sentences: FLORES-200 (`zsm_Latn`; dev for tuning, devtest held out). Reference: espeak-ng
**1.51**, voice `ms`, through its library API. No open voice is trained on it, so these rows say
how close compatible mode is to the voice, not to any voice in use. Gold sets
`tools/eval/gold/improved/ms_{dev,test}.tsv` (30 words each, from Clynes & Deterding 2011 and
Asmah Haji Omar 2008) and `tools/eval/gold/norm/ms.tsv` (15 dev, 15 held-out), written before the
rules were tuned.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 3.06 % | 2.93 % | 2.16 % | 13.1 % |
| held-out (1,012 sentences) | **2.97 %** | 2.88 % | 2.09 % | 15.4 % |

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 63.3 % | 63.3 % | 100 % |
| words, test (30) | 56.7 % | 60.0 % | **100 %** |
| normalise-only rows, held-out (15) | | | **15 / 15** |

Most of the gap with digits (held-out PER 5.89 % on 196 sentences with digits) is a deliberate
difference: the voice reads a comma between digits as the decimal sign, Malaysian text writes
thousands so (*2,400*), and uccharan reads the thousands. Without digits the remaining errors are
words the voice switches to English for, its own exceptions and its ɾr (see
[languages.md](languages.md)). Speed, same machine and method as Indonesian: 41 µs per sentence
at the median against 74 µs, **1.8×**.

### Swahili (compatible and improved mode)

Sentences: FLORES-200 (`swh_Latn`; dev for tuning, devtest held out). Reference: espeak-ng
**1.51**, voice `sw` (the voice the Piper voice `sw_CD-lanfrica-medium` was trained with; every
symbol uccharan writes for Swahili and Indonesian on the held-out sentences is in those voices'
phoneme maps). Gold sets `tools/eval/gold/improved/sw_{dev,test}.tsv` (30 words each) and
`tools/eval/gold/norm/sw.tsv` (17 dev, 17 held-out), written before the rules were tuned.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 0.82 % | 0.58 % | 0.31 % | 69.5 % |
| held-out (1,012 sentences) | **0.79 %** | 0.55 % | 0.34 % | 66.7 % |

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 96.7 % | 100 % | 100 % |
| words, test (30) | 96.7 % | 100 % | **100 %** |
| normalise-only rows, held-out (17) | | | **15 / 17** |

Speed, same machine and method as Indonesian: 28 µs per sentence at the median against 59 µs,
**2.0×**.

### Icelandic (compatible and improved mode)

Sentences: FLORES-200 (`isl_Latn`; dev for tuning, devtest held out; `build_lang_sets.py is
--flores … --min 1000000`). Reference: espeak-ng **1.52.0**, voice `is`, through its library API
(`espeakng-loader` wheel 0.2.4), the voice the four Piper voices `is_IS-bui`, `-salka`, `-steinn`
and `-ugla-medium` (Piper 0.2.0) were trained with; bolo lists `is_IS-bui-medium`. Of the 52
symbols uccharan writes for the held-out sentences, all are in bui's phoneme map but the `#` the
reference writes after a voiceless sonorant (Piper leaves it out of the reference's output too)
and two combining marks of foreign names. Gold sets `tools/eval/gold/improved/is_{dev,test}.tsv` (30
words each) and `tools/eval/gold/norm/is.tsv` (15 dev, 15 held-out), written before the rules were
tuned. The held-out sentences and the test words were scored once.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 2.28 % | 2.11 % | 1.57 % | 24.4 % |
| held-out (1,012 sentences) | **2.46 %** | 2.24 % | 1.73 % | 22.5 % |

Held-out errors: consonants 43 % (the voiceless marks and stops in compounds and names), stress
19 %, length 17 % (the long first vowel of a compound's second part, *jafnvel* jˈabhn#ʋɛːl#),
vowels 13 %. Sentences with digits: 4.84 % (the reference's *og* after hundreds differs by case).

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 56.7 % | 70.0 % | 90.0 % |
| words, test (30) | 66.7 % | 70.0 % | **93.3 %** |
| normalise-only rows, dev (15) | | | 14 / 15 |
| normalise-only rows, held-out (15) | | | **13 / 15** |

The failing normalise-only rows: numbers with spaces between the groups (as in Latvian, Czech and
Estonian), and *2 kg* (tveir kíló: the unit's gender is not given to the count).

Speed (`tools/bench/compare.py --langs is`, one thread, the same shared 4-vCPU Linux machine;
[`compare_is.json`](../tools/bench/results/compare_is.json)): 39.9 µs per sentence at the median
against espeak-ng's 74.8 µs, throughput **1.9×**.

### Estonian (compatible and improved mode)

Sentences: FLORES-200 (`est_Latn`; dev for tuning, devtest held out; `build_lang_sets.py et
--flores … --min 1000000`). Reference: espeak-ng **1.52.0**, voice `et`, through its library API
(`espeakng-loader` wheel 0.2.4), the voice the Piper voice `et_EE-news-medium` (Piper 1.5.0, four
speakers) was trained with; every symbol uccharan writes for the held-out sentences is in its
phoneme map. bolo lists no Estonian phoneme voice. Gold sets `tools/eval/gold/improved/et_{dev,test}.tsv`
(30 words each) and `tools/eval/gold/norm/et.tsv` (16 dev, 16 held-out), written before the rules
were tuned. The held-out sentences and the test words were scored once.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 4.74 % | 2.54 % | 4.48 % | 6.1 % |
| held-out (1,012 sentences) | **5.09 %** | 2.65 % | 4.94 % | 4.1 % |

This is above the other European languages. 55 % of the held-out errors are stress, nearly all
secondary stress, which the reference places from its own word list (compounds and derivatives
such as *saksamaa* sˌaksamˈaː, *märkimisväärselt*); the rules give it where a pattern shows on
the development sentences (see languages.md). Consonants are 23 % (its palatal ^, ʎ, ɲ and long
stops on words outside those patterns), vowels 12 %, length 6 %.

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 40.0 % | 40.0 % | 96.7 % |
| words, test (30) | 43.3 % | 46.7 % | **90.0 %** |
| normalise-only rows, dev (16) | | | 15 / 16 |
| normalise-only rows, held-out (16) | | | **15 / 16** |

The failing normalise-only rows are numbers with spaces between the groups (*1 000 000*, *1 500*),
read group by group as in Latvian and Czech.

Speed (`tools/bench/compare.py --langs et`, one thread, the same shared 4-vCPU Linux machine;
[`compare_et.json`](../tools/bench/results/compare_et.json)): 42.6 µs per sentence at the median
against espeak-ng's 75.4 µs, throughput **1.8×**. The first measurement gave 1.0×: the rules with a
long left context (`# {C}* {V} _ i`) were tried at every vowel. Two changes to the rule engine
(`uccharan::rules`), which give the same output for every language: the right side of an
environment is matched before the left, and a class member of one letter is compared directly
instead of through a slice comparison; for Estonian they cut the instructions per held-out run by
30 % (callgrind).

### Lithuanian (compatible and improved mode)

Sentences: FLORES-200 (`lit_Latn`; dev for tuning, devtest held out; `build_lang_sets.py lt
--flores … --min 1000000`). Reference: espeak-ng **1.52.0**, voice `lt`, through its library API
(`espeakng-loader` wheel 0.2.4). bolo lists no phoneme voice for Lithuanian; the two upstream Piper
voices (`lt_LT-ingute-medium`, `lt_LT-reginute1-medium`, Piper 1.5.0) declare `phoneme_type:
lithuanian`, Piper's own phonemiser rather than espeak-ng, so the reference here is espeak-ng's
`lt` voice and not those voices' input; every symbol uccharan writes for the held-out sentences is
in their phoneme map all the same. Gold sets `tools/eval/gold/improved/lt_{dev,test}.tsv` (30 words
each, standard stress) and `tools/eval/gold/norm/lt.tsv` (16 dev, 16 held-out), written before the
rules were tuned. The held-out sentences and the test words were scored once.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 1.13 % | 0.88 % | 0.93 % | 44.4 % |
| held-out (1,012 sentences) | **1.12 %** | 0.78 % | 0.98 % | 43.7 % |

Held-out errors: consonants 39 % (mostly a palatal mark more or less, ʂ against s), stress 37 %
(words outside the 61 listed whose stress the reference places off the penult), vowels 18 %.

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 20.0 % | 23.3 % | 56.7 % |
| words, test (30) | 26.7 % | 26.7 % | **46.7 %** |
| normalise-only rows, dev (16) | | | 16 / 16 |
| normalise-only rows, held-out (16) | | | **14 / 16** |

Both gold word sets need the standard (free) stress; the reference stresses most words on the
penult, and improved mode gets the right stress only for its listed words and rules, so these are
the numbers to improve with a stress dictionary. The two failing held-out rows: *2%* (du
procentų for du procentai: the per cent word does not agree with the count) and *t. y.*, an
abbreviation of two chunks with a space.

Speed (`tools/bench/compare.py --langs lt`, one thread, the same shared 4-vCPU Linux machine;
[`compare_lt.json`](../tools/bench/results/compare_lt.json)): 35.7 µs per sentence at the median
against espeak-ng's 65.9 µs, throughput **1.8×**.

### Latvian (compatible and improved mode)

Sentences: FLORES-200 (`lvs_Latn`; dev for tuning, devtest held out; `build_lang_sets.py lv
--flores … --min 1000000`, so that Latvian is scored on the same kind of text as the other
European languages). Reference: espeak-ng **1.52.0**, voice `lv`, through its library API
(`espeakng-loader` wheel 0.2.4; the system espeak-ng 1.51 of the measuring machine was not used),
the voice the Piper voice `lv_LV-aivars-medium` was trained with. Of the 47 symbols uccharan writes
for the held-out sentences in the Piper profile, all are in that voice's phoneme map but the tie
bar and the backtick, which the reference writes in the same words and Piper leaves out. Gold
sets `tools/eval/gold/improved/lv_{dev,test}.tsv` (30 words each) and `tools/eval/gold/norm/lv.tsv`
(18 dev, 18 held-out), written before the rules were tuned. The held-out sentences and the test
words were scored once.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 1.94 % | 1.91 % | 1.38 % | 23.3 % |
| held-out (1,012 sentences) | **1.98 %** | 1.91 % | 1.43 % | 22.7 % |

Most held-out errors are vowels (47 %): the open e of words outside the stem list (æ→e 627
times, e→æ 137), and the reference's readings of loanwords and names (o, oː or uo); then
consonants (17 %), stress (12 %) and length (10 %).

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 86.7 % | 96.7 % | 100 % |
| words, test (30) | 90.0 % | 90.0 % | **93.3 %** |
| normalise-only rows, dev (18) | | | 15 / 18 |
| normalise-only rows, held-out (18) | | | **14 / 18** at the first scoring, 15 / 18 after one fix |

The normalise-only rows that fail: a currency sign written before the amount stays before it
(*$3* dolāri trīs; the phonemiser's improved mode moves it, normalise-only mode does not, as in the
other Latin-script languages), "1 000 000" with plain spaces read group by group (as Czech), and
*plkst. 9.15*, read as a decimal: `time-context` listed *plkst.* but the word before the time
reaches it without its full stop; with *plkst* added the row passes (the only change made after
the held-out rows were scored).

Speed (`tools/bench/compare.py --langs lv`, one thread, a shared 4-vCPU Linux machine, Intel Xeon
2.1 GHz, busy with another agent's test run;
[`compare_lv.json`](../tools/bench/results/compare_lv.json)): 36.7 µs per sentence at the median
against espeak-ng's 135.3 µs, throughput **3.7×** (4.2× with 4 workers).

### Georgian (compatible and improved mode)

Sentences: Tatoeba (`kat`, split by a hash of the sentence id: 1,000 dev, 2,000 held out) and,
as a second held-out set of news text with numbers, FLORES-200 devtest (`kat_Geor`, 1,012
sentences; `FLORES_SECOND`). Reference: espeak-ng **1.52.0**, voice `ka`, through its library API
(`espeakng-loader` wheel 0.2.4), the voice the Piper voice `ka_GE-natia-medium` was trained with;
every symbol uccharan writes for the held-out sentences in the Piper profile is in its phoneme
map. Gold sets `tools/eval/gold/improved/ka_{dev,test}.tsv` (30 words each) and
`tools/eval/gold/norm/ka.tsv` (18 dev, 18 held-out). The held-out sentences and the test words
were scored once.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (Tatoeba, 1,000 sentences) | 0.06 % | 0.06 % | — | 99.8 % |
| held-out (Tatoeba, 2,000 sentences) | **0.13 %** | 0.14 % | 0.14 % | 99.7 % |
| held-out (FLORES-200 devtest, 1,012 sentences) | **0.41 %** | 0.36 % | 0.24 % | 89.8 % |

What is left on the news sentences: English words (the reference reads them with its `en` voice,
uccharan with its British RP one), and the reference's readings of hundreds inside larger
numbers (secondary stress, *400,000* ˌotxasi ˈatʰasi with x for თხ), of decimals with several
digits, and of words glued to punctuation. These were found on the held-out set and left as they
are.

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 50.0 % | 50.0 % | 100 % |
| words, test (30) | 36.7 % | 36.7 % | **100 %** |
| normalise-only rows, dev (18) | | | 18 / 18 |
| normalise-only rows, held-out (18) | | | **18 / 18** |

The reference and compatible mode fail the words with ejectives, ჩ and the uvulars, which the
voice writes without the marks; that is the voice's symbol set, kept in compatible mode.

Speed (`tools/bench/compare.py --langs ka,es --rounds 3 --threads 1`, a shared 4-vCPU Linux
machine, Intel Xeon 2.1 GHz, load about 3;
[`compare_ka.json`](../tools/bench/results/compare_ka.json)): 9.5 µs per sentence at the median
against espeak-ng's 14.2 µs, throughput **1.5×** (2.1× with the batch call; Spanish 2.1× in the
same run). The first measurement was 0.5×: the Georgian letters were classified with
`char::is_alphabetic`, which takes the slow Unicode table path for every letter, and the
spelling check of every word did the same; explicit letter ranges and a cheaper test first made
Georgian three times faster without changing any reading.

### Kazakh (compatible and improved mode)

Sentences: Tatoeba (`kaz`, split by a hash of the sentence id: 1,000 dev, 2,000 held out) and
FLORES-200 devtest (`kaz_Cyrl`, 1,012 sentences; `FLORES_SECOND`). Reference: espeak-ng
**1.52.0**, voice `kk`, through its library API (`espeakng-loader` wheel 0.2.4), the voice of the
Piper voices `kk_KZ-issai-high`, `kk_KZ-iseke-x_low` and `kk_KZ-raya-x_low` (piper 0.2.0,
130-symbol maps, which hold every symbol uccharan writes for the held-out sentences). Gold sets
`tools/eval/gold/improved/kk_{dev,test}.tsv` (30 words each) and `tools/eval/gold/norm/kk.tsv`
(18 dev, 18 held-out). The held-out sentences were scored once, and once more after two letters
of other Turkic alphabets typed in two sentences (ӛ, ҥ) were mapped to ә and ң, a fix found in the
Piper symbol check; the figures did not change.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (Tatoeba, 1,000 sentences) | 0.10 % | 0.08 % | 0.04 % | 98.5 % |
| held-out (Tatoeba, 2,000 sentences) | **0.25 %** | 0.24 % | 0.25 % | 97.5 % |
| held-out (FLORES-200 devtest, 1,012 sentences) | **0.39 %** | 0.33 % | 0.30 % | 86.2 % |

Of the Tatoeba sentences 4.2 % (dev) and 5.9 % (held-out) type a Latin i (or ə) inside Cyrillic words; compatible mode reads
them as the voice does (one word, the Latin letters by their English names). What is left:
English words, capital abbreviations whose letters the voice stresses differently (*АҚШ*
ˈɑqəʃə, *ЕҰУ*), initials written together (*Л.Н.*), and a few words of the voice's own list.

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 46.7 % | 46.7 % | 100 % |
| words, test (30) | 50.0 % | 50.0 % | **96.7 %** |
| normalise-only rows, dev (18) | | | 18 / 18 |
| normalise-only rows, held-out (18) | | | **18 / 18** |

Speed (`tools/bench/compare.py --langs kk,ka,es --rounds 3 --threads 1`, a shared 4-vCPU Linux
machine, Intel Xeon 2.1 GHz, load about 3.5;
[`compare_kk.json`](../tools/bench/results/compare_kk.json)): 11.8 µs per sentence at the median
against espeak-ng's 14.7 µs, throughput **1.3×** (1.7× with the batch call; Georgian 1.4×,
Spanish 1.8× in the same run).

### Welsh (compatible and improved mode)

Sentences: Tatoeba (`cym`, 1,755 sentences, split by a hash of the sentence id: 894 dev, 861 held
out) and FLORES-200 devtest (`cym_Latn`, 1,012 sentences; `FLORES_SECOND`). Reference: espeak-ng
**1.52.0**, voice `cy`, through its library API (`espeakng-loader` wheel 0.2.4), the voice of the
Piper voices `cy_GB-bu_tts-medium` and `cy_GB-gwryw_gogleddol-medium`; every symbol uccharan
writes for the held-out sentences is in their phoneme maps (after the fix below). Gold sets
`tools/eval/gold/improved/cy_{dev,test}.tsv` (30 words each) and `tools/eval/gold/norm/cy.tsv` (16
dev, 16 held-out). The held-out sentences were scored once, and the FLORES set once more after the
dot of a lower-cased Turkish İ (*İzmir*), which the Piper symbol check found, was dropped.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (Tatoeba, 894 sentences) | 0.71 % | 0.54 % | — | 89.4 % |
| held-out (Tatoeba, 861 sentences) | **1.02 %** | 0.82 % | 0.88 % | 87.0 % |
| held-out (FLORES-200 devtest, 1,012 sentences) | **1.52 %** (1.51 % after the fix) | 1.26 % | 1.42 % | 38.4 % |

What is left: the reference voice's vowel length in words the length rule does not predict (*athro*
ˈɑːθrɔ, *dechrau* dˈeːçraɨ but *llyfr* ɬˈøvr), function words it stresses or not, words of its own
list, and English words and names in the news sentences.

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 60.0 % | 56.7 % | 100 % |
| words, test (30) | 56.7 % | 56.7 % | **93.3 %** |
| normalise-only rows, dev (16) | | | 16 / 16 |
| normalise-only rows, held-out (16) | | | **15 / 16** |

The held-out row that fails expects *un deg y cant* for *10%*; the rules say *deg* for 10 (a choice
made on the dev rows before the held-out ones were scored; both are in use).

Speed (`tools/bench/compare.py --langs cy,es --rounds 3 --threads 1`, a shared 4-vCPU Linux
machine, Intel Xeon 2.1 GHz, load about 2;
[`compare_cy.json`](../tools/bench/results/compare_cy.json)): 9.6 µs per sentence at the median
against espeak-ng's 14.6 µs, throughput **1.4×** (2.6× with the batch call; Spanish 2.1× in the same
run).

### Luxembourgish (compatible and improved mode)

Sentences: FLORES-200 (`ltz_Latn`; dev for tuning, devtest held out; Tatoeba has 1,041 sentences).
Reference: espeak-ng **1.52.0**, voice `lb`, through its library API (`espeakng-loader` wheel
0.2.4), the voice of the Piper voice `lb_LU-marylux-medium`; every symbol uccharan writes for the
held-out sentences is in its phoneme map. Gold sets `tools/eval/gold/improved/lb_{dev,test}.tsv`
(30 words each) and `tools/eval/gold/norm/lb.tsv` (12 dev, 12 held-out). The held-out sentences
were scored once, and once more after the dot of a lower-cased Turkish İ found in the Piper
symbol check was dropped (no change).

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| dev (997 sentences) | 15.58 % | 15.76 % | 14.15 % | 0.1 % |
| held-out (1,012 sentences) | **15.68 %** | 15.93 % | 14.40 % | 0.0 % |

This is far from the other European languages. Two causes: the reference voice drops parts of
most numbers (13-19 as the unit, 21-99 as the unit, 40-90 nothing), which uccharan does not copy;
and its readings of e (eː or ə), r (ʀ or ʁ), vowel length and secondary stress follow no rule the
descriptions of the language give and that the development set showed (attempts to state one made
the dev PER worse: e long when stressed 18.4 %, e long before a consonant and a vowel 16.1 %).

| gold set | reference | compatible | improved |
|---|---|---|---|
| words, dev (30) | 66.7 % | 63.3 % | 96.7 % |
| words, test (30) | 56.7 % | 53.3 % | **93.3 %** |
| normalise-only rows, dev (12) | | | 12 / 12 |
| normalise-only rows, held-out (12) | | | **11 / 12** |

The held-out normaliser row that fails is the ordinal of a date in the masculine (*véieranzwanzegsten
Dezember*), where the gold row has the form before a month (*-ste*).

Speed (`tools/bench/compare.py --langs lb,es --rounds 3 --threads 1`, a shared 4-vCPU Linux machine,
Intel Xeon 2.1 GHz, load about 1; [`compare_lb.json`](../tools/bench/results/compare_lb.json)): 31.6
µs per sentence at the median against espeak-ng's 58.2 µs, throughput **1.8×** (Spanish 1.9× in the
same run).

### Mandarin (compatible and improved mode)

Sentences: Tatoeba (`cmn`, simplified and traditional; 1,000 dev, 2,000 held-out, split by a hash
of the sentence id, `build_lang_sets.py cmn`). Reference: espeak-ng **1.52.0**, voice `cmn`,
through its library API (`espeakng-loader`; the system espeak-ng 1.51 of the measuring machine
reads most characters through its English voice). `python tools/eval/run_eval.py --lang cmn --set
heldout`.

| set | PER | without stress | without digits | identical sentences | Piper shape PER |
|---|---|---|---|---|---|
| Tatoeba dev (1,000) | 0.33 % | 0.23 % | 0.30 % | 92.2 % | 0.72 % |
| Tatoeba held-out (2,000) | **0.41 %** | 0.28 % | 0.37 % | 91.1 % | 0.80 % |

Errors on the held-out set: stress marks 42 %, word boundaries 23 %, consonants 15 %, vowels 9 %.
Almost all are a group of characters the reference reads as one word in that sentence but not
alone (得很, 过得, 这个月), or the reverse, and its own reading of digits (sentences with digits:
2.17 %). Compatible mode's word grouping and readings come from the reference's output on each
character and on the words of the segmentation dictionary, read alone (`tools/zh_lexicon.py
--compat`); keeping also the 38 k words it reads as several pieces when no piece falls back to
English took the development PER from 0.45 % to 0.36 % for 0.8 MB more pack, and was left out.

Gold set `tools/eval/gold/cmn/gold.tsv` (`python tools/eval/zh_gold.py --split heldout`), written by
hand: 160 sentences, each with the pinyin as said (sandhi applied, neutral tones, erhua), on
polyphonic characters (行 长 了 着 得 还 都 为 和 重 只 种 处 好 少 发 分 干 当 便 乐 调 觉 降 差 传 朝 藏
曾 相 间 空 难 数 将 量 累 挑 鲜 称 应 与 更 几 教 背 结 假 散 中 看 要 号), third-tone, 一 and 不
sandhi, neutral tones, erhua, numbers and traditional characters; odd ids are the development half.
The gold pinyin is written in improved mode's notation by the script, and uccharan's output is split
back into syllables, so the rates are per syllable. The reference's tones can only be compared as
classes (it writes tones 1 and 4 alike).

| gold set | syllables wrong | tones wrong | segments wrong (no tone) | sentences exact | tone classes wrong: uccharan / espeak-ng |
|---|---|---|---|---|---|
| dev (80 sentences, 510 syllables) | 1.6 % | 1.6 % | 0.2 % | 92.5 % | 1.4 % / 11.4 % |
| held-out (80, 495) | **2.8 %** | 2.4 % | 0.4 % | 88.8 % | **2.4 % / 10.9 %** |

The dev half was used to fix the data (it found that a one-character word took the reading inside
words, and missing erhua and 个 words); the held-out half was scored once. Its misses: 个 after 这/两 not neutral, 数一数 (read shù, as a noun),
学生 and 上 given a full tone where the gold has the neutral one, a 一 before an erhua word, 里 after
田 not neutral, and three places where the rule for a one-syllable word changes a third tone that the
gold keeps (我走, 水果很, 可以走); these last are a matter of phrasing, and native speakers differ.

Speed: `tools/bench/compare.py --langs cmn --rounds 5 --threads 1` on a shared 4-vCPU Linux
machine busy with other builds: 18.7 µs per sentence at the median against 50.4 µs (**2.7×**), p99
79 µs against 406 µs, throughput 3.7× (46 k against 12 k space-separated chunks per second).


### Cantonese (compatible and improved mode)

Sentences: Tatoeba (`yue`, mostly traditional characters; 1,000 dev, 2,000 held-out, split by a
hash of the sentence id, `build_lang_sets.py yue`). Reference: espeak-ng **1.52.0**, voice `yue`,
through its library API (`espeakng-loader`). `python tools/eval/run_eval.py --lang yue --set
heldout`.

| set | PER | without stress | without digits | identical sentences | Piper shape PER |
|---|---|---|---|---|---|
| Tatoeba dev (1,000) | 0.18 % | 0.17 % | 0.14 % | 87.9 % | 1.19 % |
| Tatoeba held-out (2,000) | **0.26 %** | 0.26 % | 0.17 % | 88.6 % | 1.28 % |

On the 1,590 held-out sentences without Latin letters or digits the PER is 0.07 %. Most of the
rest is English words, which the reference reads with its `en` voice and uccharan with its British
RP one (`a`→`æ` is the most frequent difference), and digits (sentences with digits: 0.66 %).
The Piper-shape figure is high for a reason outside uccharan: the black-box tool recovers the
reference's clause terminators from the stretch of text it consumed and misses the full-width
Chinese signs (，？！), so the reference side has no commas where uccharan writes them (the same
holds for Mandarin). Compatible mode's readings come from the reference's output on each
character, on the words of the dictionary and frequency lists and on HKCanCor's words and word
pairs (`tools/yue_lexicon.py --compat`); its number readings were worked out from its output on
numbers and are read at run time by `zh/norm.rs`.

Improved mode is scored on two references with Jyutping as said (`python tools/eval/yue_gold.py
--split heldout`, `--hkcancor DIR`); the Jyutping is written in improved mode's notation by the
script and uccharan's output is cut after each run of tone letters, so the rates are per syllable.
espeak-ng's output is turned back into Jyutping (its symbols are Jyutping's) and scored the same
way.

| set | syllables wrong | tones wrong | segments wrong (no tone) | sentences exact | espeak-ng: syllables / tones wrong |
|---|---|---|---|---|---|
| hand-written, dev (70 sentences, 417 syllables) | 0.7 % | 0.2 % | 0.5 % | 95.7 % | 18.9 % / 12.5 % |
| hand-written, held-out (70, 417) | **2.2 %** | 1.9 % | 0.7 % | 87.1 % | 15.1 % / 9.4 % |
| HKCanCor, dev files (3,671 utterances, 42,135 syllables) | 5.9 % | 3.7 % | 1.5 % | 57.4 % | 14.6 % / 9.6 % |
| HKCanCor, held-out files (4,226, 47,353) | **5.9 %** | 3.3 % | 2.2 % | 58.8 % | 14.1 % / 9.6 % |

The hand-written set (`tools/eval/gold/yue/gold.tsv`, 140 sentences on polyphones, colloquial and
literary readings, changed tones, checked syllables, particles, numbers and simplified characters)
was written for this project; odd ids are the development half. The dev half and HKCanCor's dev
files were used to fix the data (the colloquial reading of characters standing alone, particles,
the resultative 到, the delimitative 下); the held-out halves were scored once. Held-out misses:
行人 read with haang4, 女 after 個 without its changed tone, 重 (zung6 "still") read cung5
"heavy", 3樓 without the changed tone of 樓, 到 in 搵到份工 read dou3, 個名 read ming4, 嘅 as a question particle (ge2), 會 in
simplified text. HKCanCor (K. K. Luke and M. L. Y. Wong, CC BY 4.0; evaluation input only) is
recorded speech of the 1990s with its own character conventions (喇 for laa1, 哩 for ni1, 來 for
lai4, 重 for zung6), which account for about a quarter of its disagreement.

Speed (`tools/bench/compare.py --langs yue --threads 1`, shared 4-vCPU Linux machine, load 4.7):
53.8 µs per sentence at the median against espeak-ng's 96.9 µs, **1.8×**; throughput 47 k against
26 k words per second.

### Korean (compatible and improved mode)

Sentences: Tatoeba (`kor`; 1,000 dev, 2,000 held-out, split by a hash of the sentence id) and
FLORES-200 `devtest` (`kor_Hang`, 1,012 sentences) as a second held-out set of news text; the
other Tatoeba sentences of the dev half and FLORES-200 `dev` were the tuning material. Reference:
espeak-ng **1.52.0**, voice `ko`, through its library API (`espeakng-loader`), the voice Kitten TTS
2 Mini's Korean front end and the Piper voice `ko_KR-kss-medium` read with.

| set | PER | without stress | without digits | identical sentences |
|---|---|---|---|---|
| Tatoeba dev (1,000) | 0.03 % | 0.02 % | 0.03 % | 99.5 % |
| Tatoeba held-out (2,000) | **0.13 %** | 0.12 % | 0.13 % | 99.6 % |
| FLORES-200 devtest, held-out (1,012) | **0.45 %** | 0.40 % | 0.35 % | 86.4 % |

On the 816 FLORES-200 sentences without Latin letters the PER is 0.02 %: what is left is English
words (the reference reads them with its `en` voice, uccharan with British RP), a few names in its
word list (나뭇잎), and a hyphen between spaces, which the reference does not take as a pause.

Gold set `tools/eval/gold/ko/gold.tsv` (`python tools/eval/ko_gold.py --split heldout`), written by
hand before improved mode was run on it: 278 words that exercise one rule of the standard
pronunciation each (liaison, neutralisation, cluster simplification, nasalisation,
liquidisation, tensification, 사이시옷, aspiration, ㅎ, palatalisation, ㅢ and ㅖ, ㄴ insertion,
the word list, common words), 31 numbers and 30 sentences, alternating between dev and held-out.
Each system's IPA and the expected Hangul are compared in one broad phonemic alphabet (lax, tense
and aspirated consonants kept apart; voicing, allophones of ㅅ and ㄹ, stress and spaces left out).

| gold set | espeak-ng `ko` | compatible | **improved** |
|---|---|---|---|
| dev, PER / items exact (170) | 11.47 % / 44.7 % | 11.64 % / 44.1 % | 0.25 % / 98.2 % |
| held-out, PER / items exact (169) | 11.18 % / 46.2 % | 10.70 % / 45.0 % | **1.38 % / 93.5 %** (1.14 % / 94.1 % ✱) |
| held-out words (139) | 10.85 % / 48.9 % | 10.12 % / 47.5 % | 1.71 % / 92.8 % |
| held-out numbers (15) | 26.97 % / 13.3 % | 26.97 % / 13.3 % | 1.97 % / 93.3 % (0 % / 100 % ✱) |
| held-out sentences (15) | 3.05 % / 53.3 % | 3.05 % / 53.3 % | 0.00 % / 100 % |

The reference reads letters one syllable pair at a time and knows few of the rules that cross a
syllable (it says 신라 sinɾa, 국물 kuqmul, 값을 kapsɯl, 같이 katɕhi with the h, 의사 ɯjsa), and always
reads numbers in Sino-Korean (3개 sam ɡɛ). Improved mode's misses on the held-out half: the
tensification and ㄴ insertion only a word list can know (절도, 불소, 줄넘기, 논일, 공업용,
베갯잇), 대관령 (a place name against the suffix rule for 령), ㄼ read as ㅂ in 넓죽하다, ㄺ before ㄱ
in a noun (닭고기, read as in the verb form 맑게), and 맏형 (palatalised before 혀 as if it were 히어).
✱ The first held-out run also read 제1장 with the native number (a bug in how 제 was taken off
the number); it was fixed and the held-out half scored again, so the figure in brackets is no
longer a clean held-out figure. The other misses were left as they are.

Speed (`tools/bench/compare.py --langs ko --rounds 15 --threads 1`, a shared 4-vCPU Linux machine
busy with other builds): 6.9 µs per sentence at the median against 17.5 µs, **2.5×**; throughput
2.6×.

### Tagalog (no reference voice; improved mode)

espeak-ng 1.51 (and 1.52) has no Tagalog voice, so there is no agreement to measure: both modes
give uccharan's reading. Sentences: Tatoeba (`tgl`; 1,000 dev, 2,000 held-out) and FLORES-200
`devtest` (`tgl_Latn`, 1,012) as a check that every sentence reads (no digits are left over, no
errors). Gold sets written by hand before the rules were run on them (`tools/eval/gold/improved/
tl_{dev,test}.tsv`, 30 words each; `tools/eval/gold/norm/tl.tsv`, 39 rows), from Schachter and
Otanes (1972), the Ortograpiyang Pambansa and Wikipedia's Tagalog phonology pages:

| gold set | uccharan (both modes) |
|---|---|
| words, dev (30) | 100 % |
| words, test (30) | **93.3 %** (28) |
| normalise-only rows, dev (20) | 100 % |
| normalise-only rows, held-out (19) | **100 %** |

The two test misses: *mga* said alone has no stress (it is a clitic; in a sentence that is right),
and *wika*, where the gold set (wikâ, final stress) and the word list (wikà, stress on the
penult) disagree; one of the two is wrong, and test rows are not changed after scoring. The normalise-only rows were written by the same hand that later
wrote the number reader, after choosing its conventions (which numbers are Spanish-derived), so
their 100 % says that the conventions are carried out, not that they are the only good ones.
The word list and the gold sets were written by one person from the same sources; a list of 290
words leaves the stress of rarer words to the penult rule, which is right for most Tagalog words
but not for all.

Speed (`tools/bench/compare.py --langs tl --rounds 15 --threads 1`, uccharan alone, a shared
4-vCPU Linux machine busy with other builds): 12.3 µs per sentence at the median, 0.39 million
words per second on one thread.

### Thai (espeak-ng as a yardstick only; improved mode)

Sentences: Tatoeba (`tha`; 1,000 dev, 2,000 held-out) and FLORES-200 `devtest` (`tha_Thai`, 1,012)
as a check that every sentence reads. Reference: espeak-ng **1.51**, voice `th` (1.52.0 reads the
same), run as a black box. It reads Thai letter by letter (see [languages.md](languages.md)), so
Thai is read the same in both modes and the agreement figures only say how far the two readings
are apart:

| set | PER | without stress | folded (segments only, sentences without digits or Latin) |
|---|---|---|---|
| dev (1,000) | 87.6 % | 85.9 % | 54.0 % (982) |
| held-out (2,000) | 87.5 % | 85.5 % | 53.8 % (1,964) |

Gold sets written by hand before the rules were run on them (`tools/eval/gold/improved/
th_{dev,test}.tsv`, 30 words each, covering the tone rules, unwritten vowels, final classes,
silent letters, clusters, ฤ and the leading consonants; `tools/eval/gold/norm/th.tsv`, 38 rows):

| gold set | espeak-ng `th` | uccharan (both modes) |
|---|---|---|
| words, dev (30) | 0 % | 100 % |
| words, test (30) | 0 % | **96.7 %** (29) |
| normalise-only rows, dev (19) | | 100 % |
| normalise-only rows, held-out (19) | | **100 %** |

The test miss is *สิบเอ็ด*, which the dictionary splits into two words (สิบ เอ็ด): the phonemes
and tones are right, but each part takes a stress. The test words were scored after the rules
were written; one rule was changed after that (a final ร after an unwritten o, *นคร*, is not
silent), and the test set was scored again with the same result. The number rows were written
by the same hand that later wrote the number reader, after its conventions were chosen (formal
24-hour clock, บาท and สตางค์), so their 100 % says that the conventions are carried out.

Speed (`tools/bench/compare.py --langs th --rounds 15 --threads 1`, a shared 4-vCPU Linux machine
busy with other builds, espeak-ng 1.51): 13.9 µs per sentence at the median against 32.4 µs,
**2.3×**; throughput 2.2×; start-up with the 0.9 MB pack 6.8 ms against 6.0 ms.

### Bhojpuri and Maithili (improved mode against the Hindi-voice fallback)

```sh
python tools/eval/build_bho_gold.py bho        # also: mai
python tools/eval/bho_eval.py --lang bho --split heldout
```

espeak-ng has no Bhojpuri or Maithili voice; the fallback is its Hindi voice, which uccharan's
compatible mode reproduces. Each gold set was written before any work on the language and split by
a hash of the item. Bhojpuri: 437 words in 12 categories and 153 short sentences, written by hand
from Shukla (1981) and Tiwari (1960); each word records where it is attested (FLORES-200 bho_Deva,
Grierson's *Linguistic Survey of India*, or the language description's examples). Maithili: 410 words (134 with
Wiktionary's own pronunciations via WikiPron, every variant accepted; the rest hand-written from
Yadav 1996 and Jha 1958) and 151 sentences. The comparison is broad: stress removed, ʌ ɐ = ə,
ɪ = i, ʊ = u, the reference's r. = ɽ, a geminate written with ː = a double consonant, aspirated
sonorants = consonant + h.

| Held-out | Hindi voice (espeak-ng `hi`) | compatible | improved |
| --- | ---: | ---: | ---: |
| Bhojpuri words (224) | 62.9 % | 63.8 % | **96.4 %** |
| — ऐ औ words / avagraha / flaps / copula | 0 / 0 / 50 / 78 % | 0 / 17 / 50 / 78 % | **86 / 100 / 95 / 100 %** |
| Bhojpuri sentences (82): PER / identical | 5.59 % / 28.0 % | 5.59 % / 28.0 % | **0.43 % / 91.5 %** |
| Maithili words (226) | 56.2 % | 54.0 % | **96.0 %** |
| — Wiktionary words / final i u / ऐ औ | 62 / 31 / 0 % | 56 / 31 / 0 % | **90 / 97 / 100 %** |
| Maithili sentences (71): PER / identical | 12.55 % / 5.6 % | 12.61 % / 5.6 % | **0.36 % / 94.4 %** |

The Bhojpuri held-out half was scored twice: first after the Bhojpuri work (words 96.0 %, sentence
PER 0.65 %, identical 89.0 %), then after the Maithili work, which added Maithili past endings to
the shared -ल- rule and the geminate notation to the comparison; the table gives the second
scoring. Development halves: Bhojpuri words 98.6 % (fallback 64.3 %), sentence PER 0.56 %
(4.50 %); Maithili words 95.1 % (58.2 %), sentence PER 0.34 % (13.48 %).

The Maithili rows are from the revision of 2026-11-29. The first version kept a final short i or u
where it is written (अछि əcʰɪ, छथि cʰətʰɪ), and so did its hand-written gold items; a native
speaker corrected the reading (əicʰ: the vowel is said before the consonant), which the literature
confirms (Grierson 1909, section 10; the standard of the Maithili linguists of Nepal, section 9;
Wikipedia, "Maithili language"). The hand-written items that the first version read as expected
were rewritten to the corrected description (61 of the 276 hand-written words and 116 of the 151
sentences, in both halves: the moved vowel, नहि, -हुँ, ए ओ after a vowel, the short antepenultimate, the
long avagraha vowel, श ष as s, व as b), so for them the held-out half is no longer unseen and the
rows say only that the rules do what the description says. The 134 Wiktionary words were not
touched: improved mode reads 119 of them as Wiktionary does (88.8 %), the first version 110
(82.1 %); the rest differ in notation (a breve on a glide, ɪɪ for a long vowel) or in a final
inherent vowel. On the earlier gold set the first version scored words 93.4 %, sentence PER 0.29 %.
Four Bhojpuri items were revised the same day (श as s in कौशल, वैश्विक, शैली and one sentence);
the Bhojpuri rows are otherwise as first measured. In FLORES-200 text improved mode now reads
29 % of Maithili words, 3.4 % of Bhojpuri words and 1.6 % of Magahi words differently from
1.2.1; compatible mode is unchanged on every sentence of the three sets. Hiatus versus diphthong
(गइल) is not visible in this broad comparison, only in stress. Speech recognisers checked (model
cards, 2026-11-14): MMS-1B-all has Maithili and Magahi adapters but no Bhojpuri (CC BY-NC 4.0);
AI4Bharat IndicConformer has a Maithili model (MIT) but no Bhojpuri; for Bhojpuri there are
community models (RESPIN ESPnet Bhojpuri, CC BY 4.0; a Whisper-small Bhojpuri ONNX model, CC BY
4.0; Vakyansh wav2vec2, no licence stated). No Piper voice takes Bhojpuri or Maithili phonemes, so
no end-to-end test was run.

**Magahi** (`python tools/eval/bho_eval.py --lang mag --split heldout`). Gold set written before
any Magahi-specific rule and split by a hash of the item: 512 words (300 Wiktionary entries via
kaikki.org, with the pronunciation converted from Wiktionary's romanisation and checked by hand, 45
of them kept in Kaithi script; 212 words attested in FLORES-200 mag_Deva or given in the grammars of
Verma 2003, Aryani 1965 and Grierson's survey, hand-written) and 152 sentences (128 written for the
set, 24 from FLORES-200). Each item records its source, licence and date. Same broad comparison,
with ʋ = w.

| Held-out | Hindi voice (espeak-ng `hi`) | compatible | improved |
| --- | ---: | ---: | ---: |
| Magahi words (270) | 64.4 % | 70.0 % | **98.5 %** |
| — copula / ऐ औ and vowel + इ उ / nasals / loans / Kaithi | 25 / 20 / 42 / 53 / 0 % | 25 / 20 / 42 / 53 / 68 % | **100 / 100 / 92 / 100 / 100 %** |
| Magahi sentences (73): PER / identical | 7.67 % / 16.4 % | 7.58 % / 17.8 % | **0.71 % / 87.7 %** |

No category is below the Hindi voice. Development half: words 98.3 % (fallback 62.8 %), sentence
PER 0.54 % (7.89 %). Before the held-out scoring, ten gold items were corrected where the written
pronunciation contradicted the spelling (थ in हथ, करथ written t; ड in कुंड written d). MMS-1B-all
has a Magahi adapter (CC BY-NC 4.0), but no Piper voice takes Magahi phonemes, so no end-to-end test
was run.

**Dogri** (`python tools/eval/bho_eval.py --lang doi --split heldout`). espeak-ng 1.52.0 has no
Dogri voice, so there is no reference reading of Dogri to measure improved mode against; it is
checked on a hand-written gold set instead. 115 words (8 example words of the Dogri phonology
descriptions, Bahri 2001 and Ghai 1991; 28 numerals as given by Bahri 2002; 16 words of the Dogri
locale of Unicode CLDR; 63 words attested in IndicCorp v2 Dogri text) and 35 sentences (IndicCorp v2
Dogri text outside the development and held-out sentence sets), with pronunciations written by hand
from those descriptions (tone, loss of voiced aspirates and h, Hindi-type deletion; conventions in
the header of `words.src`), split by a hash of the item before the Dogri rules were run on any of
it. Tone is compared as written (grave and acute accents kept); the other conventions are those of
the Bhojpuri comparison.

| Held-out | Hindi voice (espeak-ng `hi`) | compatible | improved |
| --- | ---: | ---: | ---: |
| Dogri words (70) | 44.3 % | 44.3 % | **97.1 %** |
| — words with tone (25) | 0 % | 0 % | **96 %** |
| Dogri sentences (15): PER / identical | 13.03 % / 6.7 % | 13.03 % / 6.7 % | **0.43 % / 86.7 %** |

Development half: words 100 % (fallback 40.0 %), sentence PER 0.61 % (14.11 %); its remaining
differences are inherent-vowel deletion after a cluster (लंघदे, जिंदगी) and between two inherent
vowels (झलमल). One development item was corrected after the first run, where the gold
contradicted the standard pronunciation (नौकरी nɔːkɾiː). The gold set and the rules were written
by the same hand from the same descriptions, so the figures show that improved mode implements
them; they say nothing of how a Dogri speaker would judge the forms. Compatible mode against the
Hindi voice on the 2,000 held-out IndicCorp sentences: PER 1.40 % (1.35 % without digits), 79.5 %
identical; development 1.24 %. No voice or speech recogniser for Dogri has been tried.

**Bodo** (`python tools/eval/bho_eval.py --lang brx --split heldout`). espeak-ng 1.52.0 has no
Bodo voice either, so improved mode is checked on a hand-written gold set. 150 words (62 Wiktionary
Bodo entries, CC BY-SA 4.0; 13 example words of the Government of India's Unicode document
L2/08-197; 18 numerals from the Wikipedia article "Boro language (India)" in the spelling of Bodo
text; 8 words of the Bodo locale of Unicode CLDR; 49 words attested in IndicCorp v2 Bodo text) and
35 sentences (the first article of the Universal Declaration of Human Rights as quoted in that
Wikipedia article, its pronunciation taken from the Latin version quoted there; 34 lines of
IndicCorp v2 Bodo text outside all three sentence sets), with pronunciations written by hand from
the phoneme inventory of Bhattacharya (1977, as given by Sarmah 2004) and the spelling conventions
of L2/08-197 and the Declaration (ो = ɯ, ै ौ = ɯi ɯu, the inherent vowel ɔ said where an apostrophe
follows, Hindi-type deletion otherwise, ं = ŋ, diphthongs closed by य व; conventions in the header
of `words.src`), split by a hash of the item before the Bodo rules were run on any of it. Tone is
not written in Bodo and is not part of the expected forms (see [languages.md](languages.md)). The
other conventions are those of the Bhojpuri comparison.

| Held-out | Hindi voice (espeak-ng `hi`) | compatible | improved |
| --- | ---: | ---: | ---: |
| Bodo words (79) | 2.5 % | 2.5 % | **98.7 %** |
| Bodo sentences (16): PER / identical | 52.91 % / 0.0 % | 52.91 % / 0.0 % | **0.44 % / 87.5 %** |

The one held-out word wrong is ककबरक (kɔkɔbɔrɔk for kɔkbɔrɔk): Hindi-type deletion keeps an
inherent vowel before another one. The two held-out sentences that differ are the Declaration (उदांयै
with a j the Latin version does not have, सनमान with ɔ where it writes a) and one with होन्ननै,
spelt with three n, which the reading says as nː n and the gold, misread when it was written,
as nn; the gold was left as it was. Development half: words
100 % (Hindi voice 4.2 %), sentence PER 0.00 % (48.41 %); nothing was corrected after the first
run. The Hindi voice is far off because it reads Bodo with Hindi's sounds (ə for ɔ, oː for ɯ, ɟ for
z, voiced aspirates). The gold set and the rules were written by the same hand from the same
descriptions, so the figures show that improved mode implements them; they say nothing of how a
Bodo speaker would judge the forms. Compatible mode against the Hindi voice: 2,000 held-out
IndicCorp v2 sentences PER 0.37 % (0.32 % without stress), 93.4 % identical; 1,012 FLORES-200
`devtest` sentences of IndicGenBench, a second held-out set, PER 0.48 % (0.35 %), 76.9 % identical;
development 0.40 %. No voice or speech recogniser for Bodo has been tried.

**Santali** (`python tools/eval/bho_eval.py --lang sat --split heldout`; `python
tools/eval/sat_check.py --set heldout`). espeak-ng 1.52.0 has no Santali voice and cannot read Ol
Chiki at all (it says the code point of each letter), so there is no reference reading and no
compatible-mode agreement to measure: both modes give the same reading, and the gold set has no
espeak-ng column. 164 words (23 from the Ol Chiki descriptions: Everson's Unicode proposal
L2/05-243R and the Wikipedia articles "Ol Chiki script" and "Santali language", including the Ol
Chiki text of the first article of the Universal Declaration of Human Rights quoted there; 12
numerals from that article; 25 words of the Santali locale of Unicode CLDR; 104 words attested in
IndicCorp v2 Santali text) and 35 sentences (the Declaration's first article, two sentences, and 33
lines of IndicCorp v2 Santali text outside all five sentence sets), with pronunciations written by
hand from the letter values of Everson (2005, after Zide 1996) and the phonemes of Ghosh (2008)
(conventions in the header of `words.src`), split by a hash of the item after `lang/sat.lang` was
written and before it was run on any of it.

| Held-out | espeak-ng | uccharan (both modes) |
| --- | ---: | ---: |
| Santali words (100) | — | **100.0 %** |
| Santali sentences (16): PER / identical | — | **0.00 % / 100.0 %** |

Development half: 63 of 64 words (ᱟᱹᱵᱠᱷᱟᱡᱤᱭᱟᱹᱱ "Abkhazian", a loanword whose b before kʰ the rules read
as a checked p̚ʔ), sentence PER 0.00 %; nothing was changed after the first run. Ol Chiki is a
phonemic alphabet and the gold set applies the same published letter values as the rules, by hand,
so these figures show that the rules implement the description without slips; vowel harmony,
dialect vowels and the stress and voicing of loanwords are in neither, and no Santali speaker has
judged the forms. The sentence sets can only be checked for coverage (`sat_check.py`: every Ol
Chiki word read to a pronunciation made of Santali phonemes, and the marks the rules do not say):

| Set | Sentences | Ol Chiki words | read | marks not said per 1,000 Ol Chiki characters |
| --- | ---: | ---: | ---: | ---: |
| IndicCorp v2, development | 1,000 | 12,600 | 100.00 % | 1.24 |
| IndicCorp v2, held-out | 2,000 | 25,262 | 100.00 % | 1.47 |
| IndicGenBench Flores-IN `devtest`, held-out | 1,012 | 23,935 | 100.00 % | 1.53 |
| Santali Wikipedia, held-out | 500 | 7,197 | 100.00 % | 0.36 |
| Tatoeba, held-out | 1,000 | 4,865 | 100.00 % | 0.29 |

No voice or speech recogniser for Santali has been tried.

**Manipuri** (`python tools/eval/bho_eval.py --lang mni --split heldout --bengali-voice`; `python
tools/eval/mni_check.py --set heldout`). espeak-ng 1.52.0 has no Meitei voice (`bpy` is Bishnupriya
Manipuri) and cannot read Meetei Mayek (it says the code point of each letter), so both modes give the
same reading. For Bengali-script Meitei its Bengali voice can be run, but it reads another language
(inherent ɔ, Bengali final vowels, ৱ spelt out letter by letter), so it is shown only as a measure of
how far it is, not as a reference. The gold set (`tools/eval/gold/mni`): 561 words, 375 Meetei Mayek
headwords of English Wiktionary's Manipuri entries with the pronunciation the entry gives, 150
Bengali-script spellings of the same words as IndicGenBench's Bengali-script sentences write them (with
the same pronunciation), and 36 numerals of the Wikipedia article "Meitei language" in both scripts; 33
sentences written out by hand (17 Bengali-script lines of IndicCorp v2, the 7 Meetei Mayek Tatoeba
sentences without Latin letters and 9 Meetei Mayek IndicCorp v2 lines outside the sentence sets). The
split is by a hash of the item, made before the rules were run on it; the comparison is broad (tone
marks, syllable dots and unreleased marks removed, ɐj ɐw = ei ou, glides after a vowel = i u).

| Held-out | espeak-ng `bn` | uccharan (both modes) |
| --- | ---: | ---: |
| Meetei Mayek words (193), exact | — (reads code points) | **92.2 %** |
| Bengali-script words (83), exact | 28.9 % | **95.2 %** |
| Meetei Mayek sentences (10): PER | — | **1.25 %** |
| Bengali-script sentences (9): PER | 23.32 % | **0.52 %** |

All 276 held-out words 93.1 %, all 19 sentences PER 1.04 %, 78.9 % identical. Development half:
94.0 % of 285 words (Meetei Mayek 92.7 % of 206, Bengali script 97.5 % of 79), sentence PER 0.68 %;
the `bn` voice gets 39.2 % of the Bengali-script words and PER 50.0 % (it spells out ৱ). The
remaining word errors are mostly where Wiktionary's vowel is not the one the letters write (ꯁꯍꯔ
sahaɾ, ꯂꯝꯕꯤ lambi: a for ɐ in a closed syllable, which neither script marks), loanwords with a
consonant cluster written without apun iyek (ꯙꯔꯃ dʱɐɾmɐ) and words with a final a or ɐ against the
suffix rule (মাইবা maiba, নুপা nupɐ). The Wiktionary pronunciations were written by its editors, not
for this project, but the sentences were transcribed by hand with the same conventions as the rules,
so their low PER mostly shows the rules do what the conventions say. The sentence sets can only be
checked for coverage (`mni_check.py`: every word read to a pronunciation made of Meitei phonemes; for
Bengali script, the share of word tokens read the same as a Meetei Mayek word that occurs at least
twice in IndicCorp v2, i.e. a spelling Meetei Mayek writers use):

| Set | Script | Sentences | Words | read | read as an attested Meetei Mayek word |
| --- | --- | ---: | ---: | ---: | ---: |
| IndicCorp v2, development | Meetei Mayek | 1,000 | 8,512 | 100.00 % | — |
| IndicCorp v2, held-out | Meetei Mayek | 2,000 | 17,011 | 100.00 % | — |
| Manipuri Wikipedia, held-out | Meetei Mayek | 370 | 4,615 | 100.00 % | — |
| IndicGenBench Flores-IN `dev`, development | Bengali | 997 | 18,404 | 100.00 % | 71.81 % |
| IndicGenBench Flores-IN `devtest`, held-out | Bengali | 1,012 | 19,497 | 100.00 % | 71.43 % |

Most of the Bengali-script words not matched are loanwords and names that the IndicCorp v2 text does
not have (রিপোর্ত, য়ুনাইতেদ, পোইন্ত). No voice or speech recogniser for Meitei has been tried.

**Kashmiri** (`python tools/eval/bho_eval.py --lang ks --split heldout --other-voice`; `python
tools/eval/ks_check.py --set heldout`). espeak-ng 1.52.0 has no Kashmiri voice, so both modes give the
same reading. Its Urdu voice can be run on the Perso-Arabic items and its Hindi voice on the
Devanagari ones, but they read other languages (the Urdu voice names the Kashmiri vowel marks as
letters, hence sentence PERs above 100 %), so they are shown only as a measure of how far they are,
not as a reference. The gold set (`tools/eval/gold/ks`): 1,344 words, 902 Perso-Arabic headwords of
English Wiktionary's Kashmiri entries with every pronunciation the entry gives (as extracted by
kaikki.org from the dump of 2026-10-01), 370 Devanagari spellings that these entries give (with the
same pronunciations), and 72 numerals; 42 sentences written out by hand (32 Perso-Arabic lines of
IndicCorp v2 outside the sentence sets, and 10 of them written in Kashmiri Devanagari). The split is
by a hash of the item, made before the rules were run on it; the comparison is broad (stress, tie
bars, dental marks and syllable dots removed, optional vowels in parentheses removed, ɾ = r, w = v =
ʋ, j after a consonant = ʲ, and the loanword variants x = kʰ, q = k, f = pʰ, ɣ = ɡ that the Wikipedia
article gives as free).

| Held-out | espeak-ng `ur` / `hi` (other languages) | uccharan (both modes) |
| --- | ---: | ---: |
| Perso-Arabic words (455), exact | 27.9 % (`ur`) | **95.8 %** |
| Devanagari words (190), exact | 30.5 % (`hi`) | **92.6 %** |
| Numerals (37), exact | 24.3 % (`ur`) | **100.0 %** |
| Perso-Arabic sentences (12): PER | 289.7 % (`ur`) | **0.18 %** |
| Devanagari sentences (6): PER | 182.2 % (`hi`) | **0.00 %** |

All 682 held-out words 95.2 %, all 18 sentences PER 0.14 %, 94.4 % identical (the one difference:
the hand transcription has a vowel in لیٖڈرَن that the spelling leaves out). Development half: 93.5 %
of 662 words (Perso-Arabic 95.3 % of 447, Devanagari 88.3 % of 180, numerals 97.1 % of 35), sentence
PER 0.38 %; the other voices get 31.3 % of the words. The remaining word errors are mostly where
Wiktionary has two readings of the same spelling (ن with ٛ before ɡ or z: زَنٛگ zãɡ but شۄنٛگُن ʃɔŋɡun,
أنٛز ə̃z but أنٛزرَن ənzran), Wiktionary's Devanagari spellings that follow another system (ॊ for ɔ,
ॉ for ə) and entries whose pronunciation is not the one the letters write (شُراہ ʃurah). The
Wiktionary pronunciations were written by its editors, not for this project, but the sentences were
transcribed by hand with the same conventions as the rules (and the Devanagari ones copy the
Perso-Arabic ones), so their low PER mostly shows the rules do what the conventions say. The
sentence sets can only be checked for coverage (`ks_check.py`: every word read to a pronunciation
with a vowel, made of Kashmiri phonemes):

| Set | Sentences | Words | read | written with vowel marks |
| --- | ---: | ---: | ---: | ---: |
| IndicCorp v2, development | 1,000 | 11,591 | 100.00 % | 75.3 % |
| IndicCorp v2, held-out | 1,678 | 19,387 | 100.00 % | 74.7 % |
| Kashmiri Wikipedia, held-out | 500 | 7,447 | 100.00 % | 57.2 % |

There is no Devanagari sentence set (FLORES+ `kas_Deva` is gated). No voice or speech recogniser for
Kashmiri has been tried.

**Persian** (`python tools/eval/bho_eval.py --lang fa --split heldout`; improved mode reads digits
as `normalize()` does). The gold set (`tools/eval/gold/fa/gold.tsv`): the 1,400 Persian headwords
of English Wiktionary with an Iranian (formal) pronunciation that are most frequent in the corpus
word list, with every such pronunciation of the entry (via kaikki.org), 16 numbers, ordinals,
times, decimals and amounts, and 40 sentences, both written for this set with hand-written
pronunciations before improved mode was run on them; split by a hash of the word or alternately.
The comparison is broad: no stress, the reference's q1 = ɢ and its long marks dropped, a
word-initial ʔ before a vowel not compared, and four phonetic details of Wiktionary's Iranian
transcriptions not compared (a final h after a vowel, ow and o before a consonant, n and m before a
labial, a double consonant).

| Held-out | espeak-ng `fa` | uccharan compatible | uccharan improved |
| --- | ---: | ---: | ---: |
| Wiktionary words (664), exact | **94.3 %** | 94.3 % | 92.6 % |
| Numbers (8), exact | 25.0 % | 25.0 % | **100.0 %** |
| Sentences (20): PER | 4.44 % | 4.28 % | **1.15 %** |
| Sentences (20): identical | 40.0 % | 40.0 % | **75.0 %** |

Improved mode does **not** read the held-out Wiktionary words better than the reference: its word
list comes from HomoRich's transcriptions, which follow everyday Tehran speech more than Wiktionary's
formal entries, and from that list's errors; on the development half it read 95.2 % of 736 words
against the reference's 92.8 %. Where it gains is in running text: the ezafe, which espeak-ng does
not add (and the gold sentences have in nearly every noun phrase), stress on verbal prefixes and the
spoken form of numbers, dates and times. Development half: words 95.3 % (espeak-ng 92.1 %), numbers 8
of 8, sentences PER 0.43 % (10.43 %).

A larger check of the ezafe and of the word list is `tools/eval/fa_homorich.py`: 2,000 sentences of
HomoRich's held-out tenth (no digits), whose transcriptions write the ezafe, scored in the same
broad comparison. The ezafe threshold was chosen on word pairs of that same tenth (95.1 % of
decisions right, precision 88 %, recall 89 %), so this is a tuning set for the ezafe, not a clean
held-out score, and its words share frames with the 90 % the list was built from:

| HomoRich held-out tenth (2,000 sentences) | espeak-ng `fa` | uccharan improved |
| --- | ---: | ---: |
| PER | 5.70 % | **2.79 %** |
| words read as transcribed | 75.1 % | **88.5 %** |
| of them, words with an ezafe | 20.9 % of 3,257 | **79.1 %** of 3,259 |

Every symbol uccharan writes for Persian in either mode, on all held-out sentences, is in the
phoneme table of the Piper `fa_IR` voices (157 symbols). No voice or speech recogniser for Persian
has been tried.

### Russian

Russian does not write its stress, and the stress decides how every other vowel is said, so the
reading depends on where uccharan puts it (`src/cyr.rs`, `lang/ru.lang`). Two configurations are
measured: the library as shipped (a hand-written list of 1.4 k frequent words with their stress,
endings that fix the stress, a default rule), and with the optional **stress pack** `stress-ru`
(929 k word forms with their stress from English Wiktionary's inflection tables, CC BY-SA 4.0, a
separate download). No word table was made by running espeak-ng: its Russian word list would be
copied into the table, so compatible mode reproduces the reference voice's symbols, not its
dictionary.

**Agreement with espeak-ng 1.52.0** (`python tools/eval/run_eval.py --lang ru --set heldout`;
Tatoeba, 2,000 held-out sentences; the rules were tuned on the 1,000 development sentences):

| | PER | without stress | identical sentences | words wrong |
| --- | ---: | ---: | ---: | ---: |
| without the pack | 5.69 % | 2.80 % | 45.9 % | 14.1 % |
| with `stress-ru` | **1.59 %** | 0.87 % | 72.5 % | 5.6 % |

Development set: 5.55 % and 1.52 %. History of the held-out scoring: the rules were first written
against espeak-ng 1.51 (the system package of the development machine) and the held-out set was
scored once against it (5.86 % and 1.94 %); the Piper voices were trained with espeak-ng 1.52, whose
Russian voice reduces the vowels of the clitics (не [nʲɪ], и [ɪ]) and simplifies more consonant
clusters, so the symbol habits were moved to 1.52 on the development set and the held-out set was
scored a second time (the figures above). Most remaining differences with the pack are words that
espeak-ng's own list stresses otherwise (уже́ against у́же, тебе́ against те́бе) or gives a
secondary stress (бы́ло, мо́жет), which uccharan does not copy. Without the pack, a word outside the
1.4 k list gets the stress of its ending or of the default rule, which agrees with the stress pack for 62 % of
the frequent words outside the list (Tatoeba words 1,300 to 5,000 by frequency, weighted by
count).

**Improved mode against a hand-written gold set** (`python tools/eval/cyr_gold.py --lang ru --split
heldout --pack data/packs/stress-ru.ucd`; `tools/eval/gold/ru`: 100 words chosen for vowel
reduction, ё, devoicing and assimilation, clusters, -тся/-ться, iotation and exceptions, and 22
sentences with clitics, numbers, money, dates, times and abbreviations; alternate items are
held out). espeak-ng's row uses other symbols (ɭ, ʃ, y) and is shown only as a distance:

| Held-out (50 words, 11 sentences) | espeak-ng `ru` | improved, no pack | improved + pack |
| --- | ---: | ---: | ---: |
| words exact | 4.0 % | 82.0 % | **94.0 %** |
| sentences PER | 37.1 % | 7.42 % | **1.02 %** |

Development half: 96.0 % and 100.0 % of the words, sentence PER 3.35 % and 0.00 %; three
development transcriptions were corrected after the first scoring where they were wrong (в before
д is [v], л before с is hard) or left out a standard variant. The gold set was written by the same
hand as the rules, so it shows that the rules do what the descriptions say rather than measuring
them independently. No voice or speech recogniser for Russian has been tried end to end.

**Speed** (`tools/bench/compare.py --langs ru`, 2,000 held-out sentences, one thread, a shared
4-vCPU Linux VM under load from other jobs, espeak-ng 1.52.0 through `espeakng-loader`;
[`compare_ru_linux.json`](../tools/bench/results/compare_ru_linux.json)): 16.8 µs per sentence at
the median against 36.3 µs (2.2×), 293 k words per second against 137 k (2.1×) without the pack;
20.6 µs (1.8×) and 226 k words per second (1.7×) with it. Start-up with the pack loaded is 10.3 ms
(the pack is read whole), against 2.5 ms without.

### Arabic

Measured on 2026-11-27 against **espeak-ng 1.51** (the version installed on the measuring machine,
`/usr/bin/espeak-ng`, voice `ar`), not 1.52.0 as the other rows; the rules were frozen on the
development sets before any held-out set was run, and each held-out set was run once.

**Data.** Arabic is usually written without its short vowels, so it is measured on three kinds of
text (`tools/eval/build_lang_sets.py ar`, `tools/eval/build_ar_sets.py`):

- *as written*: Tatoeba, 1,000 development and 2,000 held-out sentences (85 % of Tatoeba's Arabic
  sentences have fewer than one mark per twenty letters);
- *fully marked*: ClArTTS (CC BY 4.0), the manually marked transcripts of a Classical Arabic
  audiobook, 1,000 development and 1,000 held-out sentences split by a hash of the utterance name;
  a vowel typed before shadda is moved after it, the order of the kareem voice's transcripts and of
  diacritisers (espeak-ng 1.51 drops a vowel typed before shadda);
- *marked Tatoeba*: the 104 sentences of Tatoeba's held-out half with at least 0.6 marks per
  letter, Modern Standard Arabic, marked by their contributors (inconsistently: the article's lam
  with or without sukun, partial marking, bidirectional controls).

**Compatible mode** (`python tools/eval/run_eval.py --lang ar --set <set>`):

| Set | Sentences | PER | Without stress | Identical sentences |
| --- | ---: | ---: | ---: | ---: |
| ClArTTS, fully marked, held-out | 1,000 | **0.49 %** | 0.33 % | 81.6 % |
| ClArTTS, fully marked, development | 1,000 | 0.57 % | 0.37 % | 81.2 % |
| Tatoeba, marked, held-out | 104 | 5.36 % | 2.54 % | 52.9 % |
| Tatoeba as written, held-out | 2,000 | 31.03 % | 21.77 % | 1.1 % |
| Tatoeba as written, development | 1,000 | 30.88 % | 21.88 % | 1.2 % |

On marked text the remaining errors are stress of words espeak-ng lists in its dictionary (it gives
listed words such as قَالَ, كَانَ, فُلَانٌ their own stress and reduces it in a clause; uccharan uses
only the rule espeak-ng applies to words it does not list), Allah (espeak-ng says اللَّه with a
triple l), and spellings with a slip in the transcript. On text as written, espeak-ng reads a word
it does not list without vowels (ذهبت ðhbt, البنات ʔalbnaːt), so the comparison mostly counts the
vowels uccharan's rule layer puts in (∅→a is the most frequent edit). That reading is not what the
Arabic voices were trained on, so the measure that matters for them is the next one.

The rows "with the pack" below were measured with a `diac-ar` pack built from libtashkeel's
weights by `tools/model_packs/libtashkeel.py`. That pack is not published (the licence of the
model's training text is unclear; see `DATA_LICENSES.md`), so without one Arabic is read by the
rule layer: the rows without the pack are what the packages do.

**Unmarked text against the reading of the marked text** (`python tools/eval/ar_diac_eval.py --set
heldout --pack /path/to/diac-ar.ucd`): the marks of each held-out ClArTTS sentence are removed,
the sentence is read, and the result is compared with espeak-ng's reading of the marked original:

| Reading of the unmarked sentence | PER against espeak-ng on the marked sentence |
| --- | ---: |
| espeak-ng itself | 36.19 % |
| uccharan compatible mode, rule layer | 26.34 % |
| uccharan compatible mode with a `diac-ar` pack (not published) | **9.43 %** |
| (uccharan compatible mode on the marked sentence) | 0.49 % |

On the marked Tatoeba sentences: 35.64 %, 27.16 %, 14.94 % and 5.36 %.

**Diacritisation accuracy of the `diac-ar` pack** (not published; same script), per Arabic letter against the
original's marks (shadda and vowel in either order; a letter without marks is a class too), words
wrong when any letter is:

| Set | DER | DER, letters marked in the original | DER without case ending | WER | WER without case ending |
| --- | ---: | ---: | ---: | ---: | ---: |
| ClArTTS held-out (33,407 letters, 7,987 words) | 12.76 % | 14.28 % | 9.42 % | 38.24 % | 22.24 % |
| ClArTTS development | 12.43 % | 13.88 % | 9.17 % | 36.91 % | 21.26 % |
| Tatoeba marked, held-out (2,221 letters) | 22.56 % | 19.26 % | 20.81 % | 53.92 % | 42.99 % |

These are higher than the rates reported for models of this kind on their own test sets (2–4 %
DER on Tashkeela-derived data): ClArTTS is Classical Arabic marked by its own conventions (sukun
often left out, pausal endings), and the marked Tatoeba sentences are marked inconsistently, so part
of the "errors" are differences of convention; the confusion table (`ar_diac_eval.py`) is led by
case vowels (u↔a, i↔a) and by kasra on or before a long ī. The pack's predictions are those of
libtashkeel's onnxruntime model: the Rust forward pass gives the same marks as onnxruntime on all 1,000
held-out ClArTTS sentences, and the converter checks it against onnxruntime (10⁻⁶ in probability).

**Improved mode** (`python tools/eval/bho_eval.py --lang ar --split heldout --pack
/path/to/diac-ar.ucd`): a hand-written gold set (`tools/eval/gold/ar`, 87 words and 27 sentences
of everyday Modern Standard Arabic, written before the improved-mode rules were run on them;
pausal forms at the end, wasla inside; for an unmarked word, every reading a careful reader may give;
split by a hash, tuned on the development half only). Stress is not scored; espeak-ng's symbols are
mapped to the set's (s̪ sˤ, t̪ tˤ, χ x, Cː CC, ai aj).

| System (held-out half) | Words (45) | marked (25) | unmarked (19) | Sentence PER (10) | Identical |
| --- | ---: | ---: | ---: | ---: | ---: |
| espeak-ng `ar` | 48.9 % | 12.0 % | 94.7 % | 28.91 % | 0 % |
| uccharan compatible | 33.3 % | 12.0 % | 63.2 % | 20.07 % | 0 % |
| uccharan improved | **93.3 %** | 100 % | 84.2 % | 3.74 % | 60 % |
| uccharan improved with the pack | 88.9 % | 100 % | 73.7 % | **1.35 %** | 70 % |

Development half: improved 97.6 % of 42 words, sentence PER 1.26 % (0.99 % with the pack). The
marked words are where espeak-ng and compatible mode differ from the set by design (they say case
endings at the end of a phrase, the set has pausal forms); espeak-ng's 94.7 % on the unmarked words
is its word list (it lists كتاب, مدرسة, الشمس, …). The pack helps sentences (it supplies case
endings and the vowels of verbs) and hurts single unmarked words, which it marks as if they ended a
sentence.

**Speed** (`tools/bench/compare.py --langs ar --rounds 5 --threads 1`, 2,000 Tatoeba held-out
sentences, both as shared libraries; shared 4-vCPU Intel Xeon at 2.1 GHz, Linux, espeak-ng 1.51;
[`compare_ar_linux.json`](../tools/bench/results/compare_ar_linux.json)): uccharan 8.5 µs per
sentence at the median against 22.5 µs (**2.6×**), p99 34.5 µs against 90.6 µs, 472 k words per
second against 176 k on one thread, start-up and first call 1.11 ms against 7.47 ms; an earlier
run on the same machine gave 2.6× as well. A `diac-ar` model adds about 11 ms per sentence of 40 letters (1,000 ClArTTS sentences
in 10.7 s on one core); loading the pack takes about 10 ms.

No Arabic voice or speech recogniser has been run end to end.

### Hebrew

**Reference.** The Piper voice `he_IL-saspeech-medium` was trained on the output of Piper's own
Hebrew phonemiser (piper1-gpl 1.6, `phoneme_type: hebrew`): Nakdimon restores the points, a
rule-based reader writes IPA. That is the reference of compatible mode; it is GPL and was only run
as a black box (`tools/eval/he_eval.py --piper-src`), its output never stored. espeak-ng 1.51's
Hebrew voice is measured for the record: it reads points as English letter names and drops the
vowels of the words it does not list.

**Data.** Tatoeba (CC BY 2.0 FR), 1,000 development and 2,000 held-out sentences as written (almost
all unpointed; `tools/eval/build_lang_sets.py he`). Rules and the word list were tuned on the
development set only; the held-out set was run once.

The rows with `diac-he` were measured with a pack built from Nakdimon's weights by
`tools/model_packs/nakdimon.py`. That pack is not published (the Nakdimon corpus has no licence;
see `DATA_LICENSES.md`), so without one Hebrew is read by the rule layer: the rows without the
pack are what the packages do.

| Held-out, 2,000 sentences | PER | without stress | exact |
| --- | ---: | ---: | ---: |
| uccharan compatible, rule layer, against Piper | 15.37 % | 15.22 % | 8.8 % |
| uccharan compatible + `diac-he`, against Piper | 3.46 % | 2.99 % | 61.3 % |
| reader alone: both read the pack's points | 3.34 % | 2.87 % | 61.5 % |
| espeak-ng `he`, against Piper | 48.83 % | 42.76 % | 0.0 % |
| uccharan compatible + `diac-he`, against espeak-ng `he` | 61.6 % | 49.8 % | 0.0 % |

Development set: 16.4 % (rule layer), 4.01 % (with the pack), 3.39 % (reader alone), espeak-ng
49.7 %. Most of what is left with the pack is three habits of the reference that compatible mode
does not copy because they drop sounds (holam written on a letter is not said, so לֹא and הַכֹּל
lose their vowel; a final ה before punctuation is said h; digits are dropped): see
[languages](languages.md#hebrew).

**Diacritisation accuracy of `diac-he`** (`--nakdimon-tests`, the `tests/new/expected` folder of
Nakdimon's repository: 1,670 lines of modern hand-pointed text held out from its training;
evaluation input only, not in this repository): 3.65 % of 92,719 letters have a wrong vowel point,
dagesh or dot, 10.6 % of 20,470 words have at least one. On the Tatoeba development sentences 992
of 1,000 get exactly the points of Nakdimon run by onnxruntime (16-bit weights).

**Gold set** (`tools/eval/gold/he`, `bho_eval.py --lang he`): 112 words (52 pointed, 56 unpointed,
4 numbers) and 34 sentences (10 pointed, 24 as written), pronunciations hand-written from Coffin and
Bolozky (2005) and Glinert (2005) before the rules were run on them; stress is scored (written
before the stressed vowel), the glottal stop is not. Held-out half (54 words, 13 sentences):

| | words | sentence PER | sentences exact |
| --- | ---: | ---: | ---: |
| espeak-ng `he` | 20.4 % | 263.6 % | 0 % |
| uccharan compatible | 40.7 % | 14.62 % | 0 % |
| uccharan improved | **92.6 %** | **3.60 %** | 46.2 % |
| uccharan improved + `diac-he` | 92.6 % | 6.43 % | 61.5 % |

Development half: 98.3 % of words, sentence PER 1.46 % (the word list was extended on its failures,
so this half is optimistic).

**Speed** (`tools/bench/compare.py --langs he`, 2,000 held-out sentences, both as shared
libraries, espeak-ng 1.51; shared 4-vCPU Linux machine;
[`compare_he_linux.json`](../tools/bench/results/compare_he_linux.json)): rule layer 10.2 µs per
sentence at the median against 14.0 µs (**1.4×**), 452 k words per second against 321 k on one
thread, start-up and first call 1.14 ms against 5.86 ms. A `diac-he` model adds about 24 ms per
sentence on one core (1,000 development sentences in 24 s); loading the pack takes about 60 ms.

No Hebrew voice or speech recogniser has been run end to end.

### Ukrainian

Ukrainian is read by the same reader (`src/cyr.rs`, `lang/uk.lang`, `reader = uk`) with its own
phonology and a hand-written list of 0.8 k frequent words with their stress; the optional pack
`stress-uk` (361 k word forms from English Wiktionary's inflection tables, CC BY-SA 4.0, 2.1 MB)
serves improved mode. espeak-ng 1.52's Ukrainian voice, which the Piper `uk_UA` voices were trained
on, stresses the words its own list does not have on the second syllable from the end (мені
[mˈɛɲiː], сказав [skˈazaβ]); compatible mode does the same (`compat-stress = penult`), which took
the development PER from 8.2 % (the real stress) to 6.3 %; the stresses of espeak-ng's own list are
not copied. The symbols follow that voice: dental t̪, β for в (f before a voiceless consonant), long
iː for і, ɲ ʎ the only soft consonants written (with sʲ tsʲ before ь and a vowel), j between a
consonant and я ю є, е as ɪ right before the stress, and voicing assimilation across words.

| Tatoeba, 2,000 held-out sentences (espeak-ng 1.52.0) | PER | without stress | identical sentences |
| --- | ---: | ---: | ---: |
| compatible mode (with or without the pack) | **5.14 %** | 1.50 % | 46.8 % |

Development set 5.40 % (1.52 % without stress), scored on the held-out set once. Nearly three
quarters of the difference is stress: the words of espeak-ng's list (була [bˈula], тобі) and words
where its default and uccharan's reading part. Improved mode against the hand-written gold set
(`tools/eval/gold/uk`, 60 words and 14 sentences, alternate items held out):

| Held-out (30 words, 7 sentences) | espeak-ng `uk` | improved, no pack | improved + pack |
| --- | ---: | ---: | ---: |
| words exact | 3.3 % | 80.0 % | **96.7 %** |
| sentences PER | 43.1 % | 1.50 % | **0.75 %** |

Development half: 86.7 % and 100 % of the words, sentence PER 1.19 % both. **Speed**
([`compare_uk_linux.json`](../tools/bench/results/compare_uk_linux.json), same machine and method as
Russian): 14.2 µs per sentence at the median against 16.0 µs (1.1×), 312 k words per second against
279 k (1.1×). espeak-ng's Ukrainian voice is about twice as fast as its Russian one on these short
sentences, so the margin is small. No voice or speech recogniser for Ukrainian has been tried end to
end.

### Serbian

Serbian (`lang/sh.lang`, `lang/sr.lang`, `src/sh.rs`) is read on the Latin-script engine; Cyrillic
text is read as its Latin spelling. The rules were written from descriptions of the standard
language; the compatible-mode habits of espeak-ng 1.52's `sr` voice, which the Piper `sr_RS` voice
was trained on, were found by comparing outputs on the development sentences (none of espeak-ng's
files was read). The sets are Tatoeba's Serbian sentences, 84 % in Cyrillic and 16 % in Latin.

| Tatoeba, 2,000 held-out sentences (espeak-ng 1.52.0) | PER | without stress | without digits | identical sentences |
| --- | ---: | ---: | ---: | ---: |
| compatible mode | **0.09 %** | 0.08 % | 0.06 % | 98.9 % |

Development set 0.01 % (99.6 % identical), scored on the held-out set once. What is left: the voice's
stress of a few verb forms that depends on the words around them, and the 15 sentences with digits
(2.3 %; "1 000", ordinals). Improved mode against the hand-written gold set
(`tools/eval/gold/improved/sr_{dev,test}.tsv`): 40/40 dev words; test 42/46 when first scored,
44/46 (95.7 %) after two rows written with the wrong place of the accent were corrected
(informàcija, organizàcija; noted in the file); the two words still wrong have a rising accent on
the second syllable that no rule predicts (pšenica, rečenica). espeak-ng's voice gets 4/46 of the
test words (it reduces the unstressed vowels and reads no syllabic r). Normalise-only rows
(`tools/eval/gold/norm/sr.tsv`): 11/11 dev, 13/15 held-out (CLDR's četirista for 400, where the
row expects the standard četiristo; a year after a month name in the locative at the end of a
sentence). **Speed** ([`compare_sr_linux.json`](../tools/bench/results/compare_sr_linux.json),
shared 4-vCPU Linux VM, `--threads` default): 13.0 µs per sentence at the median against 20.2 µs
(1.5×), 358 k words per second on one thread against 234 k (1.5×).

### Croatian

Croatian (`lang/sh.lang` with `lang/hr.lang`) shares Serbian's rules; its own file holds the
reference voice's tap ɾ and æ, the ijekavian forms of the stress list and its numbers, months and
currency. Tuned on the development sentences only.

| Tatoeba, 2,000 held-out sentences (espeak-ng 1.52.0) | PER | without stress | without digits | identical sentences |
| --- | ---: | ---: | ---: | ---: |
| compatible mode | **0.17 %** | 0.17 % | 0.13 % | 97.4 % |

Development set 0.10 % (99.1 % identical). The rest: "/" read as kroz, foreign names, and the 23
sentences with digits (1.9 %). Improved mode on the hand-written gold set
(`tools/eval/gold/improved/hr_{dev,test}.tsv`): 24/25 dev words, **29/30 test words** (espeak-ng's
voice 6/30; the miss is pšenica, a second-syllable accent). Normalise-only rows
(`tools/eval/gold/norm/hr.tsv`): 10/10 dev, 13/13 held-out. **Speed**
([`compare_hr_linux.json`](../tools/bench/results/compare_hr_linux.json), shared 4-vCPU Linux VM):
14.0 µs per sentence at the median against 22.5 µs (1.6×), 334 k words per second on one thread
against 208 k (1.6×). No open voice is trained on these phonemes, so none was tried end to end.

### Bosnian

Bosnian (`lang/sh.lang` with `lang/bs.lang`) is read in Cyrillic or Latin as Serbian is; espeak-ng
1.52's `bs` voice behaves as its `hr` voice apart from šta and hiljada. Tatoeba has few Bosnian
sentences, so the held-out set is all 856 of its held-out half (and the development set 853).

| Tatoeba, 856 held-out sentences (espeak-ng 1.52.0) | PER | without stress | without digits | identical sentences |
| --- | ---: | ---: | ---: | ---: |
| compatible mode | **0.13 %** | 0.12 % | 0.12 % | 98.6 % |

Development set 0.06 % (99.3 % identical). Improved mode on the hand-written gold set
(`tools/eval/gold/improved/bs_{dev,test}.tsv`): 15/15 dev words, **23/25 test words** (espeak-ng's
voice 5/25); the misses are džamija, where the loanword rule puts the stress before -ija and the
row expects it on -mi-, and rečenica. Normalise-only rows (`tools/eval/gold/norm/bs.tsv`): 7/7 dev,
9/9 held-out. **Speed** ([`compare_bs_linux.json`](../tools/bench/results/compare_bs_linux.json),
shared 4-vCPU Linux VM): 13.6 µs per sentence at the median against 20.4 µs (1.5×), 294 k words
per second on one thread against 203 k (1.45×).

### Slovak

Slovak (`lang/sk.lang`) is a language file on the Latin-script engine, written from descriptions
of the standard language; espeak-ng 1.52's `sk` voice, which the Piper `sk_SK` voice was trained
on, was compared with on the development sentences only.

| Tatoeba, 2,000 held-out sentences (espeak-ng 1.52.0) | PER | without stress | without digits | identical sentences |
| --- | ---: | ---: | ---: | ---: |
| compatible mode | **0.46 %** | 0.44 % | 0.21 % | 94.8 % |

Development set 0.12 % (97.5 % identical): the word lists of hard consonants fit the development
sentences better than the held-out ones, and the sentences with digits carry over half of the
held-out difference (the voice's own forms of compound numbers). Improved mode on the hand-written
gold set (`tools/eval/gold/improved/sk_{dev,test}.tsv`): 20/20 dev words, **29/30 test words**
(espeak-ng's voice 21/30; the miss is nádherný, devoiced before h, which improved mode reads as
voiced ɦ). Normalise-only rows (`tools/eval/gold/norm/sk.tsv`): 10/10 dev, 10/10 held-out.
**Speed** ([`compare_sk_linux.json`](../tools/bench/results/compare_sk_linux.json), shared
4-vCPU Linux VM): 12.4 µs per sentence at the median against 16.7 µs (1.35×), 317 k words per
second on one thread against 234 k (1.35×).

### Slovenian

Slovenian (`lang/sl.lang`) is a language file on the Latin-script engine; its stress and the
quality of stressed e and o come from a default and a short list, since the spelling writes
neither. espeak-ng 1.52's `sl` voice, which the Piper `sl_SI` voice was trained on, was compared
with on the development sentences only. Tatoeba's held-out half has 1,727 sentences.

| Tatoeba, 1,727 held-out sentences (espeak-ng 1.52.0) | PER | without stress | without digits | identical sentences |
| --- | ---: | ---: | ---: | ---: |
| compatible mode | **0.72 %** | 0.67 % | 0.68 % | 86.3 % |

Scored twice: 0.76 % the first time; the tests then showed that the length rule lengthened the
already long vowels of the number words a second time, and the corrected rule gives 0.72 %.
Development set 0.88 % (87.4 % identical). What is left is mostly the voice's own open ɔː and
stresses of single words. Improved mode on the hand-written gold set
(`tools/eval/gold/improved/sl_{dev,test}.tsv`): 15/15 dev words, **27/30 test words** (espeak-ng's
voice 22/30; the misses are jabolko, gospa and pomoč, stressed off the default and not in the list).
Normalise-only rows (`tools/eval/gold/norm/sl.tsv`): 10/10 dev, 11/11 held-out. **Speed**
([`compare_sl_linux.json`](../tools/bench/results/compare_sl_linux.json), shared 4-vCPU Linux VM):
10.7 µs per sentence at the median against 13.4 µs (1.27×), 355 k words per second on one thread
against 280 k (1.27×).

### Japanese

espeak-ng's Japanese voice (1.51, the version on the measuring machine) reads kana only: for a
kanji it says "Chinese letter" in English. It cannot read the test sentences as written, so the
Japanese figures are of two kinds, on Tatoeba sentences whose furigana a Tatoeba member wrote or
reviewed (`tools/eval/build_ja_sets.py`; machine-made transcriptions are left out because they
come from a morphological analyser), split by a hash of the sentence id, the held-out half never
used for tuning (`tools/eval/ja_eval.py`):

- **Readings** (segmentation, dictionary, numbers): uccharan's kana of the sentence (`-p kana`)
  against the reading of its furigana, both in one spelling (hiragana; ー, う after o and い after
  e as the vowel before them; は へ を as わ え お), sentences with Latin letters left out since
  English reads those;
- **Compatible mode** (the kana layer): uccharan's compatible-mode phonemes for the sentence as
  written against espeak-ng reading uccharan's kana of it, phrase by phrase (phonemes, stress
  marks and word boundaries all count).

| Tatoeba | sentences | kana error rate | exact readings | compatible PER | without stress | identical |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dev | 1,000 (995 read in kana) | 0.53 % | 94.7 % | 0.32 % | 0.29 % | 98.1 % |
| **held-out** | 2,000 (1,987) | **0.79 %** | **92.7 %** | **0.34 %** | 0.32 % | **98.4 %** |

The reading errors are mostly the dictionary's choice between readings of one spelling (間 あいだ
or ま, 他 ほか or た, 市場 しじょう or いちば, この辺 このへん or このあたり, 開いて あいて or ひらいて)
and words it does not have; the dev set was used to choose the two preferred readings of
`data/sources/ja/prefer.tsv` and to add the counter 歩. The compatible-mode differences are
espeak-ng's own irregularities on a few kana sequences (っ before a vowel, リャ, ツィ). Leaving out
Open JTalk's UniDic-CSJ entries changed neither figure on the dev set (0.53 % both, 94.7 % against
94.8 % exact) and made the pack 3.5 MB smaller (8.4 MB against 11.4 MB, with the same block size
and key filter).

**Improved mode** on the hand-written gold set `tools/eval/gold/ja/gold.tsv` (82 items written
before the improved-mode output was run on them: readings, rendaku, counters, numbers, devoicing,
the moraic nasal, geminates, particles, long vowels, accent nuclei; alternate items held out):

| | dev (41) | **held-out (41)** |
| --- | ---: | ---: |
| first run | 38 (92.7 %) | 37 (90.2 %) |
| after correcting six gold items to the set's own written conventions | 41 (100 %) | **40 (97.6 %)** |

The six corrected items (人々, 4時, 9時, 7時, 六匹, 切手) broke the conventions stated in the file's
header (a devoiced vowel between voiceless consonants, ʑ between vowels) and were rewritten to
them; the rules were not changed for them. The held-out miss is 機会: the dictionary gives it
accent type 1 and improved mode does not devoice an accented mora (きꜜかい).

**Speed** ([`speed_ja.json`](../tools/eval/results/speed_ja.json)): uccharan's C library on the
2,000 held-out sentences as written, compatible mode, one thread: 18.7 k sentences per second;
espeak-ng 1.51's library reading uccharan's kana of the same sentences: 12.8 k (1.46×; 1.44× and
1.48× in two more runs, on a shared 4-vCPU container while other builds ran). espeak-ng does less here (it
reads kana that uccharan has already segmented and read), so the comparison flatters it. Loading
the dictionary pack takes about 50 ms (the connection matrix is expanded into memory) and holds
about 12 MB (the 8.4 MB image and the 3.8 MB matrix).

**Size.** The pack is 8.4 MB (486,757 entries; the lexicon 5.6 MB, the connection matrix 2.3 MB,
the key filter 0.5 MB). The WebAssembly core grew by 79 KB with the Japanese reader
(2,406,925 to 2,485,526 bytes, built with `opt-level = "s"`; 100 KB at `opt-level = 3`): the lattice, the kana writers of the three phone sets, the number
reader and the accent rules; the dictionary, connection costs and accent types are all in the pack.

## 5. Speed, start-up, memory and size

```sh
cargo build --release -p uccharan-capi
python tools/bench/compare.py --rounds 11 --langs en-us,en-gb,hi --out tools/bench/results/compare.json
node tools/bench/wasm_bench.mjs --limit 3000 --out tools/bench/results/wasm.json
```

**Method.** Both libraries are loaded as shared libraries through ctypes and called once per
sentence on the 3 000 held-out sentences, producing the same thing (an IPA string per sentence,
reference-style numbers, no punctuation). The ctypes call overhead (a few µs) is included on both
sides. Each round runs in a **fresh process**: load, initialise, warm up on 1 000 development
sentences (other text), then time every held-out sentence once. This matters for uccharan, which
keeps a small per-thread cache of recent words: timing the same sentences again and again in one
process would flatter it (0.1.0 used best-of-7 in one process; numbers are not comparable). The
two libraries take turns round by round, and the best of 11 rounds is kept for each. Throughput
is input words per second. Start-up is measured in a fresh process: loading the library,
initialising it and phonemizing one sentence. Memory is resident-set growth in a fresh process.

**The machine.** 4 vCPUs shared with other people's jobs. A control measurement (N busy Python
processes, total work relative to one) is taken at the start of each run: 1.0 / 1.6 / 1.39 for
1 / 2 / 4 processes in the run below (busy), 1.0 / 1.91 / 4.17 in the run used for the worker
rows (idle at the start). The alternation keeps load changes from favouring either side; absolute
times move by about ±10 % between runs (en-US p50 ratios of 4.65×, 5.22× and 5.28× were seen on
0.2.0 builds).

### Library, native (x86-64)

[`compare.json`](../tools/bench/results/compare.json); worker rows from
[`compare_workers.json`](../tools/bench/results/compare_workers.json), same build:

| | en-US uccharan | en-US reference | en-GB uccharan | en-GB reference | Hindi uccharan | Hindi reference |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Latency per sentence, p50 | **11.8 µs** | 62.1 µs | **11.0 µs** | 57.2 µs | **5.5 µs** | 15.7 µs |
| Latency per sentence, p99 | **48 µs** | 238 µs | **47 µs** | 216 µs | **21 µs** | 49 µs |
| Words/s, one thread | **580 k** | 114 k | **610 k** | 125 k | **965 k** | 347 k |
| Words/s, 2 workers | **1 037 k** | 203 k | **984 k** | 223 k | **1 818 k** | 595 k |
| Words/s, 4 workers | **1 639 k** | 419 k | **1 783 k** | 406 k | **2 816 k** | 768 k |
| Init + first sentence | **0.65 ms** | 4.0 ms | **0.69 ms** | 3.9 ms | **0.65 ms** | 3.8 ms |
| RSS after init | **1.9 MB** | 2.9 MB | **1.9 MB** | 2.9 MB | **1.7 MB** | 2.8 MB |
| RSS after 3 000 sentences | **3.0 MB** | 3.6 MB | **2.9 MB** | 3.6 MB | **2.7 MB** | 4.0 MB |
| Speed-up p50 / one thread / start-up | **5.3× / 5.1× / 6.2×** | | **5.2× / 4.9× / 5.6×** | | **2.8× / 2.8× / 5.8×** | |

Workers: uccharan runs one batch call (`uccharan_phonemize_lines`, one pass over the 3 000
sentences) on N native threads sharing one handle; the reference library keeps a single global
voice and cannot be called from several threads, so it runs as N separate processes, the most
favourable way to parallelise it. On 4 workers uccharan reaches 2.4× its one-thread rate (en-US)
and the reference 3.9×; uccharan's batch of 3 000 sentences is short (about 15 ms), so thread
start-up weighs more. It is still 3.9× faster in absolute terms.

The cache of recent words is part of these numbers (the warm-up text fills it with frequent
words, as a running application would); its first sentences in a fresh process are slower.

**On Windows.** On a Windows 11 laptop (Ryzen 7 5800H, the native MSVC build of the library),
`compare.py` measured a Hindi p50 of 8.7 µs per sentence, against 5.5 µs in the table above. The
two machines differ, so this is not a like-for-like comparison of the two systems. A search for a
cost that only Windows pays in the Hindi path found none: once the built-in table is loaded, a call
reads no files or environment variables, and the path uses no regular expressions, no locale and no
general Unicode normalisation. It makes about 16 heap allocations per word, as English does (15;
counted on Linux), so a slower system allocator (Windows' heap against glibc's `malloc`) would
slow English as much as Hindi; that has not been measured separately. On Windows `compare.py`
measures memory only when `psutil` is installed.

Kokoro English against misaki (`tools/bench/kokoro_speed.py`) is in section 6.

### Size

```sh
cargo build --release -p uccharan-capi --no-default-features --target-dir target/nodata
python tools/bench/sizes.py --code target/nodata/release/libuccharan.so \
    --espeak-lib .../libespeak-ng.so.1.52.0 --espeak-data .../espeak-ng-data --out tools/bench/results/sizes.json
```

What a language needs, counted the same way on both sides: for uccharan its pack (`.ucd`, self-contained);
for espeak-ng the language's dictionary plus the phoneme files every voice loads at start-up
(`phontab`, `phonindex`, `phondata`, `intonations` — espeak-ng does not start without them, even when
it only produces phonemes). Code is each shared library without data (uccharan built with
`--no-default-features`, x86-64 Linux, release profile). Compressors: gzip -9, xz -9e, zstd -19.
Bytes ([`sizes.json`](../tools/bench/results/sizes.json)):

| | Raw | gzip | xz | zstd |
| --- | ---: | ---: | ---: | ---: |
| **en-US** — uccharan `en-us.ucd` | **727 151** | 650 957 | 604 156 | 624 621 |
| en-US — espeak-ng `en_dict` + phoneme files | 827 224 | **441 434** | **379 744** | **413 762** |
| ↳ of which `en_dict` alone | 168 204 | 106 731 | 95 580 | 100 801 |
| **en-GB** — uccharan `en-gb.ucd` | **707 225** | 634 131 | 587 384 | 609 362 |
| **Hindi** — uccharan `hi.ucd` | **2 964** | **2 515** | **2 404** | **2 446** |
| Hindi — espeak-ng `hi_dict` + phoneme files | 751 163 | 361 901 | 306 464 | 336 870 |
| Code — uccharan library, no data | 817 296 | 387 196 | 313 760 | 337 458 |
| Code — espeak-ng library | **661 568** | **280 309** | **230 116** | **250 218** |
| Kokoro English — uccharan `kokoro-en-us.ucd` / `kokoro-en-gb.ucd` | 1 914 413 / 2 066 805 | 1 578 859 / 1 693 505 | 1 443 800 / 1 544 704 | 1 483 646 / 1 586 319 |

What this shows, plainly:

- **Hindi: uccharan is far smaller** in every column (its rules are code; the pack is a 3 KB
  exception list).
- **English, raw: uccharan's pack is smaller** (727 KB against 827 KB) — **compressed it is
  larger** (604 KB against 380 KB with xz). uccharan's pack is already entropy-coded, so general
  compressors gain little on it, while espeak-ng's files compress well. The English lexicon holds
  51 k exceptions to the letter-to-sound tables; espeak-ng's English dictionary is a smaller
  exception list plus spelling rules.
- **Code: espeak-ng's library is smaller** (662 KB against 817 KB raw; about 200 KB of uccharan's
  is the Rust standard library's panic, formatting and backtrace support). Code plus en-US data: uccharan
  1.54 MB raw against espeak-ng 1.49 MB — about equal; compressed, espeak-ng is smaller.
- A smaller English pack that keeps only the 24 k words of misaki's dictionaries was tried: 378 KB
  raw, 301 KB with xz (smaller than espeak-ng's files compressed), but held-out agreement fell from
  1.19 % to 1.44 % PER and held-out names from 88 % to 68 %, so it is not shipped.

Compared with 0.1.0 the English packs are 2.8× smaller (2.0 MB → 0.73 MB) and the Kokoro English
data a third smaller (2.9 / 3.1 MB → 1.9 / 2.1 MB), with every word coming out as before the compression.

| Package | Size |
| --- | ---: |
| Python wheel (abi3, x86-64 Linux; en-US and Hindi inside, other packs fetched on first use) | 1.1 MB (0.1.0: 5.5 MB) |
| Native library with every pack built in (`libuccharan.so`, default features) | 6.2 MB (0.1.0: 11.2 MB) |
| WebAssembly core | 438 KiB (165 KiB gzipped), no data; packs load on demand |

### WebAssembly (Node 22, same sentences, one call each)

Warm-up on development sentences, then each held-out sentence timed once
([`wasm.json`](../tools/bench/results/wasm.json)):

| | en-US | en-GB | Hindi |
| --- | ---: | ---: | ---: |
| Latency p50 / p99 | 14.6 µs / 79 µs | 20.7 µs / 109 µs | 9.1 µs / 36 µs |
| Words/s | 413 k | 311 k | 565 k |
| Load pack + first sentence | 14 ms | 6 ms | 12 ms |
| Module initialisation | 56 ms (once) | | |

These were measured while the machine was shared with other jobs, with the package built at
opt-level 3 (before the `wasm-release` profile below). A side-by-side run against the espeak-ng
WebAssembly build published in the npm package `phonemizer` was **not done**.

#### Opt-level of the WebAssembly package

Since 57 languages the npm package is built with the `wasm-release` profile (Cargo.toml: `release`
with `opt-level = "s"`), chosen by `bindings/wasm/build.mjs` so that CI, Pages and releases use it;
the native library, Python and C builds keep `release` (opt-level 3). Measured on main with
Hebrew, Tagalog and Thai, Node 22, 400 held-out sentences per language warmed up and timed 9
times, the median of 8 alternating runs of each build
([`wasm_opt_level.mjs`](../tools/bench/wasm_opt_level.mjs),
[`wasm_opt_level.json`](../tools/bench/results/wasm_opt_level.json)):

| µs per sentence | opt-level 3 | opt-level "s" | change |
| --- | ---: | ---: | ---: |
| English (en-US) | 25.5 | 25.0 | −2 % |
| Hindi | 19.1 | 17.1 | −10 % |
| Mandarin (with the `cmn` pack) | 32.8 | 35.0 | +7 % |
| Arabic | 13.5 | 14.9 | +10 % |
| Thai (with the `th` pack) | 18.6 | 20.1 | +8 % |
| Core size | 2,865,182 bytes | 2,360,612 bytes | −18 % |

The machine was shared, and single runs varied by up to ±20 %, so differences under about 10 %
are within the noise. On main without Thai the core went from 2,863,738 to 2,363,760 bytes (866 KB
gzipped). `wasm-opt` (binaryen) is not run on the package. The binaryen that installs from the
distribution (version 108) breaks wasm-bindgen's externref table (`Table.set` fails on start-up)
with `-O` and `-Oz`, so its speed was not measured; its sizes were 2.29 MB (`-O`) and 2.28 MB (`-Oz`)
on the opt-level "s" build, about 80 KB less.

### Targets from the design notes

| Target | Result | Met? |
| --- | --- | --- |
| Lexicon path > 100 k words/s | 0.58 M words/s through ctypes | yes |
| WebAssembly within 2–3× of native | 14.6 µs vs 11.8 µs p50 for en-US (1.2×) | yes |
| Per-language data < 5 MB | en 0.73 MB (+ 1.9 MB for Kokoro English), hi 3 KB | yes |
| WebAssembly core < 3 MB (2.5 MB until 53 languages, 2 MB until 44) | 2.61 MiB with 69 languages (2,740,552 bytes with Kazakh; Slovenian's language file and CLDR rules 28 KB, measured before Kazakh was merged); 2.57 MiB with 67 languages (2,690,809 bytes; Georgian, Lithuanian and Slovak added since 64, 76 KB together; Slovak's language file and CLDR rules about 30 KB); 2.49 MiB with 64 languages (2,614,451 bytes, Bosnian's language file and rules added, 26 KB); 2.47 MiB with 63 languages (2,588,407 bytes, Croatian's language file and CLDR rules added, 27 KB); 2.44 MiB with 62 languages (2,561,229 bytes: Serbian's rules and Cyrillic step 37 KB, measured before Latvian was merged, Latvian 18 KB); 2.39 MiB with 60 languages (2,505,726 bytes, Cantonese's reader added, 20 KB; its tables are the `yue` pack); 2.37 MiB with 59 (2,485,526 bytes, Japanese's reader added, 79 KB; its dictionary is the `ja` pack; 2.30 MiB with 58 (2,406,925 bytes, Thai's reader and number reader added, 43 KB; its dictionary is the `th` pack; 2.25 MiB with 57, 2,363,760 bytes, built with opt-level "s" since the `wasm-release` profile; 2.73 MiB, 2,863,738 bytes, at opt-level 3 with Hebrew's reader added, 61 KB; its word list is a pack; 2.67 MiB with 56, 2,802,173 bytes, Tagalog added; 2.64 MiB with 55 (2,767,398 bytes, Mandarin's reader added; its tables are the `cmn` pack); 2.58 MiB with 54 (2,700,848 bytes, Korean added with its hanja table), 2.45 MiB with 53, 2.42 MiB with 52, 2.33 MiB with 49, 439 KiB with two; the French and Vietnamese accents keep one copy of their base language file) | yes |
| en-US sentence PER ≤ 5 % vs reference | 1.16 % | yes |
| Hindi PER ≤ 5 % vs reference | 0.09 % | yes |
| End-to-end WER within +0.5 (en) / +1.0 (hi) on two Piper voices per language | en-US: amy-low +0.02, lessac −0.09; en-GB: one voice, −0.11; hi: one voice, +0.09 (Whisper large-v3, section 2) | en-US yes; en-GB and Hindi on one voice only |
| Zero out-of-table symbols | none, except U+0329 on 130-symbol Piper maps (shared with the reference) | yes, with that note |
| Faster than the reference on every axis | latency, throughput (one and several workers), start-up, memory: yes. Size: Hindi yes; English pack smaller raw but **larger compressed**, code larger | all speed axes yes; size only partly |

## 6. Kokoro

### English: agreement with misaki

```sh
python tools/eval/kokoro_eval.py --set heldout --out tools/eval/results   # with misaki installed
```

Reference: misaki 0.9.4 as Kokoro's own pipeline runs it (spaCy `en_core_web_sm` tagger, espeak-ng
fallback for words outside its dictionaries). uccharan: the Kokoro English front end with its built-in copy of
misaki 0.9.4's dictionaries (the same output, byte for byte, as when it reads misaki's JSON files:
checked again for 0.2.0 on the 4 000 held-out and prose sentences for both accents). Run again for
0.2.0. "Token error" = edit distance over Kokoro tokens / reference length.

| Accent | Set | Identical sentences | Token error | Words in misaki's dictionaries | of which POS-dependent | Words misaki sends to espeak-ng |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| en-US | Tatoeba held-out (3 000) | **94.9 %** | 0.25 % | **99.96 %** of 20 251 | 98.5 % of 3 843 | 75.0 % of 372 |
| en-US | Sherlock Holmes (1 000) | 87.2 % | 0.29 % | 99.83 % of 14 502 | 98.8 % of 3 245 | 43.8 % of 130 |
| en-GB | Tatoeba held-out | **92.3 %** | 0.36 % | **99.96 %** of 20 240 | 98.4 % of 3 843 | 56.7 % of 383 |
| en-GB | Sherlock Holmes | 88.6 % | 0.28 % | 99.83 % of 14 504 | 98.8 % of 3 245 | 55.5 % of 128 |

"POS-dependent" words are the roughly 790 entries whose pronunciation misaki chooses by part of
speech (*that*, *read*, *live*, *use*, *close* …). The rule-based tagger that replaces spaCy picks
the same entry 98.5 % of the time; the remaining 1.5 % are the only place where removing spaCy
changes the result for dictionary words. The most frequent remaining differences are the
stressed/unstressed *that* (demonstrative versus conjunction or relative), *in* at the end of a
clause, and *lives*/*live*.

Words outside misaki's dictionaries are where the two fallbacks differ (espeak-ng's spelling rules
against uccharan's CMUdict-based lexicon and rules), mostly foreign names.

### Other languages: agreement with misaki

```sh
python tools/eval/kokoro_langs_eval.py --set heldout --out tools/eval/results
```

The `kokoro` profile against the front end each language's Kokoro voices were trained on: misaki
0.9.4's `EspeakG2P` (phonemizer-fork 3.3.2, espeak-ng 1.52.0 as bundled by espeakng-loader 0.2.4)
for Spanish, French, Hindi, Italian and Brazilian Portuguese, and its `ZHG2P()` (jieba 0.42.1,
pypinyin 0.56.0, cn2an 0.5.24) for Mandarin, all run only as yardsticks. Token error = edit
distance over the NFD symbols Kokoro has an id for / reference length, spaces and punctuation
included. Measured on 2026-12-29 with 1.4.1, on a shared cloud machine with 4 logical CPUs, Python
3.12 (`tools/eval/results/kokoro_langs_heldout.json`); rules and tables were tuned on
the development sets only.

| Language | Held-out set | Token error | Identical sentences | ms per sentence misaki / uccharan |
| --- | --- | ---: | ---: | ---: |
| Spanish | FLORES-200, 1 012 | 0.53 % | 67.7 % | 0.17 / 0.05 |
| French | FLORES-200, 1 012 | 0.60 % | 66.9 % | 0.27 / 0.06 |
| Hindi | Tatoeba, 3 000 | 0.14 % | 99.0 % | 0.04 / 0.01 |
| Italian | FLORES-200, 1 012 | 0.71 % | 72.3 % | 0.20 / 0.04 |
| Brazilian Portuguese | FLORES-200, 1 012 | 0.68 % | 63.7 % | 0.24 / 0.05 |
| Mandarin | Tatoeba, 2 000 | 2.49 % | 44.1 % | 0.73 / 0.01 |
| — without the spaces between words | | 0.77 % | 82.6 % | |
| — the 1 057 sentences in simplified characters only | | 1.36 % | 64.5 % | |

The five espeak-ng languages are compatible mode's own differences from espeak-ng and, since 1.4.1,
the numbers that misaki cuts apart ("9.000" as nine, zero zero zero), which uccharan reads whole:
that is why agreement is slightly lower than for 1.3.0 (Italian 0.71 % for 0.46 %). They
equal those of `uccharan.compat.misaki` in Python, which does the same renaming. Mandarin differs
mostly in where words end: jieba joins characters that are in no dictionary with a statistical
model, which uccharan does not have, and it reads traditional text character by character, where
uccharan reads it as the simplified text. Japanese is not in this table: its `kokoro` output has
not been compared with misaki's (which needs UniDic); its readings are measured in the
[Japanese section](#japanese).

Through Kokoro-82M (`tools/eval/kokoro_langs_e2e.py`, `tools/eval/results/kokoro_langs_e2e.json`;
kokoro 0.9.4 on the CPU, same machine and day): 30 held-out sentences per language without digits
(Mandarin: in simplified characters), synthesised once from misaki's phonemes and once from the
profile's, both transcribed by Whisper large-v3 (faster-whisper, int8). Word error rate against the
written sentence; character error rate for Mandarin.

| Language, voice | Identical phoneme strings | Error rate, misaki's phonemes | Error rate, uccharan's |
| --- | ---: | ---: | ---: |
| Spanish, `ef_dora` | 24 / 30 | 1.1 % | 1.1 % |
| French, `ff_siwis` | 20 / 30 | 3.1 % | 3.4 % |
| Hindi, `hf_alpha` | 30 / 30 | 12.5 % | 13.0 % |
| Italian, `if_sara` | 22 / 30 | 1.6 % | 1.7 % |
| Brazilian Portuguese, `pf_dora` | 23 / 30 | 2.3 % | 2.5 % |
| Mandarin, `zf_xiaoxiao` (characters) | 15 / 30 | 1.4 % | 1.3 % |

Thirty sentences are a smoke test, not a significance test: every difference is a word or two
either way. Hindi's two figures differ although its thirty phoneme strings are the same, so half a
point is what one run differs from another by. The recogniser matters for the level and not for
the comparison: Whisper small on the same sentences gave two to three times these error rates
(Hindi 40 %, Mandarin 24 %), again the same for both sides. No human listened to any of it.

Kokoro's own pipeline with uccharan in place of misaki's espeak-ng fallback and espeak-ng G2P
(`uccharan.compat.misaki`) is measured in [Kokoro: without espeak-ng](integrations/kokoro.md#agreement-with-the-espeak-ng-path)
(`tools/eval/misaki_compat_eval.py`, `tools/eval/misaki_compat_e2e.py`).

### English: speed against misaki

```sh
python tools/bench/kokoro_speed.py --out tools/bench/results/kokoro_speed.json
```

Same 3 000 sentences, one call per sentence, same Python process (uccharan through its C library
with ctypes) after a warm-up on 300 development sentences; misaki without its espeak-ng fallback
(which would only slow it down):

| | misaki 0.9.4 (spaCy sm) | uccharan | |
| --- | ---: | ---: | ---: |
| Latency per sentence, p50 / p99 | 1 882 µs / 3 985 µs | **20.9 µs / 102 µs** | 90× |
| Words per second, one thread | 4.0 k | **289 k** | 73× |
| Start-up incl. dictionaries and first sentence | 1 338 ms | **0.8 ms** | |
| Memory after start-up | 194 MB | **2.3 MB** | |

uccharan's dictionaries are compiled into the library and used in place, so start-up costs almost
nothing; reading misaki's JSON instead (`load_misaki`) takes about 0.2 s and 50 MB.

### End-to-end through a Kokoro voice

```sh
ASR_THREADS=4 python tools/eval/kokoro_e2e.py --model kokoro-v1.0-int8 --lang en-us --reference misaki-output.jsonl \
    --asr faster-whisper:Systran/faster-whisper-large-v3 --sid 3 --n 300 --out tools/eval/results
```

300 held-out sentences per language (without digits) through the int8 Kokoro v1.0 multi-language
model in sherpa-onnx 2.0.4 (`phoneme_codepoints`), once from the reference front end's tokens and
once from uccharan's, transcribed by the same recogniser, Whisper large-v3 (faster-whisper, int8).
Speaker ids are sherpa-onnx's indices into the model's `voices.bin`.

Run on 1.3.0, one run per language:

| Language | Speaker id | Reference front end | Identical tokens | WER reference | WER uccharan | Difference [95 % CI] | Better / worse |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| en-US | 3 | misaki 0.9.4 | 287 / 300 | 1.22 % | **0.98 %** | −0.24 [−0.51, −0.04] | 4 / 0 |
| en-GB | 21 | misaki 0.9.4 | 277 / 300 | **0.71 %** | 0.79 % | +0.08 [−0.04, +0.24] | 1 / 3 |
| Hindi | 32 | espeak-ng 1.52 `hi` + published mapping | 3 / 300 | **9.99 %** | 10.09 % | +0.10 [−0.79, +0.96] | 16 / 19 |

- **English.** The American interval lies just below zero, but it comes from four of the thirteen
  sentences whose tokens differ, in one run; read it as "no worse", not as a gain. The built-in
  dictionaries were used.
- **Hindi.** Almost every token string differs, and almost only in its last symbol: the reference
  side here is espeak-ng's unpunctuated output with a full stop added, while the `kokoro` profile
  now writes Hindi as misaki does, which drops the danda and keeps `?`, `!` and commas. So this row
  mostly compares a sentence with and without a final full stop. The comparison with misaki's own
  Hindi output is in "Other languages: agreement with misaki" above.
- Up to 1.2.2 this table was made with Whisper base (English) and a Whisper tiny Hindi fine-tune,
  for 0.1.0. Those runs gave 2.95 % and 2.91 % (en-US), 2.08 % and 2.12 % (en-GB), 10.35 % and
  10.25 % (Hindi), with no interval excluding zero; the files are kept in
  `tools/eval/results/small-recogniser/`.

## 7. Sound-alike matching

```sh
python tools/eval/soundalike/build_items.py                    # sentences from the term sets
python tools/eval/soundalike/make_confusions.py --models /models --out raw.jsonl   # voices and recognisers
python tools/eval/soundalike/make_confusions.py --merge raw.jsonl --out tools/eval/soundalike/data/confusions.jsonl
python tools/eval/soundalike/eval.py --split dev               # thresholds are chosen here
python tools/eval/soundalike/eval.py --split heldout --systems uccharan,uccharan-plain,uccharan-words,chars,metaphone \
    --thresholds uccharan=0.80,uccharan-plain=0.80,uccharan-words=0.80,chars=0.84,metaphone=1.0 \
    --out tools/eval/results/soundalike_heldout.json
python tools/eval/soundalike/eval.py --speed --out tools/eval/results/soundalike_speed.json
```

Run on 2026-11-14. **What is measured.** [Sound-alike matching](soundalike.md) is given the whole
vocabulary and a transcript and corrects what it finds. Three things can happen: a term the
recogniser got wrong is put back (*recovery*), another span or another term is corrected (*wrong
correction*), or a sentence that has no term in it is changed (*false correction*).

**Terms** (hand-written, `tools/eval/soundalike/terms/`): 310 Indian personal names (given names
and surnames from across the country, each with its Devanagari form), 173 brand and product names
(Indian and international), 168 technical and domain terms (software, Indian finance and
administration, medicines, Hindi words used in English). 97 of the brands and terms carry a spoken
form (`pay T M`, `engine X`, `cube control`), as a word list would. Every term belongs to the
development or the held-out half by a hash of its spelling; all 651 are in the vocabulary for every
transcript of either half, as they would be in use.

**Transcripts** (`data/confusions.jsonl`): each term is put into an English sentence, a Hindi
sentence in Devanagari (a name in Devanagari; brands and jargon in Latin script, as they are
written in India) and a romanised Hindi sentence, from six to eight hand-written templates per
kind. The 1 953 sentences are spoken by synthetic voices through sherpa-onnx 2.0.1 (Piper
`en_US-amy-low` and `hi_IN-rohan-medium`; Kokoro v1.0 speakers 3, 11, 24 for English and 31, 33
for Hindi; two voices for a name in an English sentence, one otherwise) and transcribed by small
recognisers (Whisper tiny and base and Moonshine tiny for English; Whisper base told the language
is Hindi; for the romanised sentences also Whisper base told it is English): 2 263 recordings,
4 836 transcripts. Whisper base writes Hindi speech in Devanagari, in Arabic script or in Latin
letters as it pleases, and translates when told the speech is English; all of it is kept, because
a matcher behind a recogniser is handed exactly that. A further 259 mishearings were written by
hand (`terms/mishearings.tsv`: *Coat Harry*, *cube cuddle*, *ज़ोमैटो*). Transcripts that are equal
for the same term count once. The names are also scored the other way round: the vocabulary holds
their Devanagari forms and the transcripts are the Latin-script ones.

**Sentences without a term**: per half, 500 Tatoeba sentences (the held-out half has 100 Sherlock
Holmes sentences among its 300 English ones) and 30 hand-written romanised Hindi ones, as written,
plus what the recognisers made of half of them (265 and 270 recordings).

**Systems.** *uccharan*: the matcher at its defaults, with the term sets as a word list (spoken
forms included). *Plain list*: the same without the spoken forms. *Character edit distance*: one
minus the Levenshtein distance between the letters of a span and of a term (or its spoken form),
over the longer of the two. *Metaphone*: the same over Metaphone codes (the `jellyfish`
implementation). The baselines search the same spans of one to three words and settle overlaps the
same way; they have no notion of ordinary words and cannot cross scripts. Each baseline runs at the
lowest threshold that changes at most 1 % of the development sentences without a term (Metaphone
never gets there: 40 % at an exact match of codes). For uccharan that rule gave 0.65; its default
was set to 0.80, because below it wrong corrections on the development half rise quickly (26 at
0.80, 57 at 0.70, 119 at 0.65). The other two thresholds (0.90 for uncertain spans, 0.92 for
ordinary words), the costs and the pre-filter were also settled on the development half; the
held-out half was scored once, after that.

### Held-out results

| System | Threshold | Terms put back | Wrong corrections | Sentences without a term that were changed | Precision |
| --- | ---: | ---: | ---: | ---: | ---: |
| **uccharan**, word list with spoken forms | 0.80 | 43.9 % (1118 / 2546) | 23 | 0.3 % (2 / 775) | 97.8 % |
| uccharan, plain list of terms | 0.80 | 43.4 % (1105 / 2546) | 24 | 0.3 % (2 / 775) | 97.7 % |
| character edit distance | 0.84 | 8.8 % (224 / 2546) | 5 | 0.9 % (7 / 775) | 94.5 % |
| Metaphone codes | 1.00 | 18.7 % (477 / 2546) | 1455 | 38.2 % (296 / 775) | 19.9 % |

Of the sentences without a term, uccharan changed none of the 397 English ones and 2 of the 378
Hindi and romanised Hindi ones (*गाना* "song" became the brand "Gaana"; a recogniser's *سنائد* became
"Sunita"); on the development half 6 of 725. *Wrong corrections* count every correction to
something other than the sentence's term, including a term that sounds the same as the right one
(`Sentho` to "Sandhu" where "Senthil" was said).

Passing the words that occur twice or more in the development sentences as `ordinary_words`
(`uccharan-words`) changed nothing on the held-out half: the same 2 sentences.

### By kind of transcript (uccharan, held-out)

| Transcripts (Latin-script vocabulary unless said) | Term not written right | Put back | Wrong corrections |
| --- | ---: | ---: | ---: |
| English sentences | 857 | 64.2 % (550) | 11 |
| Hindi sentences written in Devanagari by the recogniser | 30 | 50.0 % (15) | 0 |
| Hindi sentences written in Arabic script by the recogniser | 431 | 19.5 % (84) | 0 |
| Hindi and Hinglish sentences written in Latin letters (or translated) | 375 | 25.1 % (94) | 7 |
| Latin-script transcripts against the names in Devanagari | 853 | 44.0 % (375) | 5 |
| *of the Latin-vocabulary rows:* | | | |
| Personal names | 904 | 46.8 % (423) | 14 |
| Brands and products | 385 | 36.6 % (141) | 1 |
| Technical and domain terms | 404 | 44.3 % (179) | 3 |
| Terms with a spoken form | 273 | 50.9 % (139) | 3 |
| Terms without one | 1420 | 42.5 % (604) | 15 |
| Hand-written mishearings | 132 | 76.5 % (101) | 0 |
| Recogniser transcripts | 2414 | 42.1 % (1017) | 23 |

- Spoken forms matter where the spelling hides the sound: for the terms that have one, recovery is
  46.2 % from the plain list and 50.9 % with them (development half: 38.0 % and 52.0 %).
- "Term not written right" includes transcripts no matcher could repair: Whisper told that
  romanised Hindi is English answers with a translation (*"We will come to the wedding in the
  meeting tomorrow"* for a sentence about Vinod), and the Arabic-script transcripts drop most short
  vowels. That, not the cross-script comparison, is why those rows are low: Devanagari transcripts
  recover half of their terms, and the Devanagari vocabulary 44 % from Latin transcripts.
- The pre-filter costs almost nothing: on the development half, comparing every span with every
  term recovers 1 281 terms against 1 278 (and makes 32 wrong corrections against 26).
- Without the romanised-Indic reading of Latin-script words, recovery on the development half
  falls from 43.6 % to 36.6 %.

### Precision and recall across thresholds (held-out)

`threshold` varies; uncertain spans still need 0.90 and ordinary words 0.92.

| `threshold` | 0.70 | 0.75 | 0.80 | 0.85 | 0.90 | 0.95 | 1.00 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Terms put back (recall) | 50.1 % | 47.6 % | 43.9 % | 39.2 % | 30.6 % | 13.8 % | 5.2 % |
| Precision | 94.2 % | 95.7 % | 97.8 % | 98.7 % | 99.4 % | 100.0 % | 100.0 % |
| Sentences without a term that were changed | 0.9 % | 0.7 % | 0.3 % | 0.3 % | 0.3 % | 0.0 % | 0.0 % |
| Wrong corrections | 71 | 49 | 23 | 11 | 3 | 0 | 0 |

The baselines at the same thresholds (terms put back / sentences without a term that were changed):

| | 0.70 | 0.75 | 0.80 | 0.85 | 0.90 | 0.95 | 1.00 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| character edit distance | 20.8 % / 22.8 % | 17.8 % / 19.2 % | 15.0 % / 6.5 % | 8.7 % / 0.9 % | 4.6 % / 0.4 % | 3.7 % / 0.4 % | 3.7 % / 0.4 % |
| Metaphone codes | 27.3 % / 59.7 % | 27.1 % / 59.7 % | 23.5 % / 43.6 % | 19.6 % / 38.2 % | 18.7 % / 38.2 % | 18.7 % / 38.2 % | 18.7 % / 38.2 % |

### Speed

`uccharan -l en-us --match-terms FILE --match-stats` on 3 000 held-out transcripts (7.8 words
each), one thread, best of three runs on the development machine while it was busy with other work.
The vocabularies are the 651 terms filled up with pairs of the names and with English words.

| Terms | Stored sequences | Building the index | Transcripts per second | Words per second |
| ---: | ---: | ---: | ---: | ---: |
| 1 000 | 3 289 | 0.04 s | 7 844 | 61 036 |
| 10 000 | 33 409 | 0.30 s | 1 468 | 11 425 |
| 50 000 | 182 094 | 2.60 s | 315 | 2 450 |

Every word starts up to three spans, each looked up in up to three readings, so the last row is
about 7 000 spans a second. Above 10 000 terms the time goes into reading the pre-filter's
lists, which grow with the vocabulary.

With these filler vocabularies the matcher also shows its limit: 1.4 % of the development
sentences without a term change against the 1 000 terms, and 11.6 % against the 10 000, because
rare English words (*alighted*, *likelier*) sound like common ones (*lighted*, *likely*). A large
vocabulary of ordinary-looking words needs recogniser confidences or higher thresholds.

### What this does not show

- The speech is synthetic and the voices read uccharan's own phonemes, so a term is pronounced the
  way one of its stored readings says. Real speakers, accents and larger recognisers make other
  errors, and a term uccharan reads wrongly would be missed where here it is found.
- The recognisers give no word confidences in this set-up, so the confidence gate is covered by
  unit tests only.
- Hindi precision rests on a hand-written list of about 950 frequent words; the 2 false
  corrections above are words outside it.

## 8. Romanised text into native script

```sh
XLIT_DATA=DIR python3 tools/eval/translit/prep.py hi                 # word pairs and the fixed split (per language)
XLIT_DATA=DIR python3 tools/eval/translit/corpus.py hi SENTENCES...  # word and word-pair counts
cargo run --release -p uccharan-lexgen -- xlit hi --data DIR         # data/packs/xlit-hi.ucd
python3 tools/eval/translit/score.py hinglish tools/eval/gold/hinglish/dev.tsv        # development
python3 tools/eval/translit/heldout.py --data DIR                    # tools/eval/results/translit_heldout.json
```

[`transliterate`](transliteration.md) writes romanised Hindi, Marathi, Bengali, Tamil, Telugu,
Gujarati, Punjabi, Kannada or Malayalam in its script and leaves English words as English. The
claims measured here: the first candidate of a single word is right about as often as a neural
transliterator's; in chat-style Hindi mixed with English the Hindi words are written correctly and
the English words are left alone; and it is small and fast enough to run in front of a voice.

### Data and split

- **Word pairs.** The Dakshina dataset's lexicons (Google Research, CC BY-SA 4.0) and Aksharantar
  (AI4Bharat). Development: Dakshina `dev`, Aksharantar `valid`. Held-out: Dakshina `test`, and the
  two hand-made parts of Aksharantar `test` that its authors report: native words (rows from
  `AK-Freq` / `AK-Uni`) and named entities (`AK-NEI` / `AK-NEF`). Training: Dakshina `train` and
  Aksharantar `train`, **minus every pair whose native word or whose romanised word occurs in a
  development or held-out file**, so each held-out input and reference is new to the model and
  absent from the spelling lexicon. One row per distinct romanised input; a candidate is right when
  it equals any reference of that input.
- **Dakshina romanised sentences.** The 5,000 held-out sentences per language (Wikipedia
  sentences romanised by annotators), every Latin word converted (`english = convert`: the
  references are fully native). Tokens are paired by position; the 10 to 265 sentences per language
  whose two sides differ in token count are skipped. Development: the first 1,500 `dev` sentences.
- **Hinglish.** `tools/eval/gold/hinglish/test.tsv`: 164 hand-written chat-style sentences, 868
  Hindi words and 130 English words, references in Devanagari with English left in Latin; among
  them a block in vowel-less chat spelling (`nhi`, `kr`, `h`). Development: `dev.tsv` (100
  sentences) and `dev-chat.tsv` (30 sentences in chat spelling). Loanwords typed in English
  spelling (`office`, `school`) count as English, by the convention of these references.
- **Strict and relaxed.** Strict is an exact match of the token. Relaxed (Devanagari) folds
  spelling variants of one word: chandrabindu = anusvara, nukta ignored, nasal + virama before a
  consonant = anusvara (हिन्दी = हिंदी), and the verb endings यी / ई and ये / ए after a written vowel
  (लिये = लिए; गयी / गई stay different). For the other scripts the two are practically the same.
- **Comparison.** IndicXlit (AI4Bharat's neural transliterator, 11 M parameters, one 127 MB
  download for 21 languages) was not run here; its numbers are the top-1 accuracies published in
  the README of https://github.com/AI4Bharat/IndicXlit (read on 2026-11-14) for the same test sets.
  Its evaluation scripts are its own, so small differences of protocol are possible. "No pack" is
  this library without a pack: the built-in Hindi list and rules, or the plain ITRANS-style
  converter.

### How the numbers were obtained, and which are clean

Weights and model sizes were chosen on the development sets. The held-out sets were then scored
once for every language. That run showed one failure in Hindi: the chat spellings of the
held-out sentences (`nhi`, `h`, `acha`) were being overruled by the model, because nothing in the
development data had exercised the hand-written chat list. `dev-chat.tsv` was written, the
failure reproduced and fixed on it, and the packs rebuilt. The packs that ship were then scored
again; they also differ from the first packs in the hand-written lists for the eight other
languages, the है / हैं rule (developed on the Dakshina development sentences) and the table
layout. So:

- the Hinglish number of the shipped Hindi pack, **98.2 %**, was obtained after a change made in
  response to held-out errors and is optimistic; the number of the one run made before that is
  **95.9 %**;
- every other number moved by about a point at most between the two runs, and both are in
  `tools/eval/results` (`translit_heldout_first.json`, `translit_heldout.json`).

### Hindi

Single words, held-out, top-1 % (top-3 in brackets):

| System | Dakshina test (4,442) | Aksharantar native words (3,643) | Aksharantar named entities (1,997) |
| --- | ---: | ---: | ---: |
| uccharan, `xlit-hi` (8.7 MB) | **68.69** (83.12) | 49.66 (69.42) | 57.04 (75.86) |
| its n-gram model alone (5.4 MB; first run) | 56.24 (78.01) | 47.32 (68.32) | 54.53 (74.06) |
| IndicXlit, published | 60.56 | 55.59 | 58.87 |
| uccharan without a pack (list, then rules) | 19.83 | 22.87 | 11.37 |
| plain ITRANS-style rules | 12.31 | 16.58 | 6.11 |

On Dakshina the first candidate is right 8.1 points more often than IndicXlit's published figure;
on Aksharantar's hand-made sets it is **behind**, by 5.9 points on native words and 1.8 on named
entities. The model by itself is behind on all three; the lead on Dakshina comes from re-ranking
with word frequency, and that test flatters a frequency prior (its words were sampled from
Wikipedia, and part of the frequency corpus is Wikipedia text). The Aksharantar words are rarer and
the frequency list knows fewer of them.

Sentences, held-out:

| System | Dakshina sentences (85,623 words): word accuracy, strict (relaxed) |
| --- | ---: |
| uccharan, `xlit-hi` | **86.47** (88.81) |
| each word alone (no context) | 85.33 (87.70) |
| first run | 86.22 (88.53) |
| without a pack (every word by list and rules) | 55.52 (57.78) |
| plain ITRANS-style rules | 35.64 (38.15) |

| System, Hinglish held-out (868 Hindi words, 130 English words) | Hindi words right, strict (relaxed) | English words converted by mistake | Hindi words left in Latin | Sentences fully right |
| --- | ---: | ---: | ---: | ---: |
| uccharan, `xlit-hi` as shipped (second scoring, see above) | 95.2 % (**98.2 %**) | 10 / 130 = 7.7 % | 3 / 868 = 0.3 % | 139 / 164 = 84.8 % |
| the same, each word alone | 94.6 % (97.5 %) | 10 / 130 = 7.7 % | 6 / 868 = 0.7 % | 135 / 164 = 82.3 % |
| first run (the clean number) | 93.1 % (**95.9 %**) | 10 / 130 = 7.7 % | 3 / 868 = 0.3 % | 124 / 164 = 75.6 % |
| without a pack (the `hinglish` list and rules) | 71.5 % (72.4 %) | 4 / 130 = 3.1 % | 174 / 868 = 20.0 % | 39 / 164 = 23.8 % |
| plain ITRANS-style rules, every word converted | 44.7 % (45.7 %) | 130 / 130 | 0 | 1 / 164 |

What is still wrong on the Hinglish set: the English words converted are homographs used as
English (`sir,`, `trust me`, `bus`, `charger use`, `me too`, `he is`) and loans the sound test
misses (`login`, `share`, `cricket`); the Hindi words are names (`delhi`, `priya`, `america`),
causatives the spelling does not distinguish (`nikalna` for निकलना / निकालना), `gaya` for गाया,
`ki` for कि, and गयी where the reference has गई. On the Dakshina sentences the commonest errors are
`hai` where the reference has हैं after a feminine form, `ki` for कि / की, and spelling variants.

### All nine languages

Single words, held-out, top-1 % (top-3 in brackets); IndicXlit = published top-1:

| Language | Pack | Dakshina test: top-1 (top-3) | IndicXlit | Aksharantar native words: top-1 (top-3) | IndicXlit | Aksharantar named entities: top-1 (top-3) | IndicXlit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Hindi | 8.7 MB | 68.69 (83.12) | 60.56 | 49.66 (69.42) | 55.59 | 57.04 (75.86) | 58.87 |
| Marathi | 7.4 MB | 74.45 (82.87) | 64.85 | 57.08 (67.93) | 63.72 | 52.55 (69.67) | 53.57 |
| Bengali | 7.8 MB | 67.09 (78.69) | 55.49 | 60.65 (75.56) | 61.70 | 46.42 (64.28) | 37.12 |
| Tamil | 7.0 MB | 75.90 (82.50) | 68.10 | 72.65 (85.16) | 69.78 | 38.81 (58.29) | 42.12 |
| Telugu | 7.0 MB | 81.45 (89.17) | 73.38 | 83.88 (92.05) | 84.69 | 53.38 (71.54) | 51.82 |
| Gujarati | 6.0 MB | 65.62 (81.26) | 62.02 | 54.72 (73.87) | 61.89 | 49.67 (69.80) | 48.89 |
| Punjabi | 3.1 MB | 53.34 (71.89) | 47.24 | 34.43 (52.24) | 40.27 | 34.05 (52.28) | 36.08 |
| Kannada | 6.7 MB | 84.40 (91.16) | 77.18 | 75.68 (86.76) | 76.18 | 48.64 (71.69) | 49.92 |
| Malayalam | 6.4 MB | 71.66 (80.26) | 63.56 | 61.62 (74.43) | 64.73 | 30.90 (44.67) | 33.93 |

The first candidate beats IndicXlit's published figure on Dakshina in all nine languages (by 3.6
to 11.6 points), is behind it on Aksharantar's native words in eight (by 0.5 to 7.2) and ahead in
Tamil, and on named entities is ahead in three (Bengali, Telugu, Gujarati) and behind in six. The
nine packs together are 60 MB.

Dakshina romanised sentences, held-out, word accuracy % (strict; relaxed in brackets):

| Language | Dakshina test inputs | Aksharantar native / entities | Sentence words | Word accuracy, strict (relaxed) | Each word alone | No pack (rules) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Hindi | 4,442 | 3,643 / 1,997 | 85,623 | 86.47 (88.81) | 85.33 | 55.52 |
| Marathi | 5,667 | 4,459 / 1,998 | 46,789 | 85.48 (85.93) | 85.14 | 16.64 |
| Bengali | 9,146 | 2,267 / 1,999 | 57,471 | 80.82 (80.83) | 80.35 | 11.97 |
| Tamil | 6,833 | 2,607 / 1,997 | 46,460 | 76.68 (76.69) | 76.46 | 9.21 |
| Telugu | 5,726 | 2,240 / 1,999 | 43,544 | 82.91 (83.64) | 82.85 | 30.62 |
| Gujarati | 10,229 | 5,243 / 1,997 | 75,619 | 82.74 (82.75) | 82.64 | 48.28 |
| Punjabi | 6,880 | 2,184 / 1,997 | 84,376 | 79.19 (79.19) | 77.01 | 29.25 |
| Kannada | 5,013 | 4,207 / 1,992 | 53,919 | 83.02 (84.44) | 82.96 | 30.03 |
| Malayalam | 5,561 | 4,854 / 1,990 | 42,398 | 70.87 (71.90) | 70.27 | 5.45 |

Outside Hindi the English / native decision is **not measured**: there is no code-mixed test set
for the other eight languages, their homograph and chat lists were written by hand without review
by a native speaker, and they use the decision weights fitted on Hindi. Context adds little for
most of them because their word-pair tables come from small corpora (8 k to 67 k pairs against
165 k for Hindi).

### What the parts are worth (Hindi, development sets)

| Part | Effect |
| --- | --- |
| word frequency in the ranking | +6.5 points top-1 on the development words |
| phonetic agreement (the sound-alike distance between the romanised word and the candidate) | +0.5 to +0.7 points |
| word-pair table in the sentence pass | +1.4 points on Dakshina development sentences, +1.8 on the Hinglish development set |
| loan test and fitted decision weights | English words converted by mistake: 33 % → 8 % of the development set's |
| chat list taking effect (listed spellings the model cannot produce) | chat-spelling development set 72.3 → 98.1 % |
| है / हैं after a plural or singular verb form | +0.15 points on Dakshina development sentences |
| pruning the model from 15.9 MB to 5.3 MB of tables | −1.2 points top-1 |
| training without the Dakshina rows (a pack without share-alike word pairs) | −1.0 point on Dakshina development words, −0.5 on sentences |

### Size and speed

A pack is 3 to 9 MB; about two thirds of it is the n-gram tables. The code adds no dependency.
One thread, words per second, on the shared
development machine (load average 2 to 3 on 4 cores during the run, so these are lower bounds):

| Language | Running text, first pass | Same text again | New words only |
| --- | ---: | ---: | ---: |
| Hindi | 12,105 | 243,270 | 3,145 |
| Marathi | 7,700 | 308,278 | 4,138 |
| Bengali | 7,793 | 338,922 | 3,246 |
| Tamil | 5,580 | 755,409 | 4,634 |
| Telugu | 5,803 | 216,228 | 3,823 |
| Gujarati | 9,648 | 230,832 | 4,603 |
| Punjabi | 17,392 | 624,892 | 6,236 |
| Kannada | 5,999 | 303,021 | 4,224 |
| Malayalam | 3,482 | 203,986 | 2,895 |

"Running text, first pass" is the 5,000 Dakshina test sentences from a cold start, so it includes
the first encounter of every word; "same text again" is five more passes in the same process;
"new words" is the Dakshina test lexicon, where every word needs the beam search and the phonetic
comparison (about a third of a millisecond each). A chat message of ten words costs 2 to 3 ms the
first time its words are seen.

### What this does not show

- The Hinglish sets are small and were written by the author of the system, and one fix was made
  after seeing held-out errors (above).
- The split removes every training pair that collides with a held-out word, so common words such
  as `wahan` are missing from the measured packs' lexicon (it writes वाहन); packs trained on all
  pairs would know more spellings, but could not be measured this way.
- The frequency prior is partly Wikipedia text and the Dakshina words come from Wikipedia: the
  Dakshina word numbers are the favourable case, the Aksharantar native words the unfavourable
  one. Real chat text is closer to the Hinglish set.
- IndicXlit's figures are published ones, not reproduced here.

## Smaller dictionaries (1.5.0)

The `LEX3` format, the packed tables and the packed rule files change no result: 295,460 outputs (71,121
sentences of the development sets in compatible and improved mode, in the Kokoro profile and
normalised) and 12,288 written forms (times, units, signs, money and dates in every language and
mode) are the same as in 1.4.4. Each dictionary was read back and compared entry by entry.

| | 1.4.4 | 1.5.0 |
| --- | ---: | ---: |
| English, both accents | 1.43 MB | 1.03 MB |
| Kokoro English, both accents | 3.98 MB | 1.37 MB |
| Japanese | 8.45 MB | 3.25 MB |
| Mandarin, Cantonese, Thai | 4.14 MB | 1.55 MB |
| The other 20 languages | 5.62 MB | 4.03 MB |
| All of these | 23.62 MB | 11.23 MB |
| WebAssembly core | 3.06 MB | 2.24 MB |
| Python extension, unpacked | 6.17 MB | 5.21 MB |

The price is time. Microseconds for a sentence of the development sets, first pass, on one server
core (Python, the better of two or three runs), and milliseconds for the first call in a language:

| | sentence, 1.4.4 | 1.5.0 | first call, 1.4.4 | 1.5.0 |
| --- | ---: | ---: | ---: | ---: |
| American English | 44 | 57 | 0.6 | 5.6 |
| Kokoro American English | 67 | 104 | 3.8 | 20 |
| Kokoro British English | 64 | 112 | 5.0 | 21 |
| Hindi | 12 | 13 | 0.0 | 0.1 |
| German | 44 | 55 | 2.4 | 6.6 |
| Persian | 17 | 29 | 2.7 | 8.6 |
| Urdu | 41 | 65 | 1.5 | 6.2 |
| Mandarin | 16 | 28 | 3.0 | 54 |
| Cantonese | 65 | 81 | 1.8 | 30 |
| Thai | 15 | 16 | 1.2 | 22 |
| Japanese | 65 | 104 | 59 | 112 |

Next to espeak-ng 1.52 (`tools/bench/compare.py --limit 1000 --rounds 5 --threads 1`, both as libraries
on the same shared 4-vCPU Linux machine; [`compare_lex3.json`](../tools/bench/results/compare_lex3.json)).
These replace the earlier figures of these languages in the README. Start-up, with the first call, is
now the slower of the two in most languages.

| | µs a sentence (p50) | espeak-ng | | start and first call, ms | espeak-ng |
| --- | ---: | ---: | ---: | ---: | ---: |
| `en-us` | 19.2 | 80.1 | 4.2× | 5.5 | 4.2 |
| `en-gb` | 18.3 | 79.3 | 4.3× | 6.8 | 5.0 |
| `hi` | 10.5 | 27.2 | 2.6× | 0.8 | 5.0 |
| `ur` | 54.5 | 183.9 | 3.4× | 18.9 | 5.0 |
| `sd` | 54.6 | 109.1 | 2.0× | 10.9 | 4.9 |
| `fa` | 23.3 | 225.5 | 9.7× | 23.3 | 4.9 |
| `de` | 46.6 | 228.9 | 4.9× | 10.2 | 4.4 |
| `nl` | 51.5 | 157.4 | 3.1× | 11.1 | 4.0 |
| `fr` | 71.1 | 256.3 | 3.6× | 9.6 | 5.1 |
| `it` | 41.9 | 192.0 | 4.6× | 7.9 | 4.6 |
| `pt-br` | 52.6 | 234.5 | 4.5× | 8.1 | 5.0 |
| `pt` | 54.4 | 282.7 | 5.2× | 10.3 | 5.1 |
| `pl` | 56.7 | 128.9 | 2.3× | 10.9 | 5.1 |
| `tr` | 43.5 | 102.3 | 2.3× | 8.1 | 4.7 |
| `cs` | 48.4 | 79.1 | 1.6× | 7.1 | 4.5 |
| `sv` | 38.3 | 118.7 | 3.1× | 7.8 | 5.0 |
| `ca` | 56.1 | 226.7 | 4.0× | 10.1 | 5.7 |
| `ro` | 50.7 | 123.2 | 2.4× | 8.0 | 3.8 |
| `hu` | 42.1 | 480.4 | 11.4× | 9.5 | 5.2 |
| `fi` | 47.5 | 71.2 | 1.5× | 8.1 | 4.5 |
| `nb` | 35.8 | 74.7 | 2.1× | 10.5 | 4.7 |
| `da` | 50.5 | 1014.7 | 20.1× | 14.5 | 5.3 |
| `cmn` | 19.2 | 54.2 | 2.8× | 15.3 | 5.6 |
| `yue` | 78.2 | 118.5 | 1.5× | 11.4 | 5.3 |
| `th` | 14.5 | 36.7 | 2.5× | 8.6 | 5.4 |
| `bn` | 13.8 | 27.8 | 2.0× | 10.7 | 4.1 |
| `ta` | 38.3 | 1336.3 | 34.9× | 9.1 | 4.7 |
| `es` | 46.8 | 98.7 | 2.1× | 5.8 | 5.2 |
| `ru` | 19.5 | 37.8 | 1.9× | 11.4 | 11.4 |
| `uk` | 15.5 | 16.9 | 1.1× | 12.0 | 5.6 |

English data with `xz -9e`: 450,204 bytes (603,628 in 1.4.4).

Start-up again in 1.5.1, whose tables are quicker to open (`compare.py --limit 200 --rounds 5`, the same
machine; [`start_1_5_1.json`](../tools/bench/results/start_1_5_1.json)), in ms with the first call:

| | 1.5.1 | espeak-ng |
| --- | ---: | ---: |
| `en-us` | 3.5 | 4.6 |
| `hi` | 0.9 | 3.8 |
| `fa` | 11.1 | 4.6 |
| `de` | 9.0 | 4.1 |
| `fr` | 5.5 | 4.0 |
| `es` | 2.7 | 3.8 |
| `pl` | 5.3 | 3.7 |
| `cmn` | 8.0 | 5.1 |
| `ru` | 5.9 | 10.5 |
| `ta` | 4.3 | 4.1 |
