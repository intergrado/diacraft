use diacraft_doc::Cell;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// A shape with a row of a pair and the text `parts`, whose field 0 is worked out by `formula` in the format `format`.
fn shape(id: u32, parts: Vec<TextPart>, formula: &str, format: &str) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .row_cell("User", None, RowKey::name("DiaCraftTwin"), "Value", "9/9")
        .row_formula("Field", None, RowKey::Ix(0), "Value", formula, "0")
        .row_cell("Field", None, RowKey::Ix(0), "Format", format)
        .text_parts(parts)
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(text.into())
}

fn field(text: &str) -> TextPart {
    TextPart::Fld { ix: 0, text: text.into() }
}

fn drawing(shape: ShapeBuilder) -> Document {
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

/// The texts of the shapes that are edited between the two drawings.
fn texts(before: &Document, now: &Document) -> Vec<String> {
    edited(before, &Worked::new(now)).into_iter().map(|edited| edited.text).collect()
}

#[test]
fn other_characters_are_an_edit_and_another_run_or_a_shared_text_is_none() {
    let of = |parts: Vec<TextPart>| drawing(shape(1, parts, "NOW()", "@"));
    let before = of(vec![chars("Go to"), chars(" 7")]);
    assert_eq!(texts(&before, &before.clone()), Vec::<String>::new());
    assert_eq!(texts(&before, &of(vec![TextPart::Cp(1), chars("Go"), TextPart::Cp(2), chars(" to 7")])), Vec::<String>::new());
    assert_eq!(texts(&before, &of(vec![chars("Go to 8")])), ["Go to 8"]);
    assert_eq!(texts(&before, &of(Vec::new())), [""]);
}

#[test]
fn a_field_put_in_or_taken_out_is_an_edit() {
    let of = |parts: Vec<TextPart>| drawing(shape(1, parts, "NOW()", "@"));
    let (without, with) = (of(vec![chars("Go ")]), of(vec![chars("Go "), field("7")]));
    assert_eq!(texts(&without, &with), ["Go 7"]);
    assert_eq!(texts(&with, &without), ["Go "]);
}

#[test]
fn a_field_that_changes_alone_is_no_edit_and_one_that_reads_a_cell_is_one() {
    let of = |formula: &str, shown: &str| drawing(shape(1, vec![chars("On "), field(shown)], formula, "@"));
    for formula in ["NOW()", "PAGENAME()", "PAGECOUNT()", "\"a\"&PAGENUMBER()"] {
        assert_eq!(texts(&of(formula, "1"), &of(formula, "2")), Vec::<String>::new(), "{formula}");
    }
    for formula in ["Prop.Cost", "Width*2", "IF(PAGENUMBER()=1,User.A,0)", "Sheet.5!Width"] {
        assert_eq!(texts(&of(formula, "1"), &of(formula, "2")), ["On 2"], "{formula}");
    }
}

#[test]
fn a_field_whose_formula_or_format_was_changed_is_an_edit() {
    let of = |formula: &str, format: &str, shown: &str| drawing(shape(1, vec![field(shown)], formula, format));
    let before = of("NOW()", "a", "1");
    assert_eq!(texts(&before, &of("PAGENUMBER()", "a", "2")), ["2"]);
    assert_eq!(texts(&before, &of("NOW()", "b", "2")), ["2"]);
    assert_eq!(texts(&before, &of("NOW()", "a", "2")), Vec::<String>::new());
}

#[test]
fn a_shape_with_no_row_of_a_pair_or_that_the_step_made_is_not_asked_about() {
    let with = |id: u32, text: &str| shape(id, vec![chars(text)], "NOW()", "@");
    let bare = |text: &str| drawing(ShapeBuilder::new(1).text(text));
    assert_eq!(texts(&bare("a"), &bare("b")), Vec::<String>::new());
    assert_eq!(texts(&drawing(with(1, "a")), &drawing(with(2, "b"))), Vec::<String>::new());
}

#[test]
fn the_shapes_are_listed_by_page_and_then_by_id_with_the_members_of_groups() {
    let with = |id: u32, text: &str| shape(id, vec![chars(text)], "NOW()", "@");
    let of = |text: &str| {
        let group = ShapeBuilder::new(9).group().child(with(2, text));
        DocBuilder::new().page(5, PageBuilder::new().shape(with(3, text)).shape(group)).page(1, PageBuilder::new().shape(with(4, text))).build()
    };
    let keys: Vec<_> = edited(&of("a"), &Worked::new(&of("b"))).iter().map(Edited::key).collect();
    assert_eq!(keys, [(5, 2), (5, 3), (1, 4)]);
}

/// A shape that shows its master's text shows another one when a cell the text's field reads is written, and its own text is none before and after.
#[test]
fn a_masters_text_whose_field_reads_a_written_cell_is_an_edit() {
    let labelled = || ShapeBuilder::new(5).row_formula("Field", None, RowKey::Ix(0), "Value", "Width", "1").text_parts(vec![chars("W "), field("1")]);
    let of = |width: &str| {
        let shape = ShapeBuilder::new(1)
            .master(1)
            .row_cell("User", None, RowKey::name("DiaCraftTwin"), "Value", "9/9")
            .cell("Width", width)
            .set(CellAddr::in_row("Field", None, RowKey::Ix(0), "Value"), Cell::constant(Value::from_text(width)));
        DocBuilder::new().master(1, MasterBuilder::new().shape(labelled())).page(1, PageBuilder::new().shape(shape)).build()
    };
    assert_eq!(texts(&of("1"), &of("1")), Vec::<String>::new());
    assert_eq!(texts(&of("1"), &of("2")).len(), 1);
}
