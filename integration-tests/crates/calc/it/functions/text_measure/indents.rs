//! `TEXTWIDTH` counts the indents: the widest that any line comes to, where it starts, held at the block's edge as it is drawn, the
//! bullet's gap on a first line, its words and `IndRight`; then the right margin and the space for the end. The differences from the same text with no indents are the ones read; the faces are the bundled
//! ones.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::FontDb;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::{TERM, em, parts, pt, shape};
use crate::probe_addr;

const TEXT: &str = "Plateau can be rectangular";

/// The differences that the indents and a bullet make to a text on one line.
const ROWS: [Difference; 12] = [
    ("IndLeft", &[("IndLeft", 0.5)], 0.5),
    ("IndFirst", &[("IndFirst", 0.5)], 0.5),
    ("IndRight", &[("IndRight", 0.5)], 0.5),
    ("IndLeft and a hanging IndFirst", &[("IndLeft", 0.5), ("IndFirst", -0.25)], 0.25),
    ("a bullet", &[("Bullet", 1.0)], 0.5),
    ("a hanging bullet", &[("Bullet", 1.0), ("IndLeft", 0.25), ("IndFirst", -0.25), ("TextPosAfterBullet", 0.0)], 0.25),
    ("a hanging bullet with its gap said", &[("Bullet", 1.0), ("IndLeft", 0.25), ("IndFirst", -0.25), ("TextPosAfterBullet", 0.25)], 0.25),
    ("a hanging bullet and IndRight", &[("Bullet", 1.0), ("IndLeft", 0.25), ("IndFirst", -0.25), ("IndRight", 0.5)], 0.75),
    ("a bullet with a gap of half an inch", &[("Bullet", 1.0), ("TextPosAfterBullet", 0.5)], 0.5),
    ("centred", &[("HorzAlign", 1.0), ("IndLeft", 0.5)], 0.5),
    ("to the right", &[("HorzAlign", 2.0), ("IndRight", 0.5)], 0.5),
    ("a first line left of the block", &[("IndFirst", -0.5)], -4.0 / 72.0),
];

/// A name, the cells of paragraph row 0, and the difference they make in inches.
type Difference = (&'static str, &'static [(&'static str, f64)], f64);

/// `formula` on `shape` in the fonts `fonts`, on a page at 1:1.
fn measured(shape: ShapeBuilder, fonts: Fonts, formula: &str) -> f64 {
    let shape = shape.row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let page = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape);
    let doc = DocBuilder::new().page(1, page).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(fonts), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{formula}: {other:?}"),
    }
}

/// A shape with `text` in `Arial`, whose bundled stand-in draws it, at 12 pt with margins of 4 pt.
fn text_shape(text: &str) -> ShapeBuilder {
    ShapeBuilder::new(1)
        .text_parts(parts(text))
        .row_cell("Character", None, RowKey::Ix(0), "Font", "Arial")
        .row_cell("Character", None, RowKey::Ix(0), "Size", &pt(12.0).to_string())
        .cell("LeftMargin", &pt(4.0).to_string())
        .cell("RightMargin", &pt(4.0).to_string())
}

/// `shape` with the cells `cells` on its paragraph row 0.
fn with_row(shape: ShapeBuilder, cells: &[(&str, f64)]) -> ShapeBuilder {
    cells.iter().fold(shape, |shape, (name, value)| shape.row_cell("Paragraph", None, RowKey::Ix(0), name, &value.to_string()))
}

/// `TEXTWIDTH(TheText)` of `text` with the paragraph cells `cells`.
fn width_of(text: &str, cells: &[(&str, f64)]) -> f64 {
    measured(with_row(text_shape(text), cells), Fonts::new(FontDb::bundled()), "TEXTWIDTH(TheText)")
}

/// Each row's difference from the same text with no indents, across, from the right and down.
#[test]
fn textwidth_counts_the_indents_and_the_gap_of_a_bullet() {
    let plain = width_of(TEXT, &[]);
    for (name, cells, difference) in ROWS {
        let width = width_of(TEXT, cells);
        assert!((width - plain - difference).abs() < 1e-9, "{name}: {width} for {plain}, wanted {difference}");
        let from_the_right: Vec<(&str, f64)> = cells.iter().copied().chain([("Flags", 1.0)]).collect();
        let width = width_of(TEXT, &from_the_right);
        assert!((width - plain - difference).abs() < 1e-9, "{name}, from the right: {width} for {plain}, wanted {difference}");
        let down = with_row(text_shape(TEXT), cells).cell("TextDirection", "1");
        let width = measured(down, Fonts::new(FontDb::bundled()), "TEXTWIDTH(TheText)");
        assert!((width - plain - difference).abs() < 1e-9, "{name}, down: {width} for {plain}, wanted {difference}");
    }
}

/// Each line counts itself: a short word on a line indented far to the right is wider than a long line above it.
#[test]
fn textwidth_counts_each_line_from_where_it_starts() {
    let two = text_shape("")
        .text_parts(vec![
            diacraft_doc::TextPart::Cp(0),
            diacraft_doc::TextPart::Pp(0),
            diacraft_doc::TextPart::Chars("Plateau can be rectangular\n".into()),
            diacraft_doc::TextPart::Pp(1),
            diacraft_doc::TextPart::Chars("Move".into()),
        ])
        .row_cell("Paragraph", None, RowKey::Ix(1), "IndLeft", "2");
    let width = measured(two, Fonts::new(FontDb::bundled()), "TEXTWIDTH(TheText)");
    let short = width_of("Move", &[("IndLeft", 2.0)]);
    assert!(short > width_of(TEXT, &[]), "the word indented 2 inches is the wider one");
    assert!((width - short).abs() < 1e-9, "{width} and {short}");
}

/// A first line indented is wider than a longer line below it.
#[test]
fn textwidth_of_an_indented_first_line_wins_over_a_longer_line() {
    let (first, second) = ("Plateau can be", "Plateau can be ab");
    let text = format!("{first}\u{2028}{second}");
    let width = width_of(&text, &[("IndFirst", 0.5)]);
    let alone = width_of(first, &[]);
    assert!(width_of(second, &[]) > alone && width_of(second, &[]) < alone + 0.5, "the second line is the longer one, by less than the indent");
    assert!((width - alone - 0.5).abs() < 1e-9, "{width} and {alone}");
}

/// With a limit the lines are measured as they break in it, each with its indent.
#[test]
fn textwidth_with_a_limit_counts_the_indents_of_the_lines_it_breaks() {
    let cells = [("IndLeft", 0.5)];
    // `Em`'s letters are 1/6 inch wide at 12 pt: the limit leaves room for one word a line.
    let shape = with_row(shape("aaaa bbbb", 12.0), &cells);
    let width = measured(shape, em(), "TEXTWIDTH(TheText,1.5)");
    let wanted = 8.0 / 72.0 + 0.5 + 4.0 / 6.0 + 1.0 / 6.0 + TERM;
    assert!((width - wanted).abs() < 1e-9, "{width} for {wanted}");
}

/// A text with no indent and no bullet keeps the width it had, to the last bit: the values are what the measure gave before it counted indents.
#[test]
fn textwidth_of_a_text_with_no_indent_keeps_every_bit() {
    let bits = |shape: ShapeBuilder, formula: &str| measured(shape, Fonts::new(FontDb::bundled()), formula).to_bits();
    let got = [
        bits(text_shape(TEXT), "TEXTWIDTH(TheText)"),
        bits(text_shape("Plateau can be\nrectangular or square"), "TEXTWIDTH(TheText)"),
        bits(with_row(text_shape(TEXT), &[("HorzAlign", 1.0)]), "TEXTWIDTH(TheText)"),
        bits(with_row(text_shape(TEXT), &[("HorzAlign", 2.0)]), "TEXTWIDTH(TheText)"),
        bits(text_shape(TEXT).cell("LeftMargin", "-0.05"), "TEXTWIDTH(TheText)"),
        bits(text_shape(TEXT), "TEXTWIDTH(TheText,1)"),
    ];
    let before = [4611965229094285908, 4610518810503963120, 4611965229094285908, 4611965229094285908, 4611727539113952466, 4607204911778156331];
    assert_eq!(got, before);
}
