//! `TEXTWIDTH` and `TEXTHEIGHT` with a limit follow the places the drawn lines end at, which the rule of the run's language gives.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::text_measure::{TERM, db_of, parts, pt};
use crate::probe_addr;

/// The height of one line of 12 point type at 120%, in inches.
const LINE: f64 = 0.2;
/// The margins of the text block, 4 points on each side.
const MARGIN: f64 = 4.0 / 72.0;

/// `formula` on a shape with `text` in face `font` at 12 point and the language `lang`, or none of its own, on a page at 1:1. The root style says `en-US`.
fn measured(text: &str, font: &str, lang: Option<&str>, formula: &str, fonts: Fonts) -> f64 {
    let mut shape = ShapeBuilder::new(1)
        .text_parts(parts(text))
        .row_cell("Character", None, RowKey::Ix(0), "Font", font)
        .row_cell("Character", None, RowKey::Ix(0), "Size", &pt(12.0).to_string())
        .row_cell("Paragraph", None, RowKey::Ix(0), "SpLine", "-1.2")
        .row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", "0")
        .cell("LeftMargin", &MARGIN.to_string())
        .cell("RightMargin", &MARGIN.to_string())
        .cell("TopMargin", &MARGIN.to_string())
        .cell("BottomMargin", &MARGIN.to_string())
        .row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    if let Some(lang) = lang {
        shape = shape.row_cell("Character", None, RowKey::Ix(0), "LangID", lang);
    }
    let page = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape);
    let doc = DocBuilder::new().root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", "en-US")).page(1, page).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(fonts), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{formula}: {other:?}"),
    }
}

/// The lines `TEXTHEIGHT` with a limit of `room` between the margins counts.
fn lines_of(text: &str, font: &str, lang: Option<&str>, room: f64, fonts: Fonts) -> f64 {
    let formula = format!("TEXTHEIGHT(TheText,{})", room + 2.0 * MARGIN);
    (measured(text, font, lang, &formula, fonts) - 2.0 * MARGIN - TERM) / LINE
}

fn bundled() -> Fonts {
    Fonts::new(FontDb::bundled())
}

#[test]
fn a_date_and_a_time_take_the_lines_that_are_drawn() {
    let text = "2026-12-27 08:30-09:45";
    let lines = lines_of(text, "Arial", Some("en-US"), 0.8, bundled());
    assert!((lines - 3.0).abs() < 1e-6, "{lines} lines");
    let limit = 0.8 + 2.0 * MARGIN;
    let width = measured(text, "Arial", Some("en-US"), &format!("TEXTWIDTH(TheText,{limit})"), bundled());
    // The widest of the lines is `27 08:30-`. It wraps behind its hyphen, so it has no space there, as the same words have at the end of a text.
    let alone = |text: &str| measured(text, "Arial", Some("en-US"), "TEXTWIDTH(TheText)", bundled());
    let widest = alone("27 08:30-");
    let space = alone("27 08:30- ") - widest;
    assert!(space > 0.01, "{space}");
    assert!((width - (widest - space)).abs() < 1e-6, "{width} is not {widest} less {space}");
}

#[test]
fn the_language_of_the_run_decides_the_lines_of_ideographs() {
    let face = || Fonts::new(db_of(&[SynthFont::new("Em").ascii(1000).chars("漢。", 1000)]));
    // Four ideographs of 1/6 inch each: a word of eight letters under a language of the west, and words of one letter under Japanese.
    let room = 4.0 / 6.0 + 1e-3;
    let english = lines_of("漢漢漢漢。漢漢漢", "Em", Some("en-US"), room, face());
    let japanese = lines_of("漢漢漢漢。漢漢漢", "Em", Some("ja-JP"), room, face());
    assert!((english - 2.0).abs() < 1e-6, "{english} lines");
    assert!((japanese - 3.0).abs() < 1e-6, "{japanese} lines");
}

#[test]
fn a_run_of_ideographs_that_no_one_gave_a_language_takes_the_lines_of_its_drawn_text() {
    let face = || Fonts::new(db_of(&[SynthFont::new("Em").ascii(1000).chars("漢。", 1000)]));
    let room = 4.0 / 6.0 + 1e-3;
    // The root style says English and the shape says nothing: the lines end between the ideographs, as on the page.
    let unstated = lines_of("漢漢漢漢。漢漢漢", "Em", None, room, face());
    assert!((unstated - 3.0).abs() < 1e-6, "{unstated} lines");
}

#[test]
fn text_height_counts_the_lines_of_the_vector_of_text_that_no_one_gave_a_language() {
    let text = "ポンプを止め、弁（2個）とSensorを見る。";
    // Every character is as wide as the type: six of 1/6 inch fill a line.
    let face = || Fonts::new(db_of(&[SynthFont::new("Em").ascii(1000).chars("ポンプを止め、弁（）個と見る。", 1000)]));
    let room = 1.0 + 1e-3;
    let unstated = lines_of(text, "Em", None, room, face());
    assert!((unstated - 5.0).abs() < 1e-6, "{unstated} lines");
    let english = lines_of(text, "Em", Some("en-US"), room, face());
    assert!((english - 4.0).abs() < 1e-6, "{english} lines");
}
