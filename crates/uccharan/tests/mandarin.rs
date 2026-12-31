//! Mandarin: segmentation, polyphonic characters, tone sandhi, erhua,
//! numbers, and both modes. The `cmn` pack is read from the source tree
//! (`.cargo/config.toml`).

use uccharan::normalize_api::{normalize, NormOptions};
use uccharan::profile::Profile;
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
fn chotu_tone_opt_in_matches_training_conventions() {
    let p = Phonemizer::new();
    let mut o = Options::new(Lang::Cmn);
    o.chotu_tone = true;
    let k = |t: &str| p.render(t, &o, Profile::Kokoro, true).replace(' ', "");
    // Third-tone sandhi, 一 before a fourth tone, and official neutral-second.
    assert_eq!(k("广场"), "kwa↗ŋꭧʰa↓ŋ");
    assert_eq!(k("一样"), "i↗ja↘ŋ");
    assert_eq!(k("认识"), "ɻə↘nʂɨ");
    assert_eq!(k("太阳"), "tʰai↘jaŋ");
    // official_python keeps kinship second syllables and 第一/统一 full.
    assert_eq!(k("妈妈"), "ma→ma→");
    assert_eq!(k("第一"), "ti↘i→");
    assert_eq!(k("统一"), "tʰʊ↓ŋi→");
    // Official English acronym spelling in mixed text.
    assert!(k("请打开 PDF 文件").contains("pˈidˌiˌɛf"));
    assert!(k("请用 CPU 和 GPU").contains("sˈipˌijˌu"));
    // Chotu number readings use 二 (二百/二千), matching the training labels,
    // and fused jieba-split neutral words keep their neutral final tone.
    assert!(k("200 grams").contains("ɚ↘pai↓"));
    assert_eq!(k("什么时候"), "ʂə↗nmɤʂɨ↗xou");
    assert_eq!(k("不知道"), "pu↘ꭧɨ→tau");
    // General 时候/知道 suffix words are not neutralised when official keeps
    // them as one word.
    assert!(k("有时候").ends_with("xou↘"));
    assert!(k("小朋友").ends_with("ŋjou↓"));
    // Lexical readings and numeric ranges where official jieba differs from
    // Kokoro's isolated readings.
    assert_eq!(k("朋友们好"), "pʰə↗ŋjoumənxau↓");
    assert_eq!(k("小朋友们好"), "ɕjau↓pʰə↗ŋjou↓mənxau↓");
    assert_eq!(k("好朋友们"), "xau↓pʰə↗ŋjoumən");
    assert_eq!(k("干嘛不骂"), "ka↘nma↗pu↗ma↘");
    assert_eq!(k("合得来"), "xɤ↗tɤ↗lai↗");
    assert_eq!(k("都会来"), "tou→xwei↘lai↗");
    assert_eq!(k("大都会"), "ta↘tu→xwei↘");
    assert_eq!(k("都会区"), "tu→xwei↘ʨʰy→");
    assert_eq!(k("都会圈"), "tou→xwei↘ʨʰɥɛ→n");
    assert_eq!(
        k("1775-1817"),
        "i↘ʨʰjɛ→nʨʰi→pai↓ʨʰi→ʂɨ↗u↓i↘ʨʰjɛ→npa→pai↓i↘ʂɨ↗ʨʰi→"
    );
    assert_eq!(
        k("1882--1944"),
        "i↘ʨʰjɛ→npa→pai↓pa→ʂɨ↗ɚ↘i↘ʨʰjɛ→nʨjou↗pai↓sɨ↘ʂɨ↗sɨ↘"
    );
    assert_eq!(k("19-20世纪"), "ʂɨ↗ʨjou↓ɚ↘ʂɨ↗ʂɨ↘ʨi↘");
    assert_eq!(k("2005-2014"), "ɚ↘ʨʰjɛ→nli↗ŋu↓ɚ↘ʨʰjɛ→nli↗ŋi↘ʂɨ↗sɨ↘");
    // Default Kokoro path must not change when the option is off.
    let base = Phonemizer::new();
    assert_eq!(
        base.render("广场", &Options::new(Lang::Cmn), Profile::Kokoro, true),
        "kwa↓ŋꭧʰa↓ŋ"
    );
    assert!(base
        .render("都会来", &Options::new(Lang::Cmn), Profile::Kokoro, true)
        .contains("tu→xwei↘"));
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

#[test]
fn kokoro_profile_writes_misakis_chinese_symbols() {
    use uccharan::profile::Profile;
    let p = Phonemizer::new();
    let o = Options::new(Lang::Cmn);
    let k = |t: &str| p.render(t, &o, Profile::Kokoro, true);
    // Words written together, the tone as an arrow after the vowel, Western punctuation.
    assert_eq!(k("你好，我是中国人。"), "ni↓xau↓, wo↓ ʂɨ↘ ꭧʊ→ŋkwo↗ ɻə↗n.");
    // The dictionary tones the voices were trained on, not the spoken neutral
    // tone or the changed tone of 一 (improved mode has those).
    assert_eq!(
        k("我的朋友有一些东西。"),
        "wo↓ tɤ pʰə↗ŋjou↓ jou↓ i→ɕje→ tʊ→ŋɕi→."
    );
    assert_eq!(k("他说：“你好”。"), "tʰa→ ʂwo→: “ni↓xau↓”.");
    // Traditional characters read as their simplified forms; numbers read out.
    assert_eq!(k("我們有3個朋友"), k("我们有三个朋友"));
    // Latin letters go through the Kokoro English front end.
    assert_eq!(k("我用Windows。"), "wo↓ jʊ↘ŋ wˈɪndOz.");
    assert!(
        uccharan::profile::unmapped(&k("去年，超过2800万人（很多）！"), Profile::Kokoro).is_empty()
    );
    let ids = uccharan::profile::kokoro_ids(&k("你好"));
    assert_eq!((ids[0], *ids.last().unwrap(), ids.len()), (0, 0, 9));
}
