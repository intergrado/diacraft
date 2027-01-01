use std::sync::Arc;

use super::{LineLetters, is_ideograph, is_kana};
use crate::TextPart;
use crate::lang::parse;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

#[test]
fn ideographs_and_kana_are_letters_and_signs_of_full_width_and_hangul_are_not() {
    for c in "漢々〇㐀豈𠀋".chars() {
        assert!(is_ideograph(c), "{c}");
    }
    for c in "ひらがなカタカナーㇰｱﾟ".chars() {
        assert!(is_kana(c), "{c}");
    }
    for c in "（），。「」・゠：？！ａＡ１가한a1 ".chars() {
        assert!(!is_kana(c) && !is_ideograph(c), "{c}");
    }
}

#[test]
fn a_row_with_an_ideograph_takes_the_language_its_text_tells_or_the_drawing_s() {
    let english = parse("en-US").unwrap();
    let parts = [TextPart::Cp(0), chars("abc"), TextPart::Cp(1), chars("漢"), TextPart::Cp(2), chars("（）")];
    let letters = LineLetters::of(&parts, 100);
    assert_eq!(letters.missing_language(0, false, Some("en-US"), &english), None);
    assert_eq!(letters.missing_language(1, false, Some("en-US"), &english), Some("zh-CN"));
    assert_eq!(letters.missing_language(2, false, Some("en-US"), &english), None);
    // A Chinese drawing gives its own tag to a text with no kana.
    let taiwan = parse("zh-TW").unwrap();
    assert_eq!(letters.missing_language(1, false, Some("en-US"), &taiwan), Some("zh-TW"));
    assert_eq!(letters.line_language(1, false, Some("en-US"), &taiwan), Some("zh-CN"));
    // A kana anywhere makes the ideographs Japanese, in a Chinese drawing too, and a row of the kana alone is one.
    let letters = LineLetters::of(&[chars("漢"), TextPart::Cp(3), chars("は")], 100);
    assert_eq!(letters.missing_language(0, false, Some("en-US"), &english), Some("ja-JP"));
    assert_eq!(letters.line_language(3, false, Some("de-DE"), &english), Some("ja-JP"));
    assert_eq!(letters.missing_language(0, false, Some("en-US"), &taiwan), Some("ja-JP"));
    assert_eq!(letters.missing_language(0, false, Some("en-US"), &parse("ja").unwrap()), Some("ja"));
}

#[test]
fn a_language_the_run_reads_as_or_states_stays() {
    let japanese = parse("ja-JP").unwrap();
    let chinese = parse("zh-CN").unwrap();
    let letters = LineLetters::of(&[chars("漢")], 100);
    // Stated by the shape or its master.
    assert_eq!(letters.missing_language(0, true, Some("en-US"), &japanese), None);
    // Japanese, Chinese and Thai of a style.
    for styled in ["ja-JP", "ja", "zh-CN", "zh-TW", "th-TH"] {
        assert_eq!(letters.missing_language(0, false, Some(styled), &japanese), None, "{styled}");
    }
    // No language of its own to speak of is none that stays.
    assert_eq!(letters.missing_language(0, false, Some(""), &japanese), Some("ja-JP"));
    // Nothing from a style: the run reads as the drawing's language, and only kana in a Chinese drawing change that.
    assert_eq!(letters.missing_language(0, false, None, &japanese), None);
    assert_eq!(letters.missing_language(0, false, None, &chinese), None);
    let kana = LineLetters::of(&[chars("水温を測る")], 100);
    assert_eq!(kana.missing_language(0, false, None, &chinese), Some("ja-JP"));
}

#[test]
fn a_field_counts_with_its_row_and_only_the_first_characters_are_read() {
    let english = parse("en-US").unwrap();
    let field = [TextPart::Cp(1), chars("ab"), TextPart::Fld { ix: 0, text: Arc::from("漢") }];
    assert_eq!(LineLetters::of(&field, 100).missing_language(1, false, Some("en-US"), &english), Some("zh-CN"));
    assert_eq!(LineLetters::of(&[chars("abc漢")], 3).missing_language(0, false, Some("en-US"), &english), None);
}

#[test]
fn hangul_makes_ideographs_korean_and_a_korean_of_a_style_stays() {
    let english = parse("en-US").unwrap();
    let korean = parse("ko").unwrap();
    let mixed = LineLetters::of(&[chars("한국어 漢字")], 100);
    assert_eq!(mixed.missing_language(0, false, None, &english), Some("ko-KR"));
    assert_eq!(mixed.line_language(0, false, None, &english), Some("ko-KR"));
    // Hangul in another run of the shape says it too, and Hangul alone asks for nothing.
    let two = LineLetters::of(&[chars("漢"), TextPart::Cp(1), chars("한")], 100);
    assert_eq!(two.missing_language(0, false, None, &english), Some("ko-KR"));
    assert_eq!(two.missing_language(1, false, None, &english), None);
    // A Korean drawing and a Korean style keep what they say.
    let hanja = LineLetters::of(&[chars("漢字")], 100);
    assert_eq!(hanja.missing_language(0, false, None, &korean), None);
    assert_eq!(hanja.missing_language(0, false, Some("ko-KR"), &english), None);
    assert_eq!(mixed.missing_language(0, false, None, &korean), None);
    // A kana comes before Hangul.
    let kana = LineLetters::of(&[chars("漢は한")], 100);
    assert_eq!(kana.missing_language(0, false, Some("ko-KR"), &english), Some("ja-JP"));
}

/// Every kind of run (its `LangID` stated or not, with an ideograph or without, in a text with a kana, with a Hangul letter, with both or with neither) under
/// every kind of style in every kind of drawing: it gets a language exactly where it holds letters, states none, and reads as no language that keeps them.
/// What it gets is Japanese, Korean or Chinese, and a run that reads as that gets nothing more.
#[test]
fn a_run_gets_a_language_only_where_it_lacks_one_and_never_a_second() {
    let is = |tag: &str, language: &str| tag.split_once('-').map_or(tag, |(first, _)| first) == language;
    let drawings = ["en-US", "ja", "ja-JP", "jam", "zh-CN", "zh-TW", "zh-Hant-HK", "th-TH", "ko-KR", "x-none"];
    let styles = ["", "en-US", "ja", "ja-JP", "jam", "zh-CN", "zh-Hant-HK", "th", "th-TH", "thv", "ko-KR", "x-ja"];
    let mut given = 0;
    for (kana, hangul, holds, stated) in (0..16).map(|k| (k & 1 != 0, k & 2 != 0, k & 4 != 0, k & 8 != 0)) {
        let beside = [if kana { "は" } else { "b" }, if hangul { "한" } else { "c" }].concat();
        let letters = LineLetters::of(&[TextPart::Cp(0), chars(if holds { "a漢" } else { "a（" }), TextPart::Cp(1), chars(&beside)], 100);
        for drawing in drawings.map(|tag| parse(tag).unwrap()) {
            // Chinese has no kana and no Hangul, and Korean has no kana.
            let of_the_drawing = ["ja", "zh", "ko"].into_iter().find(|language| is(drawing.as_str(), language));
            let wanted = if kana {
                "ja"
            } else if hangul {
                "ko"
            } else {
                of_the_drawing.unwrap_or("zh")
            };
            for styled in styles.map(Some).into_iter().chain([None]) {
                let keeps = match styled {
                    Some(style) => ["ja", "zh", "th"].iter().any(|language| is(style, language)) || is(style, "ko") && !kana,
                    // The run reads as the drawing's language.
                    None => of_the_drawing == Some(wanted),
                };
                let language = letters.missing_language(0, stated, styled, &drawing);
                let case =
                    format!("kana {kana}, Hangul {hangul}, letters {holds}, stated {stated}, style {styled:?}, drawing {drawing}: {language:?}");
                assert_eq!(language.is_some(), holds && !stated && !keeps, "{case}");
                let Some(language) = language else { continue };
                given += 1;
                assert!(is(language, wanted), "{case}");
                assert_eq!(letters.missing_language(0, false, Some(language), &drawing), None, "{case}");
            }
        }
    }
    // Of the runs with letters that state nothing: with a kana, those under six styles and eight under none; with no kana, those under five styles, and under
    // none nine beside a Hangul letter and four beside neither.
    assert_eq!(given, 2 * (10 * 6 + 8) + 2 * 10 * 5 + 9 + 4);
}
