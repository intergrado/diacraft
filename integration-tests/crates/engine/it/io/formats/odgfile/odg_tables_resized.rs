//! **A table of an `.odg` that gets a new size** is laid out as opening lays out the file that a save writes for it: the columns are laid against the new width, each row is at
//! least as high as its words need in them, the rows give what they can to the ones that need it, and the table grows when none has any to give. Its border lines reach past the corners by the same
//! distance as before. So the drawing after the new size is the drawing that the saved file opens as, to 0.01 mm.

use diacraft_doc::{Document, MemberMark, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_corners, units_per_inch};
use serde_json::{Value, json};

use super::odg_tables_opening::{cell, cell_heights, drawing, drawing_with, frame, number, open, set_text, shape_named, spanning};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, rect};

const COVERED: &str = "<table:covered-table-cell/>";

/// Row styles of 7 mm and of 3 cm, beside those of the drawings of this area.
const MORE_ROWS: &str = "<style:style style:name=\"seven\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"0.7cm\"/></style:style>\
<style:style style:name=\"three\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"3cm\"/></style:style>";

/// Everything that is drawn of the table `T`, in hundredths of a millimetre of paper.
#[derive(Debug)]
pub(super) struct Layout {
    /// The corners of the table on the page, and the width and height of its frame.
    pub(super) frame: Vec<i64>,
    /// Each cell: left, top, width and height, from the top left corner of the table.
    pub(super) cells: Vec<i64>,
    /// Each point of the lines: left and top, from the same corner.
    pub(super) lines: Vec<i64>,
}

pub(super) fn layout_of(s: &Session) -> Layout {
    let doc = s.document().expect("a drawing");
    let page = doc.pages.get(0).expect("a page").id;
    let group = shape_named(s, "T");
    let per_inch = units_per_inch(doc, page);
    #[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
    let mm = |units: f64| (units / per_inch * 2540.0).round() as i64;
    let corners = shape_corners(doc, page, group.id).expect("the corners");
    let mut frame: Vec<i64> = corners.iter().flat_map(|corner| [mm(corner.0), mm(corner.1)]).collect();
    frame.extend([mm(number(&group, "Width")), mm(number(&group, "Height"))]);
    let height = number(&group, "Height");
    let (mut cells, mut lines) = (Vec::new(), Vec::new());
    for member in group.children.iter() {
        let left = number(member, "PinX") - number(member, "LocPinX");
        let bottom = number(member, "PinY") - number(member, "LocPinY");
        let (w, h) = (number(member, "Width"), number(member, "Height"));
        match member.ext.get().and_then(|data| MemberMark::of(&data.odf)) {
            Some(MemberMark::Cell(_)) => cells.extend([mm(left), mm(height - bottom - h), mm(w), mm(h)]),
            _ => {
                for (x, y) in points(member) {
                    lines.extend([mm(left + x * w), mm(height - bottom - y * h)]);
                }
            }
        }
    }
    Layout { frame, cells, lines }
}

/// The points of the geometry of `member`, as shares of its box.
fn points(member: &Shape) -> Vec<(f64, f64)> {
    let value = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).expect("a coordinate");
    let rows = member.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").flat_map(|section| section.rows.iter());
    rows.map(|row| (value(row, "X"), value(row, "Y"))).collect()
}

/// Fails when a number of `drawn` is more than 0.01 mm from the one of `opened`.
#[track_caller]
fn assert_close(what: &str, drawn: &[i64], opened: &[i64]) {
    assert_eq!(drawn.len(), opened.len(), "{what}");
    let apart: Vec<(usize, i64, i64)> =
        drawn.iter().zip(opened).enumerate().filter(|(_, (a, b))| (*a - *b).abs() > 1).map(|(at, (a, b))| (at, *a, *b)).collect();
    assert!(apart.is_empty(), "{what} differ (place, drawn, opened): {apart:?}");
}

#[track_caller]
fn assert_same_layout(drawn: &Layout, opened: &Layout) {
    assert_close("cells", &drawn.cells, &opened.cells);
    assert_close("frame", &drawn.frame, &opened.frame);
    assert_close("lines", &drawn.lines, &opened.lines);
}

/// Saves, and checks that the file opens with the drawing that is shown, and that a second save writes the same bytes.
#[track_caller]
pub(super) fn saved_and_opens_the_same(s: &mut Session, dir: &Dir) {
    let drawn = layout_of(s);
    run(s, "file.save", json!({}));
    let bytes = dir.read("t.odg");
    let again = open(&Dir::new(), &bytes);
    assert_same_layout(&drawn, &layout_of(&again));
    run(s, "file.save", json!({}));
    assert_eq!(dir.read("t.odg"), bytes, "a second save wrote other bytes");
}

/// Gives the shapes `name` a new size, in inches.
fn resize_named(s: &mut Session, name: &str, size: Value) {
    let id = shape_named(s, name).id;
    let mut params = size;
    params["ids"] = json!([id]);
    run(s, "shape.size", params);
}

pub(super) fn resize(s: &mut Session, size: Value) {
    resize_named(s, "T", size);
}

/// The width and height of the table, in inches.
fn size_of(s: &Session) -> (f64, f64) {
    let table = shape_named(s, "T");
    (number(&table, "Width"), number(&table, "Height"))
}

/// The drawing of the frame `frame` whose columns are `co1` of `width` cm and whose rows are `ro1` of 1 cm, in the automatic styles of the content, with the cell style `ce1` of a 2 pt line.
fn stated(width: &str, rows: usize, columns: usize, words: &[&str], height: &str) -> Vec<u8> {
    let mut built = Drawing::new().common(
        "<style:style style:name=\"ce1\" style:family=\"table-cell\"><style:paragraph-properties fo:border=\"2pt solid #000000\"/></style:style>",
    );
    built.auto.push_str(&format!(
        "<style:style style:name=\"co1\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{width}cm\"/></style:style>\
         <style:style style:name=\"ro1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>"
    ));
    let cell = |word: &str| format!("<table:table-cell table:style-name=\"ce1\"><text:p>{word}</text:p></table:table-cell>");
    let mut words = words.iter();
    let table_rows: String = (0..rows)
        .map(|_| {
            let cells: String = (0..columns).map(|_| cell(words.next().expect("a word for each cell"))).collect();
            format!("<table:table-row table:style-name=\"ro1\">{cells}</table:table-row>")
        })
        .collect();
    let width: f64 = width.parse().expect("a number");
    #[expect(clippy::cast_precision_loss, reason = "a few columns")]
    let across = width * columns as f64;
    let shape = format!(
        "<draw:frame draw:layer=\"layout\" draw:name=\"T\" svg:width=\"{across}cm\" svg:height=\"{height}cm\" svg:x=\"3cm\" svg:y=\"3cm\">\
         <table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column table:style-name=\"co1\" table:number-columns-repeated=\"{columns}\"/>{table_rows}</table:table></draw:frame>"
    );
    built.page(&format!("{}{shape}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"))).bytes()
}

/// Two rows of three columns of 5 cm, with words that need more lines in a narrower table.
fn worded() -> Vec<u8> {
    let words = [
        "alpha bravo charlie delta",
        "echo foxtrot golf hotel",
        "india juliett kilo lima",
        "mike november oscar papa",
        "quebec romeo sierra tango",
        "uniform victor whiskey",
    ];
    stated("5", 2, 3, &words, "2")
}

/// Three rows of one column of 4 cm, with a 2 pt line.
fn lined() -> Vec<u8> {
    stated("4", 3, 1, &["ab", "ab", "ab"], "3")
}

#[test]
fn a_narrower_table_takes_the_rows_that_its_words_need() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    let before = cell_heights(&s);
    resize(&mut s, json!({ "width": 2.4 }));
    assert!(cell_heights(&s).iter().zip(&before).all(|(now, was)| now > was), "{before:?} {:?}", cell_heights(&s));
    saved_and_opens_the_same(&mut s, &dir);
}

#[test]
fn a_wider_table_keeps_the_ends_of_its_lines() {
    let dir = Dir::new();
    let mut s = open(&dir, &lined());
    resize(&mut s, json!({ "width": 6.0 }));
    saved_and_opens_the_same(&mut s, &dir);
}

#[test]
fn every_kind_of_new_size_is_the_size_that_opens_again() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    let (width, height) = size_of(&s);
    let sizes = [
        json!({ "width": width * 0.6 }),
        json!({ "height": height * 3.0 }),
        json!({ "height": height * 0.5 }),
        json!({ "width": width * 1.5 }),
        json!({ "width": width * 0.5, "height": height * 2.0 }),
        json!({ "width": width * 1.3, "height": height * 0.3 }),
        json!({ "width": width * 0.15, "height": height * 0.1 }),
        json!({ "width": width, "height": height }),
    ];
    for size in sizes {
        resize(&mut s, size);
        saved_and_opens_the_same(&mut s, &dir);
    }
}

#[test]
fn a_new_size_after_another_without_a_save_between_opens_again() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    resize(&mut s, json!({ "width": 2.4 }));
    resize(&mut s, json!({ "width": 4.0, "height": 1.0 }));
    saved_and_opens_the_same(&mut s, &dir);
}

#[test]
fn words_changed_before_and_after_a_new_size_open_again() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    set_text(&mut s, 1, "one\ntwo\nthree\nfour");
    resize(&mut s, json!({ "width": 2.4, "height": 2.0 }));
    saved_and_opens_the_same(&mut s, &dir);
    set_text(&mut s, 3, "one\ntwo\nthree\nfour\nfive\nsix");
    saved_and_opens_the_same(&mut s, &dir);
    set_text(&mut s, 3, "x");
    saved_and_opens_the_same(&mut s, &dir);
}

#[test]
fn a_new_size_after_a_save_that_wrote_the_rows_opens_again() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    set_text(&mut s, 0, "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight");
    saved_and_opens_the_same(&mut s, &dir);
    resize(&mut s, json!({ "height": 9.0 }));
    saved_and_opens_the_same(&mut s, &dir);
    resize(&mut s, json!({ "height": 3.0 }));
    saved_and_opens_the_same(&mut s, &dir);
    resize(&mut s, json!({ "width": 3.0 }));
    saved_and_opens_the_same(&mut s, &dir);
}

/// Two columns and three rows of 1 cm, the first cell of the row `first` over two rows.
fn merged(first: usize) -> Vec<u8> {
    let tall = |row: usize| {
        if row == first {
            format!("{}{}", spanning(6, 2), cell(1))
        } else if row == first + 1 {
            format!("{COVERED}{}", cell(1))
        } else {
            format!("{}{}", cell(1), cell(1))
        }
    };
    let rows: Vec<(&str, String)> = (0..3).map(|row| ("r1", tall(row))).collect();
    drawing(&frame(2, 2, &rows, 40))
}

#[test]
fn a_table_with_merged_cells_takes_a_new_size_as_opening_would() {
    for first in [0, 1] {
        let dir = Dir::new();
        let mut s = open(&dir, &merged(first));
        for size in [json!({ "width": 1.0 }), json!({ "height": 3.0 }), json!({ "width": 4.0, "height": 0.5 })] {
            resize(&mut s, size);
            saved_and_opens_the_same(&mut s, &dir);
        }
    }
}

#[test]
fn a_table_in_a_group_that_is_resized_is_laid_out() {
    let dir = Dir::new();
    let words = ["alpha bravo charlie delta", "echo foxtrot golf hotel"];
    let rows: Vec<(&str, String)> = words.iter().map(|_| ("r1", format!("{}{}", cell(2), cell(1)))).collect();
    let inner = format!("<draw:g draw:name=\"G\">{}{}</draw:g>", rect("B", (2.0, 7.0, 4.0, 1.0), "b"), frame(2, 4, &rows, 20));
    let mut s = open(&dir, &drawing(&inner));
    let group = shape_named(&s, "G");
    let (width, height) = (number(&group, "Width"), number(&group, "Height"));
    for size in [json!({ "width": width * 0.4 }), json!({ "height": height * 2.0 }), json!({ "width": width, "height": height * 0.5 })] {
        resize_named(&mut s, "G", size);
        saved_and_opens_the_same(&mut s, &dir);
    }
}

#[test]
fn a_turned_table_is_laid_out_about_its_top_left_corner() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    let id = shape_named(&s, "T").id;
    run(&mut s, "shape.rotate", json!({ "ids": [id], "angle": 30.0 }));
    resize(&mut s, json!({ "width": 2.4 }));
    saved_and_opens_the_same(&mut s, &dir);
    resize(&mut s, json!({ "height": 4.0 }));
    saved_and_opens_the_same(&mut s, &dir);
}

#[test]
fn a_table_on_a_page_with_a_drawing_scale_is_laid_out() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    run(&mut s, "page.scale", json!({ "preset": "metric_1_10" }));
    let (width, height) = size_of(&s);
    let per_inch = units_per_inch(s.document().expect("a drawing"), s.document().expect("a drawing").pages.get(0).expect("a page").id);
    resize(&mut s, json!({ "width": width / per_inch * 0.4, "height": height / per_inch * 1.5 }));
    saved_and_opens_the_same(&mut s, &dir);
}

#[test]
fn a_new_size_is_one_step_that_undo_and_redo_take() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    let start: Document = s.document().expect("a drawing").clone();
    let steps = s.history().expect("a history").undo_len();
    resize(&mut s, json!({ "width": 2.4 }));
    let resized = s.document().expect("a drawing").clone();
    assert_eq!(s.history().expect("a history").undo_len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), Some(&start));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(s.document(), Some(&resized));
}

#[test]
fn the_same_size_and_a_move_change_nothing_of_the_table() {
    let dir = Dir::new();
    let mut s = open(&dir, &worded());
    let (width, height) = size_of(&s);
    let drawn = layout_of(&s);
    let id = shape_named(&s, "T").id;
    s.execute("shape.size", &json!({ "ids": [id], "width": width, "height": height })).ok();
    assert_same_layout(&drawn, &layout_of(&s));
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": -1.0 }));
    let moved = layout_of(&s);
    assert_eq!((&moved.cells, &moved.lines), (&drawn.cells, &drawn.lines));
}

/// One column of 4 cm with a letter in each row of the styles `rows`, in a frame of `height` mm.
fn lettered(rows: &[&str], height: u32) -> Vec<u8> {
    let rows: Vec<(&str, String)> = rows.iter().map(|&style| (style, cell(1))).collect();
    drawing_with(MORE_ROWS, &frame(1, 4, &rows, height))
}

/// Gives the table the height `mm`.
fn made_high(s: &mut Session, mm: f64) {
    resize(s, json!({ "height": mm / 25.4 }));
}

#[test]
fn a_table_is_not_lower_than_asked_when_one_row_meets_its_least() {
    let dir = Dir::new();
    let mut s = open(&dir, &lettered(&["seven", "three", "three"], 67));
    made_high(&mut s, 55.0);
    let rows = cell_heights(&s);
    assert_eq!((rows[0], rows.iter().sum::<i64>()), (595, 5500), "{rows:?}");
    saved_and_opens_the_same(&mut s, &dir);
}

/// Columns of 1 cm and 10 cm, with paddings of 1 mm: the narrow one is at its least, 3 mm, once the table is 32.9 mm wide, since a share is cut towards 0.
#[test]
fn a_table_gets_no_narrower_than_its_narrowest_column_allows() {
    let widths = "<style:style style:name=\"w1\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"1cm\"/></style:style>\
<style:style style:name=\"w10\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"10cm\"/></style:style>";
    let table = format!(
        "<draw:frame draw:layer=\"layout\" draw:name=\"T\" svg:width=\"11cm\" svg:height=\"1cm\" svg:x=\"2cm\" svg:y=\"9cm\">\
         <table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column table:style-name=\"w1\"/><table:table-column table:style-name=\"w10\"/>\
         <table:table-row table:style-name=\"r1\">{}{}</table:table-row></table:table></draw:frame>",
        cell(1),
        cell(1)
    );
    let dir = Dir::new();
    let mut s = open(&dir, &drawing_with(widths, &table));
    let (left, top) = {
        let layout = layout_of(&s);
        (layout.frame[6], layout.frame[7])
    };
    resize(&mut s, json!({ "width": 32.0 / 25.4 }));
    let layout = layout_of(&s);
    assert_eq!((layout.cells[2], layout.cells[6], layout.frame[8]), (300, 2990, 3290));
    // `shape.size` keeps the pin, so the box of 32 mm begins 39 mm further right; what the columns need more stands at its right.
    assert!(
        (layout.frame[6] - left - 3900).abs() <= 1 && (layout.frame[7] - top).abs() <= 1,
        "the top left corner of the box asked for moved: {:?}",
        layout.frame
    );
    saved_and_opens_the_same(&mut s, &dir);
}

/// Rows that words made higher are the rows a save would write: a new size starts from them.
#[test]
fn rows_that_words_made_higher_start_a_new_size_as_drawn() {
    let dir = Dir::new();
    let mut s = open(&dir, &lettered(&["r1", "r1", "r1"], 30));
    set_text(&mut s, 0, "a\nb\nc");
    let grown = cell_heights(&s);
    assert_eq!(grown, [1383, 1000, 1000]);
    made_high(&mut s, 67.66);
    let doubled = cell_heights(&s);
    assert_eq!(doubled.iter().sum::<i64>(), 6766);
    assert!((doubled[0] - 2 * grown[0]).abs() <= 2 && (doubled[1] - 2 * grown[1]).abs() <= 2, "{doubled:?}");
    saved_and_opens_the_same(&mut s, &dir);
}

/// A connector glued to the table goes with its new edge, and opens again as it is drawn.
#[test]
fn a_connector_glued_to_the_table_follows_its_new_size() {
    let dir = Dir::new();
    let mut s = open(&dir, &lettered(&["r1", "r1"], 20));
    let other = shape_named(&s, "A").id;
    let table = shape_named(&s, "T").id;
    let line = run(&mut s, "connector.add", json!({ "from": { "id": other }, "to": { "id": table } }))["id"].as_u64().expect("the connector");
    let ends = |s: &Session| {
        let page = s.document().expect("a drawing").pages.get(0).expect("a page");
        let shape = page.shapes.walk().map(|(shape, _)| shape).find(|shape| u64::from(shape.id) == line).expect("the connector");
        (number(shape, "EndX"), number(shape, "EndY"))
    };
    let glued = ends(&s);
    resize(&mut s, json!({ "width": 3.0, "height": 2.0 }));
    assert_ne!(ends(&s), glued, "the connector stayed at the old edge");
    saved_and_opens_the_same(&mut s, &dir);
}

/// Another drawing scale gives a table another size on paper: it is laid out as the saved file opens, in the step of the change.
#[test]
fn another_drawing_scale_lays_a_table_out_as_its_saved_file_opens() {
    for bytes in [worded(), lined()] {
        let dir = Dir::new();
        let mut s = open(&dir, &bytes);
        let first = layout_of(&s);
        run(&mut s, "page.scale", json!({ "preset": "metric_1_10" }));
        let scaled = layout_of(&s);
        assert_ne!(scaled.cells, first.cells);
        saved_and_opens_the_same(&mut s, &dir);
        run(&mut s, "edit.undo", json!({}));
        assert_same_layout(&first, &layout_of(&s));
        run(&mut s, "edit.redo", json!({}));
        assert_same_layout(&scaled, &layout_of(&s));
        saved_and_opens_the_same(&mut s, &dir);
        run(&mut s, "page.scale", json!({ "preset": "none" }));
        saved_and_opens_the_same(&mut s, &dir);
    }
}
