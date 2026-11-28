//! Thai: segmentation, the tone rules, unwritten vowels, silent letters,
//! clusters, ๆ, numbers and both modes. The `th` pack is read from the
//! source tree (`.cargo/config.toml`).

use uccharan::normalize_api::{normalize, NormOptions};
use uccharan::{Lang, Mode, Options, Phonemizer};

fn read(p: &Phonemizer, text: &str, mode: Mode) -> String {
    let mut o = Options::new(Lang::Th);
    o.mode = mode;
    p.phonemize(text, &o)
}

#[test]
fn tags() {
    for t in ["th", "tha", "th-TH", "th_th", "thai"] {
        assert_eq!(Lang::parse(t), Some(Lang::Th), "{t}");
    }
}

#[test]
fn tone_rules() {
    // Consonant class × tone mark × live/dead × vowel length.
    let p = Phonemizer::new();
    for (text, want) in [
        ("ไม่", "mˈaj˥˩"),    // low class, mai ek: falling
        ("ใหม่", "mˈaj˨˩"),   // ห lends the high class, mai ek: low
        ("ไหม", "mˈaj˩˩˦"),  // high class, live: rising
        ("ไม้", "mˈaj˦˥"),    // low class, mai tho: high
        ("เด็ก", "dˈek˨˩"),   // middle class, dead: low
        ("รถ", "rˈot˦˥"),    // low class, dead short: high; unwritten o
        ("มาก", "mˈaːk˥˩"),  // low class, dead long: falling
        ("สอง", "sˈɔːŋ˩˩˦"), // high class, live: rising
        ("อยู่", "jˈuː˨˩"),    // อ lends the middle class
        ("ก๊ก", "kˈok˦˥"),    // mai tri: high
        ("จ๋า", "tɕˈaː˩˩˦"),  // mai chattawa: rising
    ] {
        assert_eq!(read(&p, text, Mode::Improved), want, "{text}");
    }
}

#[test]
fn spelling() {
    let p = Phonemizer::new();
    for (text, want) in [
        ("ขนม", "kʰa˨˩nˈom˩˩˦"),                        // unwritten a lends its class
        ("ทราย", "sˈaːj˧"),                             // ทร is s
        ("จริง", "tɕˈiŋ˧"),                              // จร without r
        ("ครับ", "kʰrˈap˦˥"),                            // a true cluster
        ("จันทร์", "tɕˈan˧"),                             // ทร์ silent
        ("อังกฤษ", "ʔaŋ˧krˈit˨˩"),                       // ฤ as ri
        ("ฤดู", "rɯ˦˥dˈuː˧"),                            // ฤ as rɯ
        ("นคร", "na˦˥kʰˈɔːn˧"),                         // a final ร is n after ɔː
        ("และ", "lˈɛʔ˦˥"),                              // ะ: a final glottal stop
        ("จริงๆ", "tɕˈiŋ˧ tɕˈiŋ˧"),                      // ๆ repeats the word
        ("ภาษาไทย", "pʰaː˧sˈaː˩˩˦ tʰˈaj˧"),             // segmented; ไทย's ย silent
        ("มหาวิทยาลัย", "ma˦˥haː˩˩˦wit˦˥tʰa˦˥jaː˧lˈaj˧"), // respelled in the pack
    ] {
        assert_eq!(read(&p, text, Mode::Improved), want, "{text}");
        // No reference voice to follow: compatible mode reads the same.
        assert_eq!(read(&p, text, Mode::Compatible), want, "{text}");
    }
}

#[test]
fn without_the_pack() {
    // Without the dictionary every syllable is a word, read with the
    // syllables around it (ขนม still lends its class).
    let p = Phonemizer::empty().rules_fallback(true);
    assert_eq!(read(&p, "ขนม", Mode::Improved), "kʰˈa˨˩ nˈom˩˩˦");
    assert_eq!(read(&p, "ไม่", Mode::Improved), "mˈaj˥˩");
}

#[test]
fn numbers() {
    let p = Phonemizer::new();
    let no = NormOptions {
        mode: Mode::Improved,
        ..NormOptions::default()
    };
    for (text, want) in [
        ("101", "หนึ่งร้อยเอ็ด"),
        ("21", "ยี่สิบเอ็ด"),
        ("12,345", "หนึ่งหมื่นสองพันสามร้อยสี่สิบห้า"),
        ("2,500,000", "สองล้านห้าแสน"),
        ("๒๕", "ยี่สิบห้า"),
        ("3.14", "สามจุดหนึ่งสี่"),
        ("50%", "ห้าสิบเปอร์เซ็นต์"),
        ("฿12.50", "สิบสองบาทห้าสิบสตางค์"),
        ("25 บาท", "ยี่สิบห้าบาท"),
        ("14:30", "สิบสี่นาฬิกาสามสิบนาที"),
        ("8.00 น. แล้ว", "แปดนาฬิกา แล้ว"),
        ("12/01/2567", "วันที่สิบสอง มกราคม สองพันห้าร้อยหกสิบเจ็ด"),
        ("พ.ศ. 2567", "พุทธศักราช สองพันห้าร้อยหกสิบเจ็ด"),
        ("ดร. สมชาย", "ดอกเตอร์ สมชาย"),
        ("จริงๆ", "จริงจริง"),
        ("081-234-5678", "ศูนย์แปดหนึ่ง สองสามสี่ ห้าหกเจ็ดแปด"),
    ] {
        assert_eq!(normalize(&p, text, Lang::Th, &no).text, want, "{text}");
    }
    // The phonemiser reads the same words.
    assert_eq!(
        read(&p, "100 บาท", Mode::Improved),
        read(&p, "หนึ่งร้อยบาท", Mode::Improved)
    );
}
