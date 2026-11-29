# Improved mode

`compatible` mode exists so that voices trained on espeak-ng phonemes keep sounding the way they
do. That means reproducing the reference where it is wrong. `improved` mode is for everything else:
training new voices, and reading text out correctly. Measured results are in
[evaluation.md](evaluation.md); this page lists what changes.

## English

| What | Compatible | Improved |
| --- | --- | --- |
| Homographs | part of speech guessed from the previous word only | cues from the whole clause: tense auxiliaries and time words (*I read it yesterday* → `ɹˈɛd`), the following word for noun/verb pairs (*record a song* / *a record*), topic words for unrelated senses (*bass* the fish, *bow* and arrows, *lead* pipe, *live* music, *minute* detail, *close* friends, *tear* the paper, *wound* the rope) |
| Names and brands | lexicon, then letter-to-sound | a hand-written list is consulted first (*Siobhan*, *Xiaomi*, *Nguyen*, Indian names and cities); mixed-case names are not split at capitals (*iPhone*, *YouTube*, *LaTeX*) |
| `Dr.` `St.` | always "doctor" / by position | "drive", "street" after a capitalised name (*Maple Dr.*, *Baker St.*) |

Numbers, dates, money, units, ranges, fractions and telephone-style digit strings are read
naturally in **both** modes unless you ask for the reference's readings (`normalize = espeak`).

## Hindi

| What | Compatible | Improved |
| --- | --- | --- |
| Schwa deletion | the reference's stress-driven pattern (`लड़कपन` → `lˈʌr.əkˌəpən`) | final deletion, then medial deletion right to left in a V C _ C V frame, with morpheme seams for common suffixes and compound heads (`lˈʌɽəkpən`, `लोकसभा` → lok·sabhā), and no deletion before a final short i/u in learned words (`अनुमति`) |
| Anusvara | nasalised vowel after a matra (`हिंदी` → `hˈĩdi`) | homorganic nasal before a stop (`hˈɪndiː`), velar before ह (`सिंह`) |
| Chandrabindu | sometimes vowel + n (`गाँव` → `ɡˈãnʋ`) | nasalised vowel (`ɡˈãʋ`) |
| Flap ड़ ढ़ | `r.` — an ASCII stand-in that leaks into the output | `ɽ` `ɽʰ` |
| Final long vowels | printed short (`पानी` → `pˈaːni`) | long (`pˈaːniː`) |
| English words in Hindi text | British English phonemes, including ones a Hindi voice never saw (`ɒ`, `əʊ`, `ɹ`, `w`) | mapped into the Hindi phone set (retroflex stops, `eː` `oː`, `ʋ`, `ɾ`) |
| Romanised Hindi | read as English | with `hinglish`: detected and read as Hindi (experimental) |

## Bhojpuri, Maithili and Magahi

Compatible mode is the reference's Hindi-voice reading of the letters; improved mode reads the
three languages as themselves (sources and open points in
[bhojpuri-maithili-review.md](bhojpuri-maithili-review.md)).

| What | Compatible | Improved |
| --- | --- | --- |
| ऐ औ, vowel letters after a vowel | Hindi `ɛː` `ɔː` (`ऐसन` → `ˈɛːsən`) | `əi` `əu`; इ उ as vowels of their own (`गइल` → `ɡˈʌil`) |
| Maithili final short ि ु | where it is written (`अछि` → `ˈʌcʰɪ`, `राति` → `ɾˈaːtɪ`) | before the consonant in native words (`ʌicʰ`, `ɾˈaːit`, `मधु` → `mˈʌudʰ`), in place in learned words (`संस्कृति`, `शक्ति`) |
| Maithili नहि एहि जाहि, -हुँ | as written | `nəi` `əi` `ɟəi`, `कहलहुँ` → `kˈʌhəlˌəũ` |
| श ष | `ʃ` `ʂ` | `s` in all three languages |
| Maithili व, क्ष | `ʋ`, `kʃ` | `b` (`विद्या` → `bˈɪdjaː`), `cʰ` (`शिक्षा` → `sˈɪcʰːaː`) |
| Avagraha | not said | a said final vowel (`चलऽ` → `cˈʌlə`), held in Maithili (`कऽ` → `kəː`) |
| Copula, pronouns, postpositions | stressed | unstressed |
| Numbers in digits | Hindi words | the language's own where they differ (दू, छव, एगारह; Maithili चारि, साठि) |

The Maithili final vowel is the difference between what the letters say and what speakers say;
compatible mode still gives the reading of the letters (*achhi* for अछि).

## Persian

| What | Compatible | Improved |
| --- | --- | --- |
| Short vowels | the reference's readings and guesses (`کتاب` → `kˈetɑb`) | a vowelled word list (HomoRich, CC0) and the affixes of a listed stem (`ketˈɑb`, `کتاب‌هایشان`) |
| Ezafe | not said (`کتاب من` → `kˈetɑb man`) | added where the word list says it is likely (`ketˈɑbe mˈan`, `xɑnˈeje bozˈorɡ`) |
| Stress | the reference's, mostly on the second-last syllable | last syllable; endings, clitics and the copula unstressed; verbal prefixes stressed (`mˈiravam`, `kˈardand`) |
| ق and غ, long marks | `q1`, `eː` `uː` `iː` `aː` | `ɢ`, no long marks |
| Punctuation before a letter (`سلام.چطوری`) | said: `nˈoqteː` | not said |
| Numbers, ordinals, dates, times | the reference's number words; dates and times piece by piece | CLDR words with و read o; ordinals; Solar Hijri and Gregorian dates; clock times; ﷼ $ € |

## Korean

| What | Compatible | Improved |
| --- | --- | --- |
| Assimilation across syllables | the reference's syllable-pair readings, few of the standard rules (`신라` `sˈinɾɐ`, `국물` `ɡˈuqmuɫ`, `같이` `ɡˈɐtɕhi`) | the standard pronunciation (표준 발음법): liaison, nasalisation, liquidisation, tensification, aspiration, ㅎ deletion, palatalisation (`ɕilla`, `kuŋmul`, `katɕʰi`) |
| Word boundaries | the reference's: a word with ㄴ or ㅁ first is joined to the word before | words apart; a final stop before ㄴ or ㅁ of the next word is a nasal (`밥 먹어` `pam mʌɡʌ`), the future modifier ㄹ tenses a bound noun (`할 수` `hal s͈u`) |
| Spelling the rules cannot see | read as written | a word list for unwritten tensification and ㄴ insertion (`문법` `munp͈ʌp`, `솜이불` `somnibul`) |
| ㅢ and ㅖ | `ɯj`, `je` everywhere | `ɰi` first in a word, `i` after a consonant or later in a word, `e` for the particle 의; `e` for ㅖ after a consonant other than ㄹ |
| Symbols | the reference's (`ɐ`, `q`, `t-` for tense consonants, stress marks) | Help:IPA/Korean: `a`, `k͈ t͈ p͈ s͈ t͈ɕ`, `kʰ tʰ pʰ tɕʰ`, voiced lax stops inside a word, `ɕ` before i, no stress marks |
| Numbers | always Sino-Korean, the reference's word breaks (`3개` `sˈɐm ɡˈɛ`) | Sino-Korean or native by the counter (`3개` 세개 `seɡɛ`), 유월, 시월, dates, clock times, money, ordinals |
| Chinese characters | the reference says "Chinese letter" for each | read in Hangul (Unihan `kHangul`) with the initial-sound rule (`大韓民國` 대한민국) |

## Mandarin

| What | Compatible | Improved |
| --- | --- | --- |
| Tones | the reference's digits after the vowel: `5` for both tones 1 and 4, `ɜ` 2, `2` 3, `1` neutral | Chao tone letters after the syllable: ˥ ˧˥ ˨˩˦ ˥˩, ˨˩ for a third tone before another syllable, none for the neutral tone |
| Third-tone sandhi | none (你好 `ni2χˈɑu2`) | inside words and next to a one-syllable word (你好 `ni˧˥xau˨˩˦`, 展览馆, 我很好) |
| 一 and 不 | as the reference: 不 joined to a following fourth tone, 一 changed only in the words it lists | yí before a fourth tone, yì before the others, yī in counting and after 第, neutral in 看一看 and 是不是 |
| Polyphonic characters | the reference's reading of each word and character | the dictionary's reading of the word, a hand-written list, context rules |
| Neutral tone | the reference's | lexical (东西, 朋友, 桌子, 妈妈, 我们) |
| Erhua | 儿 read as a syllable `ər` | r-coloured syllable (一点儿 `i˥˩tjɐɚ˨˩˦`) |
| Word boundaries | the reference's words | jieba-style dictionary segmentation; no stress marks |
| Numbers | the reference's (2,222: 二 千 二百 二十二) with `Normalize::EspeakLike`; natural readings otherwise | natural readings, 幺 for 1 in telephone numbers |

## Cantonese

| What | Compatible | Improved |
| --- | --- | --- |
| Tones | the reference's digits inside the syllable (before a final m n p t k): `1`–`6`, `ɜ` for 3, `7` for some tone-1 syllables | Chao tone letters after the syllable: ˥ ˧˥ ˧ ˨˩ ˩˧ ˨; checked syllables with the level tone of their register and an unreleased stop (`jɐt̚˥`) |
| Vowels | the reference's Jyutping spellings (`aa`, `oe`, `eo`, `yu`) | IPA: aː against ɐ, ɛː, iː, ɔː, uː, œː, ɵ, yː, ɪŋ ɪk̚, ʊŋ ʊk̚ |
| Colloquial and literary readings | the reference's reading of each character and listed word | the word list's reading, the colloquial one for a character alone (驚 geng1, 平 peng4) |
| Changed tones (變調) | in the reference's listed words | the word list's, and 阿 + name, reduplication before 哋, 下 and 吓 after a verb |
| Particles | the reference's | a hand-written list (嗎 maa3, 咪 mai6, 囉 lo1, 嘞 laak3) |
| Numbers | the reference's stretches with `Normalize::EspeakLike`; natural readings otherwise | spoken readings: 廿, 兩, 點半, 蚊 毫 仙 |

## Caveats

- Existing espeak-trained Hindi voices have never seen `ɽ` or a homorganic nasal after a matra.
  Feed them compatible output.
- The homograph cues are word lists, not a tagger. On sentences written after the rules were
  frozen they were right 82.5 % of the time (the reference: 62.5 %).
- The names list is short. On unseen names the reference did slightly better (60 % against 55 %).
