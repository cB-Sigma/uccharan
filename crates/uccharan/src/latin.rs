//! Data-driven alphabetic languages in Latin script (`lang/es.lang`, ...).
//!
//! A word is read in four steps, each described by the language file:
//!
//! 1. letter rules (`[pre]`, see [`crate::rules`]) turn the lower-cased
//!    spelling into phonemes; a rule may write `ˈ` right before a vowel it
//!    knows to be stressed (a written accent);
//! 2. syllables are the vowels listed in `vowels =` of `[meta]` (glides and
//!    the second half of a diphthong are not listed, so they do not count);
//! 3. the stress module places primary stress (`stress =`) when no rule
//!    did, then secondary stress on alternate syllables before it;
//! 4. phoneme rules (`[post]`).
//!
//! Inside a clause the words are then joined with `‿` and the `[clause]`
//! rules run over the whole string, for changes across word boundaries
//! (Spanish spirantisation and nasal assimilation), then the mode's own
//! phoneme rules (`[post.compat]`, `[post.improved]`) on each word.
//!
//! The stress rules:
//!
//! * `spanish`: the last syllable when the word ends in a consonant other
//!   than n or s, else the one before it;
//! * `penult`, `initial`, `final`: by position.
//!
//! `secondary = alternate` puts secondary stress on the first syllable and
//! every second one after it, up to two syllables before the primary;
//! `secondary = auto` on every free syllable between two unstressed ones.
//! Vowels listed in `unstressable =` never take stress.

use std::collections::HashMap;

use crate::langdef::{self, LangFile, Numbers};
use crate::rules::{Classes, RuleSet};

/// Where primary stress goes when no letter rule marked it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stress {
    /// Last syllable after a consonant other than n or s, else the penult.
    Spanish,
    /// The second syllable from the end.
    Penult,
    /// The first syllable.
    Initial,
    /// The last syllable.
    Final,
    /// The third syllable from the end.
    Antepenult,
}

/// A Latin-script language.
#[derive(Debug)]
pub struct Latin {
    /// Language tag.
    pub tag: String,
    classes: Classes,
    /// Letter passes (`[pre]`, `[pre.2]`, ...), applied in order.
    pre: Vec<RuleSet>,
    /// Letter passes of improved mode only, after the others
    /// (`[pre.improved]`, `[pre.improved.2]`).
    pre_improved: Vec<RuleSet>,
    /// Letter rules of one mode only (`[letters.compat]`,
    /// `[letters.improved]`), applied to the spelling before `[pre]`.
    letters_compat: RuleSet,
    letters_improved: RuleSet,
    /// `[respell]` lines `word spelling`: the word is read as if written
    /// so, also inside the affixes of `respell-prefixes` and
    /// `respell-suffixes` (Indonesian and Malay: which e is é);
    /// `[respell.compat]` and `[respell.improved]` for one mode only.
    respell: HashMap<String, String>,
    respell_compat: HashMap<String, String>,
    respell_improved: HashMap<String, String>,
    respell_prefixes: Vec<String>,
    respell_suffixes: Vec<String>,
    /// Phoneme passes after stress (`[post]`, `[post.2]`, ...).
    post: Vec<RuleSet>,
    /// The mode's phoneme passes, after the clause rules (`[post.compat]`
    /// then `[post.compat.2]`; `[post.improved]` then `[post.improved.2]`).
    post_compat: Vec<RuleSet>,
    post_improved: Vec<RuleSet>,
    clause: RuleSet,
    vowels: Vec<char>,
    /// Nuclei that take primary stress only when the word has no other
    /// (`unstressable =`): reduced vowels and the placeholders that letter
    /// rules write for unstressed prefixes.
    unstressable: Vec<char>,
    /// Letters that count as vowels when deciding whether a word can be
    /// read or must be spelled.
    spell_vowels: String,
    /// A letter name's open e is close when the name loses its stress
    /// (`spell-close-e = yes`).
    spell_close_e: bool,
    /// The main stress of a spelled abbreviation is on its first letter
    /// (`spell-stress = first`), not its last.
    spell_first: bool,
    /// A single consonant letter is read by its name even when the word
    /// table has an entry for it (`letter-names = yes`).
    letter_names: bool,
    /// The table's entries for two- and three-letter capitals are used
    /// (`caps-entries = yes`); otherwise such a token is spelled.
    caps_entries: bool,
    /// Capital `I` is the dotless `ı` (`dotless-i = yes`, Turkish).
    dotless_i: bool,
    /// Small words that are read as words when written in capitals
    /// (`caps-words = de het`; `*` stands for the `[unstressed]` list).
    /// Other capitals of two or three letters are spelled.
    caps_words: Vec<String>,
    /// `spell-caps = no-vowel`: outside compatible mode, capitals of two or
    /// three letters are spelled only when they have no vowel letter (Greek
    /// ΗΠΑ is read as a word, ΔΝΤ spelled).
    spell_caps_no_vowel: bool,
    /// `number-join = whole-compat`: in compatible mode, number words
    /// joined with `+` are stressed as one word, with the primary stress of
    /// the last part and the secondary stresses of the language's rule
    /// (the Greek voice's "ˌikosˌieptˈa").
    join_whole_compat: bool,
    /// `number-join = keep`: number words joined with `+` keep the stress
    /// of every part (the Vietnamese voice's "mˈyə2jmˈo6t̪").
    join_keep: bool,
    stress: Stress,
    /// See `improved-stress` in [`Latin::from_text`].
    improved_stress: Option<Stress>,
    secondary: bool,
    /// `elision = yes`: `l'`, `qu'` and the like are read with the next word.
    elision: bool,
    /// `hyphen-glottal = yes`: a word written with a hyphen between a
    /// consonant and a vowel is one word, the hyphen a glottal stop for the
    /// letter rules (Tagalog mag-aral, pag-asa, araw-araw).
    hyphen_glottal: bool,
    /// `sandhi-block = h`: words that begin with one of these letters, and
    /// numbers written in digits, take no part in the `[clause]` rules
    /// with the word before them.
    sandhi_block: Option<String>,
    /// `sandhi-block-numbers = yes`: no clause rule links a number word
    /// to the word after it either (Greek "χιλιάδες μέτρα", no z).
    sandhi_block_after_numbers: bool,
    /// `polytonic = fold`: polytonic Greek letters are read as their
    /// monotonic forms (breathings dropped, every accent the tonos).
    polytonic: bool,
    /// `tones = ⁰ 2 ɜ 4 5 6`: the word is one syllable of a tone language
    /// written with tone marks (Vietnamese): the letter rules read it
    /// without its tone mark, and the symbol of its tone (ngang, huyền,
    /// sắc, hỏi, ngã, nặng) is written after the last vowel.
    tones: Vec<String>,
    /// `native-onsets = …` and `native-codas = …`: the spelling of a native
    /// syllable (onset, vowel letters of `spell-vowels`, coda); a word
    /// that is not one is read by the request's English (the Vietnamese
    /// voice switches to English for such words).
    native: Option<(Vec<String>, Vec<String>, String)>,
    /// `[aspirated]`: words (or, with a final `*`, beginnings of words)
    /// that no clause rule reaches into.
    aspirated: Vec<(String, bool)>,
    /// `[h-muet.compat]`: in compatible mode every word written with h
    /// first is treated as in `[aspirated]` unless it is in this list
    /// (words, or beginnings of words with a final `*`), as the French
    /// reference voice does. Empty: off.
    h_muet: Vec<(String, bool)>,
    /// `fuse = na do ...`: these words make one word with the word after
    /// them, stressed again as a whole (Czech prepositions).
    fuse: Vec<String>,
    /// `fuse-max = 3`: … only when the word after them has at most this
    /// many syllables (the Slovak reference voice); 0: no limit.
    fuse_max: usize,
    /// `fuse-keep = yes`: a fused word keeps the stress of the word after
    /// the preposition, which stays unstressed (Slovenian v, z).
    fuse_keep: bool,
    /// `promote-before-final = a az`: these words take primary stress
    /// before a last word of a clause that has only secondary stress there
    /// (`word p s` in `[unstressed]`).
    promote: Vec<String>,
    /// `clitic-verbs = ont sont` and `clitic-subjects = ils elles ...`:
    /// inside a clause, these verbs have no stress after one of these
    /// pronouns (French "ils ont", not "les enfants ont").
    clitic_verbs: Vec<String>,
    /// `[context.compat]` lines `WORD PREV|PREV... READING`: in compatible
    /// mode the word right after one of these words (`*a`: a word ending
    /// in a) is read so (French "de son", "le son": the noun, stressed and
    /// with no liaison; Catalan "i" after a vowel letter).
    context: Vec<(String, Vec<String>, String)>,
    clitic_subjects: Vec<String>,
    /// `vowel-mark = yes`: inside a clause, a word written with a vowel
    /// letter first has `⁑` before its phonemes for the `[clause]` rules.
    vowel_mark: bool,
    /// `vowel-mark = h`: also words written with a silent h and a vowel.
    vowel_mark_h: bool,
    /// `vowel-mark-except = u`: a word written with one of these letters
    /// first gets `⁂` before its `⁑` (Catalan: no glide before "un").
    vowel_mark_except: String,
    /// `secondary = auto`: trochaic secondary stresses.
    auto_secondary: bool,
    /// `stress-options =` words (see [`Latin::from_text`]).
    no_auto_secondary: bool,
    final_no_secondary: bool,
    initial_secondary: bool,
    two_syllable_secondary: bool,
    final_vowel_unstressed: bool,
    /// `stress-options = before-unstressable` (final stress): the stress
    /// falls on the vowel before the first vowel that may not take it, and
    /// a word whose first vowel may not take it has none (the Kazakh
    /// reference voice: машина mˈɑʃəjnɑ, қызмет qəzmet).
    before_unstressable: bool,
    final_long: bool,
    schwa_final: bool,
    schwa_final_improved: bool,
    alternate_free: bool,
    /// `compound-first`: in compatible mode the first part of a number word
    /// joined with `+` keeps its primary stress as well as the last
    /// (Indonesian dua+puluh+lima).
    compound_first: bool,
    words: HashMap<String, (String, String)>,
    /// `[words.improved]`: readings used in improved mode only, before the
    /// word table (where the reference voice's reading is a known error).
    words_improved: HashMap<String, String>,
    /// `[spelling.improved]` lines `LETTERS FROM TO`: in improved mode a
    /// word written with LETTERS has FROM in its reading replaced by TO, at
    /// most once for each time it has the letters (French gn: nj -> ɲ).
    spelling_improved: Vec<(String, String, String)>,
    unstressed: HashMap<String, (u8, u8)>,
    /// `[unstressed.improved]`: more words without stress, in improved
    /// mode only (Russian prepositions, which the reference voice stresses).
    unstressed_improved: HashMap<String, (u8, u8)>,
    /// `[unstressed.compat]`: words without stress in compatible mode only
    /// (the reference voice's habits).
    unstressed_compat: HashMap<String, (u8, u8)>,
    /// `[clause.improved]`: clause rules of improved mode only, after
    /// `[clause]`.
    clause_improved: RuleSet,
    /// `[clause.compat]`: clause rules of compatible mode only.
    clause_compat: RuleSet,
    /// A suffix read with its own stress after the stem's (`-mente`).
    suffix: Option<(String, String)>,
    /// Letter names for spelled words (`[spell]`).
    spell: HashMap<char, String>,
    /// Letters beyond ASCII that the language file reads (`[spell]` and
    /// the letter rules of `[pre]`): see [`Latin::fold_foreign`].
    alphabet: String,
    /// Number words.
    pub numbers: Numbers,
    /// `reader = ru`: words are read by [`crate::cyr`] (stress, then
    /// letters) instead of the letter rules and the stress rule.
    reader: Option<crate::cyr::Kind>,
    /// `compat-stress = penult` (a reader language): compatible mode
    /// stresses every word of several syllables on its second vowel from the
    /// end, as the reference voice does (Ukrainian).
    compat_penult: bool,
    /// `roman-latin = yes`: Roman numerals in Latin capitals are numbers of
    /// this language, which is written in another script (Georgian).
    roman_latin: bool,
    /// `roman-latin = improved`: the same in improved mode only.
    roman_latin_improved: bool,
    /// `[abbreviations]`: written abbreviations (lower case, with their
    /// full stops) and the words said for them (improved and normalise-only
    /// mode).
    abbreviations: Vec<(String, String)>,
    /// `[stress]`, `[stress.suffix]` and `[stress.prefix]` of a reader
    /// language.
    stress_list: crate::cyr::StressList,
    /// The letter names of `[spell]` in compatible mode, where a reader
    /// language writes them as spellings (improved mode: `spell`).
    spell_compat: HashMap<char, String>,
    /// `number-rules = yes`: improved and normalise-only mode spell numbers
    /// with the rule file `lang/numbers/<tag>.txt` (`numbers` describes the
    /// reference voice's number words).
    numbers_improved: Option<Numbers>,
}

const JOIN: char = '‿';
/// Stands before a word that is cut off from the word before it.
const BLOCK: char = '⁞';
/// Stands before a word written with a vowel letter first.
const VOWEL: char = '⁑';
/// Before [`VOWEL`] for a word written with a `vowel-mark-except` letter first.
const EXCEPT: char = '⁂';
/// Stands before a clitic of a reader language (Russian из, под), for the
/// `[clause.improved]` rules.
const CLITIC: char = '⁜';

impl Latin {
    /// Parse a language file.
    pub fn from_text(text: &str) -> Result<Latin, String> {
        let f = LangFile::parse(text);
        let meta = f.meta();
        let mut classes = f.classes();
        let mut passes = |name: &str| -> Result<Vec<RuleSet>, String> {
            let mut v = vec![f.rules(name, &mut classes)?];
            for k in 2..=6 {
                let r = f.rules(&format!("{name}.{k}"), &mut classes)?;
                if !r.is_empty() {
                    v.push(r);
                }
            }
            v.retain(|r| !r.is_empty());
            Ok(v)
        };
        let pre = passes("pre")?;
        let pre_improved = passes("pre.improved")?;
        let post = passes("post")?;
        let letters_compat = f.rules("letters.compat", &mut classes)?;
        let letters_improved = f.rules("letters.improved", &mut classes)?;
        let mut mode_passes = |name: &str| -> Result<Vec<RuleSet>, String> {
            let mut v = vec![
                f.rules(name, &mut classes)?,
                f.rules(&format!("{name}.2"), &mut classes)?,
            ];
            v.retain(|r| !r.is_empty());
            Ok(v)
        };
        let post_compat = mode_passes("post.compat")?;
        let post_improved = mode_passes("post.improved")?;
        let clause = f.rules("clause", &mut classes)?;
        let clause_improved = f.rules("clause.improved", &mut classes)?;
        let clause_compat = f.rules("clause.compat", &mut classes)?;
        let stress_of = |v: Option<&str>| match v {
            Some("spanish") => Stress::Spanish,
            Some("initial") => Stress::Initial,
            Some("final") => Stress::Final,
            Some("antepenult") => Stress::Antepenult,
            _ => Stress::Penult,
        };
        let stress = stress_of(meta.get("stress").map(String::as_str));
        // `improved-stress`: the stress rule of improved mode, where it is
        // not the reference voice's (Luxembourgish: initial, the voice's
        // penultimate).
        let improved_stress = meta
            .get("improved-stress")
            .map(|v| stress_of(Some(v.as_str())));
        // `stress-options =` final-no-secondary (no secondary stress on the
        // last syllable), initial-secondary (a lone syllable before the
        // primary gets one), two-syllable-secondary, final-vowel-unstressed
        // (a word-final vowel gives its stress to the syllable before),
        // final-long (penult rule: a long final vowel after a short one),
        // schwa-final (penult rule: an unstressable penult gives the stress
        // to the last syllable, not the one before; schwa-final-improved: in
        // improved mode only), alternate-free
        // (`secondary = alternate` starts at the first syllable that may
        // take stress and passes over the ones that may not), compound-first
        // (see `compound_first`).
        let reader = meta.get("reader").and_then(|r| crate::cyr::Kind::parse(r));
        let options = meta.get("stress-options").cloned().unwrap_or_default();
        let opt = |name: &str| options.split_whitespace().any(|o| o == name);
        let respell = |name: &str| -> HashMap<String, String> {
            f.lines(name)
                .iter()
                .filter_map(|l| {
                    let mut p = l.split_whitespace();
                    Some((p.next()?.to_lowercase(), p.next()?.to_string()))
                })
                .collect()
        };
        let list = |name: &str| -> Vec<String> {
            let mut v: Vec<String> = meta
                .get(name)
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default();
            // Longest first.
            v.sort_by_key(|x| std::cmp::Reverse(x.chars().count()));
            v
        };
        Ok(Latin {
            tag: meta.get("tag").cloned().unwrap_or_default(),
            pre,
            pre_improved,
            letters_compat,
            letters_improved,
            respell: respell("respell"),
            respell_compat: respell("respell.compat"),
            respell_improved: respell("respell.improved"),
            respell_prefixes: list("respell-prefixes"),
            respell_suffixes: list("respell-suffixes"),
            post,
            post_compat,
            post_improved,
            clause,
            vowels: meta
                .get("vowels")
                .map(|v| {
                    v.split_whitespace()
                        .filter_map(|x| x.chars().next())
                        .collect()
                })
                .unwrap_or_default(),
            unstressable: meta
                .get("unstressable")
                .map(|v| {
                    v.split_whitespace()
                        .filter_map(|x| x.chars().next())
                        .collect()
                })
                .unwrap_or_default(),
            spell_vowels: meta
                .get("spell-vowels")
                .cloned()
                .unwrap_or_else(|| "aeiouáéíóúüy".to_string()),
            spell_close_e: meta.get("spell-close-e").is_some_and(|v| v == "yes"),
            spell_first: meta.get("spell-stress").is_some_and(|v| v == "first"),
            letter_names: meta.get("letter-names").is_some_and(|v| v == "yes"),
            caps_entries: meta.get("caps-entries").is_some_and(|v| v == "yes"),
            dotless_i: meta.get("dotless-i").is_some_and(|v| v == "yes"),
            caps_words: meta
                .get("caps-words")
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            spell_caps_no_vowel: meta.get("spell-caps").is_some_and(|v| v == "no-vowel"),
            join_whole_compat: meta.get("number-join").is_some_and(|v| v == "whole-compat"),
            join_keep: meta.get("number-join").is_some_and(|v| v == "keep"),
            stress,
            improved_stress,
            secondary: meta.get("secondary").is_some_and(|v| v == "alternate"),
            elision: meta.get("elision").is_some_and(|v| v == "yes"),
            hyphen_glottal: meta.get("hyphen-glottal").is_some_and(|v| v == "yes"),
            sandhi_block: meta.get("sandhi-block").cloned(),
            polytonic: meta.get("polytonic").is_some_and(|v| v == "fold"),
            native: meta.get("native-onsets").map(|o| {
                let list = |v: &str| {
                    let mut l: Vec<String> = v.split_whitespace().map(str::to_string).collect();
                    // Longest first.
                    l.sort_by_key(|x| std::cmp::Reverse(x.chars().count()));
                    l
                };
                (
                    list(o),
                    list(meta.get("native-codas").map_or("", String::as_str)),
                    // The vowel letters without their tone marks.
                    crate::compose::split_tone(
                        meta.get("spell-vowels").map_or("aeiou", String::as_str),
                    )
                    .0,
                )
            }),
            tones: meta
                .get("tones")
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            sandhi_block_after_numbers: meta
                .get("sandhi-block-numbers")
                .is_some_and(|v| v == "yes"),
            aspirated: word_patterns(&f.lines("aspirated")),
            h_muet: word_patterns(&f.lines("h-muet.compat")),
            fuse: meta
                .get("fuse")
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            fuse_max: meta
                .get("fuse-max")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            fuse_keep: meta.get("fuse-keep").is_some_and(|v| v == "yes"),
            promote: meta
                .get("promote-before-final")
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            context: f
                .lines("context.compat")
                .iter()
                .filter_map(|l| {
                    let mut p = l.split_whitespace();
                    let w = p.next()?.to_string();
                    let prev = p.next()?.split('|').map(str::to_string).collect();
                    Some((w, prev, p.next()?.to_string()))
                })
                .collect(),
            clitic_verbs: meta
                .get("clitic-verbs")
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            clitic_subjects: meta
                .get("clitic-subjects")
                .map(|v| v.split_whitespace().map(str::to_string).collect())
                .unwrap_or_default(),
            vowel_mark: meta
                .get("vowel-mark")
                .is_some_and(|v| v == "yes" || v == "h"),
            vowel_mark_h: meta.get("vowel-mark").is_some_and(|v| v == "h"),
            vowel_mark_except: meta.get("vowel-mark-except").cloned().unwrap_or_default(),
            auto_secondary: meta
                .get("secondary")
                .is_some_and(|v| v == "auto" || v == "none"),
            no_auto_secondary: meta.get("secondary").is_some_and(|v| v == "none"),
            final_no_secondary: opt("final-no-secondary"),
            initial_secondary: opt("initial-secondary"),
            two_syllable_secondary: opt("two-syllable-secondary"),
            final_vowel_unstressed: opt("final-vowel-unstressed"),
            before_unstressable: opt("before-unstressable"),
            final_long: opt("final-long"),
            schwa_final: opt("schwa-final"),
            schwa_final_improved: opt("schwa-final-improved"),
            alternate_free: opt("alternate-free"),
            compound_first: opt("compound-first"),
            words: langdef::words(&f),
            spelling_improved: f
                .lines("spelling.improved")
                .iter()
                .filter_map(|l| {
                    let mut p = l.split_whitespace();
                    Some((
                        p.next()?.to_string(),
                        p.next()?.to_string(),
                        p.next()?.to_string(),
                    ))
                })
                .collect(),
            words_improved: f
                .lines("words.improved")
                .iter()
                .filter_map(|l| {
                    let (w, r) = l.split_once(char::is_whitespace)?;
                    Some((w.to_string(), r.trim().to_string()))
                })
                .collect(),
            unstressed: langdef::unstressed(&f),
            unstressed_improved: langdef::unstressed_in(&f, "unstressed.improved"),
            unstressed_compat: langdef::unstressed_in(&f, "unstressed.compat"),
            clause_improved,
            clause_compat,
            suffix: meta.get("suffix").and_then(|v| {
                let (a, b) = v.split_once(char::is_whitespace)?;
                Some((a.to_string(), b.trim().to_string()))
            }),
            numbers: Numbers::parse(&f),
            numbers_improved: meta
                .get("number-rules")
                .filter(|v| *v == "yes")
                .and_then(|_| crate::rbnf::rules_for(meta.get("tag").map_or("", String::as_str)))
                .map(|r| {
                    // With `decimal comma-natural` the rule file's numbers
                    // read the comma as the decimal sign too.
                    let mut n = Numbers::parse(&f).with_speller(r);
                    n.decimal_comma |= n.decimal_comma_natural;
                    n
                })
                .or_else(|| {
                    // `decimal comma-natural`: improved and normalise-only
                    // mode read the comma as the decimal sign.
                    let mut n = Numbers::parse(&f);
                    n.decimal_comma = true;
                    if !n.point_improved.is_empty() {
                        n.point = n.point_improved.clone();
                    }
                    n.decimal_comma_natural.then_some(n)
                }),
            spell: spell_names(&f, reader, false),
            spell_compat: spell_names(&f, reader, true),
            reader,
            compat_penult: meta.get("compat-stress").is_some_and(|v| v == "penult"),
            roman_latin: meta.get("roman-latin").is_some_and(|v| v == "yes"),
            roman_latin_improved: meta.get("roman-latin").is_some_and(|v| v == "improved"),
            abbreviations: f
                .lines("abbreviations")
                .iter()
                .filter_map(|l| {
                    let (k, v) = l.split_once(char::is_whitespace)?;
                    Some((k.to_lowercase(), v.trim().to_string()))
                })
                .collect(),
            stress_list: crate::cyr::StressList::parse(
                &f.lines("stress"),
                &f.lines("stress.suffix"),
                &f.lines("stress.prefix"),
            ),
            alphabet: {
                // The letters of `[spell]` and of the left side of the
                // first letter rules and of the per-mode ones (later passes
                // read phonemes); in a language written with tone marks, the
                // vowel letters of `spell-vowels` with their tone marks too.
                let toned = meta.contains_key("tones");
                let mut a: Vec<char> = f
                    .lines("spell")
                    .iter()
                    .filter_map(|l| l.chars().next())
                    .chain(
                        meta.get("spell-vowels")
                            .filter(|_| toned)
                            .map(|v| v.chars().collect::<Vec<_>>())
                            .unwrap_or_default(),
                    )
                    .chain(
                        f.lines("pre")
                            .iter()
                            .chain(f.lines("letters.compat").iter())
                            .chain(f.lines("letters.improved").iter())
                            .flat_map(|l| {
                                l.split_once("->")
                                    .map_or("", |(lhs, _)| lhs)
                                    .chars()
                                    .collect::<Vec<_>>()
                            }),
                    )
                    .filter(|c| c.is_alphabetic() && !c.is_ascii())
                    .flat_map(char::to_lowercase)
                    .collect();
                a.sort_unstable();
                a.dedup();
                a.into_iter().collect()
            },
            classes,
        })
    }

    /// The abbreviation written in two or three chunks ("т. е.", "и т. д.")
    /// that the chunks `(text, followed by a full stop)` start with: how
    /// many chunks it takes and the words said for it.
    /// `clause_end`: the last of `chunks` ends a sentence with a full stop,
    /// which may be the abbreviation's own ("… 10 000 руб.").
    pub fn abbreviation(&self, chunks: &[(&str, bool)], clause_end: bool) -> Option<(usize, &str)> {
        if self.abbreviations.is_empty() {
            return None;
        }
        let mut key = String::new();
        let mut best = None;
        for (k, (t, dot)) in chunks.iter().take(3).enumerate() {
            key.push_str(&t.to_lowercase());
            if *dot {
                key.push('.');
            }
            let last = k + 1 == chunks.len();
            let found = self.abbreviations.iter().find(|(a, _)| {
                *a == key
                    || (!*dot
                        && a.ends_with('.')
                        && a[..a.len() - 1] == key
                        && ((last && clause_end) || key.contains('.')))
            });
            // One chunk ("т.е.") is read by `Numbers::abbreviation`.
            if let Some((_, v)) = found.filter(|_| k > 0) {
                best = Some((k + 1, v.as_str()));
            }
            if !*dot {
                break;
            }
        }
        best
    }

    /// True when `word`, written in Latin capitals in text of a language of
    /// another script, is a Roman numeral this language reads (`roman-latin`:
    /// two letters or more, XX, XXI; a single letter is a letter).
    /// `roman-latin = improved`: in improved mode only (Kazakh: the
    /// reference voice reads the numeral in English).
    pub fn reads_roman(&self, word: &str, compat: bool) -> bool {
        (self.roman_latin || (self.roman_latin_improved && !compat))
            && word.chars().nth(1).is_some()
            && self.roman_number(word, compat).is_some()
    }

    /// True for a word that the language's syllable spelling (`native-onsets`,
    /// `native-codas`) cannot write: a foreign word, read by English. Words
    /// without a vowel letter (abbreviations, spelled) and number words are
    /// not foreign.
    pub fn is_foreign(&self, word: &str) -> bool {
        let Some((onsets, codas, vowels)) = &self.native else {
            return false;
        };
        if word.contains(['#', '¤']) || !word.chars().all(char::is_alphabetic) {
            return false;
        }
        // Capitals of up to three letters are spelled with the language's
        // letter names.
        if word.chars().count() <= 3 && word.chars().all(char::is_uppercase) {
            return false;
        }
        let (lower, _) = crate::compose::split_tone(&word.to_lowercase());
        if !lower.chars().any(|c| vowels.contains(c)) {
            return false;
        }
        let mut rest = lower.as_str();
        // The longest onset after which a vowel letter follows (gì: g, ì).
        if let Some(o) = onsets.iter().find(|o| {
            rest.strip_prefix(o.as_str())
                .is_some_and(|r| r.starts_with(|c| vowels.contains(c)))
        }) {
            rest = &rest[o.len()..];
        }
        let nucleus = rest.len() - rest.trim_start_matches(|c| vowels.contains(c)).len();
        if nucleus == 0 || rest[..nucleus].chars().count() > 3 {
            return true;
        }
        rest = &rest[nucleus..];
        !(rest.is_empty() || codas.iter().any(|c| c == rest))
    }

    /// True when the language file lists the lower-cased word (`[words]`,
    /// `[respell]` or `[unstressed]`).
    pub fn is_listed(&self, lower: &str) -> bool {
        self.words.contains_key(lower)
            || self.respell.contains_key(lower)
            || self.unstressed.contains_key(lower)
    }

    /// The number words of a mode: the reference voice's in compatible
    /// mode, the rule file's (`number-rules = yes`) otherwise.
    pub fn numbers_for(&self, compat: bool) -> &Numbers {
        match &self.numbers_improved {
            Some(n) if !compat => n,
            _ => &self.numbers,
        }
    }

    /// The number words of normalise-only mode: the rule file's when the
    /// language has one, in every mode (they are the written language).
    pub fn numbers_written(&self) -> &Numbers {
        self.numbers_improved.as_ref().unwrap_or(&self.numbers)
    }

    fn is_vowel(&self, c: char) -> bool {
        self.vowels.contains(&c)
    }

    /// Place stress marks on a phoneme string from the letter rules.
    ///
    /// Letter rules may write `ˈ`, `ˌ` or `°` (never stressed) right before
    /// a vowel. Without a written primary stress the position rule picks
    /// one; `secondary = auto` then gives secondary stress to every
    /// syllable that is free and stands between two syllables without
    /// stress, scanning from the left (a trochaic pattern).
    fn stress(&self, ph: &str, spelling: &str) -> String {
        self.stress_in(ph, spelling, true)
    }

    /// [`Latin::stress`] for one mode (`schwa-final-improved` applies in
    /// improved mode only).
    fn stress_in(&self, ph: &str, spelling: &str, compat: bool) -> String {
        // Short words (nearly all) are worked on without the heap.
        const SHORT: usize = 64;
        let (mut cs_short, mut nuclei_short, mut level_short) =
            (['\0'; SHORT], [0usize; SHORT], [0i8; SHORT]);
        let (mut cs_long, mut nuclei_long, mut level_long) = (Vec::new(), Vec::new(), Vec::new());
        let short = ph.len() <= SHORT;
        let cs: &mut [char] = if short {
            let mut k = 0;
            for c in ph.chars() {
                cs_short[k] = c;
                k += 1;
            }
            &mut cs_short[..k]
        } else {
            cs_long.extend(ph.chars());
            &mut cs_long
        };
        let n = cs.iter().filter(|&&c| self.is_vowel(c)).count();
        let (nuclei, level): (&mut [usize], &mut [i8]) = if short {
            (&mut nuclei_short[..n], &mut level_short[..n])
        } else {
            nuclei_long.resize(n, 0);
            level_long.resize(n, 0);
            (&mut nuclei_long, &mut level_long)
        };
        let mut k = 0;
        for (i, &c) in cs.iter().enumerate() {
            if self.is_vowel(c) {
                nuclei[k] = i;
                k += 1;
            }
        }
        let is_mark = |c: char| matches!(c, 'ˈ' | 'ˌ' | '°');
        if n == 0 {
            return ph.chars().filter(|&c| !is_mark(c)).collect();
        }
        // Levels: -1 free, 0 never stressed, 2 secondary, 4 primary.
        // `‖` and `¦` are morpheme boundaries whose next free syllable
        // takes primary or secondary stress.
        let mut pending: i8 = -1;
        let mut v = 0;
        for (i, &c) in cs.iter().enumerate() {
            match c {
                '‖' => pending = 4,
                '¦' => pending = 2,
                _ => {}
            }
            if v < n && nuclei[v] == i {
                let l = match i.checked_sub(1).map(|j| cs[j]) {
                    Some('ˈ') => 4,
                    Some('ˌ') => 2,
                    Some('°') => 0,
                    _ if self.unstressable.contains(&c) => 0,
                    _ => std::mem::replace(&mut pending, -1),
                };
                level[v] = l;
                v += 1;
            }
        }
        for c in cs.iter_mut() {
            if matches!(*c, '‖' | '¦') {
                *c = '‧';
            }
        }
        let cs: &[char] = cs;
        let long = |k: usize| cs.get(nuclei[k] + 1) == Some(&'ː');
        let marked = level.iter().position(|&l| l == 4);
        let free = |k: usize| level[k] != 0;
        let stress = match self.improved_stress {
            Some(s) if !compat => s,
            _ => self.stress,
        };
        let primary = marked.or_else(|| match stress {
            // The first free syllable, found by the scan below.
            Stress::Initial if self.auto_secondary => None,
            Stress::Initial => Some((0..n).find(|&k| free(k)).unwrap_or(0)),
            Stress::Final if self.before_unstressable => match (0..n).position(|k| !free(k)) {
                Some(0) => None,
                Some(k) => Some(k - 1),
                None => Some(n - 1),
            },
            Stress::Final => Some((0..n).rev().find(|&k| free(k)).unwrap_or(n - 1)),
            Stress::Penult | Stress::Antepenult => {
                let back = if stress == Stress::Penult { 2 } else { 3 };
                let mut k = n.saturating_sub(back);
                if self.final_long && n >= 2 && long(n - 1) && !long(n - 2) {
                    k = n - 1;
                }
                if level[k] == 0 && n > 1 {
                    let schwa_final = self.schwa_final || (self.schwa_final_improved && !compat);
                    k = if schwa_final && k + 1 < n && level[k + 1] != 0 {
                        k + 1
                    } else if k > 0 {
                        k - 1
                    } else {
                        k + 1
                    };
                }
                Some(k)
            }
            Stress::Spanish => {
                let last = spelling.chars().last().unwrap_or(' ');
                Some(if matches!(last, 'a' | 'e' | 'i' | 'o' | 'u' | 'n' | 's') {
                    n.saturating_sub(2)
                } else {
                    n - 1
                })
            }
        });
        if let Some(p) = primary {
            level[p] = 4;
        }
        if self.final_vowel_unstressed
            && marked.is_none()
            && n >= 2
            && level[n - 1] == 4
            && cs.last().is_some_and(|&c| self.is_vowel(c) || c == 'ː')
        {
            level[n - 1] = 0;
            level[n - 2] = 4;
        }
        if self.secondary && primary.is_some_and(|p| p >= 2) {
            let p = primary.unwrap_or(0);
            let mut k = if self.alternate_free {
                (0..p).find(|&k| level[k] != 0).unwrap_or(p)
            } else {
                0
            };
            while k + 1 < p {
                if !self.alternate_free || level[k] < 0 {
                    level[k] = 2;
                }
                k += 2;
            }
        }
        // `before-unstressable`: a word whose first vowel may not take the
        // stress keeps none.
        let stressless = self.before_unstressable && primary.is_none();
        if self.auto_secondary && !stressless {
            let mut next = if level.contains(&4) { 2 } else { 4 };
            if self.two_syllable_secondary && n == 2 {
                if level[0] == 4 && level[1] < 0 {
                    level[1] = 2;
                } else if level[1] == 4 && level[0] < 0 {
                    level[0] = 2;
                }
            }
            if self.initial_secondary && n >= 3 && level[0] < 0 && level[1] >= 4 {
                level[0] = 2;
            }
            for k in 0..n {
                if level[k] >= 0 {
                    continue;
                }
                if next == 2 && (self.no_auto_secondary || (self.final_no_secondary && k + 1 == n))
                {
                    continue;
                }
                let before = if k == 0 { 0 } else { level[k - 1] };
                let after = if k + 1 == n { 0 } else { level[k + 1] };
                // A following rule-written secondary stress blocks a
                // secondary here; a primary may still stand before it.
                if before <= 0 && (after <= 0 || (next == 4 && after < 2)) {
                    level[k] = next;
                    next = 2;
                }
            }
            if !level.contains(&4) {
                // Every syllable was blocked: the first one that may carry it.
                let k = (0..n).find(|&k| level[k] != 0).unwrap_or(0);
                level[k] = 4;
            }
        }
        let mut out = String::with_capacity(ph.len() + 4);
        let mut v = 0;
        for (i, &c) in cs.iter().enumerate() {
            if is_mark(c) {
                continue;
            }
            if v < n && nuclei[v] == i {
                match level[v] {
                    4 => out.push('ˈ'),
                    2 => out.push('ˌ'),
                    _ => {}
                }
                v += 1;
            }
            out.push(c);
        }
        out
    }

    /// Pronunciation of one word.
    pub fn word(&self, word: &str, compat: bool) -> String {
        // Running text repeats its words: remember recent answers.
        let space = (self as *const Latin as usize) ^ usize::from(compat);
        crate::data::memo(space, word, || Some(self.word_uncached(word, compat)))
            .unwrap_or_default()
    }

    fn word_uncached(&self, word: &str, compat: bool) -> String {
        let mut lower = word.to_lowercase();
        // Polytonic Greek is read in its monotonic spelling.
        if self.polytonic {
            if let Some(m) = crate::compose::monotonic(&lower) {
                lower = m;
            }
        }
        // Number words joined with `+` keep the stress of each part, all but
        // the last demoted to secondary.
        if lower.contains('+') {
            let parts: Vec<&str> = lower.split('+').filter(|p| !p.is_empty()).collect();
            // `[words]` entries written `+word` are the reading of a part
            // inside such a compound only (Indonesian `+belas`).
            let part = |p: &str| match self.words.get(&format!("+{p}")) {
                Some((c, i)) => {
                    if compat {
                        c.clone()
                    } else {
                        i.clone()
                    }
                }
                None => self.word(p, compat),
            };
            if self.join_keep {
                return parts.iter().map(|p| part(p)).collect();
            }
            // The part that keeps its primary stress: the last one that has
            // one (Indonesian "lima+belas": belas is unstressed).
            let keep = parts
                .iter()
                .rposition(|p| *p != "ì" && part(p).contains('ˈ'))
                .unwrap_or(parts.len().saturating_sub(1));
            let mut out = String::new();
            for (k, p) in parts.iter().enumerate() {
                // The "y" of a number ("treinta y uno") is unstressed.
                if *p == "ì" {
                    out.push('i');
                    continue;
                }
                let mut w = part(p);
                if k != keep && !(k == 0 && self.compound_first && compat) {
                    // Word-level clause rules first (Spanish open e).
                    w = self.clause.apply(&w, &self.classes);
                    out.push_str(&w.replace('ˈ', "ˌ"));
                } else {
                    out.push_str(&w);
                }
            }
            if compat && self.join_whole_compat {
                return self.drop_clash(&out);
            }
            return out;
        }
        if let Some((c, i)) = self.words.get(&lower) {
            return if compat { c.clone() } else { i.clone() };
        }
        if let Some((suf, ipa)) = &self.suffix {
            if let Some(stem) = lower.strip_suffix(suf.as_str()) {
                if stem.chars().count() >= 3 {
                    return format!("{}{ipa}", self.word(stem, compat));
                }
            }
        }
        if let Some(kind) = self.reader {
            // A number key (`один#`) or a word without a stress mark is
            // stressed from the language file's list first.
            let base = lower.trim_end_matches('#');
            let marked = if let Some(clitic) = base.strip_prefix('°') {
                // A clitic: its respelling, read without stress.
                let r = crate::cyr::mark(kind, clitic, &self.stress_list, None);
                format!("°{r}")
            } else if base.contains('\u{301}') {
                crate::cyr::respell_marked(kind, base, &self.stress_list, compat)
            } else if base.contains('ё') {
                base.to_string()
            } else {
                crate::cyr::mark(kind, base, &self.stress_list, None)
            };
            let style = if compat {
                crate::cyr::Style::Compat
            } else {
                crate::cyr::Style::Improved
            };
            let mut s = crate::cyr::read(kind, &marked, style);
            for pass in &self.post {
                s = pass.apply(&s, &self.classes);
            }
            return s;
        }
        let (lower_toneless, tone) = if self.tones.is_empty() {
            (lower.clone(), 0)
        } else {
            crate::compose::split_tone(&lower)
        };
        let mut ph = self
            .respelled(&lower_toneless, compat)
            .unwrap_or_else(|| lower_toneless.clone());
        let letters = if compat {
            &self.letters_compat
        } else {
            &self.letters_improved
        };
        if !letters.is_empty() {
            ph = letters.apply(&ph, &self.classes);
        }
        for pass in &self.pre {
            ph = pass.apply(&ph, &self.classes);
        }
        if !compat {
            for pass in &self.pre_improved {
                ph = pass.apply(&ph, &self.classes);
            }
        }
        if let Some(sym) = self.tones.get(tone) {
            ph = self.with_tone(&ph, sym);
        }
        let mut s = self.stress_in(&ph, &lower, compat);
        for pass in &self.post {
            s = pass.apply(&s, &self.classes);
        }
        s
    }

    /// `ph` with the tone symbol `sym` after its last vowel (and the length
    /// mark or combining marks after it); at the end when it has no vowel.
    fn with_tone(&self, ph: &str, sym: &str) -> String {
        let cs: Vec<char> = ph.chars().collect();
        let mut at = cs.len();
        if let Some(last) = cs.iter().rposition(|&c| self.is_vowel(c)) {
            at = last + 1;
            while at < cs.len()
                && (matches!(cs[at], 'ː' | '-') || ('\u{0300}'..='\u{036f}').contains(&cs[at]))
            {
                at += 1;
            }
        }
        let mut out: String = cs[..at].iter().collect();
        out.push_str(sym);
        out.extend(&cs[at..]);
        out
    }

    /// `ph` without a secondary stress on the syllable right before the
    /// primary one (`number-join = whole-compat`: "ˌikosiðˈio").
    fn drop_clash(&self, ph: &str) -> String {
        let cs: Vec<char> = ph.chars().collect();
        let nuclei: Vec<usize> = (0..cs.len()).filter(|&i| self.is_vowel(cs[i])).collect();
        let Some(p) = nuclei
            .iter()
            .position(|&i| i > 0 && cs[i - 1] == 'ˈ')
            .filter(|&p| p > 0)
        else {
            return ph.to_string();
        };
        let before = nuclei[p - 1];
        if before > 0 && cs[before - 1] == 'ˌ' {
            let mut out: String = cs[..before - 1].iter().collect();
            out.extend(&cs[before..]);
            return out;
        }
        ph.to_string()
    }

    /// The spelling `[respell]` gives a lower-cased word, looked up whole,
    /// then without one of `respell-suffixes`, then without one of
    /// `respell-prefixes` (and a suffix).
    fn respelled(&self, lower: &str, compat: bool) -> Option<String> {
        let mode = if compat {
            &self.respell_compat
        } else {
            &self.respell_improved
        };
        if self.respell.is_empty() && mode.is_empty() {
            return None;
        }
        let find = |w: &str| mode.get(w).or_else(|| self.respell.get(w));
        let with_suffix = |w: &str| -> Option<String> {
            if let Some(r) = find(w) {
                return Some(r.clone());
            }
            self.respell_suffixes.iter().find_map(|s| {
                let stem = w.strip_suffix(s.as_str())?;
                (stem.chars().count() >= 2)
                    .then(|| find(stem))
                    .flatten()
                    .map(|r| format!("{r}{s}"))
            })
        };
        with_suffix(lower).or_else(|| {
            self.respell_prefixes.iter().find_map(|p| {
                let rest = lower.strip_prefix(p.as_str())?;
                (rest.chars().count() >= 2)
                    .then(|| with_suffix(rest))
                    .flatten()
                    .map(|r| format!("{p}{r}"))
            })
        })
    }

    /// One word read by the rules alone, as it would stand by itself (the
    /// word table is not consulted).
    pub fn rule_word(&self, word: &str, compat: bool) -> String {
        let w = self.word(word, compat);
        let w = if self.clause.is_empty() {
            w
        } else {
            self.clause.apply(&w, &self.classes)
        };
        self.finish(&w, compat)
    }

    /// The mode's phoneme rules, after the clause rules.
    fn finish(&self, s: &str, compat: bool) -> String {
        let mode = if compat {
            &self.post_compat
        } else {
            &self.post_improved
        };
        let mut s = s.to_string();
        for pass in mode {
            s = pass.apply(&s, &self.classes);
        }
        s
    }

    /// The value of a Roman numeral of at least two letters in its usual
    /// spelling (`XIV`, not `XIIII`), up to 3999.
    fn roman(w: &str) -> Option<u64> {
        const PARTS: [(u64, &str); 13] = [
            (1000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ];
        if w.len() < 2 || w.len() > 15 {
            return None;
        }
        let (mut rest, mut n) = (w, 0u64);
        for (v, s) in PARTS {
            // A subtractive pair or V, L, D once; I, X, C, M up to three times.
            let most = if s.len() == 2 || matches!(v, 5 | 50 | 500) {
                1
            } else {
                3
            };
            for _ in 0..most {
                match rest.strip_prefix(s) {
                    Some(r) => {
                        rest = r;
                        n += v;
                    }
                    None => break,
                }
            }
        }
        // Reading the value back gives the same letters only for a proper numeral.
        let mut back = String::new();
        let mut m = n;
        for (v, s) in PARTS {
            while m >= v {
                back.push_str(s);
                m -= v;
            }
        }
        (rest.is_empty() && back == w).then_some(n)
    }

    /// The value of a token that this language reads as a Roman numeral.
    /// Compatible mode follows the voice (`roman` lines of the language
    /// file); improved mode reads the numerals up to 49 in every language.
    fn roman_number(&self, w: &str, compat: bool) -> Option<u64> {
        if self.numbers.is_empty() || (compat && self.numbers.roman_off) {
            return None;
        }
        let n = Self::roman(w)?;
        let max = match self.numbers.roman_max {
            m if compat && m > 0 => m,
            _ => 49,
        };
        (n <= max && !self.numbers.roman_skip.iter().any(|s| s == w)).then_some(n)
    }

    /// The number words of a token read as a Roman numeral, with the words
    /// the reference voice says before and after it in compatible mode.
    pub fn roman_words(&self, w: &str, compat: bool) -> Option<Vec<(String, bool)>> {
        let v = self.roman_number(w, compat)?;
        let mut ws: Vec<(String, bool)> = Vec::new();
        let said = |list: &[String]| -> Vec<(String, bool)> {
            list.iter()
                .filter(|_| compat)
                .map(|w| (w.clone(), false))
                .collect()
        };
        ws.extend(said(&self.numbers.roman_before));
        match self.numbers.ordinal(v, compat) {
            Some(o) => ws.push((o.to_string(), false)),
            None => match self.numbers.roman_ordinal_words(v).filter(|_| !compat) {
                Some(o) => ws.extend(o.split_whitespace().map(|w| (w.to_string(), false))),
                None => self.numbers.cardinal(v, &mut ws),
            },
        }
        ws.extend(said(&self.numbers.roman_after));
        Some(ws)
    }

    /// The word table's reading: the word as written when it is all in
    /// capitals, else in lower case (`lower`).
    fn listed(&self, w: &str, lower: &str, table: Option<&crate::data::Data>) -> Option<String> {
        self.listed_as(w, lower, self.words.contains_key(lower), table)
    }

    /// [`Latin::listed`]; `own`: the language file has the word itself.
    fn listed_as(
        &self,
        w: &str,
        lower: &str,
        own: bool,
        table: Option<&crate::data::Data>,
    ) -> Option<String> {
        let t = table?;
        let mut found = String::new();
        let caps = w.chars().nth(1).is_some() && w.chars().all(|c| !c.is_lowercase());
        // Two or three capitals are an abbreviation, also when the letters
        // make a word of the language ("TA", "OB"), unless the language file
        // names it as a small word that stays a word.
        let short = caps && w.chars().count() <= 3 && w.chars().all(char::is_uppercase);
        // Where Roman numerals are not read as numbers, a short one is
        // spelled whatever the table says about its letters.
        let numeral = short && self.numbers.roman_off && Self::roman(w).is_some();
        if caps && !numeral && (!short || self.caps_entries) && t.lookup_uncached(w, &mut found) {
            return Some(found);
        }
        if (own && !short) || (caps && w == lower) {
            return None;
        }
        if short && !self.caps_word(lower) {
            return None;
        }
        t.lookup_uncached(lower, &mut found).then_some(found)
    }

    /// The reading of a word by the table's letter-to-sound model, with
    /// exactly one primary stress: of several the language's stress rule
    /// keeps the last (final and penult rules) or the first; without any,
    /// the first secondary stress or the first vowel takes it.
    pub fn model_word(&self, word: &str, table: &crate::data::Data) -> Option<String> {
        let lower = word.to_lowercase();
        let space = table.id() * 2 + 1;
        crate::data::memo(space, &lower, || self.model_lower(&lower, table))
    }

    /// [`Latin::model_word`] of a lower-case word, computed afresh.
    fn model_lower(&self, lower: &str, table: &crate::data::Data) -> Option<String> {
        let s = table.model_word(lower)?;
        let s = if table.stress_latent() {
            self.stress(&s, lower)
        } else {
            self.one_primary(&s)
        };
        // The stress mark stands before a glottal stop.
        Some(if s.contains('ʔ') {
            s.replace("ʔˈ", "ˈʔ").replace("ʔˌ", "ˌʔ")
        } else {
            s
        })
    }

    /// The segments of `model` with the stress marks of `rules`, when both
    /// have the same number of syllables.
    pub fn with_stress_of(&self, model: &str, rules: &str) -> Option<String> {
        let marks = |s: &str| -> Vec<char> {
            let mut v = Vec::new();
            let mut prev = ' ';
            for c in s.chars() {
                if self.is_vowel(c) {
                    v.push(if matches!(prev, 'ˈ' | 'ˌ') {
                        prev
                    } else {
                        ' '
                    });
                }
                prev = c;
            }
            v
        };
        let want = marks(rules);
        let plain = crate::ipa::strip_stress(model);
        if marks(&plain).len() != want.len() {
            return None;
        }
        let mut out = String::with_capacity(model.len() + 4);
        let mut k = 0;
        for c in plain.chars() {
            if self.is_vowel(c) {
                if want[k] != ' ' {
                    out.push(want[k]);
                }
                k += 1;
            }
            out.push(c);
        }
        Some(out)
    }

    /// The fewest stress marks (`ˈ`, `ˌ`, and `°` for "never stressed")
    /// from which the stress rule of the language gives back the stress of
    /// `reading`. Word-table models learn these marks, not the full pattern.
    pub fn latent_marks(&self, reading: &str, spelling: &str) -> String {
        let plain: Vec<char> = reading
            .chars()
            .filter(|c| !matches!(c, 'ˈ' | 'ˌ'))
            .collect();
        let nuclei: Vec<usize> = (0..plain.len())
            .filter(|&i| self.is_vowel(plain[i]))
            .collect();
        let build = |marks: &[char]| -> String {
            let mut out = String::new();
            let mut k = 0;
            for (i, &c) in plain.iter().enumerate() {
                if k < nuclei.len() && nuclei[k] == i {
                    if marks[k] != ' ' {
                        out.push(marks[k]);
                    }
                    k += 1;
                }
                out.push(c);
            }
            out
        };
        let levels = |s: &str| -> Vec<char> {
            let mut v = Vec::new();
            let mut prev = ' ';
            for c in s.chars() {
                if self.is_vowel(c) {
                    v.push(match prev {
                        'ˈ' => 'ˈ',
                        'ˌ' => 'ˌ',
                        _ => '°',
                    });
                }
                prev = c;
            }
            v
        };
        let want = levels(reading);
        let mut marks = vec![' '; nuclei.len()];
        if want.len() != nuclei.len() {
            return reading.to_string();
        }
        for _ in 0..=nuclei.len() {
            let got = levels(&self.stress(&build(&marks), spelling));
            match (0..want.len()).find(|&k| got.get(k) != Some(&want[k])) {
                None => return build(&marks),
                Some(k) if marks[k] == ' ' => marks[k] = want[k],
                Some(_) => break,
            }
        }
        build(&want)
    }

    fn one_primary(&self, s: &str) -> String {
        let n = s.matches('ˈ').count();
        if n == 1 {
            return s.to_string();
        }
        if n == 0 {
            if s.contains('ˌ') {
                return s.replacen('ˌ', "ˈ", 1);
            }
            return match s.char_indices().find(|&(_, c)| self.is_vowel(c)) {
                Some((i, _)) => format!("{}ˈ{}", &s[..i], &s[i..]),
                None => s.to_string(),
            };
        }
        let last = !matches!(self.stress, Stress::Initial);
        let keep = if last { n - 1 } else { 0 };
        let mut k = 0;
        s.chars()
            .map(|c| {
                if c == 'ˈ' {
                    k += 1;
                    if k - 1 != keep {
                        return 'ˌ';
                    }
                }
                c
            })
            .collect()
    }

    /// True for a small word that is read as a word when in capitals.
    fn caps_word(&self, lower: &str) -> bool {
        self.caps_words
            .iter()
            .any(|c| c == lower || (c == "*" && self.unstressed.contains_key(lower)))
            || self
                .numbers
                .roman_skip
                .iter()
                .any(|r| r.eq_ignore_ascii_case(lower))
    }

    /// A word read letter by letter: an acronym in capitals, or a word
    /// without vowels. `lower` is `w` in lower case.
    fn spelled(&self, w: &str, lower: &str, own: bool, compat: bool) -> Option<String> {
        let spell = if compat && self.reader.is_some() {
            &self.spell_compat
        } else {
            &self.spell
        };
        if spell.is_empty() {
            return None;
        }
        let n = w.chars().count();
        // Capitals of two or three letters are an abbreviation; longer ones
        // are read as a word when they have a vowel (`NATO`, `COVID`).
        let caps = (2..=3).contains(&n) && w.chars().all(|c| c.is_uppercase());
        // (The vowel test first: it is cheap, `is_alphabetic` is not.)
        let no_vowel = n >= 2
            && !lower.chars().any(|c| self.spell_vowels.contains(c))
            && w.chars().all(char::is_alphabetic);
        // A word of the language file is spelled only as a short abbreviation.
        let has_vowel = || lower.chars().any(|c| self.spell_vowels.contains(c));
        let abbreviation =
            caps && !self.caps_word(lower) && !(!compat && self.spell_caps_no_vowel && has_vowel());
        if !(abbreviation || (no_vowel && !own)) {
            return None;
        }
        // Turkish capital I is the dotless letter.
        let names: Vec<&String> = if self.dotless_i && caps {
            w.chars()
                .map(|c| match c {
                    'I' => 'ı',
                    'İ' => 'i',
                    c => c.to_lowercase().next().unwrap_or(c),
                })
                .map(|c| spell.get(&c))
                .collect::<Option<Vec<_>>>()?
        } else {
            lower
                .chars()
                .map(|c| spell.get(&c))
                .collect::<Option<Vec<_>>>()?
        };
        // The main stress is on the last letter (or the first, by the
        // language file); the others have secondary stress.
        let main = if self.spell_first { 0 } else { names.len() - 1 };
        let mut out = String::new();
        for (k, name) in names.iter().enumerate() {
            if k == main {
                out.push_str(name);
            } else if self.spell_close_e {
                out.push_str(&name.replace("ˈɛ", "ˌe").replace('ˈ', "ˌ"));
            } else {
                out.push_str(&name.replace('ˈ', "ˌ"));
            }
        }
        Some(out)
    }

    /// The reading of one word (`lower`: the same in lower case): from the
    /// word table, as a spelled word, from the table's model or from the
    /// letter rules.
    fn read(
        &self,
        w: &str,
        lower: &str,
        compat: bool,
        table: Option<&crate::data::Data>,
    ) -> String {
        let r = self.read_plain(w, lower, compat, table);
        if compat || self.spelling_improved.is_empty() {
            return r;
        }
        let mut r = r;
        for (letters, from, to) in &self.spelling_improved {
            let n = lower.matches(letters.as_str()).count();
            if n > 0 {
                r = r.replacen(from.as_str(), to, n);
            }
        }
        r
    }

    /// The reading of a word by the pack's improved-mode list and model.
    /// `None` leaves the word to the ordinary order: letters by themselves,
    /// abbreviations, and what the model has no letters for.
    fn read_improved(
        &self,
        w: &str,
        lower: &str,
        compat: bool,
        table: &crate::data::Data,
    ) -> Option<String> {
        let caps = w.chars().all(|c| !c.is_lowercase());
        if lower.chars().nth(1).is_none() || (caps && w != lower) {
            return None;
        }
        let mut found = String::new();
        if table.lookup_uncached(lower, &mut found) {
            return Some(found);
        }
        if self.words.contains_key(lower) || self.spelled(w, lower, false, compat).is_some() {
            return None;
        }
        self.model_lower(lower, table)
    }

    fn read_plain(
        &self,
        w: &str,
        lower: &str,
        compat: bool,
        table: Option<&crate::data::Data>,
    ) -> String {
        if !compat {
            if let Some(r) = self.words_improved.get(lower) {
                return r.clone();
            }
            if let Some(r) = table
                .and_then(crate::data::Data::improved)
                .and_then(|t| self.read_improved(w, lower, compat, t))
            {
                return r;
            }
        }
        let own = self.words.contains_key(lower);
        // With `letter-names = yes` a consonant letter by itself is said by
        // its name (elsewhere it may be a word: Polish `w`, Czech `k`).
        let mut one = lower.chars();
        let letter = match (one.next(), one.next()) {
            (Some(c), None)
                if !own
                    && c.is_alphabetic()
                    && !self.spell_vowels.contains(c)
                    && !self.unstressed.contains_key(lower)
                    && !self.fuse.iter().any(|f| f == lower) =>
            {
                self.spell.get(&c)
            }
            _ => None,
        };
        if let Some(name) = letter.filter(|_| self.letter_names) {
            return name.clone();
        }
        if let Some(kind) = self.reader {
            // Russian, Ukrainian: the word table is the stress pack.
            if let Some(s) = self.spelled(w, lower, own, compat) {
                return s;
            }
            if own {
                return self.word(w, compat);
            }
            let mut cs = w.chars();
            let capital =
                cs.next().is_some_and(char::is_uppercase) && cs.all(|c| !c.is_uppercase());
            let marked = if compat && self.compat_penult {
                crate::cyr::mark_penult(kind, lower)
            } else {
                crate::cyr::mark_name(kind, lower, capital, &self.stress_list, table)
            };
            return self.word(&marked, compat);
        }
        if let Some(s) = self.listed_as(w, lower, own, table) {
            return s;
        }
        if let Some(s) = self.spelled(w, lower, own, compat) {
            return s;
        }
        if own {
            return self.word(w, compat);
        }
        if let Some(r) = table.and_then(|t| self.model_lower(lower, t)) {
            return r;
        }
        // Letters of other alphabets (names: Łódź, Erdoğan) are read as
        // their base letters, as the reference voices read them.
        if let Some(folded) = self.fold_foreign(lower, table) {
            if let Some(r) = table.and_then(|t| self.model_lower(&folded, t)) {
                return r;
            }
            return self.word(&folded, compat);
        }
        self.word(w, compat)
    }

    /// `lower` with each letter that neither the language file nor the
    /// table's letter-to-sound model knows replaced by its base letter
    /// (`ł` l, `ř` r, `ø` o); `None` when there is no such letter.
    fn fold_foreign(&self, lower: &str, table: Option<&crate::data::Data>) -> Option<String> {
        let model = table.map_or(&[][..], crate::data::Data::model_letters);
        let known = |c: char| c.is_ascii() || self.alphabet.contains(c) || model.contains(&c);
        if lower.chars().all(known) {
            return None;
        }
        let mut out = String::with_capacity(lower.len());
        let mut changed = false;
        for c in lower.chars() {
            match crate::text::base_letter(c).filter(|_| !known(c)) {
                Some(b) => {
                    out.push_str(b);
                    changed = true;
                }
                None => out.push(c),
            }
        }
        changed.then_some(out)
    }

    /// One written word by itself: its key in the `[unstressed]` list and
    /// its phonemes from the word table, as a spelled word, from the
    /// table's model or from the letter rules. An elided word (`l'`, `qu'`)
    /// is read with the word after it.
    pub fn token(
        &self,
        text: &str,
        compat: bool,
        table: Option<&crate::data::Data>,
    ) -> (String, String) {
        let (mut ipa, at) = self.token_joined(text, compat, table);
        let key = ipa.get(at + 1..).unwrap_or("").to_string();
        ipa.truncate(at);
        (key, ipa)
    }

    /// [`Latin::token`] in one string: the phonemes, a separator at the
    /// byte offset that is returned, and the key.
    fn token_joined(
        &self,
        text: &str,
        compat: bool,
        table: Option<&crate::data::Data>,
    ) -> (String, usize) {
        // Running text repeats its words: remember recent answers.
        let space = (
            (self as *const Latin as usize) ^ usize::from(compat),
            table.map_or(0, crate::data::Data::id) * 2 + 1,
        );
        let both = crate::data::memo2(space, text, || {
            let (key, mut both) = self.token_uncached(text, compat, table);
            both.reserve(key.len() + 1);
            both.push('\u{1}');
            both.push_str(&key);
            Some(both)
        })
        .unwrap_or_default();
        let at = both.find('\u{1}').unwrap_or(both.len());
        (both, at)
    }

    fn token_uncached(
        &self,
        text: &str,
        compat: bool,
        table: Option<&crate::data::Data>,
    ) -> (String, String) {
        let owned;
        let text: &str = if text.contains('’') {
            owned = text.replace('’', "'");
            &owned
        } else {
            text
        };
        let lower = text.to_lowercase();
        match text.split_once('\'') {
            Some((head, tail))
                if self.elision
                    && !tail.is_empty()
                    && self
                        .words
                        .contains_key(&format!("{}'", head.to_lowercase()))
                    && self.listed(text, &lower, table).is_none()
                    && !self.words.contains_key(&lower) =>
            {
                let h = self.word(&format!("{head}'"), compat);
                let tail_lower = tail.to_lowercase();
                let read = self.read(tail, &tail_lower, compat, table);
                (
                    tail_lower,
                    format!("{}{}", crate::ipa::strip_stress(&h), read),
                )
            }
            _ => {
                let read = self.read(text, &lower, compat, table);
                (lower, read)
            }
        }
    }

    /// The items with each hyphenated word that the language file lists as
    /// a whole ("dix-huit", "vingt-six") made one item.
    fn join_hyphens(&self, items: &[crate::norm::Item]) -> Vec<crate::norm::Item> {
        let mut out: Vec<crate::norm::Item> = Vec::with_capacity(items.len());
        let mut i = 0;
        while i < items.len() {
            let mut end = i;
            let mut key = items[i].text.to_lowercase();
            let mut best = None;
            for (j, x) in items.iter().enumerate().skip(i + 1) {
                if !x.hyphen || x.generated {
                    break;
                }
                key.push('-');
                key.push_str(&x.text.to_lowercase());
                if self.words.contains_key(&key) {
                    best = Some(j);
                }
            }
            if let Some(j) = best {
                end = j;
            }
            // Tagalog: a hyphen between a consonant and a vowel joins the
            // parts into one word (mag-aral).
            if self.hyphen_glottal {
                let consonant_end = |t: &str| {
                    t.chars().last().is_some_and(|c| {
                        c.is_alphabetic()
                            && !self
                                .spell_vowels
                                .contains(c.to_lowercase().next().unwrap_or(c))
                    })
                };
                let vowel_start = |t: &str| {
                    t.chars().next().is_some_and(|c| {
                        self.spell_vowels
                            .contains(c.to_lowercase().next().unwrap_or(c))
                    })
                };
                while let Some(x) = items.get(end + 1) {
                    if x.hyphen
                        && !x.generated
                        && !items[end].generated
                        && consonant_end(&items[end].text)
                        && vowel_start(&x.text)
                    {
                        end += 1;
                    } else {
                        break;
                    }
                }
            }
            let mut it = items[i].clone();
            if end > i {
                let parts: Vec<&str> = items[i..=end].iter().map(|x| x.text.as_str()).collect();
                it.text = parts.join("-");
            }
            out.push(it);
            i = end + 1;
        }
        out
    }

    /// Phonemes for a run of words of this language inside one clause.
    pub fn span(
        &self,
        items: &[crate::norm::Item],
        clause_final: bool,
        compat: bool,
        lang: crate::Lang,
        table: Option<&crate::data::Data>,
    ) -> Vec<crate::WordOut> {
        let merged;
        let items = if items.iter().any(|x| x.hyphen) {
            merged = self.join_hyphens(items);
            &merged[..]
        } else {
            items
        };
        let n = items.len();
        let mut out: Vec<crate::WordOut> = Vec::with_capacity(n);
        let mut fuse_at: Option<usize> = None;
        for (i, it) in items.iter().enumerate() {
            if let Some(ws) = self.roman_words(&it.text, compat) {
                let last = ws.len() - 1;
                for (k, (w, glue)) in ws.into_iter().enumerate() {
                    let mut ipa = self.word(&w, compat);
                    // Only the last word keeps its stress (French).
                    if self.numbers.stress_last && k < last {
                        ipa.retain(|c| c != 'ˈ' && c != 'ˌ');
                    }
                    out.push(crate::WordOut::new(&w, ipa, lang, glue));
                }
                continue;
            }
            // What the key says is looked up before the phonemes change.
            let (mut ipa, at) = self.token_joined(&it.text, compat, table);
            let key = ipa.get(at + 1..).unwrap_or("");
            let context = if compat && i > 0 && !self.context.is_empty() {
                let prev = items[i - 1].text.to_lowercase();
                self.context
                    .iter()
                    .find(|(w, ps, _)| {
                        w == key
                            && ps.iter().any(|p| match p.strip_prefix('*') {
                                Some(end) => prev.ends_with(end),
                                None => *p == prev,
                            })
                    })
                    .map(|(_, _, r)| r.clone())
            } else {
                None
            };
            let unstressed = if context.is_some() {
                None
            } else {
                self.unstressed.get(key).copied().or_else(|| {
                    if compat {
                        self.unstressed_compat.get(key).copied()
                    } else {
                        self.unstressed_improved.get(key).copied()
                    }
                })
            };
            // A clitic of a reader language is read again without stress.
            let clitic_key: Option<String> =
                (self.reader.is_some() && unstressed.is_some()).then(|| key.to_string());
            let fuses = !self.fuse.is_empty() && self.fuse.iter().any(|f| f == key);
            let promoted = !self.promote.is_empty()
                && i + 2 == n
                && clause_final
                && self.promote.iter().any(|p| p == key)
                && items.get(i + 1).is_some_and(|x| {
                    self.unstressed.get(x.text.to_lowercase().as_str()) == Some(&(b'p', b's'))
                });
            let clitic = !self.clitic_verbs.is_empty()
                && i > 0
                && !(i + 1 == n && clause_final)
                && self.clitic_verbs.iter().any(|v| v == key)
                && {
                    let prev = items[i - 1].text.to_lowercase().replace('’', "'");
                    self.clitic_subjects.contains(&prev)
                };
            ipa.truncate(at);
            if let Some(r) = context {
                ipa = r;
            }
            if clitic {
                ipa = crate::ipa::strip_stress(&ipa);
            }
            // Number words before the last of a number lose their stress.
            if self.numbers.stress_last && items.get(i + 1).is_some_and(|x| x.number_tail) {
                ipa = crate::ipa::strip_stress(&ipa);
            }
            if it.number_tail && self.numbers.tail_unstressed {
                ipa = crate::ipa::strip_stress(&ipa);
            }
            if it.number_tail && self.numbers.tail_plain {
                ipa.retain(|c| c != 'ˌ');
            }
            if it.number_tail && self.numbers.demote_tail {
                ipa = ipa.replace('ˈ', "ˌ");
            }
            if promoted {
                ipa = ipa.replace('ˌ', "ˈ");
            } else if let Some((mid, fin)) = unstressed {
                let level = if i + 1 == n && clause_final { fin } else { mid };
                ipa = match level {
                    // Russian, Ukrainian: the clitic is read again without
                    // stress (its vowels reduced).
                    // `k`: no stress, the vowels as written (the
                    // reference voice's что, но); improved mode reduces them.
                    b'k' if compat => crate::ipa::strip_stress(&ipa),
                    b'0' | b'k' if clitic_key.is_some() => {
                        let k = clitic_key.as_deref().unwrap_or("");
                        if self.words.contains_key(k) {
                            format!("{CLITIC}{}", crate::ipa::strip_stress(&ipa))
                        } else {
                            format!("{CLITIC}{}", self.word(&format!("°{k}"), compat))
                        }
                    }
                    b'0' => crate::ipa::strip_stress(&ipa),
                    b's' => ipa.replace('ˈ', "ˌ"),
                    _ => ipa,
                };
            }
            if self.vowel_mark && !it.text.contains('#') {
                // A silent h before the vowel counts with `vowel-mark = h`.
                let first = it
                    .text
                    .chars()
                    .find(|c| !(self.vowel_mark_h && matches!(c, 'h' | 'H')))
                    .map(|c| c.to_lowercase().next().unwrap_or(c));
                if first.is_some_and(|c| self.spell_vowels.contains(c)) {
                    ipa.insert(0, VOWEL);
                    if first.is_some_and(|c| self.vowel_mark_except.contains(c)) {
                        ipa.insert(0, EXCEPT);
                    }
                }
            }
            // Words before which nothing links (French h aspiré, huit, onze).
            if !self.aspirated.is_empty() || (compat && !self.h_muet.is_empty()) {
                let low = it.text.to_lowercase();
                if matches_pattern(&self.aspirated, &low)
                    || (compat
                        && !self.h_muet.is_empty()
                        && low.starts_with('h')
                        && !matches_pattern(&self.h_muet, &low))
                {
                    ipa.insert(0, BLOCK);
                }
            }
            if let Some(block) = &self.sandhi_block {
                let first = it
                    .text
                    .chars()
                    .next()
                    .map(|c| c.to_lowercase().next().unwrap_or(c));
                let after_number = self.sandhi_block_after_numbers
                    && i > 0
                    && (items[i - 1].text.contains('#') || items[i - 1].generated);
                if (it.text.contains('#') && !it.number_tail)
                    || after_number
                    || first.is_some_and(|c| block.contains(c))
                {
                    ipa.insert(0, BLOCK);
                }
            }
            // Number words may carry a `#` that keeps them apart from the
            // same word in running text.
            let shown = it.text.trim_end_matches(['#', 'x']).trim_start_matches('¤');
            let shown = if it.text.contains('#') {
                shown
            } else {
                &it.text
            };
            let short = self.fuse_max == 0
                || ipa
                    .chars()
                    .filter(|&c| self.is_vowel(c) || c == '\u{329}')
                    .count()
                    <= self.fuse_max;
            if fuse_at == Some(out.len()) && !it.text.contains('#') && short {
                if let Some(prev) = out.last_mut() {
                    prev.ipa = if self.fuse_keep {
                        format!("{}{}", crate::ipa::strip_stress(&prev.ipa), ipa)
                    } else {
                        let whole = format!("{}{}", prev.ipa, ipa);
                        self.stress(&crate::ipa::strip_stress(&whole), "")
                    };
                    prev.text = format!("{} {}", prev.text, shown);
                    fuse_at = None;
                    continue;
                }
            }
            fuse_at = fuses.then_some(out.len() + 1);
            out.push(crate::WordOut::new(shown, ipa, lang, it.glue));
        }
        let mode_clause = if compat {
            &self.clause_compat
        } else {
            &self.clause_improved
        };
        if !(self.clause.is_empty() && mode_clause.is_empty()) && !out.is_empty() {
            let mut joined = String::new();
            for (k, w) in out.iter().enumerate() {
                if k > 0 {
                    joined.push(JOIN);
                }
                joined.push_str(&w.ipa);
            }
            let mut done = self.clause.apply(&joined, &self.classes);
            if !compat && !self.clause_improved.is_empty() {
                done = self.clause_improved.apply(&done, &self.classes);
            }
            if compat && !self.clause_compat.is_empty() {
                done = self.clause_compat.apply(&done, &self.classes);
            }
            let parts: Vec<&str> = done.split(JOIN).collect();
            if parts.len() == out.len() {
                for (w, p) in out.iter_mut().zip(parts) {
                    if w.ipa != p {
                        w.ipa = p.to_string();
                    }
                }
            }
        }
        for w in &mut out {
            if self.reader.is_some() {
                w.ipa.retain(|c| c != CLITIC);
            }
            if self.sandhi_block.is_some()
                || self.vowel_mark
                || !self.aspirated.is_empty()
                || !self.h_muet.is_empty()
            {
                w.ipa.retain(|c| c != BLOCK && c != VOWEL && c != EXCEPT);
            }
            let mode = if compat {
                &self.post_compat
            } else {
                &self.post_improved
            };
            for pass in mode {
                w.ipa = pass.apply(&w.ipa, &self.classes);
            }
        }
        out.retain(|w| !w.ipa.is_empty());
        out
    }
}

/// Words of a list section, `(text, prefix)`: a final `*` makes the entry
/// match every word that starts with it.
fn word_patterns(lines: &[String]) -> Vec<(String, bool)> {
    lines
        .iter()
        .flat_map(|l| l.split_whitespace())
        .map(|w| match w.strip_suffix('*') {
            Some(p) => (p.to_string(), true),
            None => (w.to_string(), false),
        })
        .collect()
}

/// True when the lower-case word `low` matches an entry of `list`.
fn matches_pattern(list: &[(String, bool)], low: &str) -> bool {
    list.iter().any(|(w, prefix)| {
        if *prefix {
            low.starts_with(w.as_str())
        } else {
            low == w
        }
    })
}

/// The letter names of `[spell]`: phonemes, or for a reader language
/// spellings with their stress marked, read here in the mode's style.
fn spell_names(
    f: &LangFile,
    reader: Option<crate::cyr::Kind>,
    compat: bool,
) -> HashMap<char, String> {
    let style = if compat {
        crate::cyr::Style::Compat
    } else {
        crate::cyr::Style::Improved
    };
    f.lines("spell")
        .iter()
        .filter_map(|l| {
            let (k, v) = l.split_once(char::is_whitespace)?;
            let v = v.trim();
            let v = match reader {
                Some(kind) => crate::cyr::read(kind, v, style),
                None => v.to_string(),
            };
            Some((k.chars().next()?, v))
        })
        .collect()
}
