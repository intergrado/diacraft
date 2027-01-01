//! `TEXTHEIGHT` of lines whose characters have several sizes: every character of a line counts, the blanks at its end, its break and the mark at the end
//! of the text too. `TEXTWIDTH` of the same texts: the blanks at the end of a line count, and its break or the mark as one space of its own size.
//!
//! Each text stands in a box 3 inches wide with no margins, at 12 points and a `SpLine` of -1.2 but for what a row says, in a face with the widths of Arial's letters.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef, TextPart};
use diacraft_fonts::synth::SynthFont;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use crate::functions::text_measure::{TERM, db_of, pt};
use crate::probe_addr;

/// The widths of the letters that the texts use, in 2,048ths of the size.
const WIDTHS: [(&str, u16); 8] =
    [("abdeghnopquL", 1139), ("ckrsvxyz", 1024), ("ft :/\u{a0}", 569), ("ijl", 455), ("m", 1706), ("w", 1479), ("T", 1251), ("-", 682)];

/// Points that two measures may be apart: the texts were read to a hundredth of a point.
const NEAR: f64 = 0.02;

/// Two words that have no room beside each other.
const A25: &str = "aaaaaaaaaaaaaaaaaaaaaaaaa";
const B25: &str = "bbbbbbbbbbbbbbbbbbbbbbbbb";

/// The texts whose lines the letters alone measure wrongly. The line feed at the end of each is the mark at the end of the text.
const COUNTED: [Case; 18] = [
    // The break of a line, a paragraph's or a soft one.
    Case { runs: &[("one", 12.0), ("\n", 24.0), ("\ntwo\n", 12.0)], paragraph: &[], height: 57.6, width: 26.69 },
    Case { runs: &[("one", 12.0), ("\n", 24.0), ("\n", 12.0)], paragraph: &[], height: 43.2, width: 26.69 },
    Case { runs: &[("one", 12.0), ("\u{2028}", 24.0), ("two\n", 12.0)], paragraph: &[], height: 43.2, width: 26.69 },
    Case { runs: &[("one", 8.0), ("\n", 24.0), ("two\n", 8.0)], paragraph: &[], height: 38.4, width: 20.02 },
    Case { runs: &[("one", 8.0), ("\n", 12.0), ("two\n", 8.0)], paragraph: &[], height: 24.0, width: 16.68 },
    Case { runs: &[("one", 12.0), ("\n", 24.0), ("two\n", 12.0)], paragraph: &[("SpLine", -2.0)], height: 72.0, width: 26.69 },
    // An empty line has the size of its own break.
    Case { runs: &[("one\u{2028}", 12.0), ("\u{2028}", 24.0), ("two\n", 12.0)], paragraph: &[], height: 57.6, width: 23.36 },
    // The blanks at the end of a line, and those at which it wraps.
    Case { runs: &[("one", 12.0), (" ", 24.0), ("\ntwo\n", 12.0)], paragraph: &[], height: 43.2, width: 30.03 },
    Case { runs: &[("one", 12.0), (" ", 24.0), ("\u{2028}two\n", 12.0)], paragraph: &[], height: 43.2, width: 30.03 },
    Case { runs: &[("one", 12.0), (" ", 24.0), ("\n", 12.0)], paragraph: &[], height: 28.8, width: 30.03 },
    Case { runs: &[(A25, 12.0), (" ", 24.0), (B25, 12.0), ("\n", 12.0)], paragraph: &[], height: 43.2, width: 173.52 },
    Case { runs: &[(A25, 12.0), (" ", 24.0), ("  ", 12.0), (B25, 12.0), ("\n", 12.0)], paragraph: &[], height: 43.2, width: 180.19 },
    // The mark at the end of the text.
    Case { runs: &[("one two", 8.0), ("\n", 12.0)], paragraph: &[], height: 14.4, width: 31.36 },
    Case { runs: &[("one two", 12.0), ("\n", 24.0)], paragraph: &[], height: 28.8, width: 48.7 },
    Case { runs: &[("one\ntwo", 8.0), ("\n", 12.0)], paragraph: &[], height: 24.0, width: 15.79 },
    Case { runs: &[("one\u{2028}two", 8.0), ("\n", 12.0)], paragraph: &[], height: 24.0, width: 15.79 },
    Case { runs: &[("one two", 12.0), ("\n", 24.0)], paragraph: &[("SpLine", 0.0)], height: 24.0, width: 48.7 },
    Case { runs: &[("one", 12.0), ("\n", 24.0), ("\n", 24.0)], paragraph: &[], height: 57.6, width: 26.69 },
];

/// The texts that the letters alone measure well.
const AGREED: [Case; 14] = [
    Case { runs: &[("one\n", 12.0)], paragraph: &[], height: 14.4, width: 23.36 },
    Case { runs: &[("one\n\ntwo\n", 12.0)], paragraph: &[], height: 43.2, width: 23.36 },
    Case { runs: &[("one\n", 12.0), ("\n", 24.0), ("two\n", 12.0)], paragraph: &[], height: 57.6, width: 23.36 },
    Case { runs: &[("one ", 12.0), ("two", 24.0), ("\n", 12.0)], paragraph: &[], height: 28.8, width: 64.04 },
    Case { runs: &[("one two\n", 8.0)], paragraph: &[], height: 9.6, width: 30.25 },
    // A mark that is smaller than the letters makes no line lower.
    Case { runs: &[("one", 24.0), ("\n", 12.0)], paragraph: &[], height: 28.8, width: 43.38 },
    // No size counts where the line spacing is a distance.
    Case { runs: &[("one", 12.0), ("\n", 24.0), ("two\n", 12.0)], paragraph: &[("SpLine", 30.0 / 72.0)], height: 60.0, width: 26.69 },
    Case { runs: &[("one\ntwo\n", 12.0)], paragraph: &[("SpBefore", 6.0 / 72.0), ("SpAfter", 12.0 / 72.0)], height: 46.8, width: 23.36 },
    // No line feed at the end: the mark has the size of the last character.
    Case { runs: &[("one ", 12.0), ("two", 8.0)], paragraph: &[], height: 14.4, width: 38.03 },
    // The blanks at the end of a line are part of its width, and a line of blanks has them all.
    Case { runs: &[("one     \n", 12.0)], paragraph: &[], height: 14.4, width: 40.03 },
    Case { runs: &[(" \n", 12.0)], paragraph: &[], height: 14.4, width: 6.67 },
    Case { runs: &[("\n\n", 12.0)], paragraph: &[], height: 28.8, width: 3.34 },
    // A line that wraps inside a word or after a hyphen has nothing behind its letters.
    Case { runs: &[("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n", 12.0)], paragraph: &[], height: 28.8, width: 213.56 },
    Case { runs: &[("aaaaaaaaaaaaaaaaaaaaa-bbbbbbbbbbbbbbbbbbbbbbb-cccccccccccccccccc\n", 12.0)], paragraph: &[], height: 43.2, width: 157.5 },
];

/// A text: its runs, each with its size in points, the `Paragraph` cells that are not the usual ones, its height and its width in points.
struct Case {
    runs: &'static [(&'static str, f64)],
    paragraph: &'static [(&'static str, f64)],
    height: f64,
    width: f64,
}

fn letters() -> Fonts {
    let mut face = SynthFont::new("Letters");
    face.units_per_em = 2048;
    for (chars, advance) in WIDTHS {
        for ch in chars.chars() {
            face = face.advance(ch, advance);
        }
    }
    Fonts::new(db_of(&[face]))
}

/// The box with the text of `case`, a `Character` row for each run.
fn boxed(case: &Case) -> ShapeBuilder {
    let mut parts = Vec::new();
    let mut shape = ShapeBuilder::new(1).cell("Width", "3");
    for (ix, (words, size)) in (0u32..).zip(case.runs) {
        parts.extend([TextPart::Cp(ix), TextPart::Chars(Arc::from(*words))]);
        shape = shape.row_cell("Character", None, RowKey::Ix(ix), "Font", "Letters").row_cell(
            "Character",
            None,
            RowKey::Ix(ix),
            "Size",
            &pt(*size).to_string(),
        );
    }
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        shape = shape.cell(margin, "0");
    }
    shape = shape.row_cell("Paragraph", None, RowKey::Ix(0), "SpLine", "-1.2");
    for (name, value) in case.paragraph {
        shape = shape.row_cell("Paragraph", None, RowKey::Ix(0), name, &value.to_string());
    }
    shape.text_parts(parts)
}

/// `formula` on the box of `case`, in points.
fn points(case: &Case, formula: &str, fonts: &Fonts) -> f64 {
    let shape = boxed(case).row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let doc = DocBuilder::new().page(1, PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape)).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(fonts.clone()), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => (q.stored - TERM) * 72.0,
        other => panic!("{:?}: {formula}: {other:?}", case.runs),
    }
}

/// The texts of `cases` that `formula` does not measure as `want` says, each with what it gives.
fn wrong(cases: &[Case], formula: &str, want: impl Fn(&Case) -> f64) -> Vec<String> {
    let fonts = letters();
    let told = cases.iter().map(|case| (case, want(case)));
    told.filter_map(|(case, want)| {
        let got = points(case, formula, &fonts);
        ((got - want).abs() > NEAR).then(|| format!("{:?} {:?}: {got:.2}, and not {want}", case.runs, case.paragraph))
    })
    .collect()
}

#[test]
fn the_blanks_the_break_and_the_mark_of_a_line_count_in_its_height() {
    let wrong = wrong(&COUNTED, "TEXTHEIGHT(TheText,3 in)", |case| case.height);
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), COUNTED.len(), wrong.join("\n"));
}

#[test]
fn a_line_whose_largest_character_is_a_letter_is_as_high_as_before() {
    let wrong = wrong(&AGREED, "TEXTHEIGHT(TheText,3 in)", |case| case.height);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_line_is_as_wide_as_its_characters_its_last_blanks_and_its_break_as_a_space() {
    for cases in [&COUNTED[..], &AGREED[..]] {
        let wrong = wrong(cases, "TEXTWIDTH(TheText,3 in)", |case| case.width);
        assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
    }
}
