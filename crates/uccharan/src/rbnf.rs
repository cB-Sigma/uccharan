//! Number words from rule-based number format rules (Unicode CLDR
//! `common/rbnf`), for the written form of numbers in normalise-only mode.
//!
//! The files in `lang/numbers/` hold the `%spellout-numbering` and
//! `%spellout-cardinal` rule sets of a language and the private sets they
//! use, as CLDR writes them, after three header lines (`point:`, `minus:`,
//! `percent:`). A rule is `base: text;`. In the text `<<` stands for the
//! number divided by the rule's divisor (the highest power of ten not above
//! its base), `>>` for the remainder, `<%set<` and `>%set>` read those with
//! another rule set, `=%set=` reads the number itself with another set, and
//! `[a|b]` is `a` when the remainder is not zero and `b` otherwise.

use std::collections::HashMap;

#[derive(Debug)]
struct Rule {
    base: u64,
    radix: u64,
    text: String,
}

/// The rule sets of one language.
#[derive(Debug, Default)]
pub struct Rbnf {
    sets: Vec<Vec<Rule>>,
    names: HashMap<String, usize>,
    /// Word for the decimal sign.
    pub point: String,
    /// Word before a negative number.
    pub minus: String,
    /// Word for `%` after a number.
    pub percent: String,
    /// `plural: east-slavic`: the `one` form of `$(cardinal,…)$` is used
    /// for counts ending in 1 but not 11 (Russian двадцать одна тысяча),
    /// not only for 1.
    pub east_slavic: bool,
    /// `plural: lithuanian`: one for counts ending in 1, few for counts
    /// ending in 2-9, other for the rest and for 11-19 (dvidešimt vienas
    /// tūkstantis, du tūkstančiai, dešimt tūkstančių).
    pub lithuanian: bool,
    /// `plural: czech`: the `few` form of `$(cardinal,…)$` is used for 2, 3
    /// and 4 only (Slovak dvadsaťdva tisíc), not for 22-24, 32-34, …
    pub czech: bool,
    /// `plural: slovenian`: `one` for counts ending in 01, `two` for 02,
    /// `few` for 03-04 (tri milijone, sto dva milijona).
    pub slovenian: bool,
}

/// The ordinal rule file of a language, when it has one.
pub fn ordinal_rules_for(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "brx" => include_str!("../lang/numbers/ord-brx.txt"),
        "ca" => include_str!("../lang/numbers/ord-ca.txt"),
        "cs" => include_str!("../lang/numbers/ord-cs.txt"),
        "da" => include_str!("../lang/numbers/ord-da.txt"),
        "de" => include_str!("../lang/numbers/ord-de.txt"),
        "doi" => include_str!("../lang/numbers/ord-doi.txt"),
        "el" => include_str!("../lang/numbers/ord-el.txt"),
        "es" => include_str!("../lang/numbers/ord-es.txt"),
        "fi" => include_str!("../lang/numbers/ord-fi.txt"),
        "fr" | "fr-be" | "fr-ch" => include_str!("../lang/numbers/ord-fr.txt"),
        "hu" => include_str!("../lang/numbers/ord-hu.txt"),
        "it" => include_str!("../lang/numbers/ord-it.txt"),
        "nb" => include_str!("../lang/numbers/ord-nb.txt"),
        "nl" => include_str!("../lang/numbers/ord-nl.txt"),
        "pl" => include_str!("../lang/numbers/ord-pl.txt"),
        "ru" => include_str!("../lang/numbers/ord-ru.txt"),
        "uk" => include_str!("../lang/numbers/ord-uk.txt"),
        "lv" => include_str!("../lang/numbers/ord-lv.txt"),
        "lt" => include_str!("../lang/numbers/ord-lt.txt"),
        "et" => include_str!("../lang/numbers/ord-et.txt"),
        "is" => include_str!("../lang/numbers/ord-is.txt"),
        "pt" | "pt-br" => include_str!("../lang/numbers/ord-pt.txt"),
        "ro" => include_str!("../lang/numbers/ord-ro.txt"),
        "sr" => SR,
        "hr" => HR,
        "bs" => BS,
        "sk" => SK,
        "sl" => SL,
        "sv" => include_str!("../lang/numbers/ord-sv.txt"),
        "cy" => include_str!("../lang/numbers/ord-cy.txt"),
        "ka" => include_str!("../lang/numbers/ord-ka.txt"),
        "kk" => include_str!("../lang/numbers/ord-kk.txt"),
        "lb" => include_str!("../lang/numbers/ord-lb.txt"),
        "tr" => include_str!("../lang/numbers/ord-tr.txt"),
        _ => return None,
    })
}

/// Serbian, Croatian, Bosnian and Slovak: one CLDR file holds the cardinal and the ordinal rule sets (it
/// is both the ordinal file and the number rule file).
const SR: &str = include_str!("../lang/numbers/ord-sr.txt");
const HR: &str = include_str!("../lang/numbers/ord-hr.txt");
const BS: &str = include_str!("../lang/numbers/ord-bs.txt");
const SK: &str = include_str!("../lang/numbers/ord-sk.txt");
const SL: &str = include_str!("../lang/numbers/ord-sl.txt");

/// The rule file of a language, when it has one.
pub fn rules_for(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "sr" => SR,
        "hr" => HR,
        "bs" => BS,
        "sk" => SK,
        "sl" => SL,
        "bn" => include_str!("../lang/numbers/bn.txt"),
        "fa" => include_str!("../lang/numbers/fa.txt"),
        "gu" => include_str!("../lang/numbers/gu.txt"),
        "kn" => include_str!("../lang/numbers/kn.txt"),
        "kok" => include_str!("../lang/numbers/kok.txt"),
        "ml" => include_str!("../lang/numbers/ml.txt"),
        "mr" => include_str!("../lang/numbers/mr.txt"),
        "ne" => include_str!("../lang/numbers/ne.txt"),
        "or" => include_str!("../lang/numbers/or.txt"),
        "pa" => include_str!("../lang/numbers/pa.txt"),
        "si" => include_str!("../lang/numbers/si.txt"),
        "ta" => include_str!("../lang/numbers/ta.txt"),
        "te" => include_str!("../lang/numbers/te.txt"),
        "ur" => include_str!("../lang/numbers/ur.txt"),
        "vi" => include_str!("../lang/numbers/vi.txt"),
        "cy" => include_str!("../lang/numbers/cy.txt"),
        "lb" => include_str!("../lang/numbers/lb.txt"),
        "lv" => include_str!("../lang/numbers/lv.txt"),
        "lt" => include_str!("../lang/numbers/lt.txt"),
        "et" => include_str!("../lang/numbers/et.txt"),
        "is" => include_str!("../lang/numbers/is.txt"),
        "vi-vn-x-south" => include_str!("../lang/numbers/vi-south.txt"),
        _ => return None,
    })
}

impl Rbnf {
    /// Parse a rule file.
    pub fn parse(text: &str) -> Rbnf {
        let mut r = Rbnf::default();
        let mut cur: Option<usize> = None;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line == "plural: lithuanian" {
                r.lithuanian = true;
                continue;
            }
            if line == "plural: east-slavic" {
                r.east_slavic = true;
            } else if line == "plural: czech" {
                r.czech = true;
            } else if line == "plural: slovenian" {
                r.slovenian = true;
            } else if let Some(v) = line.strip_prefix("point:") {
                r.point = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("minus:") {
                r.minus = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("percent:") {
                r.percent = v.trim().to_string();
            } else if line.starts_with('%') && line.ends_with(':') {
                let name = line.trim_end_matches(':').to_string();
                r.names.insert(name, r.sets.len());
                cur = Some(r.sets.len());
                r.sets.push(Vec::new());
            } else if let (Some(c), Some((head, body))) = (cur, line.split_once(':')) {
                // Rules for negative numbers, fractions and infinity are not used.
                let (base, radix) = match head.split_once('/') {
                    Some((b, x)) => (
                        b.trim().parse::<u64>(),
                        x.trim().parse::<u64>().unwrap_or(10),
                    ),
                    None => (head.trim().parse::<u64>(), 10),
                };
                let Ok(base) = base else { continue };
                let body = body.trim().trim_end_matches(';');
                let body = body.strip_prefix('\'').unwrap_or(body);
                r.sets[c].push(Rule {
                    base,
                    radix: radix.max(2),
                    text: body.to_string(),
                });
            }
        }
        for s in &mut r.sets {
            s.sort_by_key(|x| x.base);
        }
        r
    }

    /// The words for `n` ("%spellout-numbering").
    pub fn spell(&self, n: u64) -> String {
        let mut out = String::new();
        if let Some(&s) = self.names.get("%spellout-numbering") {
            self.format(s, n, &mut out, 0);
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The words for `n` by the rule set `name` (`%spellout-ordinal`), if
    /// the rules have it.
    pub fn spell_in(&self, name: &str, n: u64) -> Option<String> {
        let &s = self.names.get(name)?;
        let mut out = String::new();
        self.format(s, n, &mut out, 0);
        let w = out.split_whitespace().collect::<Vec<_>>().join(" ");
        (!w.is_empty()).then_some(w)
    }

    /// True when the rules have the set `name`.
    pub fn has(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }

    fn format(&self, set: usize, n: u64, out: &mut String, depth: u8) {
        let rules = &self.sets[set];
        let Some(mut i) = rules.iter().rposition(|r| r.base <= n) else {
            return;
        };
        if depth > 40 {
            return;
        }
        let divisor = |r: &Rule| {
            let mut d = 1u64;
            while d.checked_mul(r.radix).is_some_and(|x| x <= r.base) {
                d *= r.radix;
            }
            d
        };
        let mut d = divisor(&rules[i]);
        // A rule with both parts whose base is not a multiple of its divisor
        // gives way to the rule before it for exact multiples.
        let t = &rules[i].text;
        if i > 0 && t.contains('<') && t.contains('>') && n % d == 0 && rules[i].base % d != 0 {
            i -= 1;
            d = divisor(&rules[i]);
        }
        self.emit(&rules[i].text, set, n, d, out, depth);
    }

    fn emit(&self, text: &str, set: usize, n: u64, d: u64, out: &mut String, depth: u8) {
        let cs: Vec<char> = text.chars().collect();
        let mut i = 0;
        let named = |name: &str| -> usize {
            if name.is_empty() {
                set
            } else {
                self.names.get(name).copied().unwrap_or(set)
            }
        };
        while i < cs.len() {
            let c = cs[i];
            match c {
                '<' | '>' | '=' => {
                    let Some(j) = cs[i + 1..].iter().position(|&x| x == c) else {
                        break;
                    };
                    let inner: String = cs[i + 1..i + 1 + j].iter().collect();
                    i += j + 2;
                    // ">>>" is read as ">>".
                    while c == '>' && cs.get(i) == Some(&'>') {
                        i += 1;
                    }
                    match c {
                        '<' => self.format(named(&inner), n / d, out, depth + 1),
                        '>' => self.format(named(&inner), n % d, out, depth + 1),
                        _ if inner.starts_with('%') => {
                            self.format(named(&inner), n, out, depth + 1)
                        }
                        _ => out.push_str(&n.to_string()),
                    }
                    continue;
                }
                '[' => {
                    let j = cs[i..]
                        .iter()
                        .position(|&x| x == ']')
                        .unwrap_or(cs.len() - i - 1);
                    let inner: String = cs[i + 1..i + j].iter().collect();
                    let (a, b) = match inner.split_once('|') {
                        Some((a, b)) => (a.to_string(), b.to_string()),
                        None => (inner, String::new()),
                    };
                    self.emit(if n % d != 0 { &a } else { &b }, set, n, d, out, depth);
                    i += j + 1;
                    continue;
                }
                // `$(cardinal,one{million}other{millionen})$`: the form
                // for the count of the rule's divisor.
                '$' if cs.get(i + 1) == Some(&'(') => {
                    let rest: String = cs[i + 2..].iter().collect();
                    let Some(end) = rest.find(")$") else { break };
                    let q = n / d;
                    let teen = (11..=19).contains(&(q % 100));
                    let one = if self.lithuanian {
                        q % 10 == 1 && !teen
                    } else if self.east_slavic {
                        q % 10 == 1 && q % 100 != 11
                    } else {
                        q == 1
                    };
                    let few = if self.lithuanian {
                        (2..=9).contains(&(q % 10)) && !teen
                    } else if self.czech {
                        (2..=4).contains(&q)
                    } else {
                        (2..=4).contains(&(q % 10)) && !(12..=14).contains(&(q % 100))
                    };
                    let cat = if self.slovenian {
                        match q % 100 {
                            1 => "one",
                            2 => "two",
                            3 | 4 => "few",
                            _ => "other",
                        }
                    } else if one {
                        "one"
                    } else if few {
                        "few"
                    } else {
                        "other"
                    };
                    let body = &rest[..end];
                    let pick = |c: &str| {
                        let at = body.find(&format!("{c}{{"))?;
                        let v = &body[at + c.len() + 1..];
                        Some(v[..v.find('}')?].to_string())
                    };
                    if let Some(w) = pick(cat).or_else(|| pick("other")) {
                        out.push_str(&w);
                    }
                    i += 2 + rest[..end].chars().count() + 2;
                    continue;
                }
                '\u{ad}' => {}
                _ => out.push(c),
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        let r = Rbnf::parse(
            "point: point\n%spellout-numbering:\n0: =%spellout-cardinal=;\n%spellout-cardinal:\n\
             0: zero;\n1: one;\n2: two;\n3: three;\n4: four;\n5: five;\n20: twenty[->>];\n\
             100: << hundred[ >>|s];\n1000: << thousand[ >>];\n",
        );
        assert_eq!(r.spell(25), "twenty-five");
        assert_eq!(r.spell(300), "three hundreds");
        assert_eq!(r.spell(2105), "two thousand one hundred five");
    }

    #[test]
    fn languages() {
        let s = |tag: &str, n: u64| Rbnf::parse(rules_for(tag).unwrap()).spell(n);
        assert_eq!(s("ta", 25), "இருபத்து ஐந்து");
        assert_eq!(s("ta", 2024), "இரண்டாயிரத்து இருபத்து நான்கு");
        assert_eq!(s("te", 125), "నూట ఇరవై ఐదు");
        assert_eq!(s("mr", 125), "एकशे पंचवीस");
        assert_eq!(s("bn", 2345), "দুই হাজার তিনশো পঁয়তাল্লিশ");
        assert_eq!(s("ne", 3), "तीन");
        assert_eq!(s("kn", 125), "ನೂರ ಇಪ್ಪತ್ತೈದು");
    }
}
