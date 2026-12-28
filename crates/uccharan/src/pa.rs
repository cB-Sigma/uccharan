//! Punjabi's tones in improved mode, and the nasals of its neighbours.
//!
//! Punjabi has no breathy stops and no h inside a word: ਘ ਝ ਢ ਧ ਭ, ਹ and the
//! subscript ੍ਹ are written where the language has a tone (Bhatia 1993,
//! *Punjabi*; Gill and Gleason 1963, *A Reference Grammar of Punjabi*). At the
//! start of a word the letter gives a low tone on the vowel after it (ਘਰ
//! kə̀ɾ, which the letter rules write); after a vowel it gives a high tone on
//! that vowel (ਬਾਘ bɑ́ɡ, ਪੜ੍ਹ pə́ɽ); before a stressed vowel a low tone on
//! that one (ਪੜ੍ਹਾਈ pəɽàːiː). High is written with an acute, low with a grave.

const HIGH: char = '\u{301}';
const LOW: char = '\u{300}';
const NASAL: char = '\u{303}';

/// The spelling with ੱ written as a double letter, also where the reference
/// voice does not read it: at the end of a word and before ਘ ਝ ਢ ਧ ਭ.
pub(crate) fn doubled(word: &str) -> String {
    let mut out = String::with_capacity(word.len() + 8);
    let mut cs = word.chars().peekable();
    while let Some(c) = cs.next() {
        let next = cs.peek().copied();
        match next {
            Some(n) if c == 'ੱ' && ('ਕ'..='ੜ').contains(&n) => {
                cs.next();
                let nukta = cs.next_if_eq(&'\u{a3c}').is_some();
                // Before a breathy or aspirated letter the first half is plain.
                let first = match n {
                    'ਖ' if !nukta => 'ਕ',
                    'ਘ' => 'ਗ',
                    'ਛ' => 'ਚ',
                    'ਝ' => 'ਜ',
                    'ਠ' => 'ਟ',
                    'ਢ' => 'ਡ',
                    'ਥ' => 'ਤ',
                    'ਧ' => 'ਦ',
                    'ਫ' if !nukta => 'ਪ',
                    'ਭ' => 'ਬ',
                    n => n,
                };
                for (k, l) in [first, n].into_iter().enumerate() {
                    out.push(l);
                    if nukta {
                        out.push('\u{a3c}');
                    }
                    if k == 0 {
                        out.push('\u{a4d}');
                    }
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// One sound: a letter with its aspiration, length and marks.
struct Sound {
    stress: Option<char>,
    base: char,
    breath: bool,
    long: bool,
    nasal: bool,
    tone: Option<char>,
}

impl Sound {
    fn vowel(&self) -> bool {
        matches!(
            self.base,
            'a' | 'e' | 'i' | 'o' | 'u' | 'ɪ' | 'ʊ' | 'ɛ' | 'ɔ' | 'ə' | 'ʌ'
        )
    }

    /// Long by nature: `long` is not written on every one.
    fn heavy(&self) -> bool {
        !matches!(self.base, 'ɪ' | 'ʊ' | 'ə' | 'ʌ')
    }
}

fn parse(ipa: &str) -> Vec<Sound> {
    let mut out: Vec<Sound> = Vec::new();
    let mut stress = None;
    for c in ipa.chars() {
        // The letters that Unicode has with a tilde.
        let (c, tilde) = match c {
            'ã' => ('a', true),
            'ĩ' => ('i', true),
            'õ' => ('o', true),
            'ũ' => ('u', true),
            'ẽ' => ('e', true),
            c => (c, false),
        };
        match (c, out.last_mut()) {
            ('ˈ' | 'ˌ', _) => stress = Some(c),
            ('ʰ', Some(s)) => s.breath = true,
            ('ː', Some(s)) => s.long = true,
            (NASAL, Some(s)) => s.nasal = true,
            (HIGH | LOW, Some(s)) => s.tone = Some(c),
            _ => out.push(Sound {
                stress: stress.take(),
                base: c,
                breath: false,
                long: false,
                nasal: tilde,
                tone: None,
            }),
        }
    }
    out
}

/// The nasal said before a stop.
fn homorganic(stop: char) -> Option<char> {
    Some(match stop {
        'k' | 'ɡ' => 'ŋ',
        'c' | 'ɟ' => 'ɲ',
        'ʈ' | 'ɖ' => 'ɳ',
        't' | 'd' => 'n',
        'p' | 'b' => 'm',
        _ => return None,
    })
}

/// Nasals at the place of the stop after them; a nasal vowel before a stop is
/// the vowel and that nasal. `written`: also an n that the letters give.
fn place_nasals(v: &mut Vec<Sound>, written: bool) {
    let mut i = 0;
    while i + 1 < v.len() {
        let next = v[i + 1].base;
        if let Some(n) = homorganic(next) {
            if v[i].base == 'n' && written {
                v[i].base = n;
            } else if v[i].vowel() && v[i].nasal {
                v[i].nasal = false;
                v.insert(
                    i + 1,
                    Sound {
                        stress: None,
                        base: n,
                        breath: false,
                        long: false,
                        nasal: false,
                        tone: None,
                    },
                );
            }
        } else if matches!(next, 'n' | 'm') && v[i].vowel() && v[i].nasal && !v[i].heavy() {
            // ਪਿੰਨਾ, ਕੰਮ: the nasal sign doubles the nasal.
            v[i].nasal = false;
            v[i + 1].long = true;
        }
        i += 1;
    }
}

/// [`place_nasals`] for the other languages that write the nasal as a sign.
pub(crate) fn stop_nasals(ipa: &str) -> String {
    let mut v = parse(ipa);
    place_nasals(&mut v, false);
    write(&v)
}

/// The reading of one word with nasals at the place of the stop after them
/// and with tones for the breathy letters inside it.
pub(crate) fn spoken(ipa: &str) -> String {
    let mut v = parse(ipa);
    place_nasals(&mut v, true);
    let mut i = 1;
    while i < v.len() {
        let breathy = v[i].breath && matches!(v[i].base, 'ɡ' | 'ɟ' | 'ɖ' | 'd' | 'b' | 'ɽ');
        let h = v[i].base == 'h';
        if !breathy && !h {
            i += 1;
            continue;
        }
        let before = (0..i).rev().find(|&k| v[k].vowel());
        let after = (i + 1 < v.len() && v[i + 1].vowel()).then_some(i + 1);
        let strong = |k: usize| v[k].stress == Some('ˈ');
        let rising = after.is_some_and(strong) && before.is_none_or(|k| !v[k].heavy());
        if h && rising && v[i - 1].vowel() {
            // ਬਿਹਾਰ keeps its h.
            i += 1;
            continue;
        }
        if !v.iter().any(|s| s.tone.is_some()) {
            if rising || before.is_none() {
                if let Some(k) = after {
                    v[k].tone = Some(LOW);
                }
            } else if let Some(k) = before {
                v[k].tone = Some(HIGH);
            }
        }
        v[i].breath = false;
        if !h {
            i += 1;
            continue;
        }
        v.remove(i);
        // The inherent vowel and the short one after h are one vowel: ਸ਼ਹਿਰ
        // ʃɛ́ɾ, ਬਹੁਤ bɔ́t.
        let Some(k) = before.filter(|&k| k + 1 == i) else {
            continue;
        };
        let joined = match (v[k].base, v.get(i).map(|s| s.base)) {
            ('ə' | 'ʌ', Some('ɪ')) => Some('ɛ'),
            ('ə' | 'ʌ', Some('ʊ')) => Some('ɔ'),
            _ => None,
        };
        if let Some(b) = joined {
            let gone = v.remove(i);
            v[k].base = b;
            v[k].long = true;
            v[k].nasal |= gone.nasal;
            v[k].stress = v[k].stress.max(gone.stress);
        }
    }
    write(&v)
}

fn write(v: &[Sound]) -> String {
    let mut out = String::with_capacity(v.len() * 3);
    for s in v {
        out.extend(s.stress);
        out.push(s.base);
        out.extend(s.breath.then_some('ʰ'));
        out.extend(s.tone);
        out.extend(s.nasal.then_some(NASAL));
        out.extend(s.long.then_some('ː'));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breath_inside_a_word_is_a_tone() {
        for (from, to) in [
            ("bˈaːɡʰ", "bˈa\u{301}ːɡ"),
            ("pˈʌɽʰ", "pˈʌ\u{301}ɽ"),
            ("pəɽʰˈaːiː", "pəɽˈa\u{300}ːiː"),
            ("ʃˈʌhɪɾ", "ʃˈɛ\u{301}ːɾ"),
            ("cˈaːh", "cˈa\u{301}ː"),
            ("bɪhˈaːɾ", "bɪhˈaːɾ"),
            ("hˈaːtʰ", "hˈaːtʰ"),
            // One tone in a word.
            ("tˈʌ\u{300}ddʰaː", "tˈʌ\u{300}ddaː"),
        ] {
            assert_eq!(spoken(from), to);
        }
    }

    #[test]
    fn nasals_take_the_place_of_the_stop() {
        assert_eq!(spoken("sˈʌnbəndʰ"), "sˈʌmbə\u{301}nd");
        assert_eq!(spoken("tˈa\u{303}ːbaː"), "tˈaːmbaː");
        assert_eq!(spoken("hˈɪ\u{303}diː"), "hˈɪndiː");
    }

    #[test]
    fn addak_is_a_double_letter() {
        assert_eq!(doubled("ਦੁੱਧ"), "ਦੁਦ੍ਧ");
        assert_eq!(doubled("ਗੱਲ"), "ਗਲ੍ਲ");
    }
}
