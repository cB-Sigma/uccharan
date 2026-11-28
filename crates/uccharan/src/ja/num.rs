//! Japanese numbers in kana, with the sound changes counters cause.
//!
//! Written from standard descriptions of Japanese numerals and counters
//! (Martin 1975, *A Reference Grammar of Japanese*, ch. 12; the NHK
//! pronunciation and accent dictionary's counter tables as summarised in
//! Wikipedia's "Japanese counter word" article): 一本 いっぽん, 三本 さんぼん,
//! 六本 ろっぽん; 四時 よじ, 九時 くじ; 一日 ついたち, 二十日 はつか.

/// One part of a number: a digit word or a power word, as said.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    kind: P,
    kana: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum P {
    Digit(u8),
    Ten,
    Hundred,
    Thousand,
    /// 万, 億, 兆.
    Big,
}

const DIGITS: [&str; 10] = [
    "ゼロ",
    "イチ",
    "ニ",
    "サン",
    "ヨン",
    "ゴ",
    "ロク",
    "ナナ",
    "ハチ",
    "キュー",
];

/// `a` then `b` (one function for every join, so that the code stays small).
pub(crate) fn cat(a: &str, b: &str) -> String {
    let mut s = String::with_capacity(a.len() + b.len());
    s.push_str(a);
    s.push_str(b);
    s
}

fn group(n: u64, before_big: bool, out: &mut Vec<Part>) {
    let (th, hu, te, u) = (n / 1000, n / 100 % 10, n / 10 % 10, n % 10);
    let mut push = |kind, kana: String| out.push(Part { kind, kana });
    if th > 0 {
        let k = match th {
            1 if before_big && n == 1000 => "イッセン".to_string(),
            1 => "セン".to_string(),
            3 => "サンゼン".to_string(),
            8 => "ハッセン".to_string(),
            d => cat(DIGITS[d as usize], "セン"),
        };
        push(P::Thousand, k);
    }
    if hu > 0 {
        let k = match hu {
            1 => "ヒャク".to_string(),
            3 => "サンビャク".to_string(),
            6 => "ロッピャク".to_string(),
            8 => "ハッピャク".to_string(),
            d => cat(DIGITS[d as usize], "ヒャク"),
        };
        push(P::Hundred, k);
    }
    if te > 0 {
        let k = if te == 1 {
            "ジュー".to_string()
        } else {
            cat(DIGITS[te as usize], "ジュー")
        };
        push(P::Ten, k);
    }
    if u > 0 {
        push(P::Digit(u as u8), DIGITS[u as usize].to_string());
    }
}

fn parts(n: u64) -> Vec<Part> {
    if n == 0 {
        return vec![Part {
            kind: P::Digit(0),
            kana: "ゼロ".into(),
        }];
    }
    let mut out = Vec::new();
    let units = [
        (1_0000_0000_0000_0000u64, "ケー"),
        (1_0000_0000_0000, "チョー"),
        (1_0000_0000, "オク"),
        (1_0000, "マン"),
    ];
    let mut rest = n;
    for (scale, word) in units {
        let g = rest / scale;
        rest %= scale;
        if g == 0 {
            continue;
        }
        group(g % 10000, true, &mut out);
        // 一兆 いっちょう, 八兆 はっちょう, 十兆 じゅっちょう; 一京 いっけい.
        if matches!(word, "チョー" | "ケー") {
            if let Some(l) = out.last_mut() {
                l.kana = geminate(l).unwrap_or_else(|| l.kana.clone());
            }
        }
        out.push(Part {
            kind: P::Big,
            kana: word.into(),
        });
    }
    group(rest, false, &mut out);
    out
}

/// The part before a counter that geminates (一 いっ, 六 ろっ, 八 はっ, 十
/// じゅっ, 百 ひゃっ).
fn geminate(p: &Part) -> Option<String> {
    let cut = |s: &str, from: &str, to: &str| s.strip_suffix(from).map(|x| cat(x, to));
    match p.kind {
        P::Digit(1) => Some("イッ".into()),
        P::Digit(6) => Some("ロッ".into()),
        P::Digit(8) => Some("ハッ".into()),
        P::Ten => cut(&p.kana, "ジュー", "ジュッ"),
        P::Hundred => cut(&p.kana, "ヒャク", "ヒャッ")
            .or_else(|| cut(&p.kana, "ビャク", "ビャッ"))
            .or_else(|| cut(&p.kana, "ピャク", "ピャッ")),
        _ => None,
    }
}

/// A number in kana.
pub fn cardinal(n: u64) -> String {
    parts(n).into_iter().map(|p| p.kana).collect()
}

/// The digits after a decimal point, one by one (0 is ゼロ).
pub fn decimals(s: &str) -> String {
    s.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| DIGITS[d as usize])
        .collect()
}

/// Digits read one by one (decimals, telephone numbers): 0 is ゼロ.
pub fn digits(s: &str) -> String {
    s.chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| match d {
            2 => "ニー",
            5 => "ゴー",
            d => DIGITS[d as usize],
        })
        .collect()
}

/// How a counter changes the number before it.
#[derive(Clone, Copy, Debug)]
enum Row {
    /// No change (枚, 台, 番 …).
    Plain,
    /// h-initial: gemination and p (1, 6, 8, 10, 100), b after 3, 千, 万,
    /// 何 (本, 匹, 杯).
    H,
    /// 分: gemination and p, and p after 3 and 4 too.
    Fun,
    /// k-initial: gemination (1, 6, 8, 10, 100) (個, 回, か月).
    K,
    /// k-initial, and g after 3 (階, 軒).
    KG,
    /// s, t, ch-initial: gemination for 1, 8, 10 (冊, 歳, 着, 頭, 点).
    S,
    /// p-initial loanwords: gemination for 10 and 100 (パーセント, ページ).
    Pa,
}

/// A counter: its spelling, its reading and how it changes the number.
struct Counter {
    text: &'static str,
    kana: &'static str,
    row: Row,
}

const fn c(text: &'static str, kana: &'static str, row: Row) -> Counter {
    Counter { text, kana, row }
}

/// The forms of 4, 7 and 9 before a counter that changes them.
fn forms479(text: &str) -> [&'static str; 3] {
    match text {
        "時間" | "時" => ["ヨ", "シチ", "ク"],
        "人" => ["ヨ", "シチ", "キュー"],
        "年間" | "年生" | "年" | "円" => ["ヨ", "ナナ", "キュー"],
        "月" => ["シ", "シチ", "ク"],
        "日間" => ["ヨン", "ナナ", "ク"],
        "日" => ["ヨン", "シチ", "ク"],
        _ => ["ヨン", "ナナ", "キュー"],
    }
}

const COUNTERS: &[Counter] = &[
    c("本", "ホン", Row::H),
    c("匹", "ヒキ", Row::H),
    c("杯", "ハイ", Row::H),
    c("発", "ハツ", Row::H),
    c("泊", "ハク", Row::H),
    c("分", "フン", Row::Fun),
    c("歩", "ホ", Row::Fun),
    c("階", "カイ", Row::KG),
    c("軒", "ケン", Row::KG),
    c("個", "コ", Row::K),
    c("回", "カイ", Row::K),
    c("ヶ月", "カゲツ", Row::K),
    c("か月", "カゲツ", Row::K),
    c("カ月", "カゲツ", Row::K),
    c("ヵ月", "カゲツ", Row::K),
    c("ヶ所", "カショ", Row::K),
    c("か所", "カショ", Row::K),
    c("ヶ国", "カコク", Row::K),
    c("か国", "カコク", Row::K),
    c("件", "ケン", Row::K),
    c("曲", "キョク", Row::K),
    c("冊", "サツ", Row::S),
    c("歳", "サイ", Row::S),
    c("才", "サイ", Row::S),
    c("着", "チャク", Row::S),
    c("頭", "トー", Row::S),
    c("点", "テン", Row::S),
    c("足", "ソク", Row::S),
    c("通", "ツー", Row::S),
    c("週間", "シューカン", Row::S),
    c("週", "シュー", Row::S),
    c("センチ", "センチ", Row::S),
    c("トン", "トン", Row::S),
    c("パーセント", "パーセント", Row::Pa),
    c("%", "パーセント", Row::Pa),
    c("％", "パーセント", Row::Pa),
    c("ページ", "ページ", Row::Pa),
    c("ポイント", "ポイント", Row::Pa),
    c("時間", "ジカン", Row::Plain),
    c("時", "ジ", Row::Plain),
    c("人", "ニン", Row::Plain),
    c("年間", "ネンカン", Row::Plain),
    c("年生", "ネンセー", Row::Plain),
    c("年", "ネン", Row::Plain),
    c("月", "ガツ", Row::Plain),
    c("日間", "ニチカン", Row::Plain),
    c("日", "ニチ", Row::Plain),
    c("円", "エン", Row::Plain),
    c("枚", "マイ", Row::Plain),
    c("台", "ダイ", Row::Plain),
    c("番目", "バンメ", Row::Plain),
    c("番線", "バンセン", Row::Plain),
    c("番", "バン", Row::Plain),
    c("度", "ド", Row::Plain),
    c("秒", "ビョー", Row::Plain),
    c("号", "ゴー", Row::Plain),
    c("倍", "バイ", Row::Plain),
    c("位", "イ", Row::Plain),
    c("名", "メー", Row::Plain),
    c("ドル", "ドル", Row::Plain),
    c("ユーロ", "ユーロ", Row::Plain),
    c("キロ", "キロ", Row::Plain),
    c("メートル", "メートル", Row::Plain),
    c("グラム", "グラム", Row::Plain),
    c("リットル", "リットル", Row::Plain),
    c("万", "マン", Row::Plain),
    c("億", "オク", Row::Plain),
];

/// The longest counter at the start of `rest`: its length in bytes.
pub fn counter_at(rest: &str) -> Option<usize> {
    COUNTERS
        .iter()
        .filter(|c| rest.starts_with(c.text))
        .map(|c| c.text.len())
        .max()
}

/// The days of the month and the counts of days said with native words.
fn day(n: u64, date: bool) -> Option<&'static str> {
    Some(match n {
        1 if date => "ツイタチ",
        1 => "イチニチ",
        2 => "フツカ",
        3 => "ミッカ",
        4 => "ヨッカ",
        5 => "イツカ",
        6 => "ムイカ",
        7 => "ナノカ",
        8 => "ヨーカ",
        9 => "ココノカ",
        10 => "トオカ",
        14 => "ジューヨッカ",
        20 => "ハツカ",
        24 => "ニジューヨッカ",
        _ => return None,
    })
}

/// `n` followed by the counter written `text` (which [`counter_at`]
/// found), in kana. `date`: a day after a month (一日 ついたち).
pub fn counted(n: u64, text: &str, date: bool) -> String {
    let Some(c) = COUNTERS.iter().find(|c| c.text == text) else {
        return cardinal(n) + text;
    };
    // Whole-number readings.
    match c.text {
        "人" if n == 1 => return "ヒトリ".into(),
        "人" if n == 2 => return "フタリ".into(),
        "日" => {
            if let Some(d) = day(n, date) {
                return d.into();
            }
        }
        "日間" => {
            if let Some(d) = day(n, false).filter(|_| n != 1) {
                return cat(d, "カン");
            }
        }
        "歳" | "才" if n == 20 => return "ハタチ".into(),
        _ => {}
    }
    let mut ps = parts(n);
    let last = ps.pop().unwrap_or(Part {
        kind: P::Digit(0),
        kana: "ゼロ".into(),
    });
    let head: String = ps.iter().map(|p| p.kana.as_str()).collect();
    let k = c.kana;
    // The counter's first letter with p and b.
    let shift = |to: &str| -> String {
        let mut cs = k.chars();
        let f = cs.next().unwrap_or(' ');
        let row = "ハヒフヘホ";
        let i = row.chars().position(|x| x == f);
        match i {
            Some(i) => cat(&to.chars().nth(i).unwrap_or(f).to_string(), cs.as_str()),
            None => k.to_string(),
        }
    };
    let (p_form, b_form) = (shift("パピプペポ"), shift("バビブベボ"));
    let gem = geminate(&last);
    let tail = match (c.row, last.kind) {
        (Row::Plain, P::Digit(d @ (4 | 7 | 9))) => {
            cat(forms479(c.text)[(d as usize - 4).div_ceil(3)], k)
        }
        (Row::H | Row::Fun, _) if gem.is_some() => cat(&gem.unwrap_or_default(), &p_form),
        (Row::H, P::Digit(3) | P::Thousand | P::Big) => cat(&last.kana, &b_form),
        (Row::Fun, P::Digit(3 | 4) | P::Thousand | P::Big) => cat(&last.kana, &p_form),
        (Row::K | Row::KG, _) if gem.is_some() => cat(&gem.unwrap_or_default(), k),
        (Row::KG, P::Digit(3)) => cat("サン", &k.replacen('カ', "ガ", 1).replacen('ケ', "ゲ", 1)),
        (Row::S, P::Digit(1 | 8) | P::Ten | P::Hundred) | (Row::Pa, P::Ten | P::Hundred) => {
            cat(&gem.unwrap_or(last.kana), k)
        }
        _ => cat(&last.kana, k),
    };
    head + &tail
}

/// The value of a number written in kanji (三百二十, 二〇二四, 1万), when
/// the whole of `s` is one.
pub fn kanji_value(s: &str) -> Option<u64> {
    let digit = |c: char| -> Option<u64> {
        Some(match c {
            '〇' | '零' | '0' | '０' => 0,
            '一' | '1' | '１' => 1,
            '二' | '2' | '２' => 2,
            '三' | '3' | '３' => 3,
            '四' | '4' | '４' => 4,
            '五' | '5' | '５' => 5,
            '六' | '6' | '６' => 6,
            '七' | '7' | '７' => 7,
            '八' | '8' | '８' => 8,
            '九' | '9' | '９' => 9,
            _ => return None,
        })
    };
    if s.is_empty() {
        return None;
    }
    // Positional (二〇二四).
    if s.chars().all(|c| digit(c).is_some()) {
        if s.chars().count() > 16 {
            return None;
        }
        return s.chars().try_fold(0u64, |a, c| Some(a * 10 + digit(c)?));
    }
    let (mut total, mut section, mut cur) = (0u64, 0u64, None::<u64>);
    let mut any = false;
    for c in s.chars() {
        if let Some(d) = digit(c) {
            cur = Some(cur.unwrap_or(0) * 10 + d);
            any = true;
            continue;
        }
        let small = match c {
            '十' => 10,
            '百' => 100,
            '千' => 1000,
            _ => 0,
        };
        if small > 0 {
            section += cur.take().unwrap_or(1) * small;
            any = true;
            continue;
        }
        let big = match c {
            '万' => 1_0000u64,
            '億' => 1_0000_0000,
            '兆' => 1_0000_0000_0000,
            _ => return None,
        };
        if !any {
            return None;
        }
        total += (section + cur.take().unwrap_or(0)).max(1) * big;
        section = 0;
    }
    any.then(|| total + section + cur.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinals() {
        for (n, k) in [
            (0, "ゼロ"),
            (11, "ジューイチ"),
            (300, "サンビャク"),
            (600, "ロッピャク"),
            (800, "ハッピャク"),
            (3000, "サンゼン"),
            (8000, "ハッセン"),
            (10000, "イチマン"),
            (2024, "ニセンニジューヨン"),
            (10_000_000, "イッセンマン"),
            (1_0000_0000_0000, "イッチョー"),
            (
                123_456_789,
                "イチオクニセンサンビャクヨンジューゴマンロクセンナナヒャクハチジューキュー",
            ),
        ] {
            assert_eq!(cardinal(n), k, "{n}");
        }
    }

    #[test]
    fn counters() {
        for (n, c, k) in [
            (1, "本", "イッポン"),
            (2, "本", "ニホン"),
            (3, "本", "サンボン"),
            (6, "本", "ロッポン"),
            (8, "本", "ハッポン"),
            (10, "本", "ジュッポン"),
            (100, "本", "ヒャッポン"),
            (1000, "本", "センボン"),
            (3, "匹", "サンビキ"),
            (1, "杯", "イッパイ"),
            (1, "分", "イップン"),
            (3, "分", "サンプン"),
            (4, "分", "ヨンプン"),
            (30, "分", "サンジュップン"),
            (3, "階", "サンガイ"),
            (6, "回", "ロッカイ"),
            (8, "個", "ハッコ"),
            (1, "人", "ヒトリ"),
            (2, "人", "フタリ"),
            (4, "人", "ヨニン"),
            (21, "人", "ニジューイチニン"),
            (20, "日", "ハツカ"),
            (4, "時", "ヨジ"),
            (9, "時", "クジ"),
            (4, "月", "シガツ"),
            (9, "月", "クガツ"),
            (17, "日", "ジューシチニチ"),
            (2024, "年", "ニセンニジューヨネン"),
            (20, "歳", "ハタチ"),
            (50, "%", "ゴジュッパーセント"),
        ] {
            assert_eq!(counted(n, c, false), k, "{n}{c}");
        }
        assert_eq!(counted(1, "日", true), "ツイタチ");
    }

    #[test]
    fn kanji_numbers() {
        assert_eq!(kanji_value("三百二十"), Some(320));
        assert_eq!(kanji_value("二〇二四"), Some(2024));
        assert_eq!(kanji_value("一万二千"), Some(12000));
        assert_eq!(kanji_value("十"), Some(10));
        assert_eq!(kanji_value("百万"), Some(1_000_000));
        assert_eq!(kanji_value("億"), None);
    }
}
