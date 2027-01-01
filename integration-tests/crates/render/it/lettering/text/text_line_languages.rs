//! **The lines of Japanese and Chinese text that nobody gave a language**: a run that holds an ideograph or a kana, and
//! whose `LangID` neither the shape's own row nor its master's holds, ends its lines between ideographs and kana, whatever language a style names. A language
//! the shape or its master states keeps its own rule.
//!
//! The face is built in code, so no machine font enters: an ideograph or a kana is as wide as the type is high, a Latin letter half of that.

use std::sync::Arc;

use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_render::Renderer;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, ShapeBuilder};

use crate::support::*;

/// The size of the type, in inches: an ideograph is this wide.
const EM: f64 = 0.2;

const CHINESE: &str = "请先检查服务器（Web）的设置，再保存文件。";
const JAPANESE: &str = "彼は図書館（Web）で本を借りて、家へ帰りました。";

/// Every character a test draws that is as wide as the type.
const WIDE: &str = "请先检查服务器的设置再保存文件彼は図書館で本を借りて家へ帰りました漢字図形。，、（）・：…가나다라";

/// The vectors of text that nobody gave a language: the text, the letters that fit a line, the lines where no one states a language, and the
/// lines where the shape states `en-US`. Every character is as wide as an ideograph.
const UNSTATED_VECTORS: [(&str, f64, &[&str], &[&str]); 4] = [
    (
        "请先关闭进水泵，再检查阀门（两个）和Sensor。",
        7.0,
        &["请先关闭进水", "泵，再检查阀门", "（两个）和", "Sensor。"],
        &["请先关闭进水泵", "，再检查阀门（", "两个）和Sen", "sor。"],
    ),
    (
        "ポンプを止め、弁（2個）とSensorを見る。",
        6.0,
        &["ポンプを止", "め、弁（2", "個）と", "Sensor", "を見る。"],
        &["ポンプを止め", "、弁（2個）", "とSenso", "rを見る。"],
    ),
    ("水温計・圧力", 3.0, &["水温計", "・圧力"], &["水温計", "・圧力"]),
    ("abc（def）ghi", 5.0, &["abc（d", "ef）gh", "i"], &["abc（d", "ef）gh", "i"]),
];

/// The characters of the vectors that are not ASCII.
const VECTOR_WIDE: &str = "请先关闭进水泵，再检查阀门（两个）和。ポンプを止め弁個とを見る、水温計・圧力メモ";

fn renderer() -> Renderer {
    let mut db = diacraft_fonts::FontDb::bundled();
    db.add_font_data(diacraft_fonts::synth::SynthFont::new("Em").ascii(500).chars(WIDE, 1000).build());
    Renderer::with_fonts(db)
}

/// The documents of these tests: the root style says `en-US`, as the root style of a new drawing and of a drawing read from another program does.
fn english() -> DocBuilder {
    base().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", "en-US"))
}

/// Shape `id` of a block `width` ideographs wide, in the face and at the size above, with no `LangID`.
fn sized(shape: ShapeBuilder, width: f64) -> ShapeBuilder {
    shape
        .cell("TxtWidth", &(width * EM + 1e-6).to_string())
        .cell("TxtHeight", "4")
        .row_cell("Character", None, RowKey::Ix(0), "Size", &EM.to_string())
        .row_cell("Character", None, RowKey::Ix(0), "Font", "Em")
}

/// Shape 1 on a page of one shape, showing `text`, `width` ideographs wide, with `LangID` `lang` of its own where one is given.
fn label(text: &str, width: f64, lang: Option<&str>) -> Document {
    let mut shape = sized(rect(1, 0.0, 0.0, 2.0, 2.0).text(text), width);
    if let Some(lang) = lang {
        shape = shape.row_cell("Character", None, RowKey::Ix(0), "LangID", lang);
    }
    english().page(1, page(4.0, 4.0).shape(shape)).build()
}

/// The lines of shape 1, without the spaces and line feeds at their ends.
fn lines(doc: &Document) -> Vec<String> {
    let text = renderer().shape_text(doc, 1, 1).expect("the shape shows text");
    let chars: Vec<char> = text.runs.iter().flat_map(|run| run.text.chars()).collect();
    text.laid
        .lines
        .iter()
        .map(|line| chars.get(line.chars.clone()).unwrap_or(&[]).iter().collect::<String>().trim_end_matches([' ', '\n']).to_owned())
        .collect()
}

fn lines_of(text: &str, width: f64) -> Vec<String> {
    lines(&label(text, width, None))
}

/// No line starts with a mark that may not start one, no line ends inside a Latin word, and the lines hold the whole text.
fn ends_as_asian_lines_do(text: &str, lines: &[String], width: f64) {
    assert_eq!(lines.concat(), text, "{width}");
    assert!(lines.len() > 1, "{width}: {lines:?}");
    for pair in lines.windows(2) {
        let (above, below) = (pair[0].chars().last(), pair[1].chars().next());
        assert!(!below.is_some_and(|c| "、。，）".contains(c)), "{width}: a line starts with a mark in {lines:?}");
        assert!(
            !(above.is_some_and(|c| c.is_ascii_alphabetic()) && below.is_some_and(|c| c.is_ascii_alphabetic())),
            "{width}: a word of letters is cut in {lines:?}"
        );
    }
}

#[test]
fn chinese_and_japanese_text_that_no_one_gave_a_language_ends_its_lines_between_its_ideographs() {
    for text in [CHINESE, JAPANESE] {
        for width in [4.0, 5.0, 6.0, 7.0, 9.0] {
            ends_as_asian_lines_do(text, &lines_of(text, width), width);
        }
    }
    assert_eq!(lines_of("漢漢漢漢。漢漢漢", 4.0), ["漢漢漢", "漢。漢漢", "漢"]);
}

#[test]
fn a_shape_that_states_english_keeps_the_english_rule_and_one_that_states_nothing_does_not() {
    assert_eq!(lines(&label("漢漢漢漢。漢漢漢", 4.0, Some("en-US"))), ["漢漢漢漢", "。漢漢漢"]);
    assert_eq!(lines(&label("漢漢漢漢。漢漢漢", 4.0, None)), ["漢漢漢", "漢。漢漢", "漢"]);
    // Korean stated is its own language too.
    assert_eq!(lines(&label("漢漢漢漢。漢漢漢", 4.0, Some("ko-KR"))), ["漢漢漢漢", "。漢漢漢"]);
}

#[test]
fn the_language_a_master_states_counts_as_stated_and_the_style_of_the_master_does_not() {
    for (stated, want) in [(Some("en-US"), vec!["漢漢漢漢", "。漢漢漢"]), (None, vec!["漢漢漢", "漢。漢漢", "漢"])] {
        let mut shape = rect(5, 0.0, 0.0, 2.0, 2.0).text("漢漢漢漢。漢漢漢");
        if let Some(lang) = stated {
            shape = shape.row_cell("Character", None, RowKey::Ix(0), "LangID", lang);
        }
        let instance = sized(ShapeBuilder::new(1).master(1).cell("PinX", "1").cell("PinY", "1"), 4.0);
        let doc = english().master(1, MasterBuilder::new().shape(shape)).page(1, page(4.0, 4.0).shape(instance)).build();
        assert_eq!(lines(&doc), want, "{stated:?}");
    }
}

#[test]
fn a_kana_anywhere_in_the_text_takes_the_japanese_marks_and_none_takes_the_chinese_ones() {
    // A middle dot may start a line in Chinese and not in Japanese.
    assert_eq!(lines_of("漢漢漢・漢漢", 3.0), ["漢漢漢", "・漢漢"]);
    assert_eq!(lines_of("漢漢漢・漢漢\nは", 3.0), ["漢漢", "漢・漢", "漢", "は"]);
}

#[test]
fn a_style_s_japanese_or_chinese_comes_first_then_the_kana_then_the_drawing_s_language() {
    let text = "漢漢漢・漢漢";
    let japanese = ["漢漢", "漢・漢", "漢"];
    let chinese = ["漢漢漢", "・漢漢"];
    let shape = |text: &str| sized(rect(1, 0.0, 0.0, 2.0, 2.0).text(text), 3.0);
    // The root style says Japanese: a label of ideographs alone is Japanese too.
    let styled = base().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", "ja-JP")).page(1, page(4.0, 4.0).shape(shape(text))).build();
    assert_eq!(lines(&styled), japanese);
    // The drawing says Japanese and the root style English.
    let drawn = english().doc_cell("DocLangID", "ja-JP").page(1, page(4.0, 4.0).shape(shape(text))).build();
    assert_eq!(lines(&drawn), japanese);
    // The drawing says Chinese and the root style English: Chinese has no kana, so the text is Japanese.
    let both = "漢漢漢・漢漢\nは";
    let drawn = english().doc_cell("DocLangID", "zh-CN").page(1, page(4.0, 4.0).shape(shape(both))).build();
    assert_eq!(lines(&drawn), [japanese[0], japanese[1], japanese[2], "は"]);
    // A Chinese that the root style says stays.
    let styled = base().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", "zh-CN")).page(1, page(4.0, 4.0).shape(shape(both))).build();
    assert_eq!(lines(&styled), [chinese[0], chinese[1], "は"]);
    // A language of the shape's own in another language stays as it is, whatever the drawing says.
    let stated = shape(text).row_cell("Character", None, RowKey::Ix(0), "LangID", "en-US");
    let drawn = english().doc_cell("DocLangID", "ja-JP").page(1, page(4.0, 4.0).shape(stated)).build();
    assert_eq!(lines(&drawn), ["漢漢漢", "・漢漢"]);
}

#[test]
fn signs_of_full_width_and_hangul_alone_keep_the_english_rule() {
    // Without an ideograph or a kana a row of full-width signs is one word, cut where it no longer fits.
    assert_eq!(lines_of("（（（，，，", 3.0), ["（（（", "，，，"]);
    // Hangul is no ideograph: its row, with a full stop inside, is one word.
    assert_eq!(lines_of("가나다。라가", 5.0), ["가나다。라", "가"]);
}

#[test]
fn the_language_the_letters_are_shaped_and_cased_by_stays_the_one_of_the_style() {
    let text = renderer().shape_text(&label(CHINESE, 5.0, None), 1, 1).unwrap();
    assert!(text.runs.iter().all(|run| run.char.lang == "en-US"), "{:?}", text.runs.first().map(|run| &run.char.lang));
}

#[test]
fn a_style_that_says_thai_keeps_thai() {
    let shape = sized(rect(1, 0.0, 0.0, 2.0, 2.0).text("漢漢漢漢？漢"), 4.0);
    let doc = base().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", "th-TH")).page(1, page(4.0, 4.0).shape(shape)).build();
    // Under Thai the places are Unicode's: a line ends after a question mark there, and under Chinese it could end before one too.
    assert_eq!(lines(&doc), ["漢漢漢", "漢？漢"]);
}

/// The lines of shape 1 in a face in which every character, ASCII too, is as wide as an ideograph.
fn even_lines(doc: &Document) -> Vec<String> {
    let mut db = diacraft_fonts::FontDb::bundled();
    db.add_font_data(diacraft_fonts::synth::SynthFont::new("Em").ascii(1000).chars(VECTOR_WIDE, 1000).build());
    let text = Renderer::with_fonts(db).shape_text(doc, 1, 1).expect("the shape shows text");
    let chars: Vec<char> = text.runs.iter().flat_map(|run| run.text.chars()).collect();
    text.laid
        .lines
        .iter()
        .map(|line| chars.get(line.chars.clone()).unwrap_or(&[]).iter().collect::<String>().trim_end_matches([' ', '\n']).to_owned())
        .collect()
}

#[test]
fn the_vectors_of_text_that_no_one_gave_a_language_end_the_lines_they_name() {
    for (text, width, unstated, stated) in UNSTATED_VECTORS {
        assert_eq!(even_lines(&label(text, width, None)), unstated, "{text:?} in {width}");
        for lang in ["en-US", "x-none"] {
            assert_eq!(even_lines(&label(text, width, Some(lang))), stated, "{text:?} in {width}, {lang}");
        }
    }
    // Japanese: where the root style or the drawing says so, and where a second paragraph holds kana.
    let text = "水温計・圧力";
    let shape = |parts: Vec<TextPart>| sized(rect(1, 0.0, 0.0, 2.0, 2.0).text_parts(parts), 3.0);
    let plain = || vec![TextPart::Chars(Arc::from(text))];
    let styled = base().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", "ja-JP")).page(1, page(4.0, 4.0).shape(shape(plain())));
    let drawn = english().doc_cell("DocLangID", "ja-JP").page(1, page(4.0, 4.0).shape(shape(plain())));
    let second = vec![TextPart::Chars(Arc::from("水温計・圧力\n")), TextPart::Cp(1), TextPart::Chars(Arc::from("メモ"))];
    let kana = english().page(1, page(4.0, 4.0).shape(shape(second)));
    for doc in [styled.build(), drawn.build()] {
        assert_eq!(even_lines(&doc), ["水温", "計・圧", "力"]);
    }
    assert_eq!(even_lines(&kana.build())[..3], ["水温", "計・圧", "力"]);
    let german = english().doc_cell("DocLangID", "de-DE").page(1, page(4.0, 4.0).shape(shape(plain())));
    assert_eq!(even_lines(&german.build()), ["水温計", "・圧力"]);
}
