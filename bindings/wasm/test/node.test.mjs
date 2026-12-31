import assert from "node:assert/strict";
import { test } from "node:test";
import * as uccharan from "../index.js";

const nfd = (s) => s.normalize("NFD");

test("Kokoro Mandarin reads Latin words with the en-us front end, without en-gb", async () => {
  assert.deepEqual(uccharan.languagesFor("我用Windows。", "cmn", "kokoro"), ["cmn"]);
  assert.deepEqual(uccharan.languagesFor("我用Windows。", "cmn"), ["cmn", "en-gb"]);
  assert.equal(await uccharan.phonemize("我用Windows。", { lang: "cmn", profile: "kokoro" }), "wo↓ jʊ↘ŋ wˈɪndOz.");
  assert.equal(uccharan.isLoaded("cmn"), true);
  assert.equal(uccharan.isLoaded("en-gb"), false);
  assert.equal(uccharan.phonemizeSync("我用Windows。", { lang: "cmn", profile: "kokoro" }), "wo↓ jʊ↘ŋ wˈɪndOz.");
});

test("phonemize loads data lazily", async () => {
  assert.equal(uccharan.isLoaded("en-us"), false);
  assert.equal(await uccharan.phonemize("Hello, world."), "həlˈoʊ, wˈɜːld.");
  assert.equal(uccharan.isLoaded("en-us"), true);
  assert.equal(uccharan.isLoaded("hi"), false);
  assert.match(await uccharan.version(), /^\d+\.\d+\.\d+$/);
});

test("Chotu tone is opt-in and matches the training conventions", async () => {
  assert.equal(await uccharan.phonemize("广场", { lang: "cmn", profile: "kokoro" }), "kwa↓ŋꭧʰa↓ŋ");
  assert.equal(await uccharan.phonemize("广场", { lang: "cmn", profile: "kokoro", chotuTone: true }), "kwa↗ŋꭧʰa↓ŋ");
  assert.equal(uccharan.phonemizeSync("什么时候", { lang: "cmn", profile: "kokoro", chotuTone: true }), "ʂə↗nmɤʂɨ↗xou");
  assert.equal(uccharan.phonemizeSync("200 grams", { lang: "cmn", profile: "kokoro", chotuTone: true }), "ɚ↘pai↓ ɡɹˈæmz");
  assert.equal(uccharan.phonemizeSync("都会来", { lang: "cmn", profile: "kokoro", chotuTone: true }), "tou→xwei↘ lai↗");
  assert.equal(uccharan.phonemizeSync("大都会", { lang: "cmn", profile: "kokoro", chotuTone: true }), "ta↘tu→xwei↘");
  assert.equal(uccharan.phonemizeSync("朋友们好", { lang: "cmn", profile: "kokoro", chotuTone: true }), "pʰə↗ŋjoumən xau↓");
  assert.equal(uccharan.phonemizeSync("小朋友们好", { lang: "cmn", profile: "kokoro", chotuTone: true }), "ɕjau↓ pʰə↗ŋjou↓mən xau↓");
  assert.equal(
    uccharan.phonemizeSync("1775-1817", { lang: "cmn", profile: "kokoro", chotuTone: true }),
    "i↘ʨʰjɛ→nʨʰi→pai↓ ʨʰi→ʂɨ↗u↓i↘ʨʰjɛ→npa→pai↓ i↘ʂɨ↗ʨʰi→",
  );
});

test("languages and code mixing", async () => {
  assert.equal(await uccharan.phonemize("The car park is far.", { lang: "en-gb" }), "ðə kˈɑː pˈɑːk ɪz fˈɑː.");
  assert.equal(nfd(await uccharan.phonemize("नमस्ते दुनिया", { lang: "hi" })), nfd("nəmˈʌsteː dˈʊnɪjˌaː"));
  assert.deepEqual(uccharan.languagesFor("मैं office जा रहा हूँ", "hi"), ["hi", "en-gb"]);
  const mixed = await uccharan.phonemize("मैं office जा रहा हूँ", { lang: "hi", languageFlags: true });
  assert.ok(mixed.includes("(en)") && mixed.includes("(hi)"));
  const roman = await uccharan.phonemize("main ghar ja raha hoon", { lang: "hi", hinglish: true });
  assert.equal(nfd(roman), nfd(await uccharan.phonemize("मैं घर जा रहा हूँ", { lang: "hi" })));
});

test("profiles", async () => {
  const s = await uccharan.phonemize("Hi there. Bye!", { profile: "piper" });
  assert.deepEqual(s, ["hˈaɪ ðˈɛɹ.", "bˈaɪ!"]);
  const cps = await uccharan.phonemize("Hi there. Bye!", { profile: "sherpa-onnx" });
  assert.deepEqual(cps, s.map((x) => Array.from(x, (c) => c.codePointAt(0))));
  const k = await uccharan.phonemize("The butter is better.", { profile: "kokoro" });
  assert.ok(k.includes("T"));
  const ids = uccharan.kokoroIds(k);
  assert.equal(ids[0], 0);
  assert.equal(ids.at(-1), 0);
  assert.deepEqual(uccharan.kittenIds("a"), [0, 43, 10, 0]);
  assert.deepEqual(uccharan.matchaIds("ab"), [0, 43, 0, 44, 0]);
  const cfg = { phoneme_id_map: { _: [0], "^": [1], $: [2], h: [20], a: [14], "ɪ": [74], "ˈ": [120], ".": [10] } };
  assert.deepEqual(uccharan.piperIds("hˈaɪ.", cfg), { ids: [1, 0, 20, 0, 120, 0, 14, 0, 74, 0, 10, 0, 2], missing: [] });
});

test("sync API and errors", async () => {
  await uccharan.loadLanguage("en-us");
  assert.equal(uccharan.phonemizeSync("Hello"), "həlˈoʊ");
  await assert.rejects(() => uccharan.phonemize("x", { lang: "xx" }), /unknown language "xx" \(expected .*\bta\b/);
  await assert.rejects(() => uccharan.phonemize("x", { profile: "nope" }), /unknown profile/);
  assert.equal(await uccharan.phonemize(""), "");
});

test("synchronous use after init and loadLanguage only", async () => {
  await uccharan.init();
  await uccharan.loadLanguage("en-gb");
  assert.equal(uccharan.phonemizeSync("The car park is far.", { lang: "en-gb" }), "ðə kˈɑː pˈɑːk ɪz fˈɑː.");
  assert.throws(() => uccharan.phonemizeSync("x", { lang: "xx" }));
});

test("Kokoro English: compiled misaki data is fetched on demand", async () => {
  assert.equal(await uccharan.phonemize("I read the book yesterday.", { profile: "kokoro" }), "ˌI ɹˈɛd ðə bˈʊk jˈɛstəɹdˌA.");
  assert.equal(uccharan.hasMisaki("en-us"), true);
  assert.equal(uccharan.hasMisaki("en-gb"), false);
  await uccharan.loadMisaki("en-gb", { hello: "həlˈQ" }, "{}");
  assert.equal(await uccharan.phonemize("Hello.", { lang: "en-gb", profile: "kokoro" }), "həlˈQ.");
});

test("data-driven Indic languages need no data file", async () => {
  const { phonemize, LANGUAGES } = await import("../index.js");
  assert.ok(LANGUAGES.includes("bn"));
  assert.equal(await phonemize("কমলা", { lang: "bn" }), "kˈɔmɔlˌa");
  assert.equal(await phonemize("తెలుగు", { lang: "te" }), "tˈeluɡu");
});

test("a word table is fetched on first use, and the sync call says when it is missing", async () => {
  // Swedish has not been used by any test above.
  assert.equal(uccharan.isLoaded("sv"), false);
  assert.throws(() => uccharan.phonemizeSync("Hej", { lang: "sv" }), /language data for "sv" is not loaded/);
  assert.ok((await uccharan.phonemize("Hej", { lang: "sv" })).length > 0);
  assert.equal(uccharan.isLoaded("sv"), true);
  assert.ok(uccharan.phonemizeSync("Hej", { lang: "sv" }).length > 0);
});

test("Bhojpuri, Maithili and Magahi load the Hindi data and need no file of their own", async () => {
  for (const lang of ["mai", "bho", "mag"]) {
    const out = await uccharan.phonemize("प्रणाम! आज मौसम बहुत नीक बा।", { lang });
    assert.ok(out.length > 0, lang);
  }
  assert.equal(uccharan.isLoaded("hi"), true);
  // Maithili: a final short i is said before its consonant in improved mode.
  assert.equal(await uccharan.phonemize("अछि", { lang: "mai", improved: true }), "ʌicʰ");
  assert.equal(await uccharan.phonemize("अछि", { lang: "mai" }), "ˈʌcʰɪ");
});

test("Dogri: Hindi reading in compatible mode, tone in improved mode", async () => {
  assert.ok(uccharan.LANGUAGES.includes("doi"));
  assert.equal(await uccharan.phonemize("घर", { lang: "doi" }), await uccharan.phonemize("घर", { lang: "hi" }));
  assert.equal(await uccharan.phonemize("घर", { lang: "dogri", improved: true }), "kˈʌ̀ɾ");
  assert.equal((await uccharan.normalize("25", { lang: "doi", improved: true })).text, "पंजी");
  assert.equal((await uccharan.transliterate("tusen kiyan ho", { lang: "doi" })).text, "तुसें कि’यां हो");
});

test("Bodo: Hindi reading in compatible mode, Bodo vowels in improved mode", async () => {
  assert.ok(uccharan.LANGUAGES.includes("brx"));
  assert.equal(await uccharan.phonemize("बोलो", { lang: "brx" }), await uccharan.phonemize("बोलो", { lang: "hi" }));
  assert.equal(await uccharan.phonemize("बोलो", { lang: "bodo", improved: true }), "bˈɯlɯ");
  assert.equal(await uccharan.phonemize("बर’", { lang: "brx", improved: true }), "bˈɔrɔ");
  assert.equal((await uccharan.normalize("25", { lang: "brx", improved: true })).text, "नैजिबा");
  assert.equal((await uccharan.transliterate("ang boro raw bungw", { lang: "brx" })).text, "आं बर’ राव बुङो");
});

test("Santali: one reading in both modes (espeak-ng cannot read Ol Chiki)", async () => {
  assert.ok(uccharan.LANGUAGES.includes("sat"));
  assert.equal(await uccharan.phonemize("ᱯᱟᱹᱨᱥᱤ", { lang: "sat" }), await uccharan.phonemize("ᱯᱟᱹᱨᱥᱤ", { lang: "santali", improved: true }));
  assert.equal(await uccharan.phonemize("ᱯᱟᱹᱨᱥᱤ", { lang: "sat" }), "pərsˈi");
  assert.equal(await uccharan.phonemize("ᱢᱤᱫ", { lang: "sat" }), "mˈit̚ʔ");
  assert.equal((await uccharan.normalize("25", { lang: "sat" })).text, "ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ");
  assert.equal((await uccharan.transliterate("johar inj disom do santali kana", { lang: "sat" })).text, "ᱡᱚᱦᱟᱨ ᱤᱧ ᱫᱤᱥᱚᱢ ᱫᱚ ᱥᱟᱱᱛᱟᱲᱤ ᱠᱟᱱᱟ");
});

test("Manipuri: Meetei Mayek and Bengali script, one reading in both modes", async () => {
  assert.ok(uccharan.LANGUAGES.includes("mni"));
  assert.equal(await uccharan.phonemize("ꯃꯤꯇꯩꯂꯣꯟ", { lang: "mni" }), await uccharan.phonemize("ꯃꯤꯇꯩꯂꯣꯟ", { lang: "manipuri", improved: true }));
  assert.equal(await uccharan.phonemize("ꯃꯤꯇꯩꯂꯣꯟ", { lang: "mni" }), "miteilon");
  assert.equal(await uccharan.phonemize("মৈতৈলোন", { lang: "mni" }), "meiteilon");
  assert.equal((await uccharan.normalize("25", { lang: "mni" })).text, "ꯀꯨꯟꯃꯉꯥ");
  assert.equal((await uccharan.normalize("অমা 25", { lang: "mni" })).text, "অমা কুন্মঙা");
  assert.equal((await uccharan.transliterate("eina nangbu nungsi", { lang: "mni" })).text, "ꯑꯩꯅꯥ ꯅꯪꯕꯨ ꯅꯨꯡꯁꯤ");
});

test("Arabic: marked text as written, unmarked text by the rule layer", async () => {
  assert.ok(uccharan.LANGUAGES.includes("he"));
  assert.equal(await uccharan.phonemize("שָׁלוֹם", { lang: "he" }), "ʃˈalom");
  assert.equal(await uccharan.phonemize("שלום", { lang: "he", improved: true }), "ʃalˈom");
  assert.equal((await uccharan.normalize("25", { lang: "he" })).text, "עשרים וחמש");
  assert.ok(uccharan.LANGUAGES.includes("ar"));
  assert.equal(await uccharan.phonemize("كَتَبَ الْوَلَدُ", { lang: "ar" }), "katˌaba alwˈaladˌu");
  assert.equal(await uccharan.phonemize("الشمس", { lang: "ar", improved: true }), "ʔaʃʃˈams");
  assert.equal((await uccharan.normalize("25", { lang: "ar" })).text, "خمسة وعشرون");
});

test("Korean: the reference's readings, the standard pronunciation, numbers by their counter", async () => {
  assert.ok(uccharan.LANGUAGES.includes("ko"));
  assert.equal(await uccharan.phonemize("한국어 발음", { lang: "ko" }), "hˈɐnquqˌʌ pɐɾˈɯm");
  assert.equal(await uccharan.phonemize("나는 학교에", { lang: "korean" }), "nˈɐnɯnhˈɐqk-joˌe");
  assert.equal(await uccharan.phonemize("신라 국물 같이", { lang: "ko", improved: true }), "ɕilla kuŋmul katɕʰi");
  assert.equal((await uccharan.normalize("사과 3개", { lang: "ko" })).text, "사과 세개");
  assert.equal((await uccharan.normalize("10:30", { lang: "ko" })).text, "열시 삼십분");
  assert.equal(await uccharan.phonemize("大韓民國", { lang: "ko", improved: true }), "tɛhanminɡuk");
});

test("Mandarin: segmentation, polyphones, tone sandhi, numbers", async () => {
  assert.ok(uccharan.LANGUAGES.includes("cmn"));
  assert.equal(await uccharan.phonemize("你好，世界！", { lang: "zh" }), "ni2χˈɑu2, s.ˈi.5 tɕˈiɛ5!");
  assert.equal(await uccharan.phonemize("你好", { lang: "cmn", improved: true }), "ni˧˥xau˨˩˦");
  assert.equal((await uccharan.normalize("我有2个苹果。", { lang: "cmn" })).text, "我有两个苹果。");
});

test("Cantonese: Jyutping readings, changed tones, numbers", async () => {
  assert.ok(uccharan.LANGUAGES.includes("yue"));
  assert.equal(await uccharan.phonemize("你好，香港！", { lang: "zh-hk" }), "nˈei5 hˈou2, hˈoenɡ1 ɡˈonɡ2!");
  assert.equal(await uccharan.phonemize("廣東話", { lang: "yue", improved: true }), "kʷɔːŋ˧˥tʊŋ˥waː˧˥");
  assert.equal((await uccharan.normalize("我有2個蘋果，HK$12.50。", { lang: "yue" })).text, "我有兩個蘋果，十二港元五角。");
});

test("Kashmiri: Perso-Arabic and Devanagari, one reading in both modes", async () => {
  assert.ok(uccharan.LANGUAGES.includes("ks"));
  assert.equal(await uccharan.phonemize("کٲشُر زَبان", { lang: "ks" }), await uccharan.phonemize("کٲشُر زَبان", { lang: "kashmiri", improved: true }));
  assert.equal(await uccharan.phonemize("کٲشُر", { lang: "ks" }), "kˈəːʃur");
  assert.equal(await uccharan.phonemize("कॉशुर", { lang: "ks" }), "kˈəːʃur");
  assert.equal((await uccharan.normalize("25", { lang: "ks" })).text, "پٕنٛژٕہ");
  assert.equal((await uccharan.normalize("कॉशुर 25", { lang: "ks" })).text, "कॉशुर पॖंच़ॖह");
  assert.equal((await uccharan.transliterate("koshur chhu akh zabaan", { lang: "ks" })).text, "کٲشُر چھُ اَکھ زَبان");
});

test("Greek: letter rules and Greek number words", async () => {
  assert.ok(uccharan.LANGUAGES.includes("el"));
  assert.equal(await uccharan.phonemize("Η Αθήνα είναι η πρωτεύουσα της Ελλάδας.", { lang: "el" }), "i aθˈina ˌine i protˈevusˌa tis elˈaðas.");
  assert.equal(await uccharan.phonemize("γυναίκα και παιδιά", { lang: "el", improved: true }), "ʝinˈeka ce peðʝˈa");
  assert.equal((await uccharan.normalize("3.500 €", { lang: "el" })).text, "τρεις χιλιάδες πεντακόσια ευρώ");
});

test("Persian: the reference's reading, and short vowels, ezafe and stress in improved mode", async () => {
  assert.ok(uccharan.LANGUAGES.includes("fa"));
  assert.equal(await uccharan.phonemize("سلام", { lang: "fa" }), "salˈɑm");
  assert.equal(await uccharan.phonemize("كتاب", { lang: "farsi" }), await uccharan.phonemize("کتاب", { lang: "fa" }));
  assert.equal(await uccharan.phonemize("کتاب من", { lang: "fa", improved: true }), "ketˈɑbe mˈan");
  assert.equal((await uccharan.normalize("۲۵", { lang: "fa" })).text, "بیست و پنج");
  assert.equal((await uccharan.normalize("۱۴۰۲/۰۵/۱۲", { lang: "fa" })).text, "دوازدهم مرداد هزار و چهارصد و دو");
});

test("Indonesian: reference e in compatible mode, e list in improved mode, rupiah and ke- ordinals", async () => {
  assert.ok(uccharan.LANGUAGES.includes("id"));
  assert.equal(await uccharan.phonemize("dengan", { lang: "id" }), "dˈɛŋan");
  assert.equal(await uccharan.phonemize("dengan meja", { lang: "indonesian", improved: true }), "dəŋˈan mˈedʒa");
  assert.equal((await uccharan.normalize("Harganya Rp 15.000,-.", { lang: "id" })).text, "Harganya lima belas ribu rupiah.");
  assert.equal((await uccharan.normalize("abad ke-21", { lang: "id" })).text, "abad kedua puluh satu");
});

test("Malay: final a as ə, the decimal point, ringgit and sen", async () => {
  assert.ok(uccharan.LANGUAGES.includes("ms"));
  assert.equal(await uccharan.phonemize("saya", { lang: "ms" }), "sˈajə");
  assert.equal(await uccharan.phonemize("besar kecil", { lang: "malay", improved: true }), "bəsˈar kətʃˈel");
  assert.equal((await uccharan.normalize("RM12.50", { lang: "ms" })).text, "dua belas ringgit lima puluh sen");
  assert.equal((await uccharan.normalize("2,400", { lang: "ms" })).text, "dua ribu empat ratus");
});

test("Russian: stress list and rules, both modes, normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("ru"));
  assert.equal(await uccharan.phonemize("молоко", { lang: "ru" }), "mʌɭʌkˈo");
  assert.equal(await uccharan.phonemize("молоко", { lang: "russian", improved: true }), "məɫɐkˈo");
  assert.equal((await uccharan.normalize("21 ₽", { lang: "ru" })).text, "двадцать один рубль");
  assert.equal((await uccharan.normalize("т.е. всё", { lang: "ru" })).text, "то есть всё");
});

test("Swahili: syllabic m, Swahili time, shillings before the amount", async () => {
  assert.ok(uccharan.LANGUAGES.includes("sw"));
  assert.equal(await uccharan.phonemize("mtu", { lang: "sw" }), "ˈm̩tu");
  assert.equal(await uccharan.phonemize("mtoto", { lang: "swahili", improved: true }), "m̩tˈoto");
  assert.equal((await uccharan.normalize("9:30", { lang: "sw" })).text, "saa tatu na nusu");
  assert.equal((await uccharan.normalize("KSh 1,500", { lang: "sw" })).text, "shilingi elfu moja mia tano");
});

test("Vietnamese: tones, Northern and Southern number words", async () => {
  assert.ok(uccharan.LANGUAGES.includes("vi"));
  assert.equal(await uccharan.phonemize("Tiếng Việt có sáu thanh điệu.", { lang: "vi" }), "t̪ˈiɛɜŋ vˈiɛ6t̪ kˈɔɜ sˈaɜw tˈe-ɲ ɗˈiɛ6w.");
  assert.equal((await uccharan.normalize("Tôi có 21 cuốn sách.", { lang: "vi" })).text, "Tôi có hai mươi mốt cuốn sách.");
  assert.equal((await uccharan.normalize("105", { lang: "vi-vn-x-south" })).text, "một trăm lẻ năm");
});

test("Ukrainian: both modes and the normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("uk"));
  assert.equal(await uccharan.phonemize("молоко", { lang: "uk" }), "molˈoko");
  assert.equal(await uccharan.phonemize("молоко", { lang: "ukrainian", improved: true }), "mɔlɔkˈɔ");
  assert.equal((await uccharan.normalize("21 ₴", { lang: "uk" })).text, "двадцять одна гривня");
});

test("Tagalog: stress list, glottal stop, linker, Spanish-derived money and time", async () => {
  assert.ok(uccharan.LANGUAGES.includes("tl"));
  assert.equal(await uccharan.phonemize("hindi", { lang: "tl" }), "hindˈiʔ");
  assert.equal(await uccharan.phonemize("mag-aral", { lang: "filipino", improved: true }), "maɡʔˈaɾal");
  assert.equal((await uccharan.normalize("May 3 aso.", { lang: "tl" })).text, "May tatlong aso.");
  assert.equal((await uccharan.normalize("₱50", { lang: "tl" })).text, "singkuwenta pesos");
  assert.equal((await uccharan.normalize("3:30", { lang: "tl" })).text, "alas tres y medya");
});

test("Thai: segmentation from the th pack, tone rules, numbers in Thai words", async () => {
  assert.ok(uccharan.LANGUAGES.includes("th"));
  assert.equal(await uccharan.phonemize("ขนม", { lang: "th" }), "kʰa˨˩nˈom˩˩˦");
  assert.equal(await uccharan.phonemize("ภาษาไทย", { lang: "thai", improved: true }), "pʰaː˧sˈaː˩˩˦ tʰˈaj˧");
  assert.equal((await uccharan.normalize("฿12.50", { lang: "th" })).text, "สิบสองบาทห้าสิบสตางค์");
  assert.equal((await uccharan.normalize("14:30", { lang: "th" })).text, "สิบสี่นาฬิกาสามสิบนาที");
});

test("Japanese: the dictionary pack, counters, the Kokoro profile", async () => {
  // The dictionary (8 MB, BSD-3-Clause) is not in the npm package: pass its bytes, or serve it as data/ja.ucd.
  const { readFile } = await import("node:fs/promises");
  await uccharan.loadLanguage("ja", await readFile(new URL("../../../data/packs/ja.ucd", import.meta.url)));
  assert.ok(uccharan.LANGUAGES.includes("ja"));
  assert.equal(await uccharan.phonemize("私は学生です。", { lang: "ja" }), "wˌätäɕˈiwä ɡˌäkɯᵝse̞e̞dˈe̞sɯᵝ.");
  assert.equal(await uccharan.phonemize("3本", { lang: "ja", improved: true }), "samboɴ");
  assert.equal(await uccharan.phonemize("私は学生です。", { lang: "ja", profile: "kokoro" }), "βataɕi βa ɡakɯseː desɨ.");
  assert.equal((await uccharan.normalize("3月1日に6本", { lang: "ja" })).text, "さんがつついたちにろっぽん");
});

test("Latvian: palatals, ordinals in their case, euro after the amount", async () => {
  assert.ok(uccharan.LANGUAGES.includes("lv"));
  assert.equal(await uccharan.phonemize("ķēniņš", { lang: "lv" }), "cˈeːniɲʃ");
  assert.equal(await uccharan.phonemize("gandrīz", { lang: "latvian", improved: true }), "ɡˈandriːz");
  assert.equal((await uccharan.normalize("1998. gadā", { lang: "lv" })).text, "tūkstoš deviņsimt deviņdesmit astotajā gadā");
  assert.equal((await uccharan.normalize("5 €", { lang: "lv" })).text, "pieci eiro");
});

test("Serbian: both alphabets, both modes and the normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("sr"));
  assert.equal(await uccharan.phonemize("Добар дан", { lang: "sr" }), "dˈobɑr dˈan");
  assert.equal(await uccharan.phonemize("Србија", { lang: "sr-Latn", improved: true }), "sˈr̩bija");
  assert.equal((await uccharan.normalize("Имам 5 €.", { lang: "sr" })).text, "Имам пет евра.");
});

test("Croatian: both modes and the normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("hr"));
  assert.equal(await uccharan.phonemize("pravi", { lang: "hr" }), "pɾˈavɪ");
  assert.equal(await uccharan.phonemize("ljepota", { lang: "croatian", improved: true }), "ʎepˈota");
  assert.equal((await uccharan.normalize("2 kn", { lang: "hr" })).text, "dvije kune");
});

test("Bosnian: both alphabets and the normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("bs"));
  assert.equal(await uccharan.phonemize("Добар дан", { lang: "bs" }), "dˈobɑr dˈan");
  assert.equal(await uccharan.phonemize("ljepota", { lang: "bosnian", improved: true }), "ʎepˈota");
  assert.equal((await uccharan.normalize("Имам 5 KM.", { lang: "bs" })).text, "Имам пет марака.");
});

test("Georgian: Mkhedruli, ejectives in improved mode, vigesimal numbers", async () => {
  assert.ok(uccharan.LANGUAGES.includes("ka"));
  assert.equal(await uccharan.phonemize("წყალი", { lang: "ka" }), "tsqˈali");
  assert.equal(await uccharan.phonemize("წყალი", { lang: "georgian", improved: true }), "tsʼqʼˈali");
  assert.equal((await uccharan.normalize("21", { lang: "ka" })).text, "ოცდაერთი");
  assert.equal((await uccharan.normalize("მე-5 კლასი", { lang: "ka" })).text, "მეხუთე კლასი");
});

test("Lithuanian: palatalisation, listed stress, scale words in the count's form", async () => {
  assert.ok(uccharan.LANGUAGES.includes("lt"));
  assert.equal(await uccharan.phonemize("žmonių", { lang: "lt" }), "ʒmˈoːnʲʲuː");
  assert.equal(await uccharan.phonemize("vanduo", { lang: "lithuanian", improved: true }), "vandˈuo");
  assert.equal((await uccharan.normalize("15000", { lang: "lt" })).text, "penkiolika tūkstančių");
  assert.equal((await uccharan.normalize("21 €", { lang: "lt" })).text, "dvidešimt vienas euras");
});

test("Slovak: both modes and the normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("sk"));
  assert.equal(await uccharan.phonemize("dievča", { lang: "sk" }), "dʲiˈewtʃa");
  assert.equal(await uccharan.phonemize("kôň", { lang: "slovak", improved: true }), "kˈu̯oɲ");
  assert.equal((await uccharan.normalize("3 €", { lang: "sk" })).text, "tri eurá");
});

test("Kazakh: the voice's letters, harmony in improved mode, case endings after digits", async () => {
  assert.ok(uccharan.LANGUAGES.includes("kk"));
  assert.equal(await uccharan.phonemize("машина", { lang: "kk" }), "mˈɑʃəjnɑ");
  assert.equal(await uccharan.phonemize("оқу", { lang: "kazakh", improved: true }), "woqˈʊw");
  assert.equal((await uccharan.normalize("5-ке", { lang: "kk" })).text, "беске");
  assert.equal((await uccharan.normalize("5-ші", { lang: "kk" })).text, "бесінші");
});

test("Slovenian: both modes and the normaliser", async () => {
  assert.ok(uccharan.LANGUAGES.includes("sl"));
  assert.equal(await uccharan.phonemize("volk", { lang: "sl" }), "ʋˈoːwk");
  assert.equal(await uccharan.phonemize("otrok", { lang: "slovenian", improved: true }), "ɔtrˈɔːk");
  assert.equal((await uccharan.normalize("2 €", { lang: "sl" })).text, "dva evra");
});

test("Estonian: quantity marks, ordinals in their case, euro after the amount", async () => {
  assert.ok(uccharan.LANGUAGES.includes("et"));
  assert.equal(await uccharan.phonemize("saab", { lang: "et" }), "sˈaaːb");
  assert.equal(await uccharan.phonemize("kool", { lang: "estonian", improved: true }), "kˈoːːl");
  assert.equal((await uccharan.normalize("2024. aastal", { lang: "et" })).text, "kahe tuhande kahekümne neljandal aastal");
  assert.equal((await uccharan.normalize("5 €", { lang: "et" })).text, "viis eurot");
});

test("Welsh: digraphs, y and w as vowels, decimal numbers with their mutations", async () => {
  assert.ok(uccharan.LANGUAGES.includes("cy"));
  assert.equal(await uccharan.phonemize("mynydd", { lang: "cy" }), "mˈʌnøð");
  assert.equal(await uccharan.phonemize("rhif", { lang: "welsh", improved: true }), "r̥ˈiːv");
  assert.equal((await uccharan.normalize("300", { lang: "cy" })).text, "tri chant");
  assert.equal((await uccharan.normalize("2000", { lang: "cy" })).text, "dwy fil");
});

test("Icelandic: preaspiration, voiceless sonorants, og before the last number word", async () => {
  assert.ok(uccharan.LANGUAGES.includes("is"));
  assert.equal(await uccharan.phonemize("ekki", { lang: "is" }), "ˈɛhɟɪ");
  assert.equal(await uccharan.phonemize("til", { lang: "icelandic", improved: true }), "tˈɪːl̥");
  assert.equal((await uccharan.normalize("101", { lang: "is" })).text, "eitt hundrað og einn");
  assert.equal((await uccharan.normalize("21 €", { lang: "is" })).text, "tuttugu og ein evra");
});

test("Luxembourgish: the voice's notation, numbers with the n-rule inside them", async () => {
  assert.ok(uccharan.LANGUAGES.includes("lb"));
  assert.equal(await uccharan.phonemize("Haus", { lang: "lb" }), "hˈæːʊs");
  assert.equal(await uccharan.phonemize("Buch", { lang: "luxembourgish", improved: true }), "bˈuχ");
  assert.equal((await uccharan.normalize("45", { lang: "lb" })).text, "fënnefavéierzeg");
});

test("Kokoro profile: each language as the front end its voices were trained on writes it", async () => {
  const k = (text, lang) => uccharan.phonemize(text, { lang, profile: "kokoro" });
  assert.equal(await k("Ciao, questa pizza è buonissima, grazie ragazzi.", "it"), "ʧˈao, kwˌesta pˈiʦːa e bʊonˈiSima, ɡrˈaʦje raɡˈaʦːɪ.");
  assert.equal(await k("Olá, tudo bem? Não sei, mas acho que sim.", "pt-br"), "olˈa, tˈudʊ bˈAŋ? nˌɐ\u0303ʊ\u0303 sˈA, maz ˈaʃʊ ky sˈiŋ.");
  assert.equal(await k("¡Hola, mundo! El niño llegó (muchas gracias).", "es"), "ˈola, mˈundo! el nˈiɲo ʎeɣˈo (mˈuʧas ɣɾˈaθjas).");
  assert.equal(await k("你好，我是中国人。", "zh"), "ni↓xau↓, wo↓ ʂɨ↘ ꭧʊ→ŋkwo↗ ɻə↗n.");
  assert.equal(await k("我的朋友有一些东西。", "cmn"), "wo↓ tɤ pʰə↗ŋjou↓ jou↓ i→ɕje→ tʊ→ŋɕi→.");
  // Latin words inside Mandarin: the Kokoro English data is fetched for them.
  assert.equal(await k("我用Windows。", "cmn"), "wo↓ jʊ↘ŋ wˈɪndOz.");
  const ids = uccharan.kokoroIds(await k("你好", "cmn"));
  assert.equal(ids.length, 9);
});

test("Bengali improved mode reads words as spoken", async () => {
  assert.equal(await uccharan.phonemize("আপনি কেমন আছেন?", { lang: "bn", improved: true }), "ˌapni kˈæmon ˈatʃʰen?");
});

test("Vietnamese tones as numbers", async () => {
  const ipa = await uccharan.phonemize("mạ mã", { lang: "vi", improved: true });
  assert.equal(uccharan.toneNumbers(ipa), "mˈaː6 mˈaː4");
  assert.equal(uccharan.toneNumbers(ipa, { place: "vowel" }), "m6aː m4aː");
  assert.throws(() => uccharan.toneNumbers(ipa, { place: "start" }));
});

test("amounts before a scale word", async () => {
  assert.equal((await uccharan.normalize("$2 million", { lang: "en-us" })).text, "two million dollars");
  assert.equal(nfd((await uccharan.normalize("₹5 करोड़", { lang: "hi" })).text), nfd("पांच करोड़ रुपये"));
  assert.notEqual(await uccharan.phonemize("1,2,3", { lang: "fr" }), "");
});
