//! Cantonese: Jyutping readings, colloquial and literary readings, changed
//! tones, numbers, and both modes. The `yue` pack is read from the source
//! tree (`.cargo/config.toml`).

use uccharan::normalize_api::{normalize, NormOptions};
use uccharan::{Lang, Mode, Normalize, Options, Phonemizer};

fn compat(p: &Phonemizer, text: &str) -> String {
    p.phonemize(text, &Options::new(Lang::Yue))
}

fn espeak_like(p: &Phonemizer, text: &str) -> String {
    let mut o = Options::new(Lang::Yue);
    o.normalize = Normalize::EspeakLike;
    p.phonemize(text, &o)
}

fn improved(p: &Phonemizer, text: &str) -> String {
    let mut o = Options::new(Lang::Yue);
    o.mode = Mode::Improved;
    p.phonemize(text, &o)
}

#[test]
fn tags() {
    for t in ["yue", "yue-HK", "zh-HK", "zh_yue", "zh-yue", "cantonese"] {
        assert_eq!(Lang::parse(t), Some(Lang::Yue), "{t}");
    }
    assert_eq!(Lang::parse("zh-TW"), Some(Lang::Cmn));
}

#[test]
fn compatible_mode_follows_the_reference_voice() {
    let p = Phonemizer::new();
    assert_eq!(compat(&p, "你好，香港！"), "nˈei5 hˈou2, hˈoenɡ1 ɡˈonɡ2!");
    // Words the reference reads as one.
    assert_eq!(compat(&p, "銀行"), "ŋa4nhˈonɡ4");
    // A syllabic ng before ŋ.
    assert_eq!(compat(&p, "唔啱"), "ŋ4 ŋˈaa1m");
    // Numbers in the reference's stretches.
    assert_eq!(
        espeak_like(&p, "12345"),
        "jˌa1t baaɜkmˈaa6n lˌinɡ4 ji6 cˈi1n sˌaa7m baaɜk sˌeiɜsa6p ˈnɡ5"
    );
    assert_eq!(espeak_like(&p, "2024"), "jˌi6 ci1n jˌi6sa6p sˈeiɜ");
}

#[test]
fn improved_readings_and_changed_tones() {
    let p = Phonemizer::new();
    assert_eq!(improved(&p, "廣東話"), "kʷɔːŋ˧˥tʊŋ˥waː˧˥");
    // Checked syllables: unreleased stops, entering tones as level tones.
    assert!(
        improved(&p, "一百").contains("jɐt̚˥"),
        "{}",
        improved(&p, "一百")
    );
    assert!(improved(&p, "食飯").starts_with("sɪk̚˨"));
    // 行 haang4 / hong4 / hang4.
    assert!(improved(&p, "銀行").ends_with("hɔːŋ˨˩"));
    assert!(improved(&p, "行路").starts_with("haːŋ˨˩"));
    // Colloquial and literary readings: 生 saang1 in 學生, sang1 in 生活.
    assert!(improved(&p, "學生").ends_with("saːŋ˥"));
    assert!(improved(&p, "生活").starts_with("sɐŋ˥"));
    assert!(improved(&p, "成日").starts_with("sɛːŋ˨˩"));
    // Changed tones: 阿 before a name, reduplication before 哋.
    assert_eq!(improved(&p, "阿陳"), "aː˧ tsʰɐn˧˥");
    assert_eq!(improved(&p, "紅紅哋"), "hʊŋ˨˩ hʊŋ˧˥ tei˧˥");
    // 呢 "this" and the particle 呢.
    assert!(improved(&p, "呢本書").starts_with("niː˥"));
    // Simplified characters are read by their traditional forms.
    assert_eq!(improved(&p, "银行"), improved(&p, "銀行"));
    assert_eq!(improved(&p, "為咗"), improved(&p, "爲咗"));
}

#[test]
fn numbers_in_both_modes() {
    let p = Phonemizer::new();
    assert_eq!(improved(&p, "2個"), improved(&p, "兩個"));
    assert_eq!(improved(&p, "22"), improved(&p, "廿二"));
    assert_eq!(improved(&p, "3:30"), improved(&p, "三點半"));
    assert_eq!(improved(&p, "$12.50"), improved(&p, "十二蚊五毫"));
    assert_eq!(improved(&p, "卅一"), improved(&p, "三十一"));
    assert_eq!(compat(&p, "100蚊"), compat(&p, "一百蚊"));
}

#[test]
fn normalise_only_mode() {
    let p = Phonemizer::new();
    let n = |t: &str| normalize(&p, t, Lang::Yue, &NormOptions::default()).text;
    assert_eq!(n("我有2個蘋果。"), "我有兩個蘋果。");
    assert_eq!(
        n("2024年3月5日下午3:30"),
        "二零二四年三月五日下午三點三十分"
    );
    assert_eq!(n("加咗50%，HK$12.50"), "加咗百分之五十，十二港元五角");
    assert_eq!(n("第2名"), "第二名");
    assert_eq!(n("佢今年25歲"), "佢今年廿五歲");
    assert_eq!(n("20500"), "兩萬零五百");
    assert_eq!(n("電話：2345 6789"), "電話：二三四五六七八九");
}

#[test]
fn without_the_pack_nothing_is_read() {
    let p = Phonemizer::empty();
    assert_eq!(p.phonemize("你好", &Options::new(Lang::Yue)), "");
}
