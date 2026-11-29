# Normalise-only mode

Some voices read text, not phonemes: LLM-based and character-based models such as Indic
Parler-TTS, IndicF5, Chatterbox, VoxCPM2, Veena, Svara or Maya. Most of them misread raw digits,
dates, currency and URLs, and none documents how it handles them. `normalize` gives such a voice
the **spoken form** of a text, with every change recorded as a typed span aligned to the input:

```text
in:   Pay ₹1,50,000 by 15/08/2025 at 10:30 बजे — www.example.com
out:  Pay one lakh fifty thousand rupees by …
```

It uses the same number, date and symbol readers as the phonemiser (English, Hindi and the
number words of every data-driven language), so a text voice and a phoneme voice say the same
thing.

## API

**Python**

```python
import uccharan

n = uccharan.normalize("Pay ₹500 by 10:30.", "en-us")
n.text        # 'Pay five hundred rupees by ten thirty.'
n.sentences   # [(0, 38)]
[(s.kind, s.text, s.spoken) for s in n.spans if s.kind != "punct"]
# [('text', 'Pay', 'Pay'), ('money', '₹500', 'five hundred rupees'),
#  ('text', 'by', 'by'), ('time', '10:30', 'ten thirty')]

uccharan.normalize("UPI से 12 students", "hi", latin="transliterate").text
# 'यू पी आई से बारह स्ट्यूडन्ट्स'
```

Offsets are code points (Python string indexes); pass `byte_offsets=True` for UTF-8 byte
offsets. Every span also carries `src_utf16` and `out_utf16`.

**JavaScript**

```js
import { normalize } from "uccharan";
const n = await normalize("Pay ₹500 by 10:30.", { lang: "en-us" });
n.spans[2]; // { kind: "money", start: 4, end: 8, outStart: 4, outEnd: 23, text: "₹500", ... }
```

`start`/`end` are UTF-16 offsets (JavaScript string indexes); `src.byte` and `src.char` give the
other two.

**Rust**

```rust
use uccharan::normalize_api::{normalize, NormOptions};
use uccharan::{Lang, Phonemizer};

let p = Phonemizer::new();
let n = normalize(&p, "Pay ₹500 by 10:30.", Lang::EnUs, &NormOptions::default());
assert_eq!(n.text, "Pay five hundred rupees by ten thirty.");
```

`Normalized::to_json(input)` gives the JSON form below; `normalize_json` takes the options as
JSON.

**C**

```c
char *json = uccharan_normalize(p, "Pay ₹500.", "hi", "{\"latin\":\"transliterate\"}");
/* {"text":"…","sentences":[…],"spans":[…]} */
uccharan_string_free(json);
```

**Command line**: `uccharan -l hi -p text "₹500"` prints the spoken form; `-p text-json` the JSON
with spans; `--norm-options '{"digits":"request"}'` sets options; `--wordlist FILE` applies a
[word list](wordlists.md).

### Result

```json
{
  "text": "Pay five hundred rupees.",
  "sentences": [{"byte": [0, 24], "char": [0, 24], "utf16": [0, 24]}],
  "spans": [
    {"kind": "text", "lang": "en-us", "src": {…}, "out": {…}, "text": "Pay", "spoken": "Pay"},
    {"kind": "punct", …, "text": " ", "spoken": " "},
    {"kind": "money", "lang": "en-us", "src": {"byte": [4, 10], "char": [4, 8], "utf16": [4, 8]},
     "out": {…}, "text": "₹500", "spoken": "five hundred rupees"},
    {"kind": "punct", …, "text": ".", "spoken": "."}
  ]
}
```

Guarantees, checked by the tests (`crates/uccharan/tests/normalize_api.rs`, including 1 200
fuzzed inputs):

- the spans tile the input: in order, without gaps or overlaps, every input byte in exactly one
  span;
- the spoken forms of the spans, in order, are the output text;
- `text`, `latin` and `punct` spans are copied unchanged (spacing and punctuation are kept);
- normalising the output again changes nothing;
- every `number` span reads back to the value of its digits (English and Hindi, sampled up to
  10⁷, with lakh/crore and international grouping);
- byte, code-point and UTF-16 offsets describe the same positions.

### Span kinds

| kind | example | kind | example |
| --- | --- | --- | --- |
| `number` | 12,000 | `phone` | +91 98765 43210, 555-123-4567 |
| `decimal` | 3.14 | `digits` | 007 |
| `ordinal` | 21st, 5वां | `range` | 10-20 |
| `year` | 1984, 1990s | `fraction` | 3/4 |
| `money` | ₹500, Rs. 250, ₹5 करोड़ | `measure` | 5km, 25°C |
| `percent` | 18% | `abbreviation` | Dr., e.g., डॉ. |
| `time` | 10:30, 9:05am | `acronym` | FBI (spelled) |
| `date` | 15/08/2025, 2024-01-05 | `symbol` | & |
| `url` | www.example.com | `email` | ram@gmail.com |
| `latin` | Latin word kept in Indic text | `transliterated` | Latin word respelled |
| `wordlist` | a word-list entry | `dropped` | text left out (emoji, a dropped URL) |
| `text` | an unchanged word | `punct` | spaces and punctuation |

Number spans carry `value` (the digits read).

## Options

| Option (Python / JSON) | Values | Default |
| --- | --- | --- |
| `digits` | `context`, `request`, or a language tag | `context`: the request language, except that a number next to a Latin-script word in the text of an Indian language (Hindi, Bengali, Tamil, Urdu and the other languages of India, as code-mixed Indian text is read) is read in English ("कुल 12 students" → "कुल twelve students"); every other request language reads its own numbers next to Latin-script words, whatever its script ("Я купил 25 apples" → "Я купил двадцать пять apples", "나는 25 apples" → "나는 이십오 apples"), and so do digits written on a Latin-script word in Arabic and Hebrew text ("iPhone15" → "iPhone خمسة عشر") |
| `en_scale` (`enScale` in JS) | `auto`, `indian`, `international` | `auto`: lakh and crore for numbers written with Indian grouping (`5,00,000`) and for English inside the text of an Indian language, else thousand/million |
| `latin` | `keep`, `transliterate`, `spell` | `keep`: Latin-script words stay in Latin, as Indian TTS models are trained; `transliterate` respells them in the request script ("office" → "ऑफ़िस", "UPI" → "यू पी आई") for voices without Latin letters; `spell` reads them letter by letter |
| `urls` | `read`, `keep`, `drop` | `read`: "w w w dot example dot com", "ram ऐट द रेट gmail डॉट com" |
| `improved` (`mode` in JSON) | bool | keeps known brand names whole ("iPhone") |
| `respell` | `native`, `latin-hyphen`, `latin-plain` | respelling style for word-list entries that have IPA but no spoken form |
| `wordlists` | word lists | applied first (see [word lists](wordlists.md)) |

## Readings per language

- **English**: cardinals to 10¹⁵, decimals, signs, ordinals, years and decades, `$ £ € ₹` amounts
  (also `Rs.`, `Rs`, `INR`), `bn`/`m`/`k` multipliers, times with am/pm, ISO and slash dates
  (month first in en-US, day first in en-GB), telephone numbers digit by digit, ranges, simple
  fractions, units, abbreviations, acronyms, URLs and email addresses.
- **Hindi** (and Bhojpuri, Maithili, Sanskrit): Indian grouping with हज़ार/लाख/करोड़/अरब, दशमलव,
  रुपये/पैसे, `रु.`, dates with month names, बजकर … मिनट times, the clock idioms before बजे
  (साढ़े दस, सवा चार, पौने पाँच), fractional idioms before a scale word (डेढ़ लाख, ढाई करोड़),
  10-digit mobile numbers and `+91` numbers digit by digit, ordinals with -वां/-वीं, Devanagari digits.
  Bhojpuri, Maithili and Magahi say a number written in digits with their own words where these
  differ from Hindi (दू, एगारह, पाँच; Bhojpuri and Magahi छव; Maithili चारि, साठि, सत्तरि, उनैस);
  a number word the author wrote is left as written.
- **Latin-script languages** (es, de, nl, fr, fr-be, fr-ch, it, pt-br, pt, pl, tr, cs, sv, ca,
  ro, hu, fi, nb, da): numbers with the phonemiser's number rules of the language (the
  `[numbers]` section of its language file), written in the language's spelling: *Ich habe
  dreiundzwanzig Euro*, *septante et un* (fr-be), *femoghalvfems* (da), *mille deux cent
  quatre-vingts*. Decimals with the language's decimal sign (*drei Komma fünf*), `%`, the
  currency signs the reference voice reads (`€ $ £`, and `¥ ₹ ¢` in some languages), dates,
  times and phone numbers part by part, as the phonemiser reads them. Numbers written in groups
  of three digits ("1 500") follow the phonemiser's mode: compatible mode joins the groups where
  the reference voice does (German, Dutch, French, Polish, Swedish, Romanian, Hungarian,
  Finnish, Norwegian: across a plain space), improved mode across any space and also in Spanish,
  Italian, Portuguese, Czech and Catalan. Ordinals ("3.", "1er") are read as cardinals, as the
  phonemiser reads them. Words of the language are kept as written (abbreviations, hyphens,
  apostrophes). Phonemising the normalised text gives the phonemes of the digits, up to the
  places where a voice reads a number word differently from the same word in letters (Danish,
  Turkish and Swedish most: `crates/uccharan/tests/normalize_api.rs`,
  `latin_numbers_round_trip`).
- **Greek** (el): numbers in Greek words with the counts before *χιλιάδες* in the feminine
  (*τρεις χιλιάδες πεντακόσια*, *διακόσιες χιλιάδες*, *είκοσι μία χιλιάδες*) and neuter
  elsewhere (*είκοσι τρία βιβλία*, the default where the noun's gender is not known); ordinals
  with their ending (*1ος* πρώτος, *2η* δεύτερη, *15ο* δέκατο πέμπτο); the decimal comma and
  the full stop between groups of three digits (*3.500*, *2,5* δύο κόμμα πέντε); `%` τοις
  εκατό; `€ $ £` after the amount with the cents (*12,50 €* δώδεκα ευρώ και πενήντα λεπτά);
  dates with the month in the genitive (*15/08/2025* δεκαπέντε Αυγούστου δύο χιλιάδες είκοσι
  πέντε, the first day πρώτη); clock times with feminine hours (*13:45* δεκατρείς σαράντα
  πέντε; *10.30* after *στις*); common abbreviations in full (*κ.λπ.* και λοιπά, *π.χ.* για
  παράδειγμα, *δηλ.* δηλαδή, *μ.Χ.*, *π.μ.*, *τηλ.*, *κ.* κύριος). Gold set:
  `tools/eval/gold/norm/el.tsv`.
- **Swahili** (sw): counting numbers with the scale word first and *na* before the units
  (*2,500* elfu mbili mia tano, *101* mia moja na moja, *1,000,000* milioni moja), *nukta* for
  the decimal point, *asilimia* before the number for `%`, the shilling (`KSh`, `TSh`, `USh`,
  `Sh`) and units (*5 km* kilomita tano) before the amount, clock times in Swahili time (*9:30*
  saa tatu na nusu, *14:00* saa nane; *saa* is not said twice after "saa"), dates as *tarehe …*
  with Swahili month names, and *n.k.*, *k.m.*, *Bw.*, *Bi.*, *Dkt.*, *Prof.*, *Mhe.*
- **Icelandic** (is): cardinals in the masculine counting forms with *og* before the last element
  (*101* eitt hundrað og einn, *124* eitt hundrað tuttugu og fjórir, *1200* eitt þúsund og tvö
  hundruð), hundrað and þúsund with neuter counts, milljón with feminine ones; the decimal comma
  said *komma*, *prósent*; ordinals with a full stop (*3. maí* þriðji maí); dates in CLDR's order
  with the year in the neuter (*15.03.2024* fimmtándi mars tvö þúsund tuttugu og fjögur);
  krónur (`kr`, `kr.`, `ISK`), €, $ and £ after the amount in its form and gender (*1 kr.* ein
  króna, *21 €* tuttugu og ein evra); clock times *10:30*, and *10.30* after *kl.*; *t.d.*,
  *o.s.frv.*, *þ.e.*, *þ.e.a.s.*, *m.a.*, *u.þ.b.*, *kl.*, *nr.*.
- **Estonian** (et): cardinals by the CLDR rules with *sada* and *tuhat* for one hundred and one
  thousand (*2024* kaks tuhat kakskümmend neli), the decimal comma said *koma*, *protsenti*;
  ordinals with a full stop (*3. mai* kolmas mai), in the genitive or adessive before *aasta* and
  *aastal* (*2024. aastal* kahe tuhande kahekümne neljandal aastal), the words before the last in
  the genitive; dates in CLDR's order (*15.03.2024* viieteistkümnes märts kaks tuhat kakskümmend
  neli); €, $, £ and ¥ after the amount, the singular after one and the partitive otherwise (*1 €*
  üks euro, *5 €* viis eurot); clock times *10:30*, and *10.30* after *kell*; *nt*, *jne*, *jt*,
  *s.t*, *u*, *ca*, *lk*, *nr*, *hr*, *pr*, *dr*, *prof*.
- **Lithuanian** (lt): cardinals by the CLDR rules, the scale word in the form the count takes
  (*21000* dvidešimt vienas tūkstantis, *2024* du tūkstančiai dvidešimt keturi, *15000*
  penkiolika tūkstančių), the decimal comma said *kablelis*; ordinals with a suffix (*3-iasis*
  trečias, *5-oji* penkta, *-ame*, *-ojo*) and before *m.*, *metais* and *d.* in the case these take
  (*2024 m. kovo 15 d.* du tūkstančiai dvidešimt ketvirtų metų kovo penkioliktą dieną); dates in
  CLDR's order; €, $, £ and ¥ after the amount in its form (*21 €* dvidešimt vienas euras, *5 €*
  penki eurai, *10 €* dešimt eurų); clock times *10:30*; *pvz.*, *t. y.*, *kt.*, *m.*, *d.*,
  *val.*, *min.*, *proc.*, *tūkst.*, *mln.*, *mlrd.*, *prof.*, *dr.*, *g.*, *nr.*, *šv.*.
- **Latvian** (lv): cardinals in the written forms of Unicode CLDR (*divsimt*, *tūkstoš
  deviņsimt*, *divtūkstoš divdesmit četri*), the decimal comma said *komats*, *procenti*;
  ordinals with a full stop in the case of the word after them (*1998. gadā* tūkstoš deviņsimt
  deviņdesmit astotajā gadā, *2024. gada* divtūkstoš divdesmit ceturtā gada, *3. vietā* trešajā
  vietā, *1. janvārī* pirmajā janvārī), otherwise the nominative (*5. solis* piektais solis); dates in CLDR's
  order (*15.03.2024* divtūkstoš divdesmit ceturtā gada piecpadsmitais marts); €, $, £ and ¥
  after the amount in the form it takes (*21 $* divdesmit viens dolārs, *10 $* desmit dolāru, *1 £*
  viena mārciņa; *eiro* does not change); clock times *10:30*, and *10.30* after *plkst.*; *u.c.*,
  *utt.*, *u.tml.*, *piem.*, *t.i.*, *t.sk.*, *plkst.*, *prof.*, *Nr.*, *lpp.*.
- **Georgian** (ka): vigesimal cardinals from Unicode CLDR (*21* ოცდაერთი, *99*
  ოთხმოცდაცხრამეტი, *1999* ათას ცხრაას ოთხმოცდაცხრამეტი); ordinals written *მე-5*, *5-ე*
  (მეხუთე), *1-ლი* (პირველი) and Roman numerals before a word (*XXI საუკუნე* ოცდამეერთე საუკუნე, in
  improved mode), with მე- on the last word of a compound (ოცდამეერთე); the decimal comma (*3,5*
  სამი მთელი ხუთი მეათედი) and thousands grouped by spaces in improved mode; *პროცენტი*; ₾ with
  tetri (*5,50 ₾* ხუთი ლარი და ორმოცდაათი თეთრი), $, €, £ and ₽ after the amount; clock times
  (*10:30* ათი საათი და ოცდაათი წუთი); dates (*12.05.2024* ორი ათას ოცდაოთხი წლის თორმეტი მაისი);
  *ა.შ.*, *ე.ი.*, *ე.წ.*, *მაგ.*, *ქ.*, *გვ.*, *ბ-ნი*, *ქ-ნი* and units.
- **Kazakh** (kk): cardinals from Unicode CLDR (*21* жиырма бір, *1999* бір мың тоғыз жүз тоқсан
  тоғыз); ordinals with the harmony of each number word (*5-ші* бесінші, *6-шы* алтыншы, *21-ші*
  жиырма бірінші) and Roman numerals before a word in improved mode (*XXI ғасыр* жиырма бірінші
  ғасыр); a case or plural ending after digits joined to the number word in its harmonic form
  (*5-ке* беске, *10-нан* оннан, *6-ға* алтыға, *2024-тен* екі мың жиырма төрттен); the decimal
  comma (*3,5* үш бүтін оннан бес) and thousands grouped by spaces in improved mode; *пайыз*; ₸
  with tiyn (*5,50 ₸* бес теңге елу тиын), $, €, £ and ₽ after the amount; clock times (*10:30*
  сағат он отыз); dates (*15.03.2024* екі мың жиырма төрт жылғы он бес наурыз); *т.б.*, *т.с.с.*,
  *ж.*, *ғ.*, *млн*, *млрд* and units.
- **Welsh** (cy): decimal numbers with the mutations they cause (*20* dau ddeg, *200* dau gant,
  *300* tri chant, *600* chwe chant, *2000* dwy fil, *3000* tair mil); the traditional ordinals
  (*1af* cyntaf, *2il* ail, *3ydd* trydydd, *5ed* pumed, *21ain* unfed ar hugain); the decimal
  point *pwynt*; *y cant*; the pound (*£1* un bunt, *£2* dwy bunt, *£3* tair punt, *£5* pum punt)
  with *ceiniog*, € and $; clock times (*10:00* deg o'r gloch, *10:30* deg tri deg); dates
  (*01/03/2024* un Mawrth dwy fil dau ddeg pedwar); *e.e.*, *h.y.*, *ayyb.* and units.
- **Luxembourgish** (lb): numbers from Unicode CLDR as one word below a million, with the n-rule
  (Eifel rule) inside them (*21* eenanzwanzeg, *45* fënnefavéierzeg, *52* zweeafofzeg, *88*
  aachtanachtzeg, *101* honnerteent, *2024* zweedausendvéieranzwanzeg); the decimal comma (*3,5*
  dräi Komma fënnef) and thousands grouped by spaces in improved mode; *Prozent*; ordinals with a
  full stop (*3. Mee* drëtten Mee); €, $, £ with *Cent*; clock times (*10:30* zéng Auer drësseg);
  dates (*01.03.2024* éischten Mäerz zweedausendvéieranzwanzeg); *asw.*, *z.B.* and units.
- **Malay** (ms): as Indonesian with Malaysian conventions: the full stop is the decimal sign
  and the comma groups thousands (*2,400* dua ribu empat ratus, *3.5* tiga perpuluhan lima),
  *lapan*, *kosong*, *bilion*, `%` *peratus*, `RM` or `MYR` before an amount said as *ringgit*
  after it with *sen* for the cents (*RM12.50* dua belas ringgit lima puluh sen), clock times
  *10:30* and *10.30* after *pukul* or *jam*, Malaysian month names (*Ogos*, *Disember*), and
  abbreviations (*En.* Encik, *Pn.* Puan, *Sdn. Bhd.*, *dll.*, *yg*, *dgn*, *km*).
- **Indonesian** (id): numbers with the decimal comma and the full stop between groups
  (*1.500* seribu lima ratus, *3,5* tiga koma lima, *1.000.000* sejuta), money written with
  `Rp` or `IDR` before the amount (also `Rp15.000,-`) said as *lima belas ribu rupiah*, ordinals
  with *ke-* (*ke-21* kedua puluh satu, *ke-1* pertama), clock times *10:30* and *10.30*
  (sepuluh tiga puluh), dates with CLDR month names (*17 Agustus 2024*), and the abbreviations
  of `[abbreviations]` in its language file (*dll.* dan lain-lain, *dsb.*, *yth.*, *Jl.* Jalan,
  *km*, *kg*, *WIB*), which also keep a sentence whole after their full stop.
- **Russian** (ru): cardinals by Unicode CLDR's Russian rules (gender and case of the scale
  words: две тысячи, двадцать одна тысяча), ordinals written with a hyphen (`1-й` первый, `21-го`
  двадцать первого), a number before a month name or before года/году/год read as an ordinal
  (`5 мая 2024 года` → пятое мая две тысячи двадцать четвертого года), dates written with digits,
  clock times (`12:30` двенадцать тридцать), decimals with a comma (три запятая пять), `%`, and
  `₽ ₴ $ € £ ¥ ₹ ¢` after the amount with the noun agreeing with it (двадцать один рубль, три
  рубля, пять рублей, две гривны), and common abbreviations from the language file (`т. е.` то
  есть, `и т. д.` и так далее, `т. п.`, `т. к.`, `руб.`, `тыс.`, `млн`, `млрд`, `напр.`, `ул.`).
  ё is written as the digits' rules spell it (е).
- **Vietnamese** (vi, vi-vn-x-south): numbers in Vietnamese words by the rules of
  `lang/numbers/vi.txt` in every mode (the written language, not the voice's number words):
  *mốt*, *tư* and *lăm* after the tens (*hai mươi mốt*, *hai mươi tư*, *mười lăm*), *linh* for
  an empty tens place (*một trăm linh năm*; Southern *lẻ*), *nghìn* (Southern *ngàn*), *không
  trăm* for an empty hundreds place after a thousand or more (*một nghìn không trăm linh năm*);
  decimals with *phẩy*, *phần trăm*, *đồng* for ₫ and VNĐ, $ and €; dates *ngày mười lăm tháng
  tám năm hai nghìn không trăm hai mươi lăm* (*ngày* left out when the text has it before the
  date); clock times *10:30*, *10h30* as *mười giờ ba mươi phút*. Gold set:
  `tools/eval/gold/norm/vi.tsv`.
- **Ukrainian** (uk): the same machinery with CLDR's Ukrainian rules (дві тисячі, двадцять одна
  тисяча), ordinals with a hyphen (`1-й` перший, `3-тя` третя, `21-го` двадцять першого), a number
  before a month name or before року/році/рік read as an ordinal (`5 травня 2024 року` → п'яте
  травня дві тисячі двадцять четвертого року), decimals with a comma (три кома п'ять), `₴` and the
  other signs agreeing with the amount (двадцять одна гривня, дві гривні, п'ять гривень), `грн`, and
  the abbreviations of its language file (`і т. д.` і так далі, `т. п.`, `тис.`, `млн`, `напр.`).
- **Serbian** (sr): CLDR's Serbian rules (dve hiljade, dvadeset jedna hiljada), ordinals with a
  full stop (`21. maja` dvadeset prvog maja, `3. razred` treći razred; `maja 2024.` dve hiljade
  dvadeset četvrte, godine understood), dates (`12.5.2024.` dvanaesti maj dve hiljade dvadeset
  četvrte), clock times, decimals with zarez, `€ $ £` and the codes `RSD`, `din.` and `KM` written
  before or after the amount, agreeing with it (dvadeset jedna marka, dve marke, pedeset maraka),
  `%` as posto, abbreviations (`npr.`, `tj.`, `itd.`, `br.`, `dr.`, …). A text written in Cyrillic
  is normalised through its Latin spelling and its spans are kept; the words made for it are
  written in Cyrillic (`Имам 5 €.` Имам пет евра.). Gold set: `tools/eval/gold/norm/sr.tsv`.
- **Croatian** (hr): CLDR's Croatian rules (dvije tisuće, dvadeset i jedan), ordinals with a full
  stop (`5. svibnja` peti svibnja; the year after a month as a feminine genitive ordinal), dates
  with the month in the genitive (`12.5.2024.` dvanaesti svibnja dvije tisuće dvadeset četvrte),
  `€`, `kn`, `HRK` and `KM` agreeing with the amount (dvije kune, pedeset kuna), clock times,
  decimals, `%` as posto, abbreviations. Gold set: `tools/eval/gold/norm/hr.tsv`.
- **Bosnian** (bs): Croatian's CLDR rules with hiljada and milion (dvije hiljade, dvadeset i jedna
  marka), ordinals, dates with the month in the genitive (`5. maja` peti maja), `KM` and `BAM`
  agreeing with the amount, clock times, abbreviations in both alphabets; a Cyrillic text gets its
  words in Cyrillic, as Serbian does (`Имам 5 KM.` Имам пет марака.). Gold set:
  `tools/eval/gold/norm/bs.tsv`.
- **Slovak** (sk): CLDR's Slovak rules (dvadsaťjeden, dve tisíc), ordinals with a full stop
  (`5. mája` piateho mája), dates (`12.5.2024` dvanásteho mája dve tisíc dvadsaťštyri), clock
  times, decimals with čiarka, `€ $ £ ¥ ¢` agreeing with the amount (jedno euro, tri eurá, päť eur),
  `%` as percent, abbreviations (`napr.`, `t. j.`, `atď.`, `tzv.`, …). Gold set:
  `tools/eval/gold/norm/sk.tsv`.
- **Slovenian** (sl): CLDR's Slovenian rules with masculine cardinals (enaindvajset, dva tisoč),
  ordinals with a full stop (`5. maja` peti maja), dates, clock times, decimals with vejica, `€ $
  £` with the dual (en evro, dva evra, trije evri, pet evrov, sto dva evra), `%` as odstotkov,
  abbreviations (`npr.`, `tj.`, `itd.`, `ipd.`, `oz.`, …). Gold set: `tools/eval/gold/norm/sl.tsv`.
- **Other Indian languages** (bn, mr, ne, gu, pa, or, te, kn, ta, ml, as, kok, si, sd, ur): numbers in
  any of the Indic digit blocks or ASCII, with the language's number words, `%` and `₹`. Dates,
  times and phone numbers are read part by part. For bn, gu, kn, ml, mr, ne, or, pa, ta, te and ur the number words are the standard written
  forms from Unicode CLDR's spell-out rules (`crates/uccharan/lang/numbers/`, read by
  `uccharan::rbnf`): இருபத்து ஐந்து, दोन हजार चोवीस, পঞ্চাশ শতাংশ, पन्नास टक्के, तीन. The phonemiser keeps
  its own number words, which follow the voices. Assamese, Konkani, Sinhala and Sindhi use the
  phonemiser's number words; Sinhala and Sindhi write them by `[numbers.written]` (their number
  tables hold lookup keys, not words): විසිපහ, پنجويهه. Sanskrit writes Hindi number words in
  compatible mode and Sanskrit ones (पञ्चविंशतिः) in improved mode, as the phonemiser reads them.
  Dogri does the same with Dogri words in improved mode (पंजी, इक लक्ख, ₹25 पंजी रपेऽ), and
  there also reads ordinals written with an ending (12मीं बारांमीं, 1ला पैह्ला) and clock times
  (10:30 दस बजियै त्रीह् मिंट). Bodo likewise writes Bodo words in improved mode: native numerals up
  to the thousands and लाख, कौटि above (25 नैजिबा, 2021 नै रोजा नैजिसे, 1,50,000 से लाख बाजि रोजा),
  ordinals with -थि (21थि नैजिसेथि), ₹25 नैजिबा रां, 10:30 जि रिंगा थामजि मिनिट; its 6 and 0 (द’, लाथिख’)
  are written with the apostrophe, as Bodo spells them. Santali writes Santali words in Ol Chiki in
  both modes (espeak-ng cannot read Ol Chiki, so there is no compatible reading to follow), from
  ASCII or Ol Chiki digits: 25 ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ, 2021 ᱵᱟᱨ ᱦᱟᱡᱟᱨ ᱵᱟᱨ ᱜᱮᱞ ᱢᱤᱫ, 1,50,000 ᱢᱤᱫ ᱞᱟᱠᱷ ᱢᱚᱬᱮ
  ᱜᱮᱞ ᱦᱟᱡᱟᱨ, ₹25 ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ ᱴᱟᱠᱟ, 50% ᱢᱚᱬᱮ ᱜᱮᱞ ᱥᱟᱭ ᱠᱟᱲᱟ; it has no ordinals or clock times.
  Manipuri writes Meitei words in Meetei Mayek in both modes, as Meetei Mayek text spells them, from
  ASCII, Meetei Mayek or Bengali digits: 25 ꯀꯨꯟꯃꯉꯥ, 201 ꯆꯥꯅꯤꯒ ꯁꯨꯞꯅ ꯑꯃꯥ, 2021 ꯂꯤꯁꯤꯡ ꯑꯅꯤ ꯀꯨꯟꯃꯊꯣꯏ
  (the scale word before its count), 1,50,000 ꯂꯥꯈ ꯑꯃꯥ ꯂꯤꯁꯤꯡ ꯌꯥꯡꯈꯩ, ₹25 ꯀꯨꯟꯃꯉꯥ ꯂꯨꯄꯥ, 15/08/2024
  ꯇꯔꯥꯃꯉꯥ ꯑꯣꯒꯁ꯭ꯠ ꯂꯤꯁꯤꯡ ꯑꯅꯤ ꯀꯨꯟꯃꯔꯤ; in text written in Bengali script the same words come in Bengali
  script (অমা 25 → অমা কুন্মঙা); no ordinals or clock times.
  Kashmiri writes Kashmiri words in the Perso-Arabic script in both modes, as Wiktionary spells
  them, from ASCII, Extended Arabic-Indic (۰–۹) or Devanagari digits: 25 پٕنٛژٕہ, 800 ٲٹھ شَتھ, 2021 زٕ
  ساس اَکہٕ وُہ, 1,50,000 اَکھ لَچھ پَنٛژاہ ساس, ₹25 پٕنٛژٕہ رۄپَے, 25% پٕنٛژٕہ فیصَد, 15/08/2024 پَنٛداہ اَگَست
  زٕ ساس ژۆوُہ; in text written in Devanagari the same words come in Devanagari (कॉशुर 25 → कॉशुर
  पॖंच़ॖह); no ordinals or clock times.
- **Persian** (`fa`): numbers from ASCII, Persian (۰–۹) or Arabic-Indic digits with the
  thousands sign ٬ or a comma, in CLDR's words with و between the parts (۱۲۳۴ هزار و دویست و سی و
  چهار, 1000 هزار), in both modes (the phonemiser's compatible mode keeps the reference voice's
  number words); ordinals written with -م, -ام or -مین (۳م سوم, ۳۰ام سی‌ام, ۲۱مین بیست و یکمین);
  decimals with ٫ or a slash between two numbers (۳٫۵ and ۳/۵ سه ممیز پنج); `%` درصد; clock
  times (۱۰:۳۰ ده و سی دقیقه, ۶:۰۰ شش); amounts with ﷼ (ریال), $ (دلار) and € (یورو), before or
  after the amount, on it or apart (۲۵ € بیست و پنج یورو); dates
  year/month/day or day/month/year with / - or ., the day as an ordinal and the month by name:
  the Solar Hijri months of Iran's calendar for years below 1700 (۱۴۰۲/۰۵/۱۲ دوازدهم مرداد هزار و
  چهارصد و دو), the Gregorian ones (CLDR) from 1700 (12/05/2024 دوازدهم مه دو هزار و بیست و چهار).
  Arabic ي and ك in the text are kept as written.
 that read back to the
  phonemes of the digits (`indic_numbers_in_their_own_script` in
  `crates/uccharan/tests/normalize_api.rs`).
- **Arabic** (`ar`): numbers in ASCII, Arabic-Indic (٠–٩) or Extended Arabic-Indic digits, with
  `.`, `٫` or a decimal comma and `,` or `٬` between groups, written in Modern Standard Arabic
  words without their short-vowel marks, as Arabic is usually written (`crates/uccharan/src/ar/norm.rs`;
  the phonemiser reads the same words with their marks): 25 خمسة وعشرون, 1,234 ألف ومئتان وأربعة
  وثلاثون, 2000 ألفان, 3.5 ثلاثة فاصلة خمسة, 50% خمسون بالمئة. A number agrees with the noun after
  it (3 سيارات ثلاث سيارات, 3 كتب ثلاثة كتب) and takes the dual and the counted forms of the scale
  words (ثلاثة آلاف, أحد عشر ألفا, مئة ألف); money takes the counted forms of its unit and
  hundredths (50 ر.س خمسون ريالا سعوديا, $12.50 اثنا عشر دولارا وخمسون سنتا, also د.إ, ج.م, €,
  £, ₹); ordinals with the article (الـ5 الخامس, القرن الـ21 القرن الحادي والعشرون); dates with
  digits or month names, Gregorian or Hijri (15/3/2024 الخامس عشر من مارس عام ألفين وأربعة وعشرين,
  1 رمضان 1445 هـ الأول من رمضان عام ألف وأربعمئة وخمسة وأربعين للهجرة); clock times (10:30 الساعة
  العاشرة والنصف, 7:15 مساء الساعة السابعة والربع مساء); years with م or هـ; units (5 كم خمسة كيلومترات);
  telephone numbers digit by digit; abbreviations (د. الدكتور, أ. الأستاذ, ق.م, ص.ب, إلخ). A
  proclitic written on a number is kept (و50% وخمسون بالمئة).
- **Hebrew** (`he`): numbers written in Modern Hebrew words in full spelling, without points
  (`crates/uccharan/src/he/norm.rs`; the phonemiser reads the same words with their points).
  Counting and numbers on their own are feminine (25 עשרים וחמש, 1,234 אלף מאתיים שלושים וארבע,
  2024 אלפיים עשרים וארבע, 3.5 שלוש נקודה חמש); a number before a masculine noun is masculine
  (5 ספרים חמישה ספרים, 3 שנים שלוש שנים) and two takes its construct form (2 ספרים שני ספרים);
  scale words take their dual and construct forms (אלפיים, חמשת אלפים, שני מיליון). Money in
  shekels with agorot (₪12.50 שנים עשר שקלים וחמישים אגורות, 100 ש״ח מאה שקלים, also $, €, £, ₹),
  percent (50% חמישים אחוז), dates with digits or a month name (15/3/2024 חמישה עשר במרץ אלפיים
  עשרים וארבע: the day masculine, the year feminine), clock times (10:30 עשר ושלושים), ranges,
  units (ק״מ, ק״ג, ס״מ), ordinals after the listed nouns (המאה ה-21 המאה העשרים ואחת, הקומה ה-3
  הקומה השלישית), a prefix glued to a number (ב-200 במאתיים) and abbreviations with gershayim or
  geresh (ד״ר דוקטור, עו״ד עורך דין, ארה״ב ארצות הברית, וכו׳ וכולי); acronyms said as words (צה״ל,
  מנכ״ל) are left as written. Hebrew-calendar month names are words the phonemiser reads;
  Hebrew numerals in letters (תשפ״ה) are not read as numbers.
- **Korean** (`ko`; `crates/uccharan/src/ko.rs`): Sino-Korean numbers (일 이 삼 … 만 억 조,
  a space after each group of four digits: 12,345 만 이천삼백사십오) unless a counter that takes
  the native numbers follows, written on the number or as the next word: below 100, 하나 둘 셋
  in the forms said before a counter (한 두 세 네 스무: 3개 세개, 20명 스무명, 21살 스물한살, 3 개 세 개).
  Native counters: 개 명 살 시 마리 권 잔 병 대 장 벌 켤레 그루 송이 채 곳 가지 시간 달 사람 번째
  and a few more; Sino-Korean ones (also the default): 원 분 년 월 일 층 번 초 회 호 도 위 세 주
  개월 퍼센트 …. 6월 유월, 10월 시월; ordinals with 번째 or 째 (1번째 첫번째, 2번째 두번째) and 제
  (제3장 제삼 장); decimals with 점 and the digits one by one (3.14 삼 점 일사); money (₩25,000 이만
  오천원, 1000원 천원, $5 오 달러, € £ ¥, also after the amount: 25 € 이십오 유로); per cent (오십 퍼센트); dates (2024.3.1, 2024-03-01,
  2024/03/01 이천이십사년 삼월 일일); clock times with native hours and Sino-Korean minutes (10:30
  열시 삼십분); ranges (3~5명 세에서 다섯명); fractions (1/2 이분의 일); telephone numbers digit by
  digit with 공 (010-1234-5678 공일공 일이삼사 오육칠팔); units (5km 오 킬로미터). Chinese characters
  are written in Hangul (大韓民國 대한민국).
- **Mandarin** (`cmn`; `crates/uccharan/src/zh/norm.rs`): numbers in characters with 万 and 亿
  grouping, one 零 for a gap (1005 一千零五, 20500 两万零五百), 十 rather than 一十 at the start
  (15 十五, but 110 一百一十), 两 before 千, 万, 亿 and before a measure word (2000 两千, 2个 两个, but
  2号, 2月, 第2 二); ordinals with 第 (第3名 第三名); decimals with 点 and the digits one by one (3.14 三点
  一四); per cent (50% 百分之五十); fractions (3/4 四分之三); ranges (3-5 三到五); negative numbers
  (-5 负五); money (¥12.50 十二元五角, 100元 一百元, $5 五美元, €, £, ₹ 卢比); dates with the year digit
  by digit (2024年3月5日, 2024-03-05, 15/08/2024 二零二四年三月五日); clock times (3:05 三点零五分, 2:00
  两点); telephone numbers digit by digit (138-1234-5678, 11-digit mobiles, numbers starting with 0),
  with 幺 for 1 in improved mode (幺三八…) and 一 otherwise. Sentences end after 。！？.
- **Cantonese** (`yue`; the same module): numbers in traditional characters with 萬 and 億
  grouping (20500 兩萬零五百), 兩 before 百 千 萬 億 and before a classifier (200 兩百, 2個 兩個, but 第2
  第二, 2號 二號), **廿** for twenty in 21–29 (22 廿二, 125 一百廿五; 20 stays 二十) and 三十 for the
  thirties: the colloquial 卅 is not written, and 卅 found in text is read as 三十; ordinals with 第;
  decimals with 點 (3.14 三點一四); per cent (百分之五十); fractions (四分之三); negative numbers (負五);
  ranges with 至 in writing (三至五) and 到 in speech; dates with the year digit by digit and 日 in
  writing (2024-03-05 二零二四年三月五日), 號 in speech (三月五號); clock times with 點 and 分 (3:05
  三點零五分, 2:00 兩點), 半 for half past in speech (3:30 三點半, written 三點三十分; 個字, the
  five-minute units, are not produced and are read as written); money in writing as 元 and 角
  (HK$12.50 十二港元五角, $12.50 十二元五角, US$ 美元, € 歐元, £ 英鎊) and in speech, for the
  phonemiser's improved mode, as **蚊**, **毫** and **仙** (HK$12.50 十二蚊五毫, $0.50 五毫, $3.05
  三蚊零五仙, US$5 五美金, € 歐羅); telephone numbers digit by digit with 1 as 一 (2345 6789, +852
  2345 6789). Normalise-only mode writes the written forms; the phonemiser's improved mode reads the
  spoken ones. Output is in traditional characters, also for simplified input.
- **Tagalog** (`tl`; `crates/uccharan/src/tl.rs`): Tagalog numbers (*21* dalawampu't isa, *400*
  apat na raan, *1,525* isang libo limang daan at dalawampu't lima) with the linker before a
  counted word (*3 aso* tatlong aso); ordinals with ika- (*ika-3* ikatlo); decimals with punto and
  the digits one by one; per cent (*50%* limampung porsiyento); money in the Spanish-derived
  numbers below a thousand pesos and in Tagalog from a thousand on (*₱50* singkuwenta pesos, *₱12.50*
  dose pesos at singkuwenta sentimos, *PHP 300*, *P20*, *₱1,250* isang libo dalawang daan at
  limampung piso; *$5* limang dolyar); clock times in the Spanish-derived numbers with the time of
  day (*3:30* alas tres y medya, *14:00* alas dos ng hapon, *7:45 PM*, *alas-3*); dates as
  month/day/year (*12/25/2024* ikadalawampu't lima ng Disyembre …; *14 Hulyo* ikalabing-apat ng
  Hulyo); ranges (*5-10* lima hanggang sampu); a few fractions (*1/2* kalahati); telephone numbers
  digit by digit; *Gng.*, *Bb.*, *Dr.*, *atbp.*, *Blg.*, *n.u.*, *n.h.*, *n.g.*
- **Thai** (`th`; `crates/uccharan/src/th/norm.rs`): Thai or Arabic digits as Thai number words
  without spaces (*21* ยี่สิบเอ็ด, *101* หนึ่งร้อยเอ็ด, *12,345* หนึ่งหมื่นสองพันสามร้อยสี่สิบห้า);
  decimals with จุด (*3.14* สามจุดหนึ่งสี่); per cent (*50%* ห้าสิบเปอร์เซ็นต์); money with ฿ or
  บาท and สตางค์ (*฿12.50* สิบสองบาทห้าสิบสตางค์, *25 บาท*), $ € £ ¥ ₹; dates day/month/year
  (*12/01/2567* วันที่สิบสอง มกราคม สองพันห้าร้อยหกสิบเจ็ด; Buddhist or Gregorian years read as
  written); clock times in the formal 24-hour reading (*14:30* สิบสี่นาฬิกาสามสิบนาที, *8.00 น.*
  แปดนาฬิกา); telephone numbers digit by digit; ranges with ถึง; พ.ศ., ค.ศ., กม., ดร., ฯลฯ and
  other abbreviations; ๆ written out as the word before it (*จริงๆ* จริงจริง, with the `th` pack).

- **Japanese** (`ja`): numbers in ASCII or full-width digits written as their reading in
  hiragana, with the sound changes counters cause (3本 さんぼん, 6本 ろっぽん, 1杯 いっぱい, 10分
  じゅっぷん, 3階 さんがい, 2人 ふたり, 4時 よじ, 9時 くじ, 4月 しがつ, 20日 はつか, 20歳 はたち),
  dates (2024年3月1日 にせんにじゅうよねんさんがつついたち: 1日 after a month is ついたち), clock
  times (10:30 じゅうじさんじゅっぷん), money before or after the amount (¥1,500 せんごひゃくえん,
  $5 ごどる, 1,000円 せんえん), decimals (3.14 さんてんいちよん), percent, ordinals after 第,
  `万` and `億` after digits (3万円 さんまんえん), digit strings with a leading zero or hyphens one
  digit at a time (`crates/uccharan/src/ja/num.rs`). The rest of the text, kanji numerals
  included, is left as written: their reading needs the dictionary, which the phonemiser uses.

## Accuracy

Hand-written gold sets in `tools/eval/gold/norm/` (input, accepted spoken forms, class), split
into development and held-out halves when they were written, before the readers were tuned;
`tools/eval/norm_eval.py` scores them (sentence exact match after folding case, punctuation,
nukta and chandrabindu/anusvara). Held-out, scored once:

| Language | Sentences | Exact | WER |
| --- | ---: | ---: | ---: |
| English (en-US) | 45 | 45 | 0.0 % |
| Hindi | 42 | 42 | 0.0 % |
| Marathi | 10 | 9 | 5.0 % |
| Bengali | 10 | 9 | 7.7 % |
| Nepali | 10 | 8 | 15.4 % |
| Tamil | 10 | 5 | 53.3 % |

The English and Hindi sets were written by the same people as the readers, so they measure the
cases we thought of. The misses in that first run were number words (Tamil compounds such as
இருபத்தைந்து and இரண்டாயிரத்து, Nepali long vowels, Marathi टक्के for %). The written number words from
CLDR's spell-out rules replaced the phonemiser's for eleven languages after it; the sets were
extended and new ones written at that point (split fixed before the first run), and the
held-out halves scored again, once:

| Language | Sentences | Exact |
| --- | ---: | ---: |
| Marathi, Bengali, Nepali, Tamil | 14 each | 14 each |
| Telugu, Kannada, Malayalam, Gujarati, Punjabi, Urdu | 7 each | 7 each |
| Odia | 7 | 6 |

(The first ten held-out rows of Marathi, Bengali, Nepali and Tamil are those of the first run,
so for them this is a second scoring.) The Odia miss is the spelling of 75. Results:
`tools/eval/results/norm_{dev,heldout}.json`.
