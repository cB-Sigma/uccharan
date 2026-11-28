//! Japanese: the dictionary pack (data/packs/ja.ucd, found through
//! UCCHARAN_DATA_DIR as set in .cargo/config.toml), readings, counters,
//! the kana layer in both modes, the Kokoro profile and normalise-only mode.

use uccharan::normalize_api::{normalize, NormOptions};
use uccharan::profile::Profile;
use uccharan::{Lang, Mode, Options, Phonemizer};

fn p() -> Phonemizer {
    let p = Phonemizer::new();
    p.ensure(Lang::Ja).expect("the ja pack");
    p
}

fn compat(p: &Phonemizer, t: &str) -> String {
    p.phonemize(t, &Options::new(Lang::Ja))
}

fn improved(p: &Phonemizer, t: &str) -> String {
    let mut o = Options::new(Lang::Ja);
    o.mode = Mode::Improved;
    p.phonemize(t, &o)
}

#[test]
fn tags() {
    for t in ["ja", "jpn", "ja-jp", "ja_JP", "japanese"] {
        assert_eq!(Lang::parse(t), Some(Lang::Ja), "{t}");
    }
    assert!(p().missing_packs(Lang::Ja).is_empty());
}

#[test]
fn sentences_in_both_modes() {
    let p = p();
    // Kanji readings from the dictionary, phrases as words, particles は へ
    // を said wa e o, the reference voice's vowels and stress marks.
    assert_eq!(
        compat(&p, "私は東京大学の学生です。"),
        "wˌätäɕˈiwä tˌo̞o̞kʲo̞o̞dˌäiɡäkˈɯᵝno̞ ɡˌäkɯᵝse̞e̞dˈe̞sɯᵝ."
    );
    // Broad IPA: devoiced vowels, the accent nucleus after its mora.
    assert_eq!(
        improved(&p, "私は東京大学の学生です。"),
        "ɰataɕiɰa toːkʲoːdaꜜiɡakɯno ɡakɯ̥seːdeꜜsɯ̥."
    );
    assert_eq!(
        improved(&p, "鉛筆を3本と、ペンを六本買いました。"),
        "empi̥tsɯo sambonto, peꜜɰ̃o ɾoppoɴ kaimaꜜɕi̥ta."
    );
}

#[test]
fn counters_dates_and_times() {
    let p = p();
    for (t, want) in [
        ("1本", "ippoɴ"),
        ("3本", "samboɴ"),
        ("6本", "ɾoppoɴ"),
        ("三匹", "sambiki"),
        ("3階", "saŋɡai"),
        ("2人", "ɸɯ̥taɾi"),
        ("20日", "hatsɯ̥ka"),
        ("4時", "joʑi"),
        ("9時", "kɯʑi"),
        ("10分", "dʑɯppɯɴ"),
        ("第1回", "daꜜiikkai"),
        ("3.14", "santeɰ̃itɕijoɴ"),
    ] {
        assert_eq!(improved(&p, t), want, "{t}");
    }
    assert_eq!(improved(&p, "3月1日"), "saŋɡatsɯ tsɯitatɕi");
}

#[test]
fn kokoro_profile_uses_misakis_symbols() {
    let p = p();
    let o = Options::new(Lang::Ja);
    assert_eq!(
        p.render("私は東京大学の学生です。", &o, Profile::Kokoro, true),
        "βataɕi βa toːkʲoːdaiɡakɯ no ɡakɯseː desɨ."
    );
    let k = p.render("雑誌とファイルを1冊ずつ買った？", &o, Profile::Kokoro, true);
    assert_eq!(k, "ʣaʔɕi to ɸaiɾɯ o iʔsaʦɨ zɨʦɨ kaʔta?");
}

#[test]
fn normalise_only_mode_writes_numbers_in_hiragana() {
    let p = p();
    let n = normalize(
        &p,
        "2024年3月1日に¥1,500を払った。",
        Lang::Ja,
        &NormOptions::default(),
    );
    assert_eq!(
        n.text,
        "にせんにじゅうよねんさんがつついたちにせんごひゃくえんを払った。"
    );
    let n = normalize(&p, "10:30に3本", Lang::Ja, &NormOptions::default());
    assert_eq!(n.text, "じゅうじさんじゅっぷんにさんぼん");
}

#[test]
fn without_the_dictionary_kana_are_read_as_written() {
    let p = Phonemizer::empty();
    let o = Options::new(Lang::Ja);
    assert_eq!(p.phonemize("ありがとう", &o), "ˌäɽiɡätˈo̞ɯᵝ");
    // Kanji need the dictionary.
    assert_eq!(p.phonemize("漢字", &o), "");
}

#[test]
fn latin_words_are_read_by_english() {
    let p = p();
    let s = compat(&p, "これはiPhoneです。");
    assert!(s.contains("fˈəʊn"), "{s}");
}
