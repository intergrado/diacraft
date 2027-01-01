//! Where the lines of a text end under the rule of the run's language: a line ends after a space, a hyphen, a slash, a backslash, an en or em dash and a
//! soft hyphen, before a tab, and nowhere else; under Japanese and Chinese also between ideographs and kana. The vectors are the two tables of the measured rule, in a face of
//! letters of equal width where the table speaks of letters, and in the bundled face where it names Arial 12 pt.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, Laid, lay_out};

use crate::{cf, db, left, line_text, run};

const IDEOGRAPHS: &str = "漢字図形文。、，．「」『』（）【】〈〉《》：；！？々・％℃ーぁゃッ￥＄ゝゞヽヾ｡､｢｣･　";
const HANGUL: &str = "가나다라마바사아자";
/// The signs rule A names as no place to break, and the ones it names as places.
const SIGNS: &str = "\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\u{2008}\u{2009}\u{200A}\u{205F}\u{3000}\u{00A0}\u{2010}\u{2011}\u{2012}\u{2013}\u{2014}\u{2026}\u{202F}";

/// The vectors of the no-break signs: the text, the letters that fit a line, and the lines. `~` stands for the sign and `^` for the joiner.
const NO_BREAK_VECTORS: [(&str, f64, &str, &[&str]); 11] = [
    ("kilo ~lima", 6.0, "en-US", &["kilo", "~lima"]),
    ("kilo ~~lima", 6.0, "en-US", &["kilo", "~~lima"]),
    ("kilo ~ lima", 6.0, "en-US", &["kilo ~", "lima"]),
    ("mike kilo ~lima", 9.0, "en-US", &["mike kilo", "~lima"]),
    ("mike kilo~lima", 10.0, "en-US", &["mike", "kilo~lima"]),
    ("mike kilo~ lima", 9.0, "en-US", &["mike", "kilo~", "lima"]),
    ("mike kilo ^lima", 9.0, "en-US", &["mike", "kilo ^lima"]),
    ("kilo-~lima", 6.0, "en-US", &["kilo-~", "lima"]),
    ("kilo ~", 4.0, "en-US", &["kilo", "~"]),
    ("漢漢 ~漢漢", 3.0, "zh-CN", &["漢漢", "~漢漢"]),
    ("漢漢~漢漢", 3.0, "zh-CN", &["漢", "漢~漢", "漢"]),
];

/// A face in which every letter advances one em, the ideographs too, and the zero width characters none.
fn equal() -> FontDb {
    let face = SynthFont::new("Em").ascii(1000).chars(IDEOGRAPHS, 1000).chars(HANGUL, 1000).chars(SIGNS, 1000).chars("\u{200B}\u{2060}\u{FEFF}", 0);
    db(&[face])
}

/// A face whose Latin letters advance six tenths of an em and whose ideographs one: the widths of a proportional face beside full-width letters.
fn mixed() -> FontDb {
    db(&[SynthFont::new("Mixed").ascii(600).chars(IDEOGRAPHS, 1000)])
}

fn letters(font: &str, lang: &str) -> CharFormat {
    CharFormat { size: 0.1, complex_size: 0.1, lang: lang.to_owned(), ..cf(font, 0.0) }
}

fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(3.0), ..BlockFormat::default() }
}

fn texts(text: &str, laid: &Laid) -> Vec<String> {
    laid.lines.iter().map(|l| line_text(text, l).trim_end_matches(' ').to_owned()).collect()
}

/// The lines of `text` in `lang`, in a block that holds `width` em of the face of equal width.
fn lines(lang: &str, text: &str, width: f64) -> Vec<String> {
    let c = letters("Em", lang);
    let laid = lay_out(&[run(text, &c, &left())], &block(), Some(0.1 * width + 1e-6), &equal());
    texts(text, &laid)
}

/// The same in the face whose Latin letters are narrower than its ideographs.
fn lines_mixed(lang: &str, text: &str, width: f64) -> Vec<String> {
    let c = letters("Mixed", lang);
    let laid = lay_out(&[run(text, &c, &left())], &block(), Some(0.1 * width + 1e-6), &mixed());
    texts(text, &laid)
}

#[test]
fn a_line_ends_after_a_hyphen_a_slash_or_a_backslash_whatever_follows() {
    let cases: [(&str, f64, [&str; 2]); 7] = [
        ("5555-5555", 7.0, ["5555-", "5555"]),
        ("5555/5555", 7.0, ["5555/", "5555"]),
        ("nnnn\\nnnn", 7.0, ["nnnn\\", "nnnn"]),
        ("aaaa--5555", 5.0, ["aaaa-", "-5555"]),
        ("aaaa -5555", 6.0, ["aaaa -", "5555"]),
        ("aaaa-bbbb", 7.0, ["aaaa-", "bbbb"]),
        ("aaaa//bbbb", 5.0, ["aaaa/", "/bbbb"]),
    ];
    for (text, width, want) in cases {
        assert_eq!(lines("en-US", text, width), want, "{text:?} in {width}");
    }
}

#[test]
fn a_question_mark_and_a_brace_are_no_places_and_nothing_breaks_before_a_bracket() {
    let cases: [(&str, f64, [&str; 2]); 4] = [
        ("nnnn?nnnn", 7.0, ["nnnn?nn", "nn"]),
        ("nnnn}nnnn", 7.0, ["nnnn}nn", "nn"]),
        ("aaaa(aaaa", 6.0, ["aaaa(a", "aaa"]),
        ("(alpha)(beta)(gamma)", 14.0, ["(alpha)(beta)(", "gamma)"]),
    ];
    for (text, width, want) in cases {
        assert_eq!(lines("en-US", text, width), want, "{text:?} in {width}");
    }
    for sign in ['!', '|', '\u{2026}', '\u{2010}', '\u{2012}', '\u{200B}', '\u{3000}'] {
        let text = format!("aaaa{sign}aaaa");
        // Six letters, or seven where the sign takes no room.
        let cut = if sign == '\u{200B}' { 7 } else { 6 };
        let first: String = text.chars().take(cut).collect();
        let rest: String = text.chars().skip(cut).collect();
        assert_eq!(lines("en-US", &text, 6.0), [first, rest], "{text:?}");
    }
    for space in '\u{2005}'..='\u{200A}' {
        let text = format!("aaaa{space}aaaa");
        let first: String = text.chars().take(6).collect();
        let rest: String = text.chars().skip(6).collect();
        assert_eq!(lines("en-US", &text, 6.0), [first, rest], "U+{:04X}", u32::from(space));
    }
    let text = "aaaa\u{205F}aaaa";
    assert_eq!(lines("en-US", text, 6.0), ["aaaa\u{205F}a", "aaa"]);
}

#[test]
fn a_line_ends_after_the_wide_spaces_and_after_the_dashes_and_never_before_a_dash() {
    for space in ['\u{2002}', '\u{2003}', '\u{2004}'] {
        let text = format!("aaaa{space}aaaa");
        assert_eq!(lines("en-US", &text, 6.0), [format!("aaaa{space}"), "aaaa".to_owned()], "U+{:04X}", u32::from(space));
    }
    for dash in ['\u{2013}', '\u{2014}'] {
        let text = format!("aaaa{dash}aaaa");
        assert_eq!(lines("en-US", &text, 6.0), [format!("aaaa{dash}"), "aaaa".to_owned()], "U+{:04X}", u32::from(dash));
        // The line has room for `aa aaaa` and no more: a dash that ended the next line would break between `aaaa` and it.
        let text = format!("aa aaaa{dash}a");
        assert_eq!(lines("en-US", &text, 7.0), ["aa".to_owned(), format!("aaaa{dash}a")], "U+{:04X}", u32::from(dash));
    }
}

#[test]
fn a_no_break_space_and_a_word_joiner_allow_no_break() {
    // Behind a hyphen all five signs hold the line: the no-break space, the figure space, the narrow no-break space, the word joiner and U+FEFF. Behind a
    // space the word joiner and U+FEFF hold it too, and the three spaces do not.
    for sign in ['\u{00A0}', '\u{2007}', '\u{202F}', '\u{2060}', '\u{FEFF}'] {
        // The last two take no room.
        let joiner = matches!(sign, '\u{2060}' | '\u{FEFF}');
        let cut = if joiner { 8 } else { 7 };
        let text = format!("aaaa-{sign}aaaa");
        let first: String = text.chars().take(cut).collect();
        let rest: String = text.chars().skip(cut).collect();
        assert_eq!(lines("en-US", &text, 7.0), [first, rest], "{text:?}");
        let text = format!("aaaa {sign}aaaa");
        let want: [String; 2] =
            if joiner { [text.chars().take(8).collect(), text.chars().skip(8).collect()] } else { ["aaaa".to_owned(), format!("{sign}aaaa")] };
        assert_eq!(lines("en-US", &text, 7.0), want, "{text:?}");
    }
}

#[test]
fn the_rows_that_name_arial_twelve_point_end_their_lines_where_the_rule_says() {
    // The bundled face of a name it does not hold: the same on every machine.
    let db = FontDb::bundled();
    let c = CharFormat { lang: "en-US".to_owned(), ..cf("Arial", 12.0) };
    let cases: [(&str, f64, &[&str]); 4] = [
        ("2026-12-27 08:30-09:45", 0.8, &["2026-12-", "27 08:30-", "09:45"]),
        ("+351-21-555-0199", 0.55, &["+351-", "21-", "555-", "0199"]),
        ("rate 5%-10% (2.5-3.5)", 0.8, &["rate 5%-", "10% (2.5-", "3.5)"]),
        // The bundled face is narrower than Arial: the fifteenth letter fits 1.10 in of it, so the width is a little under.
        ("(alpha)(beta)(gamma)", 1.05, &["(alpha)(beta)(", "gamma)"]),
    ];
    for (text, width, want) in cases {
        let laid = lay_out(&[run(text, &c, &left())], &block(), Some(width), &db);
        assert_eq!(texts(text, &laid), want, "{text:?} in {width}");
    }
}

#[test]
fn ideographs_are_one_word_in_a_language_of_the_west() {
    assert_eq!(lines("en-US", "漢漢漢漢。漢漢漢", 4.0), ["漢漢漢漢", "。漢漢漢"]);
    assert_eq!(lines_mixed("en-US", "ab 漢漢漢漢漢漢", 4.0), ["ab", "漢漢漢漢", "漢漢"]);
    assert_eq!(lines_mixed("en-US", "漢漢漢abcdef漢漢", 4.5), ["漢漢漢ab", "cdef漢漢"]);
    // No language is that rule too, and so is Korean.
    for lang in ["", "ko-KR", "en-GB", "ru-RU"] {
        assert_eq!(lines(lang, "漢漢漢漢。漢漢漢", 4.0), ["漢漢漢漢", "。漢漢漢"], "{lang:?}");
    }
}

#[test]
fn japanese_and_chinese_break_between_ideographs_and_beside_a_word_of_other_letters() {
    for lang in ["ja-JP", "zh-CN", "zh-TW", "ja", "zh_HK"] {
        assert_eq!(lines_mixed(lang, "ab 漢漢漢漢漢漢", 4.0), ["ab 漢漢", "漢漢漢漢"], "{lang}");
        assert_eq!(lines(lang, "漢漢漢abcdef漢漢", 4.0), ["漢漢漢", "abcd", "ef漢漢"], "{lang}: a word of other letters stays whole");
        assert_eq!(lines(lang, "abc漢漢漢", 4.0), ["abc漢", "漢漢"], "{lang}");
        assert_eq!(lines(lang, "漢漢(abc)漢", 5.0), ["漢漢", "(abc)", "漢"], "{lang}");
        assert_eq!(lines(lang, "漢漢漢\u{200B}abcd", 4.0), ["漢漢漢\u{200B}", "abcd"], "{lang}: what draws nothing is no character to stand beside");
    }
}

/// `starts` may not start a line: it goes down with the ideograph before it.
fn may_not_start(lang: &str, starts: char) {
    let text = format!("漢漢漢{starts}漢漢");
    assert_eq!(lines(lang, &text, 3.0), ["漢漢".to_owned(), format!("漢{starts}漢"), "漢".to_owned()], "{lang}: U+{:04X}", u32::from(starts));
}

/// `starts` may start a line.
fn may_start(lang: &str, starts: char) {
    let text = format!("漢漢漢{starts}漢漢");
    assert_eq!(lines(lang, &text, 3.0), ["漢漢漢".to_owned(), format!("{starts}漢漢")], "{lang}: U+{:04X}", u32::from(starts));
}

/// `ends` may not end a line: it goes down with the ideograph after it.
fn may_not_end(lang: &str, ends: char) {
    let text = format!("漢漢{ends}漢漢漢");
    assert_eq!(lines(lang, &text, 3.0), ["漢漢".to_owned(), format!("{ends}漢漢"), "漢".to_owned()], "{lang}: U+{:04X}", u32::from(ends));
}

/// `ends` may end a line.
fn may_end(lang: &str, ends: char) {
    let text = format!("漢漢{ends}漢漢漢");
    assert_eq!(lines(lang, &text, 3.0), [format!("漢漢{ends}"), "漢漢漢".to_owned()], "{lang}: U+{:04X}", u32::from(ends));
}

#[test]
fn what_may_not_start_a_line_is_said_for_japanese_and_for_chinese() {
    for lang in ["ja-JP", "zh-CN"] {
        for starts in "、。，．」』）】〉》：；！？々".chars() {
            may_not_start(lang, starts);
        }
        for starts in "ーぁゃッ".chars() {
            may_start(lang, starts);
        }
    }
    for starts in "・％℃".chars() {
        may_not_start("ja-JP", starts);
        may_start("zh-CN", starts);
        may_start("zh-TW", starts);
    }
}

#[test]
fn what_may_not_end_a_line_is_said_for_japanese_and_for_chinese() {
    for lang in ["ja-JP", "zh-CN"] {
        for ends in "「『（【〈《￥".chars() {
            may_not_end(lang, ends);
        }
    }
    may_not_end("ja-JP", '＄');
    may_end("zh-CN", '＄');
}

#[test]
fn a_line_never_starts_with_a_mark_that_may_not_after_a_space_either() {
    for lang in ["ja-JP", "zh-CN"] {
        assert_eq!(lines(lang, "漢漢 。漢", 3.0), ["漢", "漢 。", "漢"], "{lang}: the space and the full stop stay with the ideograph before them");
    }
    // Nor ends with an opening bracket, the spaces after it aside.
    assert_eq!(lines("ja-JP", "漢漢「 漢漢", 3.0), ["漢漢", "「 漢", "漢"]);
}

#[test]
fn hangul_is_a_word_under_korean_and_under_japanese() {
    for lang in ["ko-KR", "ja-JP", "zh-CN", "en-US"] {
        assert_eq!(lines(lang, "가나 다라마바 사아자", 4.0), ["가나", "다라마바", "사아자"], "{lang}");
    }
}

#[test]
fn thai_keeps_its_places_under_a_thai_run_alone() {
    // What Unicode's rules say: a line may end behind a question mark under Thai and not under any other language.
    assert_eq!(lines("th-TH", "nnnn?nnnn", 7.0), ["nnnn?", "nnnn"]);
    assert_eq!(lines("en-US", "nnnn?nnnn", 7.0), ["nnnn?nn", "nn"]);
}

#[test]
fn the_run_that_holds_the_letter_before_the_place_decides_it() {
    let db = equal();
    let (english, japanese) = (letters("Em", "en-US"), letters("Em", "ja-JP"));
    let both = |first: &CharFormat, second: &CharFormat| {
        let text = "漢漢漢漢漢漢";
        let runs = [run("漢漢", first, &left()), run("漢漢漢漢", second, &left())];
        let laid = lay_out(&runs, &block(), Some(0.3 + 1e-6), &db);
        texts(text, &laid)
    };
    // The place after an English ideograph is none, and the places of the Japanese run start with the one behind its first ideograph.
    assert_eq!(both(&english, &japanese), ["漢漢漢", "漢漢漢"]);
    // Behind a Japanese ideograph a line may end, whatever run follows.
    assert_eq!(both(&japanese, &english), ["漢漢", "漢漢漢", "漢"]);
}

#[test]
fn a_line_may_end_behind_a_plain_space_that_a_no_break_space_follows() {
    // A browser writes a double space as a space and a no-break space. The line ends behind the space, and not before it.
    let cases: [(&str, f64, [&str; 2]); 5] = [
        ("aaaa \u{A0}bbbb", 7.0, ["aaaa", "\u{A0}bbbb"]),
        ("aaaa\u{A0} bbbb", 7.0, ["aaaa\u{A0}", "bbbb"]),
        // Three pairs in a row: the line ends behind the second space.
        ("aaaa \u{A0} \u{A0} \u{A0}bbbb", 7.0, ["aaaa \u{A0}", "\u{A0} \u{A0}bbbb"]),
        ("aaaa \u{A0}\u{A0}\u{A0}bbbb", 7.0, ["aaaa", "\u{A0}\u{A0}\u{A0}bbbb"]),
        // At the end of a paragraph the no-break space takes a line of its own.
        ("aaaa \u{A0}", 4.5, ["aaaa", "\u{A0}"]),
    ];
    for (text, width, want) in cases {
        assert_eq!(lines("en-US", text, width), want, "{text:?} in {width}");
    }
    // The figure space and the narrow no-break space as the no-break space, and under Japanese and Chinese as under the others.
    for space in ['\u{2007}', '\u{202F}'] {
        assert_eq!(lines("en-US", &format!("aaaa {space}bbbb"), 7.0), ["aaaa".to_owned(), format!("{space}bbbb")], "U+{:04X}", u32::from(space));
    }
    assert_eq!(lines("ja-JP", "aaaa \u{A0}bbbb", 7.0), ["aaaa", "\u{A0}bbbb"]);
}

#[test]
fn a_no_break_space_beside_a_tab_or_a_sign_allows_no_break() {
    // A tab stands behind the pair: the line ends between the space and the no-break space, and the tab goes with the word.
    assert_eq!(lines("en-US", "aaaa \u{A0}\tbb", 8.0), ["aaaa", "\u{A0}\tbb"]);
    // A tab before the no-break space: no line ends straight behind a tab.
    assert_eq!(lines("en-US", "aaaa \t\u{A0}bb", 8.0), ["aaaa", "\t\u{A0}bb"]);
    for sign in ['-', '/', '\u{00AD}'] {
        let text = format!("aaaa{sign}\u{A0}bbbb");
        assert!(lines("en-US", &text, 7.0)[0] != format!("aaaa{sign}"), "{text:?}");
    }
}

#[test]
fn the_vectors_of_the_no_break_signs_end_the_lines_they_name() {
    for (spaces, joiner) in [('\u{A0}', '\u{2060}'), ('\u{2007}', '\u{FEFF}'), ('\u{202F}', '\u{2060}')] {
        for (text, width, lang, want) in NO_BREAK_VECTORS {
            let sign = |text: &str| text.replace('~', &spaces.to_string()).replace('^', &joiner.to_string());
            let want: Vec<String> = want.iter().map(|line| sign(line)).collect();
            assert_eq!(lines(lang, &sign(text), width), want, "{text:?} in {width} with U+{:04X}", u32::from(spaces));
        }
    }
}
