//! Typing in the cells of a table of an OpenDocument drawing: a double click or a click on the selected table chooses the cell, Tab goes to the next, and typing with no cell chosen changes
//! nothing.

use diacraft_engine::Session;
use diacraft_engine::draw::table_cells;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use serde_json::json;

use super::editing::{at, click_at, edit_window_on, key, type_text};
use crate::support::{Rest, TempDir, Window, button, move_to, run_command};

/// A flat drawing whose page holds a table of 3 columns of 3 cm and 2 rows of 1 cm, the first cell of the first row over two columns, at (6, 12) cm from the top left corner of an A4 page.
pub(crate) fn drawing() -> String {
    let cell = |word: &str| format!("<table:table-cell table:style-name=\"cell\"><text:p>{word}</text:p></table:table-cell>");
    let span = "<table:table-cell table:style-name=\"cell\" table:number-columns-spanned=\"2\"><text:p>m</text:p></table:table-cell><table:covered-table-cell/>";
    let row = |cells: String| format!("<table:table-row table:style-name=\"row1\">{cells}</table:table-row>");
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let table = format!(
        "<table:table>{column}{column}{column}{}{}</table:table>",
        row(format!("{span}{}", cell("c"))),
        row(format!("{}{}{}", cell("d"), cell("e"), cell("f"))),
    );
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" \
         xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" \
         xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" office:version=\"1.3\" \
         office:mimetype=\"application/vnd.oasis.opendocument.graphics\"><office:automatic-styles>\
         <style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\"/></style:page-layout>\
         <style:style style:name=\"col3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style>\
         <style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>\
         <style:style style:name=\"cell\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\"/><style:text-properties fo:font-size=\"10pt\"/></style:style>\
         </office:automatic-styles><office:master-styles><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles><office:body><office:drawing>\
         <draw:page draw:name=\"page1\" draw:master-page-name=\"Default\"><draw:frame draw:name=\"T\" svg:x=\"6cm\" svg:y=\"12cm\" svg:width=\"9cm\" svg:height=\"2cm\">{table}</draw:frame></draw:page>\
         </office:drawing></office:body></office:document>"
    )
}

/// The drawing with a second table `U` like the first, 4 cm lower on the page.
fn drawing_of_two() -> String {
    let one = drawing();
    let start = one.find("<draw:frame").expect("the frame");
    let end = one.find("</draw:frame>").expect("its end") + "</draw:frame>".len();
    let second = one[start..end].replace("draw:name=\"T\"", "draw:name=\"U\"").replace("svg:y=\"12cm\"", "svg:y=\"16cm\"");
    format!("{}{second}{}", &one[..end], &one[end..])
}

/// The window on the drawing, and the `ID` of its table and of its cells in the order Tab goes: `m`, `c`, `d`, `e`, `f`.
pub(crate) fn open() -> (Window, u32, Vec<u32>, TempDir) {
    open_on(&drawing())
}

/// The window on `markup`, and what [`open`] says of its first table.
pub(crate) fn open_on(markup: &str) -> (Window, u32, Vec<u32>, TempDir) {
    let (session, dir) = opened(markup);
    let w = edit_window_on(session, [1200.0, 800.0]);
    let (table, cells) = table_of(&w);
    (w, table, cells, dir)
}

/// The session that holds `markup`, and the directory the file lies in.
pub(crate) fn opened(markup: &str) -> (Session, TempDir) {
    let dir = TempDir::new("table-cells");
    let path = dir.path().join("t.fodg");
    std::fs::write(&path, markup).unwrap();
    let mut session = Session::new();
    session.execute("file.open", &json!({ "path": path })).unwrap();
    (session, dir)
}

/// The `ID` of the first table of the window's first page and of its cells in the order Tab goes.
pub(crate) fn table_of(w: &Window) -> (u32, Vec<u32>) {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let table = page.shapes.iter().next().expect("the table").id;
    let cells = table_cells(doc, page.id, table);
    assert_eq!(cells.len(), 5);
    (table, cells)
}

/// The middle of the place (`row`, `column`), counted from 0, in inches from the bottom left corner of the page.
pub(crate) fn place(row: u32, column: u32) -> (f64, f64) {
    ((6.0 + 3.0 * f64::from(column) + 1.5) / 2.54, (29.7 - 12.0 - (f64::from(row) + 0.5)) / 2.54)
}

/// Two presses at once on a point of the page: a double click.
pub(crate) fn double_click(w: &mut Window, (x, y): (f64, f64)) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for _ in 0..2 {
        button(w, pos, true);
        button(w, pos, false);
    }
    w.rest();
}

fn click(w: &mut Window, (x, y): (f64, f64)) {
    click_at(w, x, y);
}

pub(crate) fn words_of(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.walk().map(|(shape, _)| shape).find(|shape| shape.id == id).expect("the shape");
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let diacraft_engine::doc::TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
}

fn all_words(w: &Window, cells: &[u32]) -> Vec<String> {
    cells.iter().map(|id| words_of(w, *id)).collect()
}

#[test]
fn a_double_click_in_a_table_opens_the_cell_under_the_pointer() {
    let (mut w, table, cells, _dir) = open();
    double_click(&mut w, place(1, 2));
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]));
    assert_eq!(w.state().edited_text(), Some("f"));
    assert!(w.query_all_by_label("Table, row 2, column 3").next().is_some(), "the box and the status bar name the cell");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), None);
    assert_eq!(w.state().selection(), [table], "Escape ends the typing and leaves the table selected");
}

#[test]
fn after_one_cell_is_closed_a_double_click_opens_another() {
    let (mut w, table, cells, _dir) = open();
    double_click(&mut w, place(1, 0));
    assert_eq!(w.state().edited_text_shape(), Some(cells[2]));
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().selection(), [] as [u32; 0]);
    for _ in 0..60 {
        w.step();
    }
    double_click(&mut w, place(1, 2));
    assert_eq!(w.state().selection(), [table]);
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]), "{:?}", w.state().notice());
}

#[test]
fn after_a_cell_of_one_table_a_double_click_opens_a_cell_of_another() {
    let (mut w, table, cells, _dir) = open_on(&drawing_of_two());
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let other = page.shapes.iter().nth(1).expect("the second table").id;
    let other_cells = table_cells(doc, page.id, other);
    // A place of the second table: 4 cm below the same place of the first.
    let lower = |(x, y): (f64, f64)| (x, y - 4.0 / 2.54);
    double_click(&mut w, place(1, 0));
    assert_eq!(w.state().edited_text_shape(), Some(cells[2]));
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);
    for _ in 0..60 {
        w.step();
    }
    double_click(&mut w, lower(place(1, 2)));
    assert_eq!(w.state().selection(), [other]);
    assert_eq!(w.state().edited_text_shape(), Some(other_cells[4]), "{:?}", w.state().notice());
    // From the open box straight to a cell of the first table.
    for _ in 0..60 {
        w.step();
    }
    double_click(&mut w, place(1, 1));
    assert_eq!(w.state().selection(), [table]);
    assert_eq!(w.state().edited_text_shape(), Some(cells[3]), "{:?}", w.state().notice());
}

#[test]
fn a_click_on_the_selected_table_and_typing_types_in_the_cell_under_it() {
    let (mut w, _, cells, _dir) = open();
    click(&mut w, place(0, 0));
    click(&mut w, place(1, 1));
    type_text(&mut w, "z");
    assert_eq!(w.state().edited_text_shape(), Some(cells[3]), "the cell under the second click");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(all_words(&w, &cells), ["m", "c", "d", "z", "f"]);
}

#[test]
fn typing_on_a_selected_table_with_no_cell_chosen_changes_nothing() {
    let (mut w, table, cells, _dir) = open();
    let before = all_words(&w, &cells);
    click(&mut w, place(0, 0));
    assert_eq!(w.state().selection(), [table]);
    type_text(&mut w, "z");
    assert_eq!(w.state().edited_text_shape(), None);
    assert_eq!(w.state().notice(), Some("Click a cell to type in it."));
    assert_eq!(all_words(&w, &cells), before);
    assert!(!w.state().session().is_dirty());
}

#[test]
fn tab_passes_covered_places_goes_back_with_shift_and_stays_on_the_last_cell() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(0, 0));
    assert_eq!(w.state().edited_text_shape(), Some(cells[0]));
    type_text(&mut w, "n");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(cells[1]), "the covered place is passed");
    assert_eq!(words_of(&w, cells[0]), "n", "the words are kept");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(cells[2]));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(w.state().edited_text_shape(), Some(cells[1]));
    for _ in 0..3 {
        key(&mut w, Key::Tab, Modifiers::NONE);
    }
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]));
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]), "the last cell stays open");
    assert_eq!(w.state().notice(), Some("This is the last cell. DiaCraft does not add rows yet."));
    type_text(&mut w, "q");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(all_words(&w, &cells), ["n", "c", "d", "e", "q"]);
}

#[test]
fn find_shows_a_match_in_a_cell_and_typing_then_goes_to_that_cell() {
    let (mut w, table, cells, _dir) = open();
    run_command(&mut w, "window.find", json!({ "what": "e", "action": "next" }));
    assert_eq!(w.state().selection(), [table], "a table is picked as one shape");
    let line = w.state().window_state()["find"]["line"].as_str().unwrap_or_default().to_owned();
    assert!(line.contains("the cell in row 2, column 2"), "{line}");
    let why = w.state().command_enabled("format.shape").expect_err("a table keeps its fills and lines");
    assert!(why.contains("keeps its own fills and lines"), "{why}");
    run_command(&mut w, "window.find", json!({ "close": true }));
    type_text(&mut w, "z");
    assert_eq!(w.state().edited_text_shape(), Some(cells[3]));
}

#[test]
fn a_command_greyed_for_a_selected_table_gives_the_reason_that_fits_it() {
    let (mut w, table, _, _dir) = open();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2.0, "y": 2.0 }));
    let shape = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().expect("the shape dropped").id;
    w.state_mut().select(&[table, shape]);
    w.rest();
    for (command, words) in [
        ("arrange.add_to_group", "Shapes cannot be added to a table. Group the table with them instead."),
        ("window.behavior", "A table of an OpenDocument drawing keeps its own behavior. Ungroup it to change it."),
        ("format.shape", "A table of an OpenDocument drawing keeps its own fills and lines. Ungroup it to change them."),
    ] {
        assert_eq!(w.state().command_enabled(command).expect_err(command), words, "{command}");
    }
}

#[test]
fn rotate_text_change_shape_and_convert_to_group_say_why_a_table_refuses_them() {
    let (mut w, table, _, _dir) = open();
    w.state_mut().select(&[table]);
    w.rest();
    for (command, words) in [
        ("format.rotateText", "The words of a table turn only with the whole table. Ungroup it to turn them on their own."),
        ("arrange.changeShape", "A new shape would replace the cells of a table and their words. Ungroup it to change one cell."),
        ("arrange.convert_to_group", "A table is a group already. Ungroup it to get its cells as shapes."),
    ] {
        assert_eq!(w.state().command_enabled(command).expect_err(command), words, "{command}");
    }
}

#[test]
fn a_locked_table_opens_no_box() {
    let (mut w, table, _, _dir) = open();
    run_command(&mut w, "sheet.set_cell", json!({ "id": table, "cell": "LockTextEdit", "formula": "1" }));
    double_click(&mut w, place(1, 0));
    assert_eq!(w.state().edited_text_shape(), None);
    assert!(w.state().notice().is_some_and(|notice| notice.contains("locked")), "{:?}", w.state().notice());
}
