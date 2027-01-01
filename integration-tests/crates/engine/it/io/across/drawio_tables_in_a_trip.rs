//! A draw.io table keeps its lines and its title after a `.drawio` save, and is a table again when its cells say where the lines are (
//! and M-OUT-GEO).

use diacraft_doc::{Document, Section, Shape};
use diacraft_engine::Session;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::run;

/// The style of a row and of a cell, neither of which keeps a side of its own.
const ROW: &str = "shape=tableRow;horizontal=0;startSize=0;swimlaneHead=0;swimlaneBody=0;fillColor=none;collapsible=0;top=0;left=0;bottom=0;right=0;";
const CELL: &str = "shape=partialRectangle;connectable=0;fillColor=none;top=0;left=0;bottom=0;right=0;";

/// A piece of a line, as shares of the table's box with y down.
type Piece = ((f64, f64), (f64, f64));

fn vertex(id: &str, parent: &str, style: &str, (x, y, w, h): (f64, f64, f64, f64), inside: &str, more: &str) -> String {
    let words = if id == "t" { "Orders" } else { "" };
    format!(
        "<mxCell id=\"{id}\" value=\"{words}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"{more}><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" \
         as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

/// The drawing of a draw.io file of one page holding the table: 180 by 150 px with a title bar of `title` px, `more` keys on its style, three rows of 30 px of three cells
/// each, the second row's of the widths `second`. With `merged`, the first cell takes two rows and two columns and hides the three it covers.
fn opened(more: &str, title: u32, second: [u32; 3], merged: bool) -> Document {
    opened_with(ROW, more, title, second, merged)
}

/// [`opened`] with the style `middle` on the second row.
fn opened_with(middle: &str, more: &str, title: u32, second: [u32; 3], merged: bool) -> Document {
    let style = format!("shape=table;startSize={title};container=1;collapsible=0;childLayout=tableLayout;fillColor=#dae8fc;{more}");
    let mut cells = vertex("t", "1", &style, (100.0, 100.0, 180.0, 150.0), "", "");
    for r in 0..3u32 {
        let row = format!("r{r}");
        cells.push_str(&vertex(&row, "t", if r == 1 { middle } else { ROW }, (0.0, f64::from(title + r * 30), 180.0, 30.0), "", ""));
        let mut x = 0;
        for (c, width) in (0u32..).zip(if r == 1 { second } else { [60, 60, 60] }) {
            let id = format!("{row}c{c}");
            let alternate = format!("<mxRectangle width=\"{width}\" height=\"30\" as=\"alternateBounds\"/>");
            let place = (f64::from(x), 0.0, f64::from(width), 30.0);
            cells.push_str(&match (merged, r, c) {
                (true, 0, 0) => vertex(&id, &row, &format!("{CELL}rowspan=2;colspan=2;"), (0.0, 0.0, 120.0, 60.0), &alternate, ""),
                (true, 0, 1) | (true, 1, 0 | 1) => vertex(&id, &row, CELL, place, "", " visible=\"0\""),
                _ => vertex(&id, &row, CELL, place, "", ""),
            });
            x += width;
        }
    }
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    reopen(&mxfile(&[page]))
}

fn table_of(doc: &Document) -> &Shape {
    doc.first_foreground_page().expect("a page").shapes.iter().next().expect("the table")
}

fn cell_value(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn number(shape: &Shape, name: &str) -> f64 {
    cell_value(shape, name).unwrap_or_else(|| panic!("no number in {name}"))
}

/// Whether a section is one closed path (the box, or a title's fill), which is no line of the table's.
fn closed(section: &Section) -> bool {
    let point = |row: &diacraft_doc::Row| {
        let value = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        value("X").zip(value("Y"))
    };
    let moves = section.rows.iter().filter(|row| row.row_type.as_deref() == Some("MoveTo")).count();
    moves == 1 && section.rows.first().and_then(|row| point(row)) == section.rows.last().and_then(|row| point(row))
}

/// The pieces of every `Geometry` section of the table that is a line, as shares of the box.
fn lines(table: &Shape) -> Vec<Piece> {
    let (w, h) = (number(table, "Width"), number(table, "Height"));
    let mut pieces = Vec::new();
    for section in table.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && !closed(s)) {
        let mut at = None;
        for row in &section.rows {
            let value = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
            let Some((x, y)) = value("X").zip(value("Y")) else { continue };
            let to = (x / w, 1.0 - y / h);
            if let (Some(from), Some("LineTo")) = (at.replace(to), row.row_type.as_deref()) {
                pieces.push(if (from.1, from.0) <= (to.1, to.0) { (from, to) } else { (to, from) });
            }
        }
    }
    pieces.sort_by(|a, b| {
        let near = |p: (f64, f64)| ((p.1 * 100.0).round(), (p.0 * 100.0).round());
        (near(a.0), near(a.1)).partial_cmp(&(near(b.0), near(b.1))).expect("numbers")
    });
    pieces
}

fn near_all(a: &[Piece], b: &[Piece]) -> bool {
    let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-3 && (p.1 - q.1).abs() < 1e-3;
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| near(p.0, q.0) && near(p.1, q.1))
}

/// Where the title stands and how tall it is.
fn title_of(table: &Shape) -> [Option<f64>; 2] {
    ["TxtPinY", "TxtHeight"].map(|name| cell_value(table, name))
}

#[test]
fn every_table_of_v104_shows_the_same_lines_and_title_after_a_save() {
    let plain = [60, 60, 60];
    let cases = [
        ("", 30, plain, false),
        ("rowLines=0;", 30, plain, false),
        ("columnLines=0;", 30, plain, false),
        ("swimlaneLine=0;", 30, plain, false),
        ("strokeColor=none;", 30, plain, false),
        ("", 0, plain, false),
        ("", 30, [40, 80, 60], false),
        ("", 30, plain, true),
    ];
    for case @ (more, title, second, merged) in cases {
        let mut doc = opened(more, title, second, merged);
        let (drawn, heading) = (lines(table_of(&doc)), title_of(table_of(&doc)));
        assert_eq!(drawn.is_empty(), more.contains("strokeColor"), "{case:?}: {drawn:?}");
        for round in 1..=3 {
            let (xml, saved) = save(&doc);
            let id = format!("s{}", table_of(&doc).id);
            let style = style_of(&xml, &id);
            if !merged {
                assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("table"), "{case:?} round {round}: {style}");
                assert_eq!(key_of(&xml, &id, "startSize"), Some(title.to_string()), "{case:?} round {round}: {style}");
                assert_eq!(key_of(&xml, &id, "childLayout").as_deref(), Some("tableLayout"), "{case:?} round {round}: {style}");
                for key in ["swimlaneLine", "rowLines", "columnLines"] {
                    assert_eq!(key_of(&xml, &id, key).is_some_and(|v| v == "0"), more.contains(key), "{case:?} round {round}: {style}");
                }
                // The table, three rows and nine cells, and no loose line beside them.
                assert_eq!(xml.matches("vertex=\"1\"").count(), 13, "{case:?} round {round}: {xml}");
            }
            assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "{case:?}: {:?}", saved.written.notes);
            doc = reopen(&xml);
            assert!(near_all(&lines(table_of(&doc)), &drawn), "{case:?} round {round}: {:?} against {drawn:?}\n{style}", lines(table_of(&doc)));
            let now = title_of(table_of(&doc));
            assert!(
                heading.iter().zip(now).all(|(a, b)| a.zip(b).is_none_or(|(a, b)| (a - b).abs() < 1e-3)),
                "{case:?}: {now:?} against {heading:?}\n{style}"
            );
        }
    }
}

/// The edges of the rows and cells of `table`, as shares of its box, y down: the top of each row, and the left of each cell that is not at the table's left.
fn edges(table: &Shape) -> (Vec<f64>, Vec<f64>) {
    let (w, h) = (number(table, "Width"), number(table, "Height"));
    let mut tops = Vec::new();
    let mut lefts = Vec::new();
    for row in &table.children {
        tops.push(1.0 - (number(row, "PinY") + number(row, "Height") / 2.0) / h);
        for cell in &row.children {
            let left = (number(row, "PinX") - number(row, "Width") / 2.0 + number(cell, "PinX") - number(cell, "Width") / 2.0) / w;
            if left > 0.01 {
                lefts.push(left);
            }
        }
    }
    (tops, lefts)
}

/// Whether every row top and every inner cell edge has a line at it.
fn lines_at_the_edges(table: &Shape, what: &str) {
    let found = lines(table);
    let (tops, lefts) = edges(table);
    let level = |y: f64| found.iter().any(|(a, b)| (a.1 - y).abs() < 1e-3 && (b.1 - y).abs() < 1e-3);
    let upright = |x: f64| found.iter().any(|(a, b)| (a.0 - x).abs() < 1e-3 && (b.0 - x).abs() < 1e-3);
    for y in &tops {
        assert!(level(*y), "{what}: no line at the row top {y}: {found:?}");
    }
    for x in &lefts {
        assert!(upright(*x), "{what}: no line at the cell edge {x}: {found:?}");
    }
}

#[test]
fn the_lines_of_a_table_stay_between_its_cells_when_it_is_resized_and_saved() {
    let doc = opened("", 30, [60, 60, 60], false);
    let table = table_of(&doc);
    lines_at_the_edges(table, "as opened");
    let (id, w, h) = (table.id, number(table, "Width"), number(table, "Height"));
    let (x, y) = (number(table, "PinX") - w / 2.0, number(table, "PinY") - h / 2.0);
    let mut s = Session::with_test_document(doc).expect("a session");
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": x, "y": y, "width": w * 1.6, "height": h * 1.4}));
    let resized = s.document().expect("a drawing");
    lines_at_the_edges(table_of(resized), "resized");
    let (xml, _) = save(resized);
    let id = format!("s{id}");
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some("table"), "{}", style_of(&xml, &id));
    let back = reopen(&xml);
    lines_at_the_edges(table_of(&back), "saved and opened");
}

/// What `key` says on each row of the table of `doc` in the saved file `xml`.
fn on_rows(doc: &Document, xml: &str, key: &str) -> Vec<Option<String>> {
    table_of(doc).children.iter().map(|row| key_of(xml, &format!("s{}", row.id), key)).collect()
}

/// The number of cells of each row.
fn grid(table: &Shape) -> Vec<usize> {
    table.children.iter().map(|row| row.children.len()).collect()
}

/// draw.io gives a row with no `startSize` a title of 40 px and moves the table's lines by it (S-R59), so each row says its own. The title
/// of a table that is written as what it shows stands where its bar was: draw.io places the words of a stencil in its whole box.
#[test]
fn rows_say_how_wide_their_title_is_and_a_title_stays_in_its_bar() {
    let titled = ROW.replace("startSize=0;", "startSize=20;");
    let cases = [
        ("a title", ROW, 30, false, ["0", "0", "0"], "2"),
        ("no title", ROW, 0, false, ["0", "0", "0"], "2"),
        ("merged cells", ROW, 30, true, ["0", "0", "0"], "122"),
        ("a row with a title", titled.as_str(), 30, false, ["0", "20", "0"], "122"),
    ];
    for (what, middle, title, merged, rows, below) in cases {
        let doc = opened_with(middle, "", title, [60, 60, 60], merged);
        let (xml, _) = save(&doc);
        assert_eq!(on_rows(&doc, &xml, "startSize"), rows.map(|size| Some(size.to_owned())), "{what}: {xml}");
        let sideways = rows.map(|size| (size != "0").then(|| "0".to_owned()));
        assert_eq!(on_rows(&doc, &xml, "horizontal"), sideways, "{what}: {xml}");
        assert_eq!(key_of(&xml, &format!("s{}", table_of(&doc).id), "spacingBottom").as_deref(), Some(below), "{what}: {xml}");
        let back = reopen(&xml);
        assert_eq!(grid(table_of(&back)), grid(table_of(&doc)), "{what}");
        assert!(near_all(&lines(table_of(&back)), &lines(table_of(&doc))), "{what}: {:?}", lines(table_of(&back)));
        let (again, _) = save(&back);
        assert_eq!(again, xml, "{what}");
    }
}
