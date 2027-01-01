//! What a refresh leaves alone is settled by **the formula in force**. A row that holds a value of its own with `F="Inh"` takes its formula from further up, which is the
//! form in which files hold a field of a master. The rules for a field on a background page, for a save that gives a page another name and for a field that tells the time
//! hold for such a row as for a row with the formula itself.
//!
//! The drawings are built here: a master with a `Field` section, and instances whose rows hold a value and `F="Inh"`. Each instance holds words of its own or shows the
//! master's.

use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{check_session, page_names, run};

/// 2026-01-01 00:00 UTC.
const NEW_YEAR: i64 = 1_767_225_600;

/// A `Field` row: the attributes of its `Value` cell, its number format and its type.
fn row(ix: u32, value: &str, format: &str, kind: u32) -> String {
    format!(r#"<Row IX="{ix}"><Cell N="Value" {value}/><Cell N="Format" V="{format}" U="STR"/><Cell N="Type" V="{kind}"/></Row>"#)
}

/// A master with the field rows `rows` and the words `words`.
fn master(rows: &str, words: &str) -> MasterSpec {
    let sheet = format!(
        r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Section N="Field">{rows}</Section><Text>{words}</Text>"#
    );
    MasterSpec::new(2, "Fields").shapes(&shape_with(5, r#" Type="Shape""#, &sheet))
}

/// An instance of the master with the field rows `rows` of its own, and its own words if it has any.
fn instance(id: u32, rows: &str, words: Option<&str>) -> String {
    let text = words.map(|words| format!("<Text>{words}</Text>")).unwrap_or_default();
    let cells = format!(r#"<Cell N="PinX" V="{id}"/><Cell N="PinY" V="5"/><Section N="Field">{rows}</Section>{text}"#);
    shape_with(id, r#" Type="Shape" Master="2""#, &cells)
}

/// The drawing `bytes`, opened from `fields.vsdx`.
fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("fields.vsdx", bytes) }));
    s
}

/// What the fields of the shape `id` of `page` show.
fn shows(s: &Session, page: u32, id: u32) -> Vec<String> {
    shown_text_view(doc(s), page, id).expect("the shape").fields.iter().map(|field| field.text.clone()).collect()
}

/// A page number and a page name on a background page, which a foreground page uses. Instance 1 has its own words and instance 2 shows the master's.
fn on_a_background() -> Vec<u8> {
    let rows = row(0, r#"V="7" F="PAGENUMBER()""#, "@", 0) + &row(1, r#"V="Front" U="STR" F="PAGENAME()""#, "@", 0);
    let held = row(0, r#"V="7" F="Inh""#, "@", 0) + &row(1, r#"V="Front" U="STR" F="Inh""#, "@", 0);
    let own = r#"My <fld IX="0">7</fld> <fld IX="1">Front</fld>"#;
    let shapes = instance(1, &held, Some(own)) + &instance(2, &held, None);
    VsdxBuilder::new()
        .master(master(&rows, r#"Page <fld IX="0">7</fld> of <fld IX="1">Front</fld>"#))
        .page(PageSpec::new(1, "Front").attrs(r#" BackPage="2""#))
        .page(PageSpec::new(2, "Behind").attrs(r#" Background="1""#).shapes(&shapes))
        .build()
}

#[test]
fn a_page_number_and_a_page_name_on_a_background_page_keep_their_text_through_a_move() {
    let dir = Dir::new();
    let mut s = opened(&dir, &on_a_background());
    run(&mut s, "shape.move", json!({ "ids": [1, 2], "page": 2, "dx": 0.1, "dy": 0.0 }));
    check_session(&s).unwrap();
    for id in [1, 2] {
        assert_eq!(shows(&s, 2, id), ["7", "Front"], "shape {id}");
    }
}

#[test]
fn a_page_number_and_a_page_name_on_a_background_page_keep_their_text_through_a_new_width() {
    let dir = Dir::new();
    let mut s = opened(&dir, &on_a_background());
    for id in [1, 2] {
        run(&mut s, "sheet.set_cell", json!({ "page": 2, "id": id, "cell": "Width", "formula": "3 in" }));
    }
    check_session(&s).unwrap();
    for id in [1, 2] {
        assert_eq!(shows(&s, 2, id), ["7", "Front"], "shape {id}");
    }
}

#[test]
fn a_save_that_gives_a_page_another_name_works_out_the_field_that_shows_it() {
    let rows = row(0, r#"V="page1" U="STR" F="PAGENAME()""#, "@", 0);
    let held = row(0, r#"V="page1" U="STR" F="Inh""#, "@", 0);
    // A shape with no master, whose page number was saved as 9.
    let number = shape_with(
        3,
        r#" Type="Shape""#,
        &format!(
            r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Section N="Field">{}</Section><Text><fld IX="0">9</fld></Text>"#,
            row(0, r#"V="9" F="PAGENUMBER()""#, "@", 0)
        ),
    );
    let shapes = instance(1, &held, Some(r#"My <fld IX="0">page1</fld>"#)) + &instance(2, &held, None) + &number;
    let bytes = VsdxBuilder::new().master(master(&rows, r#"On <fld IX="0">page1</fld>"#)).page(PageSpec::new(1, "page1").shapes(&shapes)).build();
    let dir = Dir::new();
    let mut s = opened(&dir, &bytes);
    run(&mut s, "file.save_as", json!({ "path": dir.path("copy.diacraft") }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path("copy.diacraft") }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("back.vsdx") }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("back.vsdx") }));
    // A drawing written from the model has the page names the reference application keeps, so `page1` is `Page-1` in the file. Only in the file: a `.diacraft` drawing is
    // not made the model that its VSDX file reads as, so it keeps the name and the texts it has.
    for (what, s, name) in [("the drawing after the save", &s, "page1"), ("the file", &back, "Page-1")] {
        assert_eq!(page_names(s), [name], "{what}");
        for id in [1, 2] {
            assert_eq!(shows(s, 1, id), [name], "{what}, shape {id}");
        }
        assert_eq!(shows(s, 1, 3), ["9"], "{what}: the page number keeps its text");
    }
}

#[test]
fn a_date_that_shows_a_time_of_its_own_keeps_it_on_a_copy() {
    let rows = row(0, r#"V="2000-01-01T00:00:00" U="DATE" F="NOW()""#, "{&lt;202&gt;}", 5);
    let held = row(0, r#"V="2001-02-03T00:00:00" U="DATE" F="Inh""#, "{&lt;202&gt;}", 5);
    let own = r#"My <fld IX="0">February 3, 2001</fld>"#;
    let shapes = instance(1, &held, Some(own)) + &instance(2, &held, None);
    let bytes =
        VsdxBuilder::new().master(master(&rows, r#"Made <fld IX="0">January 1, 2000</fld>"#)).page(PageSpec::new(1, "P").shapes(&shapes)).build();
    let dir = Dir::new();
    let mut s = opened(&dir, &bytes);
    s.pin_clock(Some(NEW_YEAR));
    s.pin_zone(None);
    let made = run(&mut s, "shape.duplicate", json!({ "ids": [1, 2] }));
    check_session(&s).unwrap();
    let copies: Vec<u32> = made["ids"].as_array().expect("ids").iter().filter_map(|id| id.as_u64().and_then(|id| u32::try_from(id).ok())).collect();
    assert_eq!(copies.len(), 2, "{made}");
    for id in [1, 2].into_iter().chain(copies) {
        assert_eq!(shows(&s, 1, id), ["February 3, 2001"], "shape {id}");
    }
}

#[test]
fn a_value_with_no_formula_is_a_constant_and_does_not_take_the_masters() {
    let rows = row(0, r#"V="7" F="PAGENUMBER()""#, "@", 0);
    let held = row(0, r#"V="fixed" U="STR""#, "@", 0);
    let shapes = instance(1, &held, Some(r#"<fld IX="0">old</fld>"#));
    let bytes = VsdxBuilder::new()
        .master(master(&rows, r#"<fld IX="0">7</fld>"#))
        .page(PageSpec::new(1, "Front").attrs(r#" BackPage="2""#))
        .page(PageSpec::new(2, "Behind").attrs(r#" Background="1""#).shapes(&shapes))
        .build();
    let dir = Dir::new();
    let mut s = opened(&dir, &bytes);
    run(&mut s, "shape.move", json!({ "ids": [1], "page": 2, "dx": 0.1, "dy": 0.0 }));
    check_session(&s).unwrap();
    // A constant reads no page: it is worked out on a background page too, to the value the row holds.
    assert_eq!(shows(&s, 2, 1), ["fixed"]);
}
