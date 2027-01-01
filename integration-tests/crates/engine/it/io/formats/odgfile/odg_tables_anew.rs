//! **A table that a save writes anew** (a copy, a paste, one that Undo brings back, one of a `.vsdx` or a `.diacraft` file saved as `.odg`) opens as high as it was shown:
//! the heights of its rows are written when opening would find others.
//!
//! Letters and sizes are those of [`super::odg_tables_opening`]: a cell of one line needs 5.95 mm. Heights are in hundredths of a millimetre of paper.

use diacraft_doc::{MemberMark, Shape, TableMark};
use diacraft_engine::Session;
use diacraft_engine::draw::units_per_inch;
use serde_json::json;

use super::odg_tables_heights::length_after;
use super::odg_tables_opening::{cell, drawing, frame, number, open, spanning};
use crate::run;
use crate::support::odg_build::{Dir, content_of, part_of};

const COVERED: &str = "<table:covered-table-cell/>";

/// What is drawn of one table: the height of each cell in the order of the table, and of the table.
type Drawn = (Vec<i64>, i64);

/// What a file says of one table: the height each row states, and the height of its frame.
type Said = (Vec<i64>, i64);

/// The table (that of V23): one column of 4 cm, rows of 1, 1 and 2 cm with a letter each.
fn letters() -> Vec<u8> {
    drawing(&frame(1, 4, &[("r1", cell(1)), ("r1", cell(1)), ("r2", cell(1))], 40))
}

/// The table: two columns of 2 cm, three rows of 1 cm, a cell of six lines over two rows from the row `first`.
fn merged(first: usize) -> Vec<u8> {
    let cells = |row: usize| match row {
        row if row == first => format!("{}{}", spanning(6, 2), cell(1)),
        row if row == first + 1 => format!("{COVERED}{}", cell(1)),
        _ => format!("{}{}", cell(1), cell(1)),
    };
    let rows: Vec<(&str, String)> = (0..3).map(|row| ("r1", cells(row))).collect();
    drawing(&frame(2, 2, &rows, 40))
}

/// The groups that are tables, on the page at `at`.
fn tables_of(s: &Session, at: usize) -> Vec<Shape> {
    let page = s.document().unwrap().pages.get(at).unwrap();
    let is_table = |shape: &Shape| shape.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some();
    page.shapes.walk().map(|(shape, _)| shape).filter(|shape| is_table(shape)).map(|shape| Shape::clone(shape)).collect()
}

fn hundredths(s: &Session, at: usize, units: f64) -> i64 {
    let doc = s.document().unwrap();
    let per_inch = units_per_inch(doc, doc.pages.get(at).unwrap().id);
    #[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
    let mm = (units / per_inch * 2540.0).round() as i64;
    mm
}

/// Every table of the first page, the lowest first: the drawing moves a copy, so its height says which one it is.
fn drawn(s: &Session) -> Vec<Drawn> {
    let mut out: Vec<Drawn> = tables_of(s, 0)
        .iter()
        .map(|group| {
            let cells = group
                .children
                .iter()
                .filter(|member| matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_))))
                .map(|member| hundredths(s, 0, number(member, "Height")))
                .collect();
            (cells, hundredths(s, 0, number(group, "Height")))
        })
        .collect();
    out.sort_by_key(|(cells, high)| (*high, cells.clone()));
    out
}

/// What the file states of each table, the lowest first.
fn said(file: &[u8]) -> Vec<Said> {
    let content = content_of(file);
    let parts = format!("{content}{}", part_of(file, "styles.xml"));
    let style_of = |name: &str| parts.split(&format!("style:name=\"{name}\"")).nth(1).and_then(|rest| rest.split("</style:style>").next());
    let quoted = |text: &str, mark: &str| text.split(mark).nth(1).and_then(|rest| rest.split('"').next()).map(str::to_owned);
    let mut out: Vec<Said> = content
        .split("<draw:frame")
        .skip(1)
        .filter_map(|rest| rest.split("</draw:frame>").next())
        .filter(|frame| frame.contains("<table:table "))
        .map(|frame| {
            let rows = frame
                .split("<table:table-row")
                .skip(1)
                .map(|row| {
                    let name = quoted(row.split('>').next().unwrap(), "table:style-name=\"").expect("a row style");
                    length_after(style_of(&name).expect("the style"), "style:row-height=\"")
                })
                .collect();
            (rows, length_after(frame, "svg:height=\""))
        })
        .collect();
    out.sort_by_key(|(rows, high)| (*high, rows.clone()));
    out
}

/// Gives the table `id` the height `mm`.
fn lower(s: &mut Session, id: u32, mm: f64) {
    run(s, "shape.size", json!({ "ids": [id], "height": mm / 25.4 }));
}

/// Saves as `name`, checks that the file opens with every table as it is drawn and that a second save writes the same bytes, and gives what the file says.
#[track_caller]
fn saved_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<Said> {
    let before = drawn(s);
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read(name);
    let again = open(&Dir::new(), &bytes);
    assert_eq!(drawn(&again), before, "the file opens with other heights");
    run(s, "file.save", json!({}));
    assert_eq!(dir.read(name), bytes, "a second save wrote other bytes");
    said(&bytes)
}

/// The table that `shape.duplicate` of the table `T` makes.
fn duplicate(s: &mut Session) -> u32 {
    let table = tables_of(s, 0)[0].id;
    let copy = run(s, "shape.duplicate", json!({ "ids": [table] }));
    u32::try_from(copy["ids"][0].as_u64().expect("the copy's ID")).unwrap()
}

#[test]
fn a_copy_that_is_made_lower_opens_as_high_as_it_was_shown() {
    for (height, rows_said, high) in [(25.0, [1000, 1000, 2000], 2500), (20.0, [595, 595, 810], 2000), (15.0, [1000, 1000, 2000], 1785)] {
        let dir = Dir::new();
        let mut s = open(&dir, &letters());
        let copy = duplicate(&mut s);
        lower(&mut s, copy, height);
        let said = saved_as(&mut s, &dir, "t.odg");
        assert_eq!(said, [(rows_said.to_vec(), high), (vec![1000, 1000, 2000], 4000)], "height {height}");
    }
}

#[test]
fn a_pasted_copy_that_is_made_lower_opens_as_high_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    let table = tables_of(&s, 0)[0].id;
    lower(&mut s, table, 20.0);
    run(&mut s, "edit.copy", json!({ "ids": [table] }));
    run(&mut s, "edit.paste", json!({}));
    assert_eq!(saved_as(&mut s, &dir, "t.odg"), [(vec![595, 595, 810], 2000), (vec![595, 595, 810], 2000)]);
}

#[test]
fn a_lower_table_that_undo_brings_back_opens_as_high_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    let table = tables_of(&s, 0)[0].id;
    lower(&mut s, table, 20.0);
    run(&mut s, "shape.delete", json!({ "ids": [table] }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(saved_as(&mut s, &dir, "t.odg"), [(vec![595, 595, 810], 2000)]);
}

#[test]
fn a_lower_table_of_a_diacraft_or_vsdx_file_is_saved_as_high_as_it_is_shown() {
    for name in ["t.diacraft", "t.vsdx"] {
        let dir = Dir::new();
        let mut s = open(&dir, &letters());
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut s = crate::blank_session();
        run(&mut s, "file.open", json!({ "path": dir.path(name) }));
        let table = tables_of(&s, 0)[0].id;
        lower(&mut s, table, 20.0);
        assert_eq!(saved_as(&mut s, &dir, "back.odg"), [(vec![595, 595, 810], 2000)], "{name}");
    }
}

/// A cell over two rows, on a copy.
#[test]
fn a_lower_copy_with_a_merged_cell_opens_as_it_was_shown() {
    for (first, rows_said, high) in [(1, [595, 595, 1970], 3160), (0, [595, 1970, 595], 3160)] {
        let dir = Dir::new();
        let mut s = open(&dir, &merged(first));
        let copy = duplicate(&mut s);
        lower(&mut s, copy, 30.0);
        let said = saved_as(&mut s, &dir, "t.odg");
        assert_eq!(said[0], (rows_said.to_vec(), high), "the cell from row {first}");
        assert_eq!(said[1], (vec![1000, 1000, 1000], 4000));
    }
}

/// A page with a drawing scale. The rows are lengths on paper, and the frame's height is a length of the drawing, which another scale leaves as it is.
#[test]
fn a_copy_on_a_page_that_gets_a_drawing_scale_opens_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    duplicate(&mut s);
    run(&mut s, "page.scale", json!({ "preset": "metric_1_2" }));
    assert_eq!(saved_as(&mut s, &dir, "t.odg"), [(vec![595, 595, 810], 4000), (vec![595, 595, 810], 4000)]);
}
