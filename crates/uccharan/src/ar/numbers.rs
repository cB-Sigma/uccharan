//! Arabic number words, fully vowelled, after Ryding, *A Reference Grammar
//! of Modern Standard Arabic* (2005), chapter 15, and the CLDR Arabic
//! number spell-out rules.
//!
//! Cardinals agree in gender with what they count (3–10 take the opposite
//! form: ثَلَاثَةُ رِجَالٍ, ثَلَاثُ نِسَاءٍ) and are given in the nominative or
//! genitive case; the dual is used for two hundred, thousand, million and
//! billion (مِئَتَانِ, أَلْفَانِ, مِلْيُونَانِ). A counted noun takes the form the
//! count asks for ([`counted`]): singular for 1 and 2 (the dual), plural
//! genitive for 3–10, singular accusative for 11–99, singular genitive for
//! hundreds, thousands and more.

/// Grammatical gender of what is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    /// Masculine (also the form for counting and for abstract numbers).
    M,
    /// Feminine.
    F,
}

/// Grammatical case of a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Nominative (a number said on its own).
    Nom,
    /// Genitive (after a preposition or a noun: عَامَ أَلْفَيْنِ).
    Gen,
}

/// Units 0–10, masculine counting form, nominative.
const UNITS_M: [&str; 11] = [
    "صِفْرٌ",
    "وَاحِدٌ",
    "اثْنَانِ",
    "ثَلَاثَةٌ",
    "أَرْبَعَةٌ",
    "خَمْسَةٌ",
    "سِتَّةٌ",
    "سَبْعَةٌ",
    "ثَمَانِيَةٌ",
    "تِسْعَةٌ",
    "عَشَرَةٌ",
];
/// Units 0–10, feminine, nominative.
const UNITS_F: [&str; 11] = [
    "صِفْرٌ",
    "وَاحِدَةٌ",
    "اثْنَتَانِ",
    "ثَلَاثٌ",
    "أَرْبَعٌ",
    "خَمْسٌ",
    "سِتٌّ",
    "سَبْعٌ",
    "ثَمَانٍ",
    "تِسْعٌ",
    "عَشْرٌ",
];
/// The tens 20–90 (nominative -ūna; genitive -īna).
const TENS: [&str; 8] = [
    "عِشْرُونَ",
    "ثَلَاثُونَ",
    "أَرْبَعُونَ",
    "خَمْسُونَ",
    "سِتُّونَ",
    "سَبْعُونَ",
    "ثَمَانُونَ",
    "تِسْعُونَ",
];
/// The first word of 13–19, masculine (with -ata) and feminine.
const TEEN_M: [&str; 7] = ["ثَلَاثَةَ", "أَرْبَعَةَ", "خَمْسَةَ", "سِتَّةَ", "سَبْعَةَ", "ثَمَانِيَةَ", "تِسْعَةَ"];
const TEEN_F: [&str; 7] = ["ثَلَاثَ", "أَرْبَعَ", "خَمْسَ", "سِتَّ", "سَبْعَ", "ثَمَانِيَ", "تِسْعَ"];
/// 300–900 as one word (nominative unit, genitive hundred).
const HUNDREDS: [&str; 7] = [
    "ثَلَاثُمِئَةٍ",
    "أَرْبَعُمِئَةٍ",
    "خَمْسُمِئَةٍ",
    "سِتُّمِئَةٍ",
    "سَبْعُمِئَةٍ",
    "ثَمَانِمِئَةٍ",
    "تِسْعُمِئَةٍ",
];

/// The genitive of a nominative word: -un → -in, -u → -i, the dual -āni →
/// -ayni, the tens -ūna → -īna.
fn genitive(w: &str) -> String {
    if let Some(stem) = w.strip_suffix("َانِ") {
        return format!("{stem}َيْنِ");
    }
    if let Some(stem) = w.strip_suffix("ُونَ") {
        return format!("{stem}ِينَ");
    }
    let mut s = w.to_string();
    if let Some(stem) = s.strip_suffix('\u{064c}') {
        s = format!("{stem}\u{064d}");
    } else if let Some(stem) = s.strip_suffix('\u{064f}') {
        s = format!("{stem}\u{0650}");
    } else if let Some(stem) = s.strip_suffix("ٌّ") {
        s = format!("{stem}ٍّ");
    }
    s
}

fn case(w: &str, c: Case) -> String {
    match c {
        Case::Nom => w.to_string(),
        Case::Gen => genitive(w),
    }
}

/// The words of 0 ≤ n ≤ 99.
fn below_hundred(n: u64, g: Gender, c: Case) -> Vec<String> {
    let units = if g == Gender::M { &UNITS_M } else { &UNITS_F };
    match n {
        0..=10 => vec![case(units[n as usize], c)],
        11 => {
            if g == Gender::M {
                vec!["أَحَدَ".into(), "عَشَرَ".into()]
            } else {
                vec!["إِحْدَى".into(), "عَشْرَةَ".into()]
            }
        }
        12 => {
            let a = match (g, c) {
                (Gender::M, Case::Nom) => "اثْنَا",
                (Gender::M, Case::Gen) => "اثْنَيْ",
                (Gender::F, Case::Nom) => "اثْنَتَا",
                (Gender::F, Case::Gen) => "اثْنَتَيْ",
            };
            let b = if g == Gender::M {
                "عَشَرَ"
            } else {
                "عَشْرَةَ"
            };
            vec![a.into(), b.into()]
        }
        13..=19 => {
            let k = (n - 13) as usize;
            if g == Gender::M {
                vec![TEEN_M[k].into(), "عَشَرَ".into()]
            } else {
                vec![TEEN_F[k].into(), "عَشْرَةَ".into()]
            }
        }
        _ => {
            let tens = case(TENS[(n / 10 - 2) as usize], c);
            let u = n % 10;
            if u == 0 {
                vec![tens]
            } else {
                // The unit, then wa- and the tens (وَاحِدٌ وَعِشْرُونَ).
                vec![case(units[u as usize], c), format!("وَ{tens}")]
            }
        }
    }
}

/// The words of 0 ≤ n ≤ 999.
fn below_thousand(n: u64, g: Gender, c: Case) -> Vec<String> {
    let h = n / 100;
    let rest = n % 100;
    let mut out = Vec::new();
    match h {
        0 => {}
        1 => out.push(case("مِئَةٌ", c)),
        2 => out.push(case("مِئَتَانِ", c)),
        _ => out.push(HUNDREDS[(h - 3) as usize].to_string()),
    }
    if rest > 0 || h == 0 {
        let mut r = below_hundred(rest, g, c);
        if h > 0 {
            r[0] = format!("وَ{}", r[0]);
        }
        out.extend(r);
    }
    out
}

/// The forms of a scale word: singular nominative, dual nominative, plural
/// genitive (after 3–10), singular accusative (after 11–99), singular
/// genitive (after hundreds).
struct Scale {
    one: &'static str,
    two: &'static str,
    plural: &'static str,
    acc: &'static str,
    gen: &'static str,
}

const THOUSAND: Scale = Scale {
    one: "أَلْفٌ",
    two: "أَلْفَانِ",
    plural: "آلَافٍ",
    acc: "أَلْفًا",
    gen: "أَلْفٍ",
};
const MILLION: Scale = Scale {
    one: "مِلْيُونٌ",
    two: "مِلْيُونَانِ",
    plural: "مَلَايِينَ",
    acc: "مِلْيُونًا",
    gen: "مِلْيُونٍ",
};
const BILLION: Scale = Scale {
    one: "مِلْيَارٌ",
    two: "مِلْيَارَانِ",
    plural: "مِلْيَارَاتٍ",
    acc: "مِلْيَارًا",
    gen: "مِلْيَارٍ",
};

/// A noun counted by a number: its forms (see [`counted`]).
#[derive(Clone, Copy, Debug)]
pub struct Noun {
    /// Singular, nominative (رِيَالٌ سُعُودِيٌّ).
    pub one: &'static str,
    /// Dual, nominative (رِيَالَانِ سُعُودِيَّانِ).
    pub two: &'static str,
    /// Plural, genitive, after 3–10 (رِيَالَاتٍ سُعُودِيَّةٍ).
    pub plural: &'static str,
    /// Singular accusative, after 11–99 (رِيَالًا سُعُودِيًّا).
    pub acc: &'static str,
    /// Singular genitive, after 100, 1000 … (رِيَالٍ سُعُودِيٍّ).
    pub gen: &'static str,
    /// Gender of the noun.
    pub gender: Gender,
}

/// `count` of the scale: its words.
fn scaled(count: u64, s: &Scale, c: Case) -> Vec<String> {
    match count {
        1 => vec![case(s.one, c)],
        2 => vec![case(s.two, c)],
        _ => {
            let form = scale_form(count, s);
            let mut w = if form == s.acc {
                cardinal(count, Gender::M, c)
            } else {
                construct(count, Gender::M, c)
            };
            w.push(form.to_string());
            w
        }
    }
}

/// A count before the noun it counts, in construct (ثَلَاثَةُ آلَافٍ, مِئَتَا
/// أَلْفٍ): the final tanwin becomes a plain vowel and the dual loses its n.
pub(crate) fn construct(n: u64, g: Gender, c: Case) -> Vec<String> {
    let mut w = cardinal(n, g, c);
    if let Some(last) = w.last_mut() {
        let l = last.clone();
        *last = if let Some(stem) = l.strip_suffix("ًا") {
            format!("{stem}َ")
        } else if let Some(stem) = l.strip_suffix("َانِ") {
            format!("{stem}َا")
        } else if let Some(stem) = l.strip_suffix("َيْنِ") {
            format!("{stem}َيْ")
        } else if let Some(stem) = l.strip_suffix('\u{064c}') {
            format!("{stem}\u{064f}")
        } else if let Some(stem) = l.strip_suffix('\u{064d}') {
            format!("{stem}\u{0650}")
        } else {
            l
        };
    }
    w
}

/// The form of a scale word or noun after a count: plural after 3–10,
/// accusative singular after 11–99, genitive singular otherwise.
pub(crate) fn form_after(count: u64) -> usize {
    let r = count % 100;
    if (3..=10).contains(&r) {
        0
    } else if (11..=99).contains(&r) {
        1
    } else {
        2
    }
}

fn scale_form(count: u64, s: &Scale) -> &'static str {
    [s.plural, s.acc, s.gen][form_after(count)]
}

/// The words of a cardinal number.
pub fn cardinal(n: u64, g: Gender, c: Case) -> Vec<String> {
    if n < 1000 {
        return below_thousand(n, g, c);
    }
    let mut out: Vec<String> = Vec::new();
    let groups = [
        (1_000_000_000u64, &BILLION),
        (1_000_000, &MILLION),
        (1_000, &THOUSAND),
    ];
    let mut rest = n;
    if n >= 1_000_000_000_000 {
        // Beyond the scales: digit by digit.
        return n
            .to_string()
            .bytes()
            .map(|d| case(UNITS_M[(d - b'0') as usize], c))
            .collect();
    }
    for (size, s) in groups {
        let count = rest / size;
        rest %= size;
        if count == 0 {
            continue;
        }
        let mut w = scaled(count, s, c);
        if !out.is_empty() {
            w[0] = format!("وَ{}", w[0]);
        }
        out.extend(w);
    }
    if rest > 0 {
        let mut w = below_thousand(rest, g, c);
        w[0] = format!("وَ{}", w[0]);
        out.extend(w);
    }
    out
}

/// A number and the noun it counts, in the forms the number asks for:
/// رِيَالٌ وَاحِدٌ, رِيَالَانِ, ثَلَاثَةُ رِيَالَاتٍ, خَمْسُونَ رِيَالًا, مِئَةُ رِيَالٍ.
pub fn counted(n: u64, noun: &Noun) -> Vec<String> {
    let g = noun.gender;
    match n {
        1 => {
            let mut w: Vec<String> = noun.one.split(' ').map(String::from).collect();
            w.push(
                if g == Gender::M {
                    "وَاحِدٌ"
                } else {
                    "وَاحِدَةٌ"
                }
                .into(),
            );
            w
        }
        2 => noun.two.split(' ').map(String::from).collect(),
        _ => {
            // The counting forms are named after the gender of the noun
            // (ثَلَاثَةُ رِجَالٍ, ثَلَاثُ نِسَاءٍ).
            let k = form_after(n);
            let form = [noun.plural, noun.acc, noun.gen][k];
            let mut w = if k == 1 {
                cardinal(n, g, Case::Nom)
            } else {
                construct(n, g, Case::Nom)
            };
            w.extend(form.split(' ').map(String::from));
            w
        }
    }
}

/// Ordinals 1–10, masculine, with the article (الْأَوَّلُ …); feminine
/// forms add -a (الْأُولَى for the first).
const ORD_M: [&str; 10] = [
    "الْأَوَّلُ",
    "الثَّانِي",
    "الثَّالِثُ",
    "الرَّابِعُ",
    "الْخَامِسُ",
    "السَّادِسُ",
    "السَّابِعُ",
    "الثَّامِنُ",
    "التَّاسِعُ",
    "الْعَاشِرُ",
];
const ORD_F: [&str; 10] = [
    "الْأُولَى",
    "الثَّانِيَةُ",
    "الثَّالِثَةُ",
    "الرَّابِعَةُ",
    "الْخَامِسَةُ",
    "السَّادِسَةُ",
    "السَّابِعَةُ",
    "الثَّامِنَةُ",
    "التَّاسِعَةُ",
    "الْعَاشِرَةُ",
];

/// The ordinal with the article (الْخَامِسُ عَشَرَ, الْحَادِي وَالْعِشْرُونَ),
/// for 1–99; larger numbers are read as the article and the cardinal.
pub fn ordinal(n: u64, g: Gender, c: Case) -> Vec<String> {
    let unit = |k: u64| -> String {
        let w = if g == Gender::M {
            ORD_M[(k - 1) as usize]
        } else {
            ORD_F[(k - 1) as usize]
        };
        case(w, c)
    };
    match n {
        1..=10 => vec![unit(n)],
        11..=19 => {
            let first = match (n, g) {
                (11, Gender::M) => "الْحَادِيَ".to_string(),
                (11, Gender::F) => "الْحَادِيَةَ".to_string(),
                // The first word of 12–19 ends in -a (الْخَامِسَ عَشَرَ).
                _ => format!(
                    "{}َ",
                    unit(n - 10).trim_end_matches(['\u{064f}', '\u{0650}'])
                ),
            };
            let ten = if g == Gender::M {
                "عَشَرَ"
            } else {
                "عَشْرَةَ"
            };
            vec![first, ten.into()]
        }
        20..=99 => {
            let tens = format!("الْ{}", case(TENS[(n / 10 - 2) as usize], c));
            let u = n % 10;
            if u == 0 {
                return vec![tens];
            }
            let first = match (u, g) {
                (1, Gender::M) => "الْحَادِي".to_string(),
                (1, Gender::F) => "الْحَادِيَةُ".to_string(),
                _ => unit(u),
            };
            vec![first, format!("وَ{tens}")]
        }
        _ => {
            let mut w = cardinal(n, g, c);
            w[0] = format!("الْ{}", w[0]);
            w
        }
    }
}

/// The spelling a word has in pause: its final short vowel or tanwin is
/// not written (-an written with alif keeps the alif).
pub fn pausal(w: &str) -> String {
    let mut s = w.to_string();
    if let Some(stem) = s.strip_suffix("ًا") {
        return format!("{stem}َا");
    }
    while let Some(c) = s.chars().last() {
        if matches!(c, '\u{064b}'..='\u{0650}') {
            s.pop();
        } else {
            break;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(n: u64) -> String {
        cardinal(n, Gender::M, Case::Nom).join(" ")
    }

    #[test]
    fn cardinals() {
        assert_eq!(s(0), "صِفْرٌ");
        assert_eq!(s(13), "ثَلَاثَةَ عَشَرَ");
        assert_eq!(s(21), "وَاحِدٌ وَعِشْرُونَ");
        assert_eq!(s(200), "مِئَتَانِ");
        assert_eq!(s(305), "ثَلَاثُمِئَةٍ وَخَمْسَةٌ");
        assert_eq!(s(2000), "أَلْفَانِ");
        assert_eq!(s(3000), "ثَلَاثَةُ آلَافٍ");
        assert_eq!(s(11000), "أَحَدَ عَشَرَ أَلْفًا");
        assert_eq!(s(100_000), "مِئَةُ أَلْفٍ");
        assert_eq!(s(1985), "أَلْفٌ وَتِسْعُمِئَةٍ وَخَمْسَةٌ وَثَمَانُونَ");
        assert_eq!(s(2_000_000), "مِلْيُونَانِ");
        assert_eq!(
            cardinal(2024, Gender::M, Case::Gen).join(" "),
            "أَلْفَيْنِ وَأَرْبَعَةٍ وَعِشْرِينَ"
        );
        assert_eq!(cardinal(3, Gender::F, Case::Nom).join(" "), "ثَلَاثٌ");
    }

    #[test]
    fn counted_nouns() {
        let riyal = Noun {
            one: "رِيَالٌ",
            two: "رِيَالَانِ",
            plural: "رِيَالَاتٍ",
            acc: "رِيَالًا",
            gen: "رِيَالٍ",
            gender: Gender::M,
        };
        assert_eq!(counted(1, &riyal).join(" "), "رِيَالٌ وَاحِدٌ");
        assert_eq!(counted(2, &riyal).join(" "), "رِيَالَانِ");
        assert_eq!(counted(5, &riyal).join(" "), "خَمْسَةُ رِيَالَاتٍ");
        assert_eq!(counted(50, &riyal).join(" "), "خَمْسُونَ رِيَالًا");
        assert_eq!(counted(100, &riyal).join(" "), "مِئَةُ رِيَالٍ");
    }

    #[test]
    fn ordinals() {
        assert_eq!(ordinal(5, Gender::M, Case::Nom).join(" "), "الْخَامِسُ");
        assert_eq!(ordinal(15, Gender::M, Case::Nom).join(" "), "الْخَامِسَ عَشَرَ");
        assert_eq!(
            ordinal(21, Gender::M, Case::Nom).join(" "),
            "الْحَادِي وَالْعِشْرُونَ"
        );
        assert_eq!(ordinal(3, Gender::F, Case::Nom).join(" "), "الثَّالِثَةُ");
    }
}
