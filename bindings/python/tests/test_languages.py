"""The data-driven Indic languages need no pack and route Latin words to English."""

import pytest

import uccharan


def test_indic_languages():
    assert uccharan.phonemize("কমলা", lang="bn") == uccharan.phonemize("কমলা", lang="bn-bd")
    assert uccharan.phonemize("मराठी", lang="mr").startswith("məɾ")
    assert "bn" in uccharan.LANGUAGES and "te" in uccharan.LANGUAGES
    ids = uccharan.phonemize("తెలుగు", lang="te", profile="sherpa-onnx")
    assert ids and ids[0]


def test_dogri():
    # Compatible mode is the Hindi reading; improved mode reads Dogri tone.
    assert "doi" in uccharan.LANGUAGES
    assert uccharan.phonemize("घर", lang="doi") == uccharan.phonemize("घर", lang="hi")
    assert uccharan.phonemize("घर", lang="dogri", improved=True) == "kˈʌ̀ɾ"
    assert uccharan.phonemize("ज्हार", lang="doi", improved=True) == "ɟˈàːɾ"
    assert uccharan.normalize("25", "doi", improved=True).text == "पंजी"
    assert uccharan.transliterate("tusen kiyan ho", "doi").text == "तुसें कि’यां हो"


def test_bodo():
    # Compatible mode is the Hindi reading; improved mode reads Bodo (ो = ɯ,
    # the apostrophe = the inherent vowel ɔ).
    assert "brx" in uccharan.LANGUAGES
    assert uccharan.phonemize("बोलो", lang="brx") == uccharan.phonemize("बोलो", lang="hi")
    assert uccharan.phonemize("बोलो", lang="bodo", improved=True) == "bˈɯlɯ"
    assert uccharan.phonemize("बर’", lang="brx", improved=True) == "bˈɔrɔ"
    assert uccharan.normalize("25", "brx", improved=True).text == "नैजिबा"
    assert uccharan.transliterate("ang boro raw bungw", "brx").text == "आं बर’ राव बुङो"


def test_santali():
    # Ol Chiki: espeak-ng cannot read it, so both modes give the Santali
    # reading (ᱹ = ə, the glottal letters checked at the end of a word, stress
    # on the second syllable).
    assert "sat" in uccharan.LANGUAGES
    assert uccharan.phonemize("ᱯᱟᱹᱨᱥᱤ", lang="sat") == uccharan.phonemize("ᱯᱟᱹᱨᱥᱤ", lang="santali", improved=True)
    assert uccharan.phonemize("ᱯᱟᱹᱨᱥᱤ", lang="sat") == "pərsˈi"
    assert uccharan.phonemize("ᱢᱤᱫ", lang="sat") == "mˈit̚ʔ"
    assert uccharan.normalize("25", "sat").text == "ᱵᱟᱨ ᱜᱮᱞ ᱢᱚᱬᱮ"
    assert uccharan.transliterate("johar inj disom do santali kana", "sat").text == "ᱡᱚᱦᱟᱨ ᱤᱧ ᱫᱤᱥᱚᱢ ᱫᱚ ᱥᱟᱱᱛᱟᱲᱤ ᱠᱟᱱᱟ"


def test_manipuri():
    # Meetei Mayek: espeak-ng cannot read it, so both modes give the Meitei
    # reading; Bengali-script Meitei is read as the Meetei Mayek it spells.
    assert "mni" in uccharan.LANGUAGES
    assert uccharan.phonemize("ꯃꯤꯇꯩꯂꯣꯟ", lang="mni") == uccharan.phonemize("ꯃꯤꯇꯩꯂꯣꯟ", lang="manipuri", improved=True)
    assert uccharan.phonemize("ꯃꯤꯇꯩꯂꯣꯟ", lang="mni") == "miteilon"
    assert uccharan.phonemize("মৈতৈলোন", lang="mni") == "meiteilon"
    assert uccharan.normalize("25", "mni").text == "ꯀꯨꯟꯃꯉꯥ"
    assert uccharan.normalize("অমা 25", "mni").text == "অমা কুন্মঙা"
    assert uccharan.transliterate("eina nangbu nungsi", "mni").text == "ꯑꯩꯅꯥ ꯅꯪꯕꯨ ꯅꯨꯡꯁꯤ"


def test_hebrew():
    # Pointed text is read as written; unpointed text gets its vowels from the
    # frequent-word list and rules (or from a diac-he model pack, if one is loaded).
    assert "he" in uccharan.LANGUAGES
    assert uccharan.phonemize("שָׁלוֹם", lang="he") == "ʃˈalom"
    assert uccharan.phonemize("שלום", lang="hebrew", improved=True) == "ʃalˈom"
    assert uccharan.phonemize("סֵפֶר", lang="he", improved=True) == "sˈefeʁ"
    assert uccharan.normalize("25", "he").text == "עשרים וחמש"
    assert uccharan.normalize("קניתי 3 ספרים ב-50 ₪", "he").text == "קניתי שלושה ספרים בחמישים שקלים"


def test_arabic():
    # Marked text is read as written; unmarked text gets its vowels from the
    # rule layer (or from a diac-ar model pack, if one is loaded).
    assert "ar" in uccharan.LANGUAGES
    assert uccharan.phonemize("كَتَبَ الْوَلَدُ", lang="ar") == "katˌaba alwˈaladˌu"
    assert uccharan.phonemize("الشمس", lang="ar", improved=True) == "ʔaʃʃˈams"
    assert uccharan.phonemize("مَدْرَسَةٌ", lang="arabic", improved=True) == "mˈadrasa"
    assert uccharan.normalize("25", "ar").text == "خمسة وعشرون"
    assert uccharan.normalize("اشتريت 3 سيارات بـ 50 ر.س", "ar").text == "اشتريت ثلاث سيارات بـ خمسون ريالا سعوديا"


def test_kashmiri():
    # Perso-Arabic (the official orthography): espeak-ng has no Kashmiri
    # voice, so both modes give the Kashmiri reading; Devanagari Kashmiri is
    # read as the Perso-Arabic word it spells.
    assert "ks" in uccharan.LANGUAGES
    assert uccharan.phonemize("کٲشُر زَبان", lang="ks") == uccharan.phonemize("کٲشُر زَبان", lang="kashmiri", improved=True)
    assert uccharan.phonemize("کٲشُر", lang="ks") == "kˈəːʃur"
    assert uccharan.phonemize("कॉशुर", lang="ks") == "kˈəːʃur"
    assert uccharan.normalize("25", "ks").text == "پٕنٛژٕہ"
    assert uccharan.normalize("कॉशुर 25", "ks").text == "कॉशुर पॖंच़ॖह"
    assert uccharan.transliterate("koshur chhu akh zabaan", "ks").text == "کٲشُر چھُ اَکھ زَبان"


def test_greek():
    # Greek: letter rules (espeak-ng voice "el"), Greek number words.
    assert "el" in uccharan.LANGUAGES
    assert uccharan.phonemize("Η Αθήνα είναι η πρωτεύουσα της Ελλάδας.", lang="el") == "i aθˈina ˌine i protˈevusˌa tis elˈaðas."
    assert uccharan.phonemize("γυναίκα", lang="greek") == "jinˈeka"
    assert uccharan.phonemize("γυναίκα και παιδιά", lang="el", improved=True) == "ʝinˈeka ce peðʝˈa"
    assert uccharan.normalize("3.500 €", "el").text == "τρεις χιλιάδες πεντακόσια ευρώ"
    assert uccharan.normalize("π.χ. 15/08/2025", "el").text == "για παράδειγμα δεκαπέντε Αυγούστου δύο χιλιάδες είκοσι πέντε"


def test_persian():
    # Compatible mode follows the reference voice (espeak-ng fa, which the
    # Piper fa_IR voices were trained with); improved mode reads short
    # vowels from the vowelled word list, adds the ezafe and puts the stress
    # where Persian has it.
    assert "fa" in uccharan.LANGUAGES
    assert uccharan.phonemize("سلام", lang="fa") == "salˈɑm"
    assert uccharan.phonemize("كتاب", lang="farsi") == uccharan.phonemize("کتاب", lang="fa")
    assert uccharan.phonemize("کتاب من", lang="fa", improved=True) == "ketˈɑbe mˈan"
    assert uccharan.phonemize("می‌روم", lang="fa", improved=True) == "mˈiravam"
    assert uccharan.normalize("۲۵", "fa").text == "بیست و پنج"
    assert uccharan.normalize("۱۴۰۲/۰۵/۱۲", "fa").text == "دوازدهم مرداد هزار و چهارصد و دو"


def test_indonesian():
    # Compatible mode follows the reference voice (a stressed e is ɛ);
    # improved mode reads e as ə unless the word list has é.
    assert "id" in uccharan.LANGUAGES
    assert uccharan.phonemize("dengan", lang="id") == "dˈɛŋan"
    assert uccharan.phonemize("dengan meja", lang="indonesian", improved=True) == "dəŋˈan mˈedʒa"
    assert uccharan.normalize("Harganya Rp 15.000,-.", "id").text == "Harganya lima belas ribu rupiah."
    assert uccharan.normalize("abad ke-21", "id").text == "abad kedua puluh satu"


def test_malay():
    # Final a as ə, i and u lowered in a closed last syllable, ringgit and sen.
    assert "ms" in uccharan.LANGUAGES
    assert uccharan.phonemize("saya", lang="ms") == "sˈajə"
    assert uccharan.phonemize("besar kecil", lang="malay", improved=True) == "bəsˈar kətʃˈel"
    assert uccharan.normalize("RM12.50", "ms").text == "dua belas ringgit lima puluh sen"
    assert uccharan.normalize("2,400", "ms").text == "dua ribu empat ratus"


def test_russian():
    # Stress from the built-in list of frequent words and the stress rules;
    # compatible mode in the reference voice's symbols, improved mode in IPA.
    assert "ru" in uccharan.LANGUAGES
    assert uccharan.phonemize("молоко", lang="ru") == "mʌɭʌkˈo"
    assert uccharan.phonemize("молоко", lang="russian", improved=True) == "məɫɐkˈo"
    assert uccharan.phonemize("ещё", lang="ru-RU") == "jɪɕˈɵ"
    assert uccharan.normalize("21 ₽", "ru").text == "двадцать один рубль"
    assert uccharan.normalize("5 мая 2024 года", "ru").text == "пятое мая две тысячи двадцать четвертого года"
    assert uccharan.normalize("т.е. всё", "ru").text == "то есть всё"


def test_swahili():
    # Penultimate stress, syllabic m, Swahili time, shillings before the amount.
    assert "sw" in uccharan.LANGUAGES
    assert uccharan.phonemize("mtu", lang="sw") == "ˈm̩tu"
    assert uccharan.phonemize("mtoto", lang="swahili", improved=True) == "m̩tˈoto"
    assert uccharan.normalize("9:30", "sw").text == "saa tatu na nusu"
    assert uccharan.normalize("KSh 1,500", "sw").text == "shilingi elfu moja mia tano"


def test_vietnamese():
    # Vietnamese: tones after the nucleus as the espeak-ng voice "vi" writes
    # them; Northern number words in improved and normalise-only mode.
    assert "vi" in uccharan.LANGUAGES and "vi-vn-x-south" in uccharan.LANGUAGES
    assert uccharan.phonemize("Tiếng Việt có sáu thanh điệu.", lang="vi") == "t̪ˈiɛɜŋ vˈiɛ6t̪ kˈɔɜ sˈaɜw tˈe-ɲ ɗˈiɛ6w."
    assert uccharan.phonemize("người", lang="vietnamese", improved=True) == "ŋˈɨə˨˩j"
    assert uccharan.normalize("Tôi có 21 cuốn sách.", "vi").text == "Tôi có hai mươi mốt cuốn sách."
    assert uccharan.normalize("105", "vi-vn-x-south").text == "một trăm lẻ năm"


def test_ukrainian():
    # Compatible mode in the reference voice's symbols and its default
    # stress; improved mode with the stress list and Ukrainian phonology.
    assert "uk" in uccharan.LANGUAGES
    assert uccharan.phonemize("молоко", lang="uk") == "molˈoko"
    assert uccharan.phonemize("молоко", lang="ukrainian", improved=True) == "mɔlɔkˈɔ"
    assert uccharan.phonemize("життя", lang="uk-UA", improved=True) == "ʒɪtʲːˈa"
    assert uccharan.normalize("21 ₴", "uk").text == "двадцять одна гривня"
    assert uccharan.normalize("5 травня 2024 року", "uk").text == "пʼяте травня дві тисячі двадцять четвертого року"


def test_korean():
    # The reference's readings in compatible mode, the standard pronunciation
    # in improved mode, and numbers by their counter.
    assert "ko" in uccharan.LANGUAGES
    assert uccharan.phonemize("한국어 발음", lang="ko") == "hˈɐnquqˌʌ pɐɾˈɯm"
    assert uccharan.phonemize("나는 학교에", lang="korean") == "nˈɐnɯnhˈɐqk-joˌe"
    assert uccharan.phonemize("신라 국물 같이", lang="ko", improved=True) == "ɕilla kuŋmul katɕʰi"
    assert uccharan.normalize("사과 3개", "ko").text == "사과 세개"
    assert uccharan.normalize("2024.3.1", "ko").text == "이천이십사년 삼월 일일"
    assert uccharan.normalize("10:30", "ko").text == "열시 삼십분"


def test_mandarin() -> None:
    assert "cmn" in uccharan.LANGUAGES
    assert uccharan.phonemize("你好，世界！", lang="zh") == "ni2χˈɑu2, s.ˈi.5 tɕˈiɛ5!"
    assert uccharan.phonemize("你好", lang="cmn", improved=True) == "ni˧˥xau˨˩˦"
    assert uccharan.normalize("我有2个苹果。", "cmn").text == "我有两个苹果。"


def test_tagalog():
    # Stress and glottal stop from the word list, linker, Spanish-derived
    # numbers for money and time.
    assert "tl" in uccharan.LANGUAGES
    assert uccharan.phonemize("hindi", lang="tl") == "hindˈiʔ"
    assert uccharan.phonemize("mag-aral", lang="filipino", improved=True) == "maɡʔˈaɾal"
    assert uccharan.normalize("May 3 aso.", "tl").text == "May tatlong aso."
    assert uccharan.normalize("₱50", "tl").text == "singkuwenta pesos"
    assert uccharan.normalize("3:30", "tl").text == "alas tres y medya"


def test_maithili_final_short_vowels():
    # A final short i or u is said before its consonant in improved mode;
    # compatible mode keeps the reading of the letters.
    assert uccharan.phonemize("अछि", lang="mai", improved=True) == "ʌicʰ"
    assert uccharan.phonemize("राति", lang="mai", improved=True) == "ɾˈaːit"
    assert uccharan.phonemize("संस्कृति", lang="mai", improved=True).endswith("ɪ")
    assert uccharan.phonemize("अछि", lang="mai") == "ˈʌcʰɪ"


def test_thai():
    # Segmentation, the tone rules, numbers in Thai words.
    assert "th" in uccharan.LANGUAGES
    assert uccharan.phonemize("ขนม", lang="th") == "kʰa˨˩nˈom˩˩˦"
    assert uccharan.phonemize("ภาษาไทย", lang="thai", improved=True) == "pʰaː˧sˈaː˩˩˦ tʰˈaj˧"
    assert uccharan.normalize("฿12.50", "th").text == "สิบสองบาทห้าสิบสตางค์"
    assert uccharan.normalize("14:30", "th").text == "สิบสี่นาฬิกาสามสิบนาที"

def test_japanese():
    # Words and readings from the ja dictionary pack (fetched like a word
    # table); the reference voice's symbols, broad IPA with the accent
    # nucleus, misaki's symbols for Kokoro; numbers with their counters.
    assert "ja" in uccharan.LANGUAGES
    assert uccharan.phonemize("私は学生です。", lang="ja") == "wˌätäɕˈiwä ɡˌäkɯᵝse̞e̞dˈe̞sɯᵝ."
    assert uccharan.phonemize("3本", lang="jpn", improved=True) == "samboɴ"
    assert uccharan.phonemize("私は学生です。", lang="ja", profile="kokoro") == "βataɕi βa ɡakɯseː desɨ."
    assert uccharan.normalize("3月1日に6本", "ja").text == "さんがつついたちにろっぽん"
def test_cantonese() -> None:
    assert "yue" in uccharan.LANGUAGES
    assert uccharan.phonemize("你好，香港！", lang="zh-hk") == "nˈei5 hˈou2, hˈoenɡ1 ɡˈonɡ2!"
    assert uccharan.phonemize("廣東話", lang="yue", improved=True) == "kʷɔːŋ˧˥tʊŋ˥waː˧˥"
    assert uccharan.normalize("我有2個蘋果，HK$12.50。", "yue").text == "我有兩個蘋果，十二港元五角。"


def test_latvian():
    # Initial stress, long vowels, palatals, ordinals in their case, euro.
    assert "lv" in uccharan.LANGUAGES
    assert uccharan.phonemize("ķēniņš", lang="lv") == "cˈeːniɲʃ"
    assert uccharan.phonemize("gandrīz", lang="latvian", improved=True) == "ɡˈandriːz"
    assert uccharan.normalize("1998. gadā", "lv").text == "tūkstoš deviņsimt deviņdesmit astotajā gadā"
    assert uccharan.normalize("5 €", "lv").text == "pieci eiro"


def test_serbian():
    # Both alphabets; compatible mode in the reference voice's reduced
    # vowels, improved mode unreduced with syllabic r; the normaliser writes
    # a Cyrillic text's numbers in Cyrillic.
    assert "sr" in uccharan.LANGUAGES
    assert uccharan.phonemize("Добар дан", lang="sr") == "dˈobɑr dˈan"
    assert uccharan.phonemize("Dobar dan", lang="sr-Latn") == "dˈobɑr dˈan"
    assert uccharan.phonemize("Србија", lang="serbian", improved=True) == "sˈr̩bija"
    assert uccharan.normalize("21 KM", "sr").text == "dvadeset jedna marka"
    assert uccharan.normalize("Имам 5 €.", "sr").text == "Имам пет евра."


def test_croatian():
    # The Serbian rules with Croatian's own: ijekavian forms, tisuća, kuna.
    assert "hr" in uccharan.LANGUAGES
    assert uccharan.phonemize("pravi", lang="hr") == "pɾˈavɪ"
    assert uccharan.phonemize("ljepota", lang="croatian", improved=True) == "ʎepˈota"
    assert uccharan.normalize("2 kn", "hr").text == "dvije kune"


def test_bosnian():
    # Serbian's rules in either alphabet, ijekavian, hiljada, the mark.
    assert "bs" in uccharan.LANGUAGES
    assert uccharan.phonemize("Добар дан", lang="bs") == "dˈobɑr dˈan"
    assert uccharan.phonemize("ljepota", lang="bosnian", improved=True) == "ʎepˈota"
    assert uccharan.normalize("Имам 5 KM.", "bs").text == "Имам пет марака."


def test_georgian():
    # Mkhedruli, the reference voice's symbols in compatible mode, ejectives
    # in improved mode, vigesimal numbers.
    assert "ka" in uccharan.LANGUAGES
    assert uccharan.phonemize("წყალი", lang="ka") == "tsqˈali"
    assert uccharan.phonemize("წყალი", lang="georgian", improved=True) == "tsʼqʼˈali"
    assert uccharan.normalize("21", "ka").text == "ოცდაერთი"
    assert uccharan.normalize("მე-5 კლასი", "ka").text == "მეხუთე კლასი"


def test_lithuanian():
    # Palatalisation, ia as e, free stress from the list, the year and day as ordinals.
    assert "lt" in uccharan.LANGUAGES
    assert uccharan.phonemize("žmonių", lang="lt") == "ʒmˈoːnʲʲuː"
    assert uccharan.phonemize("vanduo", lang="lithuanian", improved=True) == "vandˈuo"
    assert uccharan.normalize("15000", "lt").text == "penkiolika tūkstančių"
    assert uccharan.normalize("21 €", "lt").text == "dvidešimt vienas euras"


def test_slovak():
    # Initial stress, ô and ie, the reference voice's w; euro agreement.
    assert "sk" in uccharan.LANGUAGES
    assert uccharan.phonemize("dievča", lang="sk") == "dʲiˈewtʃa"
    assert uccharan.phonemize("kôň", lang="slovak", improved=True) == "kˈu̯oɲ"
    assert uccharan.normalize("3 €", "sk").text == "tri eurá"


def test_kazakh():
    # The reference voice's letters in compatible mode, harmony in improved
    # mode, case endings after digits in their harmonic form.
    assert "kk" in uccharan.LANGUAGES
    assert uccharan.phonemize("машина", lang="kk") == "mˈɑʃəjnɑ"
    assert uccharan.phonemize("оқу", lang="kazakh", improved=True) == "woqˈʊw"
    assert uccharan.normalize("5-ке", "kk").text == "беске"
    assert uccharan.normalize("5-ші", "kk").text == "бесінші"


def test_slovenian():
    # Penultimate stress by default, the list, the dual of the euro.
    assert "sl" in uccharan.LANGUAGES
    assert uccharan.phonemize("volk", lang="sl") == "ʋˈoːwk"
    assert uccharan.phonemize("otrok", lang="slovenian", improved=True) == "ɔtrˈɔːk"
    assert uccharan.normalize("2 €", "sl").text == "dva evra"


def test_estonian():
    # Quantity marks, õ, ordinals in their case, euro after the amount.
    assert "et" in uccharan.LANGUAGES
    assert uccharan.phonemize("saab", lang="et") == "sˈaaːb"
    assert uccharan.phonemize("kool", lang="estonian", improved=True) == "kˈoːːl"
    assert uccharan.normalize("2024. aastal", "et").text == "kahe tuhande kahekümne neljandal aastal"
    assert uccharan.normalize("5 €", "et").text == "viis eurot"


def test_welsh():
    # Digraphs, y and w as vowels, decimal numbers with their mutations.
    assert "cy" in uccharan.LANGUAGES
    assert uccharan.phonemize("mynydd", lang="cy") == "mˈʌnøð"
    assert uccharan.phonemize("rhif", lang="welsh", improved=True) == "r̥ˈiːv"
    assert uccharan.normalize("300", "cy").text == "tri chant"
    assert uccharan.normalize("2000", "cy").text == "dwy fil"


def test_icelandic():
    # Preaspiration, voiceless sonorants, og before the last number word, króna.
    assert "is" in uccharan.LANGUAGES
    assert uccharan.phonemize("ekki", lang="is") == "ˈɛhɟɪ"
    assert uccharan.phonemize("til", lang="icelandic", improved=True) == "tˈɪːl̥"
    assert uccharan.normalize("101", "is").text == "eitt hundrað og einn"
    assert uccharan.normalize("21 €", "is").text == "tuttugu og ein evra"


def test_luxembourgish():
    # The reference voice's notation in compatible mode, numbers as one word
    # with the n-rule inside them.
    assert "lb" in uccharan.LANGUAGES
    assert uccharan.phonemize("Haus", lang="lb") == "hˈæːʊs"
    assert uccharan.phonemize("Buch", lang="luxembourgish", improved=True) == "bˈuχ"
    assert uccharan.normalize("45", "lb").text == "fënnefavéierzeg"


def test_bengali_improved_mode_reads_words_as_spoken():
    assert uccharan.phonemize("আপনি কেমন আছেন?", "bn") == "ˌapɔnˌi kˈemɔn ˈatʃʰen?"
    assert uccharan.phonemize("আপনি কেমন আছেন?", "bn", improved=True) == "ˌapni kˈæmon ˈatʃʰen?"


def test_vietnamese_tone_numbers():
    ipa = uccharan.phonemize("mạ mã", "vi", improved=True)
    assert uccharan.tone_numbers(ipa) == "mˈaː6 mˈaː4"
    assert uccharan.tone_numbers(ipa, place="vowel") == "m6aː m4aː"
    south = uccharan.phonemize("mạ mã", "vi-vn-x-south", improved=True)
    assert uccharan.tone_numbers(south, "vi-vn-x-south") == "mˈaː6 mˈaː3"
    with pytest.raises(ValueError):
        uccharan.tone_numbers(ipa, place="start")


def test_amounts_and_lists():
    assert uccharan.normalize("₹5 करोड़", "hi").text == "पांच करोड़ रुपये"
    assert uccharan.normalize("$2 million", "en-us").text == "two million dollars"
    assert uccharan.normalize("R$ 1.250,00", "pt-br").text == "mil duzentos e cinquenta reais"
    assert uccharan.phonemize("1,2,3", "fr") != ""
    k = uccharan.phonemize("₹1,25,000", "hi", profile="kokoro")
    assert k == uccharan.phonemize("₹1,25,000", "hi")


def test_misaki_drop_in_keeps_numbers_whole():
    from uccharan.compat.misaki import UccharanG2P

    g2p = UccharanG2P(language="it")
    assert g2p("9.000 persone")[0] == uccharan.phonemize("9.000 persone", "it", profile="kokoro")
    assert g2p("uno, due. 3, 4")[0].count(",") == 2


def test_russian_words_with_marked_stress():
    def say(w, improved):
        return uccharan.phonemize(w, "ru", improved=improved)

    for plain, marked in [("конечно", "коне́чно"), ("скучно", "ску́чно"), ("чтобы", "что́бы")]:
        assert say(marked, True) == say(plain, True)
    assert say("что́", False) == "ʃtˈo"
    assert say("за́мок", True) != say("замо́к", True)
