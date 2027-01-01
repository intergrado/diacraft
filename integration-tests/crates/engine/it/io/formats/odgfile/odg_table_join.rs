//! **Words typed in a table's cells and then saved**: the window's commands change the words, the save writes them into the file's table, and the file opened again shows the same picture.

use std::sync::Arc;

use diacraft_doc::{MemberMark, SectionKey, Shape, Value as SheetValue};
use diacraft_engine::Session;
use serde_json::json;

use super::odg_table_words::{
    CM, TABLE, cell, drawing, frame, id_anywhere, image, one_table, open_table, paragraph, plain_table, saved_twice, words,
};
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{Dir, content_of, open_bytes_in};

/// How far apart two places of a picture may be and be the same, in inches: a file states hundredths of a millimetre.
pub(super) const SAME: f64 = 0.002;

/// A cell's place (row, column), and its top, left, width and height from the top left corner of its table.
pub(super) type CellBox = ((u32, u32), [f64; 4]);

fn group_of(s: &Session, name: &str) -> Shape {
    let doc = s.document().unwrap();
    let id = id_anywhere(doc, name);
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape));
    shapes.into_iter().find(|shape| shape.id == id).map(|shape| Shape::clone(shape)).expect("the table")
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(SheetValue::number).unwrap_or(0.0)
}

fn place_of(member: &Arc<Shape>) -> Option<(u32, u32)> {
    let Some(MemberMark::Cell(mark)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { return None };
    Some((mark.row, mark.column))
}

/// The `ID` of the cell at `at` (row, column) of the table `name`.
pub(super) fn cell_id(s: &Session, name: &str, at: (u32, u32)) -> u32 {
    let group = group_of(s, name);
    group.children.iter().find(|member| place_of(member) == Some(at)).map(|member| member.id).expect("the cell")
}

pub(super) fn set_text(s: &mut Session, name: &str, at: (u32, u32), text: &str) {
    let id = cell_id(s, name, at);
    run(s, "shape.set_text", json!({ "id": id, "text": text }));
}

/// The height and width of the table `name`, and each of its cells.
pub(super) fn picture(s: &Session, name: &str) -> ([f64; 2], Vec<CellBox>) {
    let group = group_of(s, name);
    let height = number(&group, "Height");
    let mut cells: Vec<CellBox> = group
        .children
        .iter()
        .filter_map(|member| {
            let at = place_of(member)?;
            let left = number(member, "PinX") - number(member, "LocPinX");
            let top = height - (number(member, "PinY") - number(member, "LocPinY") + number(member, "Height"));
            Some((at, [top, left, number(member, "Width"), number(member, "Height")]))
        })
        .collect();
    cells.sort_by_key(|(at, _)| *at);
    ([height, number(&group, "Width")], cells)
}

#[track_caller]
fn same_picture(was: &([f64; 2], Vec<CellBox>), now: &([f64; 2], Vec<CellBox>)) {
    let near = |a: &f64, b: &f64| (a - b).abs() < SAME;
    assert!(was.0.iter().zip(&now.0).all(|(a, b)| near(a, b)), "the table {:?} became {:?}", was.0, now.0);
    assert_eq!(was.1.len(), now.1.len());
    for ((at, a), (other, b)) in was.1.iter().zip(&now.1) {
        assert_eq!(at, other);
        assert!(a.iter().zip(b).all(|(a, b)| near(a, b)), "cell {at:?} {a:?} became {b:?}");
    }
}

/// Saves the drawing into its own file, opens the bytes again and saves with no edit: the same bytes. → the session opened again.
#[track_caller]
fn saved_and_opened(s: &mut Session, dir: &Dir) -> Session {
    let own = s.path().and_then(|path| path.file_name()).and_then(|name| name.to_str()).expect("a file of its own").to_owned();
    let bytes = saved_twice(s, dir, &own);
    let next = format!("of-{own}");
    let mut again = open_bytes_in(dir, &next, &bytes);
    save(&mut again);
    assert!(dir.read(&next) == bytes, "a file opened and saved with no edit changed");
    again
}

/// Whether the words of the cell at `at` are bold.
fn bold(s: &Session, name: &str, at: (u32, u32)) -> bool {
    let group = group_of(s, name);
    let member = group.children.iter().find(|member| place_of(member) == Some(at)).expect("the cell");
    let row = member.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.rows.first());
    let style = row.and_then(|row| row.cells.get("Style")).and_then(|cell| cell.value.as_ref()).and_then(SheetValue::number);
    style.is_some_and(|style| (style as u32) & 1 == 1)
}

#[test]
fn words_that_grow_a_row_are_read_back_as_they_were_drawn() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    let opened = picture(&s, "T");
    set_text(&mut s, "T", (0, 0), "a\nb\nc");
    let grown = picture(&s, "T");
    assert!(grown.0[0] > opened.0[0] + 0.1, "three lines need more than the row has: {grown:?}");
    let again = saved_and_opened(&mut s, &dir);
    same_picture(&grown, &picture(&again, "T"));
    assert_eq!(words(&again, "T"), ["a\nb\nc", "b1", "a2", "b2"]);
}

#[test]
fn a_grown_row_goes_back_in_the_session_that_saved_it() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    let opened = picture(&s, "T");
    set_text(&mut s, "T", (0, 0), "a\nb\nc");
    save(&mut s);
    set_text(&mut s, "T", (0, 0), "a1");
    same_picture(&opened, &picture(&s, "T"));
    let again = saved_and_opened(&mut s, &dir);
    same_picture(&opened, &picture(&again, "T"));
}

#[test]
fn words_taken_out_after_opening_again_leave_no_row_lower_than_the_file_says() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    set_text(&mut s, "T", (0, 0), "a\nb\nc");
    let mut again = saved_and_opened(&mut s, &dir);
    let stated = picture(&again, "T");
    set_text(&mut again, "T", (0, 0), "a1");
    same_picture(&stated, &picture(&again, "T"));
    let third = saved_and_opened(&mut again, &dir);
    same_picture(&stated, &picture(&third, "T"));
    assert_eq!(words(&third, "T"), ["a1", "b1", "a2", "b2"]);
}

#[test]
fn bold_on_a_whole_table_is_saved_and_so_are_its_undo_and_redo() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    let table = id_anywhere(s.document().unwrap(), "T");
    let cells = [(0, 0), (0, 1), (1, 0), (1, 1)];
    for (step, command, wanted) in [("bold", "text.format", true), ("undo", "edit.undo", false), ("redo", "edit.redo", true)] {
        let params = if command == "text.format" { json!({ "ids": [table], "bold": true }) } else { json!({}) };
        run(&mut s, command, params);
        let again = saved_and_opened(&mut s, &dir);
        for at in cells {
            assert_eq!(bold(&again, "T", at), wanted, "{step}: cell {at:?}");
        }
        assert_eq!(words(&again, "T"), ["a1", "b1", "a2", "b2"], "{step}");
    }
}

#[test]
fn a_cell_over_two_rows_that_grows_the_last_is_read_back_as_drawn() {
    let dir = Dir::new();
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let spanned = "<table:table-cell table:style-name=\"cell\" table:number-rows-spanned=\"2\"><text:p>a</text:p></table:table-cell>";
    let row = |cells: &str| format!("<table:table-row table:style-name=\"row1\">{cells}</table:table-row>");
    let rows = [
        row(&format!("{}{}", cell(&paragraph("h1")), cell(&paragraph("h2")))),
        row(&format!("{spanned}{}", cell(&paragraph("b1")))),
        row(&format!("<table:covered-table-cell/>{}", cell(&paragraph("b2")))),
    ];
    let element = format!("{TABLE}{column}{column}{}</table:table>", rows.concat());
    let mut s = open_table(&dir, &drawing(&frame("T", 9.0, "3cm", &element)));
    let opened = picture(&s, "T");
    set_text(&mut s, "T", (1, 0), "a\nb\nc\nd\ne\nf");
    let grown = picture(&s, "T");
    assert!(grown.0[0] > opened.0[0] + 0.1, "six lines need more than two rows have: {grown:?}");
    let again = saved_and_opened(&mut s, &dir);
    same_picture(&grown, &picture(&again, "T"));
}

#[test]
fn words_typed_after_a_resize_are_read_back_as_drawn() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    let group = group_of(&s, "T");
    let (x, y) = (number(&group, "PinX") - number(&group, "LocPinX"), number(&group, "PinY") - number(&group, "LocPinY"));
    let id = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "shape.resize", json!({ "id": id, "x": x, "y": y - 2.0 * CM, "width": number(&group, "Width"), "height": 4.0 * CM }));
    set_text(&mut s, "T", (0, 0), "a\nb\nc\nd\ne\nf");
    let grown = picture(&s, "T");
    assert!(grown.0[0] > 4.0 * CM + 0.1, "six lines need more than the resized row has: {grown:?}");
    let again = saved_and_opened(&mut s, &dir);
    same_picture(&grown, &picture(&again, "T"));
}

#[test]
fn a_replace_over_every_cell_is_saved() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    let done = run(&mut s, "edit.replace", json!({ "what": "a", "with": "zz", "scope": "all" }));
    assert_eq!(done["replaced"].as_u64(), Some(2), "{done}");
    let again = saved_and_opened(&mut s, &dir);
    assert_eq!(words(&again, "T"), ["zz1", "b1", "zz2", "b2"]);
    let content = content_of(&dir.read("t.odg"));
    assert!(!content.contains("<draw:image"), "{content}");
}

/// Saves `s` as the `.odg` `name` and opens it. A table that is written anew takes the words and not the heights of its rows: it is as high as `drawn`, and the rows share that
/// height as the file states them.
#[track_caller]
fn words_and_height_in_an_odg(s: &mut Session, dir: &Dir, name: &str, drawn: &([f64; 2], Vec<CellBox>)) {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path(name) }));
    let shown = picture(&back, "T");
    assert!((shown.0[0] - drawn.0[0]).abs() < SAME, "{name}: {shown:?} is not as high as {drawn:?}");
    assert_eq!(words(&back, "T"), ["a\nb\nc", "b1", "a2", "b2"], "{name}");
}

#[test]
fn a_typed_table_goes_through_the_other_formats() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    set_text(&mut s, "T", (0, 0), "a\nb\nc");
    let grown = picture(&s, "T");
    for (name, out) in [("t.diacraft", "from-diacraft.odg"), ("t.vsdx", "from-vsdx.odg")] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut other = Session::isolated();
        run(&mut other, "file.open", json!({ "path": dir.path(name) }));
        same_picture(&grown, &picture(&other, "T"));
        assert_eq!(words(&other, "T"), ["a\nb\nc", "b1", "a2", "b2"], "{name}");
        words_and_height_in_an_odg(&mut other, &dir, out, &grown);
    }
    // Save As writes no flat drawing from another file, so the same table is typed in as a flat drawing.
    let flat = frame("T", 9.0, "2cm", &plain_table()).replace(&image(), "<draw:image><office:binary-data>VkNMTVRG</office:binary-data></draw:image>");
    let mut s = open_bytes_in(&dir, "flat.fodg", &drawing(&flat).flat_bytes());
    set_text(&mut s, "T", (0, 0), "a\nb\nc");
    same_picture(&grown, &picture(&s, "T"));
    let mut again = saved_and_opened(&mut s, &dir);
    same_picture(&grown, &picture(&again, "T"));
    words_and_height_in_an_odg(&mut again, &dir, "from-flat.odg", &grown);
}
