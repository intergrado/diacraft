//! The lines of a draw.io table: the line below its title, and the lines between its rows and between its columns (S-R59
//!). draw.io draws them for the table itself, so they are a second `Geometry` section of the table with the table's own line.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx};

/// The style of a row, which keeps no side of its own.
const ROW: &str = "shape=tableRow;horizontal=0;startSize=0;swimlaneHead=0;swimlaneBody=0;fillColor=none;collapsible=0;top=0;left=0;bottom=0;right=0;";

/// The style of a cell, which keeps no side of its own.
const CELL: &str = "shape=partialRectangle;connectable=0;fillColor=none;top=0;left=0;bottom=0;right=0;";

const TITLE: &[Piece] = &[((0.0, 30.0), (180.0, 30.0))];
const ROWS: &[Piece] = &[((0.0, 60.0), (180.0, 60.0)), ((0.0, 90.0), (180.0, 90.0))];
const COLUMNS: &[Piece] = &[((60.0, 30.0), (60.0, 120.0)), ((120.0, 30.0), (120.0, 120.0))];

/// A piece of a line in px from the table's top left corner, from its end nearest the top.
type Piece = ((f64, f64), (f64, f64));

/// The keys changed on the table, and the lines that are left.
type Case = (&'static str, &'static [&'static [Piece]]);

/// A cell of `size` px at `x` in `row`, with `keys` more on its style, `inside` in its geometry and the attributes `more` on the cell.
fn cell(id: &str, row: &str, x: u32, (w, h): (u32, u32), keys: &str, inside: &str, more: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{CELL}{keys}\" vertex=\"1\" parent=\"{row}\"{more}><mxGeometry x=\"{x}\" width=\"{w}\" height=\"{h}\" \
         as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

/// The table: 180 by 150 px with a title of `title` px and three rows of 30 px, each of three cells; `second` gives the widths of the second row's cells. With `merged`, the
/// first cell takes two rows and two columns and hides the three it covers.
fn v104(keys: &str, title: u32, second: [u32; 3], merged: bool) -> String {
    let style = format!("shape=table;startSize={title};container=1;collapsible=0;childLayout=tableLayout;{keys}");
    let mut cells = vtx("t", "1", &style, 40.0, 40.0, 180.0, 150.0);
    for r in 0..3u32 {
        let row = format!("r{r}");
        cells.push_str(&vtx(&row, "t", ROW, 0.0, f64::from(title + r * 30), 180.0, 30.0));
        let mut x = 0;
        for (c, width) in (0u32..).zip(if r == 1 { second } else { [60, 60, 60] }) {
            let id = format!("{row}c{c}");
            let alternate = format!("<mxRectangle width=\"{width}\" height=\"30\" as=\"alternateBounds\"/>");
            cells.push_str(&match (merged, r, c) {
                (true, 0, 0) => cell(&id, &row, x, (120, 60), "rowspan=2;colspan=2;", &alternate, ""),
                (true, 0, 1) | (true, 1, 0 | 1) => cell(&id, &row, x, (width, 30), "", "", " visible=\"0\""),
                _ => cell(&id, &row, x, (width, 30), "", "", ""),
            });
            x += width;
        }
    }
    cells
}

fn read(cells: &str) -> (Read, Arc<Shape>) {
    let read = read_cells(cells);
    let shape = only(&read);
    (read, shape)
}

fn ordered((a, b): Piece) -> Piece {
    let whole = |p: (f64, f64)| ((p.0 * 100.0).round() / 100.0, (p.1 * 100.0).round() / 100.0);
    let (a, b) = (whole(a), whole(b));
    if (a.1, a.0) <= (b.1, b.0) { (a, b) } else { (b, a) }
}

fn sorted(mut pieces: Vec<Piece>) -> Vec<Piece> {
    pieces.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    pieces
}

/// The pieces that the second section of a table of `w` by `h` px draws.
fn lines(shape: &Shape, (w, h): (f64, f64)) -> Vec<Piece> {
    let geo = S(shape).geo();
    let Some(section) = geo.last().filter(|_| geo.len() > 1) else { return Vec::new() };
    let (kinds, points) = (section.kinds(), section.draw());
    sorted(
        (1..points.len())
            .filter(|&i| kinds[i] == "LineTo")
            .map(|i| ordered(((points[i - 1].0 * w, points[i - 1].1 * h), (points[i].0 * w, points[i].1 * h))))
            .collect(),
    )
}

fn want(pieces: &[&[Piece]]) -> Vec<Piece> {
    sorted(pieces.iter().flat_map(|held| held.iter().copied().map(ordered)).collect())
}

#[test]
fn v104_the_lines_of_a_table_are_those_that_its_keys_leave() {
    let cases: [Case; 4] = [
        ("", &[TITLE, ROWS, COLUMNS]),
        ("rowLines=0;", &[TITLE, COLUMNS]),
        ("columnLines=0;", &[TITLE, ROWS]),
        ("swimlaneLine=0;", &[ROWS, COLUMNS]),
    ];
    for (keys, expected) in cases {
        let (_, shape) = read(&v104(keys, 30, [60, 60, 60], false));
        assert_eq!(lines(&shape, (180.0, 150.0)), want(expected), "{keys:?}");
        let geo = S(&shape).geo();
        assert_eq!(geo.len(), 3, "{keys:?}: the title's fill, the box, and the lines");
        assert!(geo[0].flag("NoLine") && !geo[0].flag("NoFill"), "{keys:?}: the title is filled and has no line");
        assert!(geo[1].flag("NoFill") && !geo[1].flag("NoLine"), "{keys:?}: the box keeps the table's border");
        assert!(geo[2].flag("NoFill") && !geo[2].flag("NoLine"), "{keys:?}: the lines take the border's colour and width");
    }
    let (_, unlined) = read(&v104("strokeColor=none;", 30, [60, 60, 60], false));
    assert_eq!(S(&unlined).geo().len(), 2, "a table with no line has none inside");
}

#[test]
fn v104_a_table_with_no_title_has_its_lines_from_its_top() {
    let (_, shape) = read(&v104("", 0, [60, 60, 60], false));
    let expected: &[Piece] =
        &[((0.0, 30.0), (180.0, 30.0)), ((0.0, 60.0), (180.0, 60.0)), ((60.0, 0.0), (60.0, 90.0)), ((120.0, 0.0), (120.0, 90.0))];
    assert_eq!(lines(&shape, (180.0, 150.0)), want(&[expected]));
}

#[test]
fn v104_cells_of_other_widths_bend_the_column_line() {
    let (_, shape) = read(&v104("", 30, [40, 80, 60], false));
    let columns: &[Piece] =
        &[((60.0, 30.0), (60.0, 60.0)), ((60.0, 60.0), (40.0, 90.0)), ((40.0, 90.0), (60.0, 120.0)), ((120.0, 30.0), (120.0, 120.0))];
    assert_eq!(lines(&shape, (180.0, 150.0)), want(&[TITLE, ROWS, columns]));
}

#[test]
fn v104_a_merged_cell_has_no_line_inside() {
    let (read, shape) = read(&v104("", 30, [60, 60, 60], true));
    let left: &[Piece] =
        &[((120.0, 60.0), (180.0, 60.0)), ((0.0, 90.0), (180.0, 90.0)), ((60.0, 90.0), (60.0, 120.0)), ((120.0, 30.0), (120.0, 120.0))];
    assert_eq!(lines(&shape, (180.0, 150.0)), want(&[TITLE, left]));
    assert_eq!(S(&shape).user().get("drawio_table").map(String::as_str), Some("title=1;cells=own"));
    assert_eq!(read.report.warnings.get("drawio_shape_approximated"), None);
}

#[test]
fn a_table_whose_title_is_at_its_left_has_its_lines_past_it() {
    let mut cells = vtx("t", "1", "shape=table;horizontal=0;startSize=40;container=1;childLayout=tableLayout;", 40.0, 40.0, 240.0, 60.0);
    for (row, y) in [("a", 0.0), ("b", 30.0)] {
        cells.push_str(&vtx(row, "t", ROW, 40.0, y, 200.0, 30.0));
        cells.push_str(&vtx(&format!("{row}0"), row, CELL, 0.0, 0.0, 120.0, 30.0));
        cells.push_str(&vtx(&format!("{row}1"), row, CELL, 120.0, 0.0, 80.0, 30.0));
    }
    let (_, shape) = read(&cells);
    let expected: &[Piece] = &[((40.0, 0.0), (40.0, 60.0)), ((40.0, 30.0), (240.0, 30.0)), ((160.0, 0.0), (160.0, 60.0))];
    assert_eq!(lines(&shape, (240.0, 60.0)), want(&[expected]));
}

#[test]
fn a_table_keeps_its_name_and_the_lines_it_hides_for_a_save() {
    let cases = [("rowLines=0;columnLines=0;", "title=1;rowLines=0;columnLines=0"), ("swimlaneLine=0;", "startSize=30;swimlaneLine=0")];
    for (keys, kept) in cases {
        let (read, shape) = read(&v104(keys, 30, [60, 60, 60], false));
        let user = S(&shape).user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some("table"), "{keys:?}");
        assert_eq!(user.get("drawio_table").map(String::as_str), Some(kept), "{keys:?}");
        assert_eq!(read.report.warnings.get("drawio_shape_approximated"), None);
        let ignored = read.report.warnings.get("drawio_style_keys_ignored").map(|n| n.cases.join(" ")).unwrap_or_default();
        assert!(!ignored.contains("rowLines") && !ignored.contains("columnLines"), "{ignored}");
    }
}

#[test]
fn a_table_of_cells_that_each_claim_every_row_and_column_is_read_with_no_more_lines_than_cells() {
    let mut cells = vtx("t", "1", "shape=table;startSize=20;container=1;childLayout=tableLayout;", 0.0, 0.0, 300.0, 4020.0);
    for r in 0..200u32 {
        let row = format!("r{r}");
        cells.push_str(&vtx(&row, "t", ROW, 0.0, f64::from(20 + r * 20), 300.0, 20.0));
        for c in 0..3u32 {
            cells.push_str(&cell(&format!("{row}c{c}"), &row, c * 100, (100, 20), "rowspan=999999999;colspan=999999999;", "", ""));
        }
    }
    let (_, shape) = read(&cells);
    let rows = S(&shape).geo().last().map_or(0, |section| section.kinds().len());
    assert!(rows <= 4 * 600 + 2, "{rows} rows for 600 cells");
}
