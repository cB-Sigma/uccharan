//! Mandarin: segmentation, polyphonic characters, tone sandhi, erhua,
//! numbers, and both modes. The `cmn` pack is read from the source tree
//! (`.cargo/config.toml`).

use uccharan::normalize_api::{normalize, NormOptions};
use uccharan::{Lang, Mode, Normalize, Options, Phonemizer};

fn compat(p: &Phonemizer, text: &str) -> String {
    p.phonemize(text, &Options::new(Lang::Cmn))
}

fn espeak_like(p: &Phonemizer, text: &str) -> String {
    let mut o = Options::new(Lang::Cmn);
    o.normalize = Normalize::EspeakLike;
    p.phonemize(text, &o)
}

fn improved(p: &Phonemizer, text: &str) -> String {
    let mut o = Options::new(Lang::Cmn);
    o.mode = Mode::Improved;
    p.phonemize(text, &o)
}

#[test]
fn tags() {
    for t in [
        "cmn", "zh", "zh-CN", "zh_TW", "zh-hans", "zh-hant", "zho", "chi",
    ] {
        assert_eq!(Lang::parse(t), Some(Lang::Cmn), "{t}");
    }
}

#[test]
fn compatible_mode_follows_the_reference_voice() {
    let p = Phonemizer::new();
    assert_eq!(
        compat(&p, "我们是中国人。"),
        "wˈo2 mˈə1n s.ˈi.5 ts.ˈonɡ5 kˈuoɜ ʐˈəɜn."
    );
    assert_eq!(compat(&p, "你好，世界！"), "ni2χˈɑu2, s.ˈi.5 tɕˈiɛ5!");
    // 不 before a fourth tone: one word, rising.
    assert_eq!(compat(&p, "我不要"), "wˈo2 puɜjˈɑu5");
    // Numbers as the reference reads them.
    assert_eq!(
        espeak_like(&p, "2222"),
        "ˈər5 tɕhˈiɛ5n ər5pˈai2 ˌər5s.i.ɜˈər5"
    );
    assert_eq!(espeak_like(&p, "50%"), "wu2s.ˈi.ɜ pəsˈɛnt");
}

#[test]
fn improved_readings_and_sandhi() {
    let p = Phonemizer::new();
    // Third tone before third tone; the last one full.
    assert_eq!(improved(&p, "你好"), "ni˧˥xau˨˩˦");
    // 行 háng / xíng, 长 zhǎng / cháng.
    let s = improved(&p, "银行在长城旁边。");
    assert!(s.starts_with("in˧˥xaŋ˧˥"), "{s}");
    assert!(s.contains("ʈʂʰaŋ˧˥ʈʂʰəŋ˧˥"), "{s}");
    assert!(improved(&p, "他长得很高").contains("ʈʂaŋ˨˩"));
    // 一 and 不.
    assert_eq!(improved(&p, "一定"), "i˧˥tiŋ˥˩");
    assert!(improved(&p, "我不去").ends_with("pu˧˥ tɕʰy˥˩"));
    assert!(improved(&p, "第一").ends_with("i˥"));
    // Neutral tones: 的, 们, kinship terms.
    assert_eq!(improved(&p, "妈妈"), "ma˥ma");
    assert!(improved(&p, "我们的").contains("mən"));
    // Erhua.
    assert_eq!(improved(&p, "玩儿"), "wɐɚ˧˥");
    // Traditional characters read as their simplified forms.
    assert_eq!(improved(&p, "銀行"), improved(&p, "银行"));
}

#[test]
fn numbers_in_both_modes() {
    let p = Phonemizer::new();
    assert_eq!(improved(&p, "2个"), improved(&p, "两个"));
    assert_eq!(improved(&p, "2024年"), improved(&p, "二零二四年"));
    assert_eq!(improved(&p, "3:05"), improved(&p, "三点零五分"));
    assert_eq!(compat(&p, "100元"), compat(&p, "一百元"));
}

#[test]
fn normalise_only_mode() {
    let p = Phonemizer::new();
    let n = |t: &str| normalize(&p, t, Lang::Cmn, &NormOptions::default()).text;
    assert_eq!(n("我有2个苹果。"), "我有两个苹果。");
    assert_eq!(
        n("2024年3月5日下午3:05"),
        "二零二四年三月五日下午三点零五分"
    );
    assert_eq!(n("增长了50%，¥12.50"), "增长了百分之五十，十二元五角");
    assert_eq!(n("第3名"), "第三名");
    assert_eq!(n("20500"), "两万零五百");
    let improved = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    assert_eq!(
        normalize(&p, "13812345678", Lang::Cmn, &improved).text,
        "幺三八幺二三四五六七八"
    );
    assert_eq!(n("13812345678"), "一三八一二三四五六七八");
}

#[test]
fn without_the_pack_nothing_is_read() {
    let p = Phonemizer::empty();
    assert_eq!(p.phonemize("你好", &Options::new(Lang::Cmn)), "");
}
