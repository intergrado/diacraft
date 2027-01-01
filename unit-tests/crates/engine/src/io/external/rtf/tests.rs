//! Pasted rich text: the faces and colours that a document says once, and every control word with the smallest and largest numbers.

use super::style::Style;
use super::tables::Tables;
use crate::formatting::{LineSpacing, Rgb, TextFormat, TextPaint};
use crate::io::external::{Content, Kind, Read, Span};

/// Every control word that `Style::word` knows.
const WORDS: [&str; 35] = [
    "plain",
    "pard",
    "b",
    "i",
    "ul",
    "ulnone",
    "uldb",
    "strike",
    "striked",
    "caps",
    "scaps",
    "super",
    "sub",
    "nosupersub",
    "v",
    "deleted",
    "fs",
    "f",
    "cf",
    "ql",
    "qc",
    "qr",
    "qj",
    "qd",
    "rtlpar",
    "ltrpar",
    "li",
    "ri",
    "fi",
    "lin",
    "rin",
    "sb",
    "sa",
    "sl",
    "slmult",
];

/// The least, the most and the places between of a number a control word takes.
const NUMBERS: [i64; 7] = [i64::MIN, -1, 0, 1, 7_200, 100_000, i64::MAX];

/// The words and their formats that `rtf` reads.
fn words(rtf: &str) -> (String, Vec<Span>) {
    let read = super::read(rtf.as_bytes()).expect("rich text is read");
    let Read::Content(content) = read else { panic!("no content in {rtf:?}: {read:?}") };
    let Content::Text(text) = &content.content else { panic!("not text: {:?}", content.content) };
    (text.to_string(), content.formats.clone())
}

/// The face of the character at `at`, if a span gives it one.
fn font_at(spans: &[Span], at: usize) -> Option<String> {
    spans.iter().find(|span| span.start <= at && at < span.end).and_then(|span| span.format.font.clone())
}

/// The colour of the character at `at`, if a span gives it one.
fn colour_at(spans: &[Span], at: usize) -> Option<TextPaint> {
    spans.iter().find(|span| span.start <= at && at < span.end).and_then(|span| span.format.color)
}

/// `\plain` puts both the style's face and the group's face back to the document's default.
#[test]
fn plain_returns_to_the_documents_default_face() {
    let (text, spans) = words(r"{\rtf1\ansi\deff0{\fonttbl{\f0 Arial;}{\f1\fcharset2 Symbol;}}\f1 a\plain abc}");
    assert!(text.ends_with("abc"), "plain letters after a symbol face: {text:?}");
    let at = text.chars().count() - 3;
    assert_eq!(font_at(&spans, at).as_deref(), Some("Arial"), "the letters after plain: {text:?} {spans:?}");
}

/// A document with a default face begins its words in that face.
#[test]
fn the_document_begins_with_its_default_face() {
    let (text, spans) = words(r"{\rtf1\deff0{\fonttbl{\f0 Courier New;}}text}");
    assert_eq!(text, "text");
    assert_eq!(font_at(&spans, 0).as_deref(), Some("Courier New"), "{spans:?}");
}

/// Entry 0 of the colour table is the automatic entry where the table begins with a semicolon, and the first colour where it does not.
#[test]
fn color_zero_is_the_first_entry_of_the_color_table() {
    let (text, spans) = words(r"{\rtf1{\colortbl\red255\green0\blue0;}\cf0 red}");
    assert_eq!(text, "red");
    assert_eq!(colour_at(&spans, 0), Some(TextPaint::Colour(Rgb(255, 0, 0))), "{spans:?}");
    let (text, spans) = words(r"{\rtf1{\colortbl;\red255\green0\blue0;}\cf0 red}");
    assert_eq!(text, "red");
    assert_eq!(colour_at(&spans, 0), None, "the automatic entry has no colour: {spans:?}");
}

/// A finite number inside its limits.
fn finite_inside(value: Option<f64>, least: f64, most: f64, what: &str) {
    if let Some(value) = value {
        assert!(value.is_finite() && (least..=most).contains(&value), "{what} is {value}, not within {least} to {most}");
    }
}

/// That every number of `format` is finite and inside the limits of the text dialog.
fn inside_limits(format: &TextFormat, whose: &str) {
    finite_inside(format.size, 0.000_001, 1_000.0, &format!("{whose} size"));
    for (name, value) in [("ind_left", format.ind_left), ("ind_right", format.ind_right), ("ind_first", format.ind_first)] {
        finite_inside(value, -100.0, 100.0, &format!("{whose} {name}"));
    }
    for (name, value) in [("space_before", format.space_before), ("space_after", format.space_after)] {
        finite_inside(value, 0.0, 7_200.0, &format!("{whose} {name}"));
    }
    if let Some(line) = format.line {
        match line {
            LineSpacing::Percent(percent) => finite_inside(Some(percent), 0.000_001, 1_000.0, &format!("{whose} line percent")),
            LineSpacing::Points(points) => finite_inside(Some(points), 0.000_001, 7_200.0, &format!("{whose} line points")),
        }
    }
    for (name, value) in
        [("transparency", format.transparency), ("scale", format.scale), ("spacing", format.spacing), ("text_position", format.text_position)]
    {
        if let Some(value) = value {
            assert!(value.is_finite(), "{whose} {name} is {value}");
        }
    }
    for value in format.margins.into_iter().flatten() {
        assert!(value.is_finite(), "{whose} margin is {value}");
    }
}

#[test]
fn every_word_with_the_least_and_most_numbers_has_a_finite_format_and_pastes() {
    let tables = Tables::default();
    let mut cases = 0_usize;
    for word in WORDS {
        for number in NUMBERS {
            cases += 1;
            let mut style = Style::default();
            style.word(word, Some(number));
            let run = style.run_format(&tables);
            let paragraph = style.paragraph_format();
            inside_limits(&run, &format!("{word} {number} run"));
            inside_limits(&paragraph, &format!("{word} {number} paragraph"));
            let rtf = format!("{{\\rtf1{{\\{word}{number} x}}y}}");
            let read = crate::io::external::read(Kind::Rtf, rtf.as_bytes());
            let made = match read {
                Ok(Read::Content(external)) => external,
                other => panic!("{word} {number}: the paste failed: {other:?}"),
            };
            for span in &made.formats {
                inside_limits(&span.format, &format!("{word} {number} pasted"));
            }
        }
    }
    assert_eq!(cases, 245);
}
