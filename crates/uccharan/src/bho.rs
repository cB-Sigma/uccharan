//! Bhojpuri (`bho`) and Maithili (`mai`) in Devanagari (and Kaithi, see
//! [`crate::kaithi`]).
//!
//! The reference phonemizer has no voice for either language; Bhojpuri and
//! Maithili text given to it is read with the Hindi voice. Compatible mode
//! therefore reproduces that Hindi reading exactly. Improved mode starts from
//! uccharan's improved Hindi reading and applies what the languages' grammars
//! describe differently (Shukla 1981, *Bhojpuri Grammar*; Tiwari 1960, *The
//! Origin and Development of Bhojpuri*; Grierson, *Linguistic Survey of
//! India* V.2, 1903, and *An Introduction to the Maithili Dialect*, 2nd ed.
//! 1909; Jha 1958, *The Formation of the Maithili Language*; Yadav 1996, *A
//! Reference Grammar of Maithili*; Masica 1991):
//!
//! * a vowel letter इ उ after another vowel is a vowel of its own (hiatus),
//!   not the second half of a Hindi-style diphthong: गइल ɡəil, रउआ ɾəuaː;
//! * ऐ औ are the diphthongs əi əu (Hindi ɛː ɔː);
//! * the avagraha ऽ after a word marks a pronounced final short vowel
//!   (imperatives and the 2nd person: चलऽ cələ, देखऽ deːkʰə);
//! * ड़ ढ़ are flaps ɽ ɽʱ;
//! * Maithili says a final short i u written ि ु before the consonant it
//!   is written after (अछि əicʰ; see [`maithili`]) and keeps a word-final
//!   inherent vowel after a conjunct;
//! * श and ष are s in all three languages;
//! * the copula, auxiliaries and pronouns are unstressed;
//! * numbers keep the Hindi reading except for the words that differ.

use crate::hi::Hindi;
use crate::norm::Item;
use crate::{Lang, WordOut};

/// Words without stress in improved mode (copula, auxiliaries, pronouns,
/// postpositions, particles).
const UNSTRESSED_BHO: &[&str] = &[
    "इ",
    "मे",
    "बाटी",
    "बाटीं",
    "बाड़ें",
    "बाड़ऽ",
    "हई",
    "हईं",
    "हउए",
    "हवन",
    "हवें",
    "आ",
    "उ",
    "ऊ",
    "ई",
    "ए",
    "ओ",
    "क",
    "का",
    "कि",
    "की",
    "के",
    "को",
    "खातिर",
    "जे",
    "जौन",
    "त",
    "तऽ",
    "तू",
    "तोहार",
    "न",
    "ना",
    "नू",
    "पर",
    "बा",
    "बाटे",
    "बाड़न",
    "बाड़ी",
    "बाड़ू",
    "बाड़े",
    "बानी",
    "भी",
    "में",
    "रहल",
    "रहे",
    "ले",
    "से",
    "हम",
    "हमार",
    "हवे",
    "ह",
    "हऽ",
    "हउवे",
    "हो",
];

const UNSTRESSED_MAI: &[&str] = &[
    "अइछ",
    "ऐछ",
    "कऽ",
    "कें",
    "छनि",
    "छन्हि",
    "छैथ",
    "तऽ",
    "तें",
    "तेँ",
    "नइ",
    "नै",
    "सऽ",
    "सें",
    "आ",
    "ई",
    "ओ",
    "क",
    "कि",
    "के",
    "केँ",
    "को",
    "छथि",
    "छल",
    "छलाह",
    "छलै",
    "छी",
    "छै",
    "छैक",
    "जे",
    "त",
    "तँ",
    "तोहर",
    "नहि",
    "पर",
    "मे",
    "में",
    "सँ",
    "से",
    "हम",
    "हमर",
    "अछि",
    "एहि",
    "ओहि",
    "भेल",
    "छथिन",
    "अहाँ",
];

/// Number words read differently from Hindi (improved mode).
const NUMBERS_BHO: &[(&str, &str)] = &[
    ("दो", "दू"),
    ("छह", "छव"),
    ("छः", "छव"),
    ("ग्यारह", "एगारह"),
    ("पहला", "पहिला"),
    ("पहली", "पहिला"),
    ("दूसरा", "दूसर"),
    ("दूसरी", "दूसर"),
    ("तीसरा", "तीसर"),
    ("तीसरी", "तीसर"),
    ("चौथा", "चउथा"),
    ("चौथी", "चउथा"),
];

const NUMBERS_MAI: &[(&str, &str)] = &[
    ("दो", "दू"),
    ("छह", "छह"),
    ("ग्यारह", "एगारह"),
    ("पहला", "पहिल"),
    ("पहली", "पहिल"),
    ("दूसरा", "दोसर"),
    ("दूसरी", "दोसर"),
    ("तीसरा", "तेसर"),
    ("तीसरी", "तेसर"),
    ("चौथा", "चारिम"),
    ("चौथी", "चारिम"),
];

fn is_vowel_ipa(c: char) -> bool {
    "aeiouəɐɑɛɪɔʊʌæɜ".contains(c)
}

/// Endings of the Bhojpuri past (-ल-) forms.
const PAST_ENDINGS: &[&str] = &[
    "ल",
    "ला",
    "ली",
    "ले",
    "लें",
    "लीं",
    "लन",
    "लस",
    "लू",
    "लसि",
    "लनि",
    "लऽ",
    "नी",
    "लाह",
    "लक",
    "लथि",
    "लहुँ",
    "लौँ",
    "लौं",
    "लीह",
];

/// The stem of a past form whose stem is a bare CəC syllable pair (रहलन,
/// देखलस, पढ़ला): the inherent vowel before ल is said.
fn past_stem(w: &str) -> Option<&str> {
    // Plural pronouns in -नी.
    if matches!(w, "हमनी" | "तोहनी" | "ओहनी" | "एहनी" | "उहनी" | "इहनी")
    {
        return None;
    }
    for e in PAST_ENDINGS {
        if let Some(stem) = w.strip_suffix(e) {
            let cs: Vec<char> = stem.chars().filter(|&c| c != '़').collect();
            let cons = |c: char| ('क'..='ह').contains(&c);
            // Two or three letters, all consonants or a long vowel sign after the first.
            let sign = |c: char| matches!(c, 'ा' | 'े' | 'ो' | 'ी' | 'ू' | 'ि' | 'ु');
            let ok = match cs.as_slice() {
                [a, b] => cons(*a) && cons(*b),
                [a, v, b] => cons(*a) && (sign(*v) || cons(*v)) && cons(*b),
                [a, v, b, c] => cons(*a) && sign(*v) && cons(*b) && cons(*c),
                _ => false,
            };
            if ok {
                return Some(stem);
            }
        }
    }
    None
}

const UNSTRESSED_MAG: &[&str] = &[
    "आउ",
    "अउ",
    "ई",
    "ऊ",
    "उ",
    "इ",
    "के",
    "कि",
    "जे",
    "ला",
    "लगी",
    "लेल",
    "पर",
    "मे",
    "में",
    "से",
    "हइ",
    "हई",
    "हय",
    "हकई",
    "हकइ",
    "हकय",
    "हका",
    "हके",
    "हको",
    "हथ",
    "हम",
    "हल",
    "हलइ",
    "हलई",
    "हलय",
    "हियो",
    "हे",
    "हो",
];

const NUMBERS_MAG: &[(&str, &str)] = &[
    ("दो", "दू"),
    ("छह", "छव"),
    ("छः", "छव"),
    ("ग्यारह", "एगारह"),
    ("पहला", "पहिला"),
    ("पहली", "पहिला"),
    ("दूसरा", "दोसर"),
    ("दूसरी", "दोसर"),
    ("तीसरा", "तेसर"),
    ("तीसरी", "तेसर"),
];

/// Magahi words whose reading is not the Hindi one of their spelling.
const WORDS_MAG: &[(&str, &str)] = &[("में", "मे")];

fn is_consonant(c: char) -> bool {
    ('क'..='ह').contains(&c) || ('\u{0958}'..='\u{095f}').contains(&c)
}

/// Improved reading of one Magahi word (Verma 2003, "Magahi", in Cardona &
/// Jain, *The Indo-Aryan Languages*; Aryani 1965, *A Grammar of Magahi*;
/// Grierson, *Linguistic Survey of India* V.2):
///
/// * no ʃ ʂ ɳ: श ष are s, ण and the anusvara before a retroflex are n;
///   Sanskrit loans starting with व (not वा) have b;
/// * the verb endings -ई/-इ after a bare consonant and -लय -तय -कय (हलई,
///   गेलय, होतय) end in the diphthong əi;
/// * a final short ि ु is said, and the inherent vowel before its
///   consonant drops as before any other vowel (अखनि əkʰni);
/// * an anusvara after a long vowel nasalises it before a stop (जांच ɟãːc);
///   before ह it is n;
/// * a reduplicated word is read as twice its half (लसलस ləsləs);
/// * no final inherent vowel after a conjunct (क्षेत्र).
fn magahi(hi: &Hindi<'_>, w: &str) -> String {
    let w = WORDS_MAG
        .iter()
        .find(|(from, _)| *from == w)
        .map_or(w, |(_, to)| to);
    let cs: Vec<char> = w.chars().collect();
    let n = cs.len();
    // Reduplication.
    if n >= 4 && n % 2 == 0 && cs[..n / 2] == cs[n / 2..] && is_consonant(cs[0]) {
        let half: String = cs[..n / 2].iter().collect();
        let h = magahi(hi, &half);
        return format!("{h}{}", crate::ipa::strip_stress(&h));
    }
    // Anusvara after a long vowel: a nasal vowel.
    let mut sp = String::with_capacity(w.len());
    for (i, &c) in cs.iter().enumerate() {
        let after_long = i > 0
            && matches!(
                cs[i - 1],
                'ा' | 'ी' | 'ू' | 'े' | 'ो' | 'आ' | 'ई' | 'ऊ' | 'ए' | 'ओ'
            );
        let before_fricative = cs
            .get(i + 1)
            .is_some_and(|&d| matches!(d, 'स' | 'श' | 'ष' | 'ह'));
        sp.push(if c == 'ं' && after_long && !before_fricative {
            'ँ'
        } else {
            c
        });
    }
    let last = cs.last().copied();
    let before = if n >= 2 { Some(cs[n - 2]) } else { None };
    let bare_before = before.is_some_and(is_consonant);
    let ai_ending = bare_before
        && n >= 2
        && ((matches!(last, Some('ई' | 'इ'))
            // Of the two-letter words only the copula (हई, छई): मई, नई and
            // कई end in a long ī.
            && (n > 2 || matches!(cs[0], 'ह' | 'छ' | 'थ')))
            || (last == Some('य') && (n == 2 || matches!(before, Some('ल' | 'त' | 'क')))));
    let mut ipa = if ai_ending {
        // Read with a final -ā, then turn it into the diphthong.
        let mut stem: String = sp.chars().take(n - 1).collect();
        stem.push('ा');
        let r = base_word(hi, &stem, Lang::Mag);
        match r.strip_suffix("aː") {
            Some(base) => format!("{base}əi"),
            None => r,
        }
    } else if matches!(last, Some('ि' | 'ु')) && bare_before && n >= 3 {
        // Final short i/u: drop the inherent vowel before the last consonant
        // (VCəC -> VCC), then add the vowel.
        let stem: String = sp.chars().take(n - 1).collect();
        let r = base_word(hi, &stem, Lang::Mag);
        let mut chars: Vec<char> = r.chars().collect();
        let pos = chars.iter().rposition(|&c| c == 'ə' || c == 'ʌ');
        if let Some(p) = pos {
            let cons_after = chars[p + 1..].iter().all(|&c| !is_vowel_ipa(c) && c != 'ː');
            let k = chars[..p]
                .iter()
                .rposition(|&c| is_vowel_ipa(c) || c == 'ː');
            // Exactly one consonant (with its marks) between the vowels.
            let one_cons = k.is_some_and(|k| {
                chars[k + 1..p]
                    .iter()
                    .filter(|&&c| !matches!(c, 'ʰ' | 'ʱ' | 'ˈ' | 'ˌ' | '\u{303}'))
                    .count()
                    == 1
            });
            if cons_after && one_cons && p + 1 < chars.len() {
                chars.remove(p);
            }
        }
        let mut r: String = chars.into_iter().collect();
        r.push(if last == Some('ि') { 'i' } else { 'u' });
        r
    } else {
        base_word(hi, &sp, Lang::Mag)
    };
    // No final inherent vowel after a conjunct.
    if n >= 3 && cs[n - 2] == '्' && is_consonant(cs[n - 1]) {
        if let Some(s) = ipa.strip_suffix('ə') {
            ipa = s.to_string();
        }
    }
    let mut ipa = ipa
        .replace(['ʃ', 'ʂ'], "s")
        .replace('ɳ', "n")
        .replace("ŋɦ", "nɦ")
        .replace("ŋh", "nh");
    if cs.first() == Some(&'व') && !matches!(cs.get(1), Some('ा' | 'ॉ')) {
        for (from, to) in [("ʋ", "b"), ("w", "b"), ("ˈʋ", "ˈb"), ("ˈw", "ˈb")] {
            if let Some(rest) = ipa.strip_prefix(from) {
                ipa = format!("{to}{rest}");
                break;
            }
        }
    }
    ipa
}

/// Maithili words read as their everyday shorter spelling (the standard of
/// the Maithili linguists of Nepal, section 8, "ध्वनि-लोप": नहि is नै).
/// एहि ओहि जाहि ताहि are not here: a native speaker says them as written.
const WORDS_MAI: &[(&str, &str)] = &[
    ("नहि", "नै"),
    ("नहिं", "नै"),
    ("नहिँ", "नै"),
];

/// Learned (tatsama) and borrowed Maithili words that keep their final
/// short i or u in place; the words with a Sanskrit-only letter or a
/// conjunct are recognised by [`mai_learned`] and need no entry.
const MAI_LEARNED: &[&str] = &[
    // Pronoun forms said as written, by a native speaker's ear.
    "एहि",
    "ओहि",
    "जाहि",
    "ताहि",
    "अति",
    "गति",
    "पति",
    "मति",
    "यति",
    "रति",
    "कदापि",
    "यद्यपि",
    // Numbers "all two, three, four" and words usually written with ऊ ई.
    "आगु",
    "कनि",
    "किछु",
    "चारु",
    "तीनु",
    "दुनु",
    "दूनु",
    "पाछु",
    "अतिथि",
    "अनु",
    "अपि",
    "अरुचि",
    "अवधि",
    "आदि",
    "इत्यादि",
    "उपाधि",
    "कपि",
    "कवि",
    "कटु",
    "कोटि",
    "गिरि",
    "गुरु",
    "घरेलु",
    "छवि",
    "तथापि",
    "तनु",
    "तरु",
    "तिथि",
    "दयालु",
    "धनु",
    "नाभि",
    "निधि",
    "पहलु",
    "बलि",
    "बहु",
    "भानु",
    "भूमि",
    "मनु",
    "मुनि",
    "मेरु",
    "यदि",
    "रघु",
    "राशि",
    "राहु",
    "रुचि",
    "लघु",
    "लिपि",
    "विधि",
    "शुचि",
    "साधु",
    "सूचि",
    "हरि",
    "हानि",
    "हिंदु",
    "हेतु",
    // The conjunction कि written on the word before.
    "किएकि",
    "कियाकि",
    "चूँकि",
    "चूंकि",
    "जबकि",
    "जेकि",
    "जेनाकि",
    "ताकि",
    "बल्कि",
    "बाकि",
    "हालाँकि",
    "हालांकि",
    // An anusvara before the last consonant (native आंखि, फंसि move theirs).
    "किंतु",
    "क्रांति",
    "जंतु",
    "तंतु",
    "परंतु",
    "बंधु",
    "बिंदु",
    "भ्रांति",
    "शांति",
    "संधि",
    "सिंधु",
];

/// Learned heads of compounds (गतिविधि, रणनीति, जलवायु, राष्ट्रपति …).
const MAI_LEARNED_HEADS: &[&str] = &[
    "अवधि",
    "गुरु",
    "जाति",
    "धातु",
    "नीति",
    "निधि",
    "भूमि",
    "रीति",
    "लिपि",
    "वायु",
    "विधि",
    "समिति",
    "सूचि",
];

/// Native words in -ति of three letters or more (the others are Sanskrit
/// abstract nouns: अनुमति, नियति, समिति).
const MAI_NATIVE_TI: &[&str] = &["अधराति", "मदति", "सम्पति", "बिपति", "विपति"];

/// Native nouns and pronouns whose genitive in -क is common (the vowel
/// moves inside the word too: हारिक is said हाइरक); a list, because most
/// words in -िक are Sanskrit adjectives (आरम्भिक, आधुनिक).
const MAI_BEFORE_K: &[&str] = &[
    "आँखि",
    "आंखि",
    "आगि",
    "चारि",
    "दालि",
    "पाँखि",
    "पाखि",
    "पानि",
    "बाढ़ि",
    "माटि",
    "राति",
    "लोकनि",
    "हारि",
];

/// Case markers written on the noun (the standard writes रामसँ, घरमे).
const MAI_CLITICS: &[&str] = &["मे", "में", "सँ", "केँ", "कें", "पर", "टा"];

/// Is this Maithili word in short ि or ु a learned one, which keeps the
/// vowel where it is written? The standard of the Maithili linguists of
/// Nepal (section 9) moves the vowel only in "words that have become
/// Maithili" and names the tatsama words रश्मि and सुधांशु as untouched.
fn mai_learned(w: &str, cs: &[char]) -> bool {
    let n = cs.len();
    if MAI_LEARNED.contains(&w) || MAI_LEARNED_HEADS.iter().any(|h| w.ends_with(h)) {
        return true;
    }
    // Letters of Sanskrit and of foreign words, or a conjunct at the start
    // of the word.
    if mai_learned_shape(w, cs) {
        return true;
    }
    // A conjunct before the last vowel, unless it ends in ह (काल्हि, छन्हि).
    if n >= 4 && cs[n - 3] == '्' && cs[n - 2] != 'ह' {
        return true;
    }
    let last = cs[n - 2];
    let letters: usize = cs
        .iter()
        .filter(|&&c| is_consonant(c) || is_vowel_letter(c))
        .count();
    match (last, cs[n - 1]) {
        // Sanskrit abstract nouns in -ति and -धि, and nouns in -तु -यु -शु.
        ('त', 'ि') => letters >= 3 && !MAI_NATIVE_TI.contains(&w) && !w.ends_with("राति"),
        ('ध', 'ि') => letters >= 3,
        ('त' | 'य' | 'श', 'ु') => true,
        _ => false,
    }
}

fn is_vowel_letter(c: char) -> bool {
    ('अ'..='औ').contains(&c)
}

/// The Maithili move of a final short i or u to before the consonant it is
/// written after: अछि əicʰ, राति ɾaːit, मधु məudʰ (see [`maithili`]). `ipa`
/// ends in that vowel. `None` when the word has no vowel to lean on or ends
/// in a cluster other than a sonorant and h.
fn epenthesis(ipa: &str) -> Option<String> {
    let mut cs: Vec<char> = ipa.chars().collect();
    let v = match cs.last()? {
        'ɪ' | 'i' => 'i',
        'ʊ' | 'u' => 'u',
        _ => return None,
    };
    cs.pop();
    if matches!(cs.last(), Some('ˈ' | 'ˌ')) {
        cs.pop();
    }
    let vowelish = |c: char| is_vowel_ipa(c) || c == 'ː' || c == '\u{303}';
    let k = cs.iter().rposition(|&c| vowelish(c))?;
    let cluster: Vec<char> = cs[k + 1..]
        .iter()
        .copied()
        .filter(|c| !matches!(c, 'ʰ' | 'ʱ' | 'ˈ' | 'ˌ'))
        .collect();
    if !matches!(cluster.as_slice(), [_] | [_, 'h' | 'ɦ']) {
        return None;
    }
    let j = cs[..=k].iter().rposition(|&c| is_vowel_ipa(c))?;
    let same = matches!((cs[j], v), ('ɪ' | 'i', 'i') | ('ʊ' | 'u', 'u'));
    if same {
        // The same vowel twice is one long vowel (लिखि liːkʰ); after a
        // diphthong that already ends in it nothing is added (सकैथि).
        let second_half = j > 0 && is_vowel_ipa(cs[j - 1]);
        if !second_half && !cs[j..=k].contains(&'ː') {
            cs[j] = v;
            cs.insert(j + 1, 'ː');
        }
    } else {
        cs.insert(k + 1, v);
    }
    Some(cs.into_iter().collect())
}

/// Maithili व is said b (the standard, section 3: विद्या, नव, देवता are
/// said बिद्या, नब, देबता), except as the glide of a conjunct (स्व, द्व).
fn mai_b(ipa: String, cs: &[char]) -> String {
    let glide: Vec<bool> = cs
        .iter()
        .enumerate()
        .filter(|(_, &c)| c == 'व')
        .map(|(i, _)| i >= 2 && cs[i - 1] == '्' && !matches!(cs[i - 2], 'र' | 'ल'))
        .collect();
    let sounds = ipa.chars().filter(|&c| c == 'ʋ' || c == 'w').count();
    if glide.is_empty() || sounds != glide.len() {
        return ipa;
    }
    let mut k = 0;
    ipa.chars()
        .map(|c| {
            if c == 'ʋ' || c == 'w' {
                k += 1;
                if glide[k - 1] {
                    c
                } else {
                    'b'
                }
            } else {
                c
            }
        })
        .collect()
}

/// Improved reading of one Maithili word. On top of the shared Bihari
/// reading ([`base_word`]):
///
/// * a final short i or u after a consonant is said before that consonant:
///   अछि əicʰ, छथि cʰəitʰ, राति ɾaːit, आँखि ãikʰ, पानि paːin, मधु məudʰ,
///   बालु baːul, काल्हि kaːilh, and inside the word before a case marker
///   (हारिक "हाइरक"). Grierson (*An Introduction to the Maithili Dialect*,
///   2nd ed. 1909, section 10) heard these vowels as "only half-pronounced
///   … barely audible"; today they are said before the consonant
///   (Central Institute of Indian Languages, "Maithili", as cited by
///   Wikipedia, "Maithili language", Phonology: अछि is commonly अइछ, रवि
///   रइब, मधु मउध, बालु बाउल; the standard of the Maithili linguists of
///   Nepal, based on R. Yadav's views, section 9 "ध्वनि स्थानान्तरण": शनि
///   शइन, पानि पाइन, दालि दाइल, माटि माइट, काछु काउछ, मासु माउस;
///   Wiktionary gives both readings for चारि, राति, साठि, सत्तरि). Learned
///   words keep the vowel in place ([`mai_learned`]); so does compatible
///   mode, which is the reading of the letters as written;
/// * the endings -हि -हु -हुँ after a consonant lose their h (तखनहि, कतहु,
///   कहलहुँ are said तखनै, कतौ, कहलौँ) and न्हि is नि (the same standard,
///   section 8);
/// * श and ष are s (Yadav 1996, pp. 15–27: they are "typically pronounced
///   as a dental fricative /s/ in most styles"; Grierson, section 25), क्ष is
///   cʰ, doubled inside a word (Grierson: "pronounced like च्छ", लक्ष्मी
///   Lacchmi), and व is b;
/// * ए and ओ written after another vowel are short glides (कएल kəel, आएल
///   aːel, आओत aːot: Wikipedia lists əe̯ aːe̯ aːo̯ among the diphthongs);
/// * a word-final anusvara after a consonant is m (एवं, स्वयं).
fn maithili(hi: &Hindi<'_>, w: &str) -> String {
    let w = WORDS_MAI
        .iter()
        .find(|(from, _)| *from == w)
        .map_or(w, |(_, to)| to);
    let cs: Vec<char> = w.chars().collect();
    // A case marker written on a word in short i or u.
    for cl in MAI_CLITICS.iter().chain(&["क"]) {
        let Some(stem) = w.strip_suffix(cl) else {
            continue;
        };
        let sc: Vec<char> = stem.chars().collect();
        let moves = if *cl == "क" {
            MAI_BEFORE_K.contains(&stem)
        } else {
            mai_moves(stem, &sc)
        };
        if moves {
            let head = maithili(hi, stem);
            let tail = if *cl == "क" {
                let vowel_last = head
                    .chars()
                    .last()
                    .is_some_and(|c| is_vowel_ipa(c) || c == 'ː');
                if vowel_last { "k" } else { "ək" }.to_string()
            } else {
                crate::ipa::strip_stress(&maithili(hi, cl))
            };
            return format!("{head}{tail}");
        }
    }
    let n = cs.len();
    let mut sp = w.to_string();
    // क्ष: छ at the start of a word, च्छ inside.
    if sp.contains("क्ष") {
        if let Some(rest) = sp.strip_prefix("क्ष") {
            sp = format!("छ{rest}");
        }
        sp = sp.replace("क्ष", "च्छ");
    }
    let bare = |i: usize| i < n && is_consonant(cs[i]);
    let moves = mai_moves(w, &cs);
    if moves && n >= 4 && cs[n - 3] == '्' && cs[n - 2] == 'ह' && cs[n - 4] == 'न' {
        // न्हि is नि.
        sp = cs[..n - 3].iter().chain(&cs[n - 1..]).collect();
    }
    // -हि -हु -हुँ after a consonant, in a word of three letters or more.
    let (body, nasal) = match cs.last() {
        Some('ँ' | 'ं') => (n - 1, true),
        _ => (n, false),
    };
    let h_ending = body >= 4
        && cs[body - 2] == 'ह'
        && matches!(cs[body - 1], 'ि' | 'ु')
        && bare(body - 3)
        && (nasal || moves)
        && (!nasal || cs[body - 1] == 'ु');
    let ipa = if h_ending {
        let mut r: String = cs[..body - 2].iter().collect();
        r.push(if cs[body - 1] == 'ि' { 'ै' } else { 'ौ' });
        if nasal {
            r.push('ँ');
        }
        base_word(hi, &r, Lang::Mai)
    } else {
        let r = base_word(hi, &sp, Lang::Mai);
        if moves {
            epenthesis(&r).unwrap_or(r)
        } else {
            r
        }
    };
    let ipa = if mai_learned_shape(w, &cs) {
        ipa
    } else {
        short_antepenult(ipa, &cs)
    };
    mai_b(ipa.replace(['ʃ', 'ʂ'], "s"), &cs)
}

/// A word with a letter or an initial conjunct of Sanskrit or of a foreign
/// language (the part of [`mai_learned`] that does not look at the ending).
fn mai_learned_shape(w: &str, cs: &[char]) -> bool {
    w.contains([
        'ऋ', 'ृ', 'ष', 'ण', 'ः', '\u{0958}', '\u{0959}', '\u{095a}', '\u{095b}', '\u{095e}',
    ]) || (1..cs.len()).any(|i| cs[i] == '़' && !matches!(cs[i - 1], 'ड' | 'ढ'))
        || w.contains("ज्ञ")
        || w.contains("क्ष")
        || cs.get(1) == Some(&'्')
}

/// Grierson's "rule of the short antepenultimate" (1909, sections 32–34;
/// first seen by Hoernle) for e and o, the two vowels whose shortening the
/// spelling cannot show: a long vowel three or more syllables from the end
/// of a native word is short (एकरा ekɾaː against एकर eːkəɾ; ओकरा, तोहरा,
/// देखलक, देखैत). Syllables are counted as he counts them: every written
/// vowel and inherent vowel except a final silent one and a final short i
/// or u, and ऐ औ as two. Wiktionary's Maithili pronunciations follow the
/// same rule.
fn short_antepenult(ipa: String, cs: &[char]) -> String {
    let n = cs.len();
    // (is e or o, syllables) per written vowel, in order.
    let mut nuclei: Vec<(bool, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = cs[i];
        if is_consonant(c) {
            let mut j = i + 1;
            if cs.get(j) == Some(&'़') {
                j += 1;
            }
            match cs.get(j) {
                Some('्') => {}
                Some(&m) if ('ा'..='ौ').contains(&m) => {
                    let last_short = j == n - 1 && matches!(m, 'ि' | 'ु');
                    if !last_short {
                        nuclei.push((
                            matches!(m, 'े' | 'ो'),
                            if matches!(m, 'ै' | 'ौ') { 2 } else { 1 },
                        ));
                    }
                    j += 1;
                }
                // The inherent vowel, silent at the end of the word.
                _ if j < n => nuclei.push((false, 1)),
                _ => {}
            }
            i = j;
        } else {
            if is_vowel_letter(c) {
                nuclei.push((
                    matches!(c, 'ए' | 'ओ'),
                    if matches!(c, 'ऐ' | 'औ') { 2 } else { 1 },
                ));
            }
            i += 1;
        }
    }
    let total: usize = nuclei.iter().map(|x| x.1).sum();
    let mut after = total;
    // Which of the word's e and o are short, in order.
    let mut short: Vec<bool> = Vec::new();
    for &(eo, syl) in &nuclei {
        after -= syl;
        if eo {
            short.push(after >= 2);
        }
    }
    if !short.contains(&true) {
        return ipa;
    }
    let chars: Vec<char> = ipa.chars().collect();
    let sounds = chars.iter().filter(|&&c| c == 'e' || c == 'o').count();
    if sounds != short.len() {
        return ipa;
    }
    let mut out = String::with_capacity(ipa.len());
    let mut k = 0;
    let mut drop = false;
    for c in chars {
        if drop && c == 'ː' {
            drop = false;
            continue;
        }
        drop = false;
        if c == 'e' || c == 'o' {
            drop = short[k];
            k += 1;
        }
        out.push(c);
    }
    out
}

/// Does this Maithili word end in a short i or u that moves before its
/// consonant?
fn mai_moves(w: &str, cs: &[char]) -> bool {
    let n = cs.len();
    n >= 3
        && matches!(cs[n - 1], 'ि' | 'ु')
        && (is_consonant(cs[n - 2]) || cs[n - 2] == '़')
        && !mai_learned(w, cs)
}

/// Improved reading of one Devanagari word.
pub fn word(hi: &Hindi<'_>, w: &str, lang: Lang) -> String {
    match lang {
        Lang::Mag => magahi(hi, w),
        Lang::Mai => maithili(hi, w),
        // Bhojpuri has one sibilant: श and ष are said s (Grierson,
        // "Bihari", Encyclopaedia Britannica 1911: "the sibilants ś and s
        // are both pronounced as a dental s"; Bhojpuri writers spell देस,
        // सहर, सुरू, कोसिस).
        _ => base_word(hi, w, lang).replace(['ʃ', 'ʂ'], "s"),
    }
}

/// The Bhojpuri / Maithili reading (Magahi builds on it, without the
/// Bhojpuri past-stem vowel).
fn base_word(hi: &Hindi<'_>, w: &str, lang: Lang) -> String {
    let maithili = lang == Lang::Mai;
    let (stem, avagraha) = match w.strip_suffix('ऽ') {
        Some(s) if !s.is_empty() => (s, true),
        _ => (w, false),
    };
    // Maithili short e and o (ऎ ॆ ऒ ॊ), as in Wiktionary's spellings.
    let short_eo = stem.contains(['ऎ', 'ॆ', 'ऒ', 'ॊ']);
    let respelled;
    let stem = if short_eo {
        respelled = stem
            .replace('ऎ', "ए")
            .replace('ॆ', "े")
            .replace('ऒ', "ओ")
            .replace('ॊ', "ो");
        respelled.as_str()
    } else {
        stem
    };
    // Bhojpuri and Magahi writers also spell the second vowel of गइल, कइल,
    // अउर, आउर with the long letter (गईल, कईल, अऊर, आऊर): the same word.
    let respelled_iu;
    let stem = if !maithili && stem.contains(['ई', 'ऊ']) {
        let cs: Vec<char> = stem.chars().collect();
        respelled_iu = (0..cs.len())
            .map(|i| {
                let medial = i > 0
                    && (is_consonant(cs[i - 1]) || matches!(cs[i - 1], '़' | 'अ' | 'आ'))
                    && cs.get(i + 1).is_some_and(|&c| is_consonant(c));
                match cs[i] {
                    'ई' if medial => 'इ',
                    'ऊ' if medial => 'उ',
                    c => c,
                }
            })
            .collect::<String>();
        respelled_iu.as_str()
    } else {
        stem
    };
    // A final anusvara after a consonant, in a word of two consonants or
    // more, is the m of a Sanskrit word (एवं, स्वयं), not a nasal vowel.
    let respelled_m;
    let stem = match stem.strip_suffix('ं') {
        Some(s)
            if s.chars().last().is_some_and(is_consonant)
                && s.chars()
                    .filter(|&c| is_consonant(c) || is_vowel_letter(c))
                    .count()
                    >= 2 =>
        {
            respelled_m = format!("{s}म");
            respelled_m.as_str()
        }
        _ => stem,
    };
    let mut ipa = match past_stem(stem) {
        Some(st) if lang != Lang::Mag && hi.lookup(stem).is_none() => hi.word_seam(stem, st),
        _ => hi.word(stem, false),
    };
    if ipa.is_empty() {
        return ipa;
    }
    // इ उ after a vowel: hiatus, not a diphthong.
    let has_iu = stem.chars().skip(1).any(|c| matches!(c, 'इ' | 'उ'));
    if has_iu {
        let mut out = String::with_capacity(ipa.len());
        let mut prev_vowel = false;
        for c in ipa.chars() {
            let c2 = match c {
                'ɪ' if prev_vowel => 'i',
                'ʊ' if prev_vowel => 'u',
                _ => c,
            };
            out.push(c2);
            if c2 == 'ː' || c2 == 'ˈ' || c2 == 'ˌ' {
                continue;
            }
            prev_vowel = is_vowel_ipa(c2);
        }
        ipa = out;
    }
    if short_eo {
        ipa = ipa.replacen("eː", "e", 1).replacen("oː", "o", 1);
    }
    if stem.contains(['ऐ', 'ै']) {
        ipa = ipa.replace("ɛː", "əi");
    }
    if stem.contains(['औ', 'ौ']) {
        ipa = ipa.replace("ɔː", "əu");
    }
    // The nasal diphthongs (Maithili तैँ, कहलौँ).
    ipa = ipa
        .replace("ɛ\u{303}ː", "əi\u{303}")
        .replace("ɛ\u{303}", "əi\u{303}")
        .replace("ɔ\u{303}ː", "əu\u{303}")
        .replace("ɔ\u{303}", "əu\u{303}");
    if maithili {
        ipa = short_glides(&ipa);
        // A final short i or u written ि ु is said (Hindi lengthens or drops it).
        let last = stem.chars().last();
        if last == Some('ि') && !ipa.ends_with('ɪ') && !ipa.ends_with('i') {
            ipa.push('ɪ');
        } else if last == Some('ु') && !ipa.ends_with('ʊ') && !ipa.ends_with('u') {
            ipa.push('ʊ');
        }
    }
    if avagraha {
        // The written final short vowel is said.
        let ends_vowel = ipa
            .chars()
            .last()
            .is_some_and(|c| is_vowel_ipa(c) || c == 'ː');
        if !ends_vowel {
            ipa.push('ə');
        }
        // Maithili holds it: कऽ, लऽ (the standard of the Maithili linguists
        // of Nepal, section 8: the vowel before the mark "is said long";
        // Wikipedia's vowel table has əː for अऽ).
        if maithili && ipa.ends_with(['ə', 'ʌ']) {
            ipa.push('ː');
        }
    }
    ipa
}

/// Maithili ए and ओ written after another vowel: a short glide in the same
/// syllable (कएल kəel, आओत aːot), with the stress on the vowel before it.
fn short_glides(ipa: &str) -> String {
    let cs: Vec<char> = ipa.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(cs.len());
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let long = cs.get(i + 1) == Some(&'ː') && cs.get(i + 2) != Some(&'\u{303}');
        if matches!(c, 'e' | 'o') && long {
            let mark = matches!(out.last(), Some('ˈ' | 'ˌ'));
            let before = out.len() - usize::from(mark);
            // The sound before: a vowel, with its length and nasal marks.
            let mut b = before;
            while b > 0 && matches!(out[b - 1], 'ː' | '\u{303}') {
                b -= 1;
            }
            let after_vowel = b > 0 && is_vowel_ipa(out[b - 1]);
            if after_vowel {
                if mark {
                    // The stress moves to the vowel the glide leans on.
                    let m = out.pop().unwrap();
                    let mut j = out.len() - 1;
                    while j > 0 && !is_vowel_ipa(out[j]) {
                        j -= 1;
                    }
                    while j > 0 && is_vowel_ipa(out[j - 1]) {
                        j -= 1;
                    }
                    if j == 0 || !matches!(out[j - 1], 'ˈ' | 'ˌ') {
                        out.insert(j, m);
                    }
                }
                out.push(c);
                i += 2;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out.into_iter().collect()
}

/// More number words; पाँच has a nasal vowel in all three languages. Maithili: चारि, साठि, सत्तरि, उनैस, पन्द्रह, सोड़ह
/// (Wikipedia, "Maithili grammar", Numerals; the Maithili numerals of
/// Wiktionary).
const DIGITS_ALL: &[(&str, &str)] = &[("पांच", "पाँच")];
const DIGITS_MAI: &[(&str, &str)] = &[
    ("चार", "चारि"),
    ("पंद्रह", "पन्द्रह"),
    ("सोलह", "सोड़ह"),
    ("उन्नीस", "उनैस"),
    ("साठ", "साठि"),
    ("सत्तर", "सत्तरि"),
];

/// Rewrite the Hindi number words that the number reader wrote for a number
/// in digits (improved mode); a number word the author wrote is read as
/// written.
pub fn adapt_numbers(items: &mut [Item], lang: Lang) {
    let table = match lang {
        Lang::Mai => NUMBERS_MAI,
        Lang::Mag => NUMBERS_MAG,
        _ => NUMBERS_BHO,
    };
    let digits: &[(&str, &str)] = if lang == Lang::Mai { DIGITS_MAI } else { &[] };
    for it in items.iter_mut().filter(|it| it.generated) {
        if let Some((_, to)) = table
            .iter()
            .chain(DIGITS_ALL)
            .chain(digits)
            .find(|(from, _)| *from == it.text)
        {
            it.text = (*to).to_string();
        }
    }
}

/// Phonemes for a run of Devanagari items of a Bhojpuri or Maithili request.
pub fn span(
    hi: &Hindi<'_>,
    items: &[Item],
    clause_final: bool,
    compat: bool,
    lang: Lang,
) -> Vec<WordOut> {
    let mut out = hi.span(items, clause_final, compat);
    for w in &mut out {
        w.lang = lang;
    }
    if compat {
        return out;
    }
    let unstressed = match lang {
        Lang::Mai => UNSTRESSED_MAI,
        Lang::Mag => UNSTRESSED_MAG,
        _ => UNSTRESSED_BHO,
    };
    for (w, it) in out.iter_mut().zip(items) {
        let mut ipa = word(hi, &it.text, lang);
        if unstressed.contains(&it.text.as_str()) {
            ipa = crate::ipa::strip_stress(&ipa);
        }
        w.ipa = ipa;
    }
    out
}

/// Bhojpuri and Maithili texts often write the avagraha as a Latin `s`
/// right after a Devanagari letter (`हs`, `सs`); restore it. With `upper`,
/// a capital `S` too (Dogri `रुपेS` for रुपेऽ).
pub fn avagraha_s(text: &str, upper: bool) -> Option<String> {
    let cs: Vec<char> = text.chars().collect();
    let hit = |i: usize| {
        (cs[i] == 's' || (upper && cs[i] == 'S'))
            && i > 0
            && ('\u{0900}'..='\u{097f}').contains(&cs[i - 1])
            && cs.get(i + 1).is_none_or(|c| !c.is_alphanumeric())
    };
    if !(0..cs.len()).any(hit) {
        return None;
    }
    Some(
        (0..cs.len())
            .map(|i| if hit(i) { 'ऽ' } else { cs[i] })
            .collect(),
    )
}

/// Common romanised Bhojpuri spellings (as typed in chat and on social
/// media) and their Devanagari, for the experimental romanised path.
const ROMAN_BHO: &[(&str, &str)] = &[
    ("aail", "आइल"),
    ("aawat", "आवत"),
    ("aur", "अउर"),
    ("auri", "अउरी"),
    ("ba", "बा"),
    ("baa", "बा"),
    ("baade", "बाड़े"),
    ("baadi", "बाड़ी"),
    ("baani", "बानी"),
    ("baate", "बाटे"),
    ("babuji", "बाबूजी"),
    ("bade", "बाड़े"),
    ("badi", "बाड़ी"),
    ("bahut", "बहुत"),
    ("bani", "बानी"),
    ("bate", "बाटे"),
    ("bhail", "भइल"),
    ("bhaiya", "भइया"),
    ("bhojpuri", "भोजपुरी"),
    ("bolela", "बोलेला"),
    ("boleni", "बोलेनी"),
    ("chal", "चल"),
    ("chala", "चलऽ"),
    ("dekha", "देखऽ"),
    ("dugo", "दूगो"),
    ("ego", "एगो"),
    ("ehi", "एही"),
    ("ekar", "एकर"),
    ("gaanv", "गाँव"),
    ("gail", "गइल"),
    ("gaon", "गाँव"),
    ("gayil", "गइल"),
    ("ghar", "घर"),
    ("ha", "ह"),
    ("ham", "हम"),
    ("hamaar", "हमार"),
    ("hamar", "हमार"),
    ("hamni", "हमनी"),
    ("hawe", "हवे"),
    ("hum", "हम"),
    ("ihan", "इहाँ"),
    ("jaat", "जात"),
    ("jaib", "जाइब"),
    ("jaun", "जउन"),
    ("ji", "जी"),
    ("ka", "का"),
    ("kaa", "का"),
    ("kahan", "कहाँ"),
    ("kahat", "कहत"),
    ("kahe", "काहे"),
    ("kail", "कइल"),
    ("kaisan", "कइसन"),
    ("kaise", "कइसे"),
    ("karab", "करब"),
    ("karat", "करत"),
    ("kauno", "कउनो"),
    ("ke", "के"),
    ("khana", "खाना"),
    ("kuch", "कुछ"),
    ("kuchh", "कुछ"),
    ("laika", "लइका"),
    ("laiki", "लइकी"),
    ("mai", "माई"),
    ("me", "में"),
    ("na", "ना"),
    ("naikhe", "नइखे"),
    ("neek", "नीक"),
    ("nik", "नीक"),
    ("ohi", "ओही"),
    ("okar", "ओकर"),
    ("parnam", "परनाम"),
    ("rahal", "रहल"),
    ("rahe", "रहे"),
    ("raua", "रउआ"),
    ("rauaa", "रउआ"),
    ("rauwa", "रउवा"),
    ("sabh", "सभ"),
    ("sabhe", "सभे"),
    ("se", "से"),
    ("theek", "ठीक"),
    ("thik", "ठीक"),
    ("tohaar", "तोहार"),
    ("tohar", "तोहार"),
    ("tu", "तू"),
    ("uhan", "उहाँ"),
];

/// Romanised Bhojpuri: rewrite listed Latin words as Devanagari (so that the
/// romanised-Hindi classifier then sees a Devanagari-leaning clause).
pub fn rewrite_roman(items: &mut [Item]) {
    for it in items {
        let w = it.text.to_lowercase();
        if let Ok(k) = ROMAN_BHO.binary_search_by(|p| p.0.cmp(w.as_str())) {
            it.text = ROMAN_BHO[k].1.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bhojpuri_words() {
        let hi = Hindi::new(None);
        let w = |s: &str| crate::ipa::strip_stress(&word(&hi, s, Lang::Bho));
        assert_eq!(w("गइल"), "ɡʌil");
        assert!(w("चलऽ").ends_with('ə'));
        assert!(w("ऐसन").starts_with("əi"));
        assert!(w("बाड़े").contains('ɽ'));
        // The long letter for the second vowel of गइल, अउर; one sibilant.
        assert_eq!(w("गईल"), w("गइल"));
        assert_eq!(w("अऊर"), w("अउर"));
        assert_eq!(w("कई"), "kʌiː");
        assert_eq!(w("देश"), "deːs");
        assert_eq!(w("एवं"), "eːʋəm");
    }

    #[test]
    fn maithili_final_short_vowels() {
        let hi = Hindi::new(None);
        let w = |s: &str| crate::ipa::strip_stress(&word(&hi, s, Lang::Mai));
        // The vowel is said before the consonant it is written after.
        for (word, ipa) in [
            ("अछि", "ʌicʰ"),
            ("छथि", "cʰʌitʰ"),
            ("राति", "ɾaːit"),
            ("आबि", "aːib"),
            ("आँखि", "a\u{303}ikʰ"),
            ("पानि", "paːin"),
            ("मधु", "mʌudʰ"),
            ("बालु", "baːul"),
            ("काल्हि", "kaːilh"),
            ("कहलनि", "kʌhələin"),
            ("छन्हि", "cʰʌin"),
            ("पोखरि", "poːkʰəiɾ"),
            ("सुनि", "sʊin"),
            ("लिखि", "liːkʰ"),
            ("सकैथि", "səkəitʰ"),
            ("रातिक", "ɾaːitək"),
            ("पानिमे", "paːinmeː"),
        ] {
            assert_eq!(w(word), ipa, "{word}");
        }
        // Learned words keep it in place.
        for word in [
            "संस्कृति",
            "शक्ति",
            "स्थिति",
            "व्यक्ति",
            "अनुमति",
            "गति",
            "नीति",
            "रणनीति",
            "यदि",
            "आदि",
            "विधि",
            "वस्तु",
            "गुरु",
            "मृत्यु",
            "हालांकि",
            "यद्यपि",
            "शांति",
            "किछु",
        ] {
            let r = w(word);
            assert!(r.ends_with('ɪ') || r.ends_with('ʊ'), "{word}: {r}");
        }
        // Words read as their shorter spelling, and the endings that lose h.
        assert_eq!(w("नहि"), "nəi");
        // The pronoun forms keep their h and their vowel.
        assert_eq!(w("एहि"), "eːhɪ");
        assert_eq!(w("ओहि"), "oːhɪ");
        assert_eq!(w("जाहि"), "ɟaːhɪ");
        assert_eq!(w("तखनहि"), "tʌkʰnəi");
        assert_eq!(w("कतहु"), "kʌtəu");
        assert_eq!(w("कहलहुँ"), "kʌhələu\u{303}");
        // A verb stem in ह keeps it.
        assert_eq!(w("रहि"), "ɾʌih");
    }

    #[test]
    fn maithili_sounds() {
        let hi = Hindi::new(None);
        let w = |s: &str| crate::ipa::strip_stress(&word(&hi, s, Lang::Mai));
        assert_eq!(w("देश"), "deːs");
        assert_eq!(w("भाषा"), "bʰaːsaː");
        assert_eq!(w("विद्या"), "bɪdjaː");
        assert_eq!(w("नव"), "nʌb");
        assert_eq!(w("स्वयं"), "sʋʌjəm");
        assert_eq!(w("क्षेत्र"), "cʰeːtɾə");
        assert_eq!(w("शिक्षा"), "sɪcʰːaː");
        assert_eq!(w("कएल"), "kəel");
        assert_eq!(w("आओत"), "aːot");
        assert_eq!(w("कऽ"), "kəː");
        assert_eq!(w("तैँ"), "təi\u{303}");
        // The short antepenultimate.
        assert_eq!(w("एकरा"), "ekɾaː");
        assert_eq!(w("एकर"), "eːkəɾ");
        assert_eq!(w("देखलक"), "dekʰələk");
        assert_eq!(w("उल्लेख"), "ʊlːeːkʰ");
    }

    #[test]
    fn number_words_from_digits_only() {
        let it = |t: &str, generated: bool| {
            let mut i = Item::word(t);
            i.generated = generated;
            i
        };
        let mut items = vec![
            it("दो", false),
            it("दो", true),
            it("चार", true),
            it("पांच", true),
        ];
        adapt_numbers(&mut items, Lang::Mai);
        let texts: Vec<&str> = items.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(texts, ["दो", "दू", "चारि", "पाँच"]);
        let mut items = vec![it("दो", true), it("छह", true)];
        adapt_numbers(&mut items, Lang::Mag);
        assert_eq!(items[0].text, "दू");
        assert_eq!(items[1].text, "छव");
    }

    #[test]
    fn magahi_words() {
        let hi = Hindi::new(None);
        let w = |s: &str| crate::ipa::strip_stress(&word(&hi, s, Lang::Mag));
        assert!(w("हलई").ends_with("ləi"));
        assert!(w("गेलय").ends_with("ləi"));
        assert!(w("अखनि").ends_with("kʰni"));
        assert!(w("जांच").contains('\u{303}'));
        assert!(!w("देश").contains('ʃ'));
        assert_eq!(w("में"), "meː");
    }
}
