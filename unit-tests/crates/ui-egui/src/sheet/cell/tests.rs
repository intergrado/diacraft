use diacraft_engine::sheetview::{CellValue, CellView, FromView, Origin};

use super::*;

/// A cell as the engine reads it, with the fields the texts depend on.
fn cell(formula: &str, shown: &str, value: CellValue) -> CellView {
    CellView {
        name: "Width".to_owned(),
        col: None,
        reference: Some("Width".to_owned()),
        formula: formula.to_owned(),
        formula_u: None,
        value,
        unit: Some("IN"),
        shown: shown.to_owned(),
        error: None,
        origin: Origin::Local,
        from: None,
        guarded: false,
        parsed: true,
        worked_out: true,
        truncated: false,
    }
}

#[test]
fn a_number_is_read_with_its_unit_and_an_exponent_only_when_digits_follow_it() {
    assert_eq!(number_and_unit("2.5 in"), Some((2.5, "in".to_owned())));
    assert_eq!(number_and_unit("  -0.25 MM "), Some((-0.25, "mm".to_owned())));
    assert_eq!(number_and_unit("25%"), Some((25.0, "%".to_owned())));
    assert_eq!(number_and_unit("1e3"), Some((1000.0, String::new())));
    assert_eq!(number_and_unit("2 ea"), Some((2.0, "ea".to_owned())), "the e of a unit is no exponent");
    assert_eq!(number_and_unit("3.0000 deg"), Some((3.0, "deg".to_owned())));
    assert_eq!(number_and_unit("Width*0.5"), None);
    assert_eq!(number_and_unit(".5"), Some((0.5, String::new())));
    assert_eq!(number_and_unit("."), None);
    assert_eq!(number_and_unit("-"), None);
    assert_eq!(number_and_unit(""), None);
    assert_eq!(number_and_unit("1e999"), None, "a number that is not finite is none");
}

#[test]
fn a_value_that_reads_as_its_formula_is_left_out_by_number_and_not_by_text() {
    let plain = cell("2.5 in", "2.5000 in", CellValue::Number(2.5));
    assert!(reads_alike(&plain), "`2.5 in` and `2.5000 in` are one number");
    assert_eq!(texts(&plain, true, true), Texts { formula: "2.5 in", value: "" });
    let worked = cell("Width*0.5", "1.2500 in", CellValue::Number(1.25));
    assert!(!reads_alike(&worked), "a formula that is no plain value is shown with its value");
    assert_eq!(texts(&worked, true, true), Texts { formula: "Width*0.5", value: "1.2500 in" });
    // Another unit is another value.
    assert!(!reads_alike(&cell("2.5 mm", "2.5000 in", CellValue::Number(2.5))));
    // A number that differs in the fifth decimal is the same to four.
    assert!(reads_alike(&cell("0.6667", "0.6667", CellValue::Number(0.666_666))));
    assert!(!reads_alike(&cell("0.6", "0.6667", CellValue::Number(0.666_666))));
    // A text in quotation marks reads as the text.
    assert!(reads_alike(&cell("\"say \"\"hi\"\"\"", "say \"hi\"", CellValue::Text("say \"hi\"".to_owned()))));
    assert!(!reads_alike(&cell("\"a\"&\"b\"", "ab", CellValue::Text("ab".to_owned()))));
    assert!(reads_alike(&cell("TRUE", "TRUE", CellValue::Bool(true))));
    assert!(!reads_alike(&cell("#FF0000", "RGB(255, 0, 0)", CellValue::Text("#FF0000".to_owned()))), "the colour's words tell more than its hex");
}

#[test]
fn the_toggles_choose_the_texts_and_an_error_or_an_unread_formula_is_never_left_out() {
    let plain = cell("2.5 in", "2.5000 in", CellValue::Number(2.5));
    assert_eq!(texts(&plain, true, false), Texts { formula: "2.5 in", value: "" }, "Formulas alone");
    assert_eq!(texts(&plain, false, true), Texts { formula: "", value: "2.5000 in" }, "Values alone: four decimals, zeros kept");
    let mut broken = cell("1/0", "#DIV/0!", CellValue::None);
    broken.error = Some("#DIV/0!".to_owned());
    assert_eq!(texts(&broken, true, true), Texts { formula: "1/0", value: "#DIV/0!" });
    let mut same = cell("#REF!", "#REF!", CellValue::None);
    same.error = Some("#REF!".to_owned());
    assert!(!reads_alike(&same), "an error is shown as the value it is");
    let mut unread = cell("1 +* 2", "not read", CellValue::Number(3.0));
    unread.parsed = false;
    assert_eq!(texts(&unread, true, true), Texts { formula: "1 +* 2", value: "not read" });
    let mut unknown = cell("FOO(2)", "2.0000 in?", CellValue::Number(2.0));
    unknown.worked_out = false;
    assert_eq!(texts(&unknown, true, true).value, "2.0000 in?");
}

#[test]
fn each_ink_is_a_token_and_a_cell_is_inked_by_where_it_comes_from() {
    let t = Tokens::light();
    assert_eq!(ink_of(Origin::Local).colour(&t), t.sheet_local);
    assert_eq!(ink_of(Origin::Inherited).colour(&t), t.text);
    assert_eq!(ink_of(Origin::Default).colour(&t), t.sheet_default);
    assert_eq!(Ink::Error.colour(&t), t.sheet_error);
    assert_eq!(Ink::Dim.colour(&t), t.text_dim);
    let words: Vec<&str> = [Ink::Text, Ink::Local, Ink::Default, Ink::Error, Ink::Dim].iter().map(|i| i.word()).collect();
    assert_eq!(words, ["text", "local", "default", "error", "dim"]);
}

#[test]
fn a_cell_says_where_it_comes_from_and_what_its_error_means() {
    let mut c = cell("2 in", "2.0000 in", CellValue::Number(2.0));
    assert_eq!(where_from(&c), "Own: the sheet holds this cell");
    c.origin = Origin::Inherited;
    c.from = Some(FromView { kind: "master", id: 3, name: Some("Process".to_owned()), shape: Some(1), family: None });
    assert_eq!(where_from(&c), "From the master Process (ID 3)");
    c.from = Some(FromView { kind: "style", id: 0, name: Some("Normal".to_owned()), shape: None, family: Some("line") });
    assert_eq!(where_from(&c), "From the style Normal");
    c.origin = Origin::Default;
    c.from = None;
    assert_eq!(where_from(&c), "Default: not in the drawing");
    assert_eq!(error_meaning("#DIV/0!"), Some("Division by zero"));
    assert_eq!(error_meaning("#REF!"), Some("The referenced cell does not exist"));
    assert_eq!(error_meaning("#SOMETHING!"), None);
    c.error = Some("#DIV/0!".to_owned());
    c.shown = "#DIV/0!".to_owned();
    let tip = tooltip(&c);
    assert!(tip.contains("#DIV/0!: Division by zero") && tip.contains("Default: not in the drawing"), "{tip}");
    c.parsed = false;
    assert!(tooltip(&c).contains("could not be read"), "an unread formula says so, with the value saved with it");
    c.parsed = true;
    c.worked_out = false;
    assert!(tooltip(&c).contains("cannot work this function out yet"));
}

#[test]
fn a_cells_name_for_assistive_technology_says_its_place_its_texts_and_its_origin() {
    let c = cell("2 in", "2.0000 in", CellValue::Number(2.0));
    assert_eq!(accessible_name("Shape Transform", &c), "Shape Transform, Width: formula 2 in, value 2.0000 in, own");
    let mut inherited = c.clone();
    inherited.origin = Origin::Inherited;
    inherited.reference = None;
    assert_eq!(accessible_name("Shape Transform", &inherited), "Shape Transform, Width: formula 2 in, value 2.0000 in, inherited");
}
