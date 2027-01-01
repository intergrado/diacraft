//! The line jumps of a `.drawio` file. draw.io draws a jump only on a connector that asks for one by `jumpStyle`, over the connectors drawn before it. The open writes the page's
//! rule and each connector's cells so that DiaCraft draws the same jumps, and a save writes the keys back.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, Value as Held};
use diacraft_engine::Session;
use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::{ClipboardOffer, Received};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile, plain_page};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::formats::drawiofile::drawio_save_shapes::save;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The level connector of the vectors, from left to right.
const LEVEL: Ends = ((100.0, 100.0), (300.0, 100.0));
/// The upright connector that crosses it, from top to bottom.
const UPRIGHT: Ends = ((200.0, 50.0), (200.0, 150.0));

const NEVER: (Option<f64>, Option<f64>) = (None, Some(1.0));
const ARC: (Option<f64>, Option<f64>) = (Some(1.0), None);

/// A row of the vector table V169.
struct Row {
    level: &'static str,
    upright: &'static str,
    code: f64,
    factor: Option<f64>,
    level_cells: (Option<f64>, Option<f64>),
    upright_cells: (Option<f64>, Option<f64>),
    upright_jumps: &'static [Jump],
    counted: u64,
}

type Ends = ((f64, f64), (f64, f64));

/// One jump on a route: the kind of its row, where it starts and ends along the connector's `X`, and the bow of an arc (0 for any other).
type Jump = (&'static str, f64, f64, f64);

/// A free connector `id` with the style keys `keys`, from one point to the other, px.
fn edge(id: &str, keys: &str, ((x1, y1), (x2, y2)): Ends) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"endArrow=none;{keys}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"{x1}\" y=\"{y1}\" as=\"sourcePoint\"/><mxPoint x=\"{x2}\" y=\"{y2}\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

fn crossing(level: &str, upright: &str) -> String {
    edge("a", level, LEVEL) + &edge("b", upright, UPRIGHT)
}

/// A session that has opened the page of `cells`, the folder of its file, and the result of the open.
fn opened(cells: &str) -> (Session, Dir, Value) {
    let dir = Dir::new();
    let path = dir.write("lines.drawio", mxfile(&[plain_page("Page-1", cells)]).as_bytes());
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    (s, dir, answer)
}

fn note_count(answer: &Value, class: &str) -> u64 {
    let notes = answer["imported"]["notes"].as_array().cloned().unwrap_or_default();
    notes.iter().find(|n| n["class"] == class).map_or(0, |n| n["count"].as_u64().unwrap())
}

/// The connectors of the first page, in drawing order.
fn connectors(d: &Document) -> Vec<&Arc<Shape>> {
    d.pages.iter().next().unwrap().shapes.iter().filter(|shape| shape.sheet.cell("BeginX").is_some()).collect()
}

fn number(cell: Option<&diacraft_doc::Cell>) -> Option<f64> {
    cell.and_then(|c| c.value.as_ref()).and_then(Held::number)
}

/// A cell of the page's sheet, as the page holds it.
fn page_cell(d: &Document, name: &str) -> Option<f64> {
    number(d.pages.iter().next().unwrap().sheet.cell(name))
}

/// The jump cells a connector holds itself: `ConLineJumpStyle` and `ConLineJumpCode`.
fn held(shape: &Shape) -> (Option<f64>, Option<f64>) {
    (number(shape.sheet.cell("ConLineJumpStyle")), number(shape.sheet.cell("ConLineJumpCode")))
}

/// The jumps of the connector's route, to a thousandth of an inch.
fn jumps(shape: &Shape) -> Vec<Jump> {
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").expect("a route");
    let rows: Vec<_> = section.rows.iter().filter(|row| !row.del).collect();
    let at = |row: usize, name: &str| {
        let value = rows[row].cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.value.as_ref()).and_then(Held::number);
        (value.unwrap_or(0.0) * 1000.0).round() / 1000.0
    };
    (1..rows.len())
        .filter_map(|i| {
            let kind = match rows[i].row_type.as_deref() {
                Some("ArcTo") => "ArcTo",
                Some("MoveTo") => "MoveTo",
                Some("PolylineTo") => "PolylineTo",
                _ => return None,
            };
            Some((kind, at(i - 1, "X"), at(i, "X"), if kind == "ArcTo" { at(i, "A") } else { 0.0 }))
        })
        .collect()
}

const fn row(level: &'static str, upright: &'static str, code: f64, factor: Option<f64>) -> Row {
    Row { level, upright, code, factor, level_cells: NEVER, upright_cells: ARC, upright_jumps: &[], counted: 0 }
}

fn table() -> Vec<Row> {
    let arc = "jumpStyle=arc;";
    vec![
        Row { level_cells: (None, None), upright_cells: (None, None), ..row("", "", 0.0, None) },
        Row { upright_jumps: &[("ArcTo", 0.47, 0.53, -0.03)], ..row("", arc, 4.0, Some(0.48)) },
        Row { level_cells: ARC, upright_cells: NEVER, ..row(arc, "", 4.0, Some(0.48)) },
        Row {
            level_cells: (Some(3.0), None),
            upright_cells: (Some(2.0), None),
            upright_jumps: &[("MoveTo", 0.47, 0.53, 0.0)],
            ..row("jumpStyle=sharp;", "jumpStyle=gap;", 4.0, Some(0.48))
        },
        Row { upright_jumps: &[("ArcTo", 0.42, 0.58, -0.08)], ..row("", "jumpStyle=arc;jumpSize=16;", 4.0, Some(1.28)) },
        Row { upright_jumps: &[("ArcTo", 0.45, 0.55, -0.05)], ..row("", "jumpStyle=arc;strokeWidth=3;", 4.0, Some(0.8)) },
        Row { level_cells: (None, Some(4.0)), ..row("noJump=1;", arc, 4.0, Some(0.48)) },
        Row {
            upright_cells: (Some(2.0), None),
            upright_jumps: &[("MoveTo", 0.47, 0.53, 0.0)],
            counted: 1,
            ..row("", "jumpStyle=line;", 4.0, Some(0.48))
        },
    ]
}

#[track_caller]
fn is_the_row(d: &Document, row: &Row, named: &str) {
    let page: Vec<Option<f64>> = ["LineJumpCode", "PageLineJumpDirY", "LineJumpFactorX", "LineJumpFactorY"].map(|name| page_cell(d, name)).into();
    let right = (row.code != 0.0).then_some(2.0);
    assert_eq!(page, [Some(row.code), right, row.factor, row.factor], "page cells of {named}");
    let shapes = connectors(d);
    assert_eq!((held(shapes[0]), held(shapes[1])), (row.level_cells, row.upright_cells), "connector cells of {named}");
    assert_eq!((jumps(shapes[0]).as_slice(), jumps(shapes[1]).as_slice()), ([].as_slice(), row.upright_jumps), "jumps of {named}");
}

#[test]
fn each_row_of_the_vector_has_the_cells_and_draws_the_jumps_that_draw_io_does() {
    for row in table() {
        let named = format!("{} and {}", row.level, row.upright);
        let (s, _dir, answer) = opened(&crossing(row.level, row.upright));
        is_the_row(doc(&s), &row, &named);
        assert_eq!(note_count(&answer, "drawio_jump_approximated"), row.counted, "{named}");
    }
}

#[test]
fn a_jump_on_an_upright_line_stands_to_the_right_whichever_way_the_line_runs() {
    let (from, to) = UPRIGHT;
    let cells = edge("a", "", LEVEL) + &edge("b", "jumpStyle=arc;", (to, from));
    let (s, _dir, _) = opened(&cells);
    assert_eq!(jumps(connectors(doc(&s))[1]), [("ArcTo", 0.47, 0.53, 0.03)]);
}

#[test]
fn the_page_takes_the_chord_that_most_of_its_connectors_have_and_counts_the_others() {
    let upright = |id: &str, keys: &str, x: f64| edge(id, keys, ((x, 50.0), (x, 150.0)));
    let (arc, big) = ("jumpStyle=arc;", "jumpStyle=arc;jumpSize=16;");
    let most = edge("a", "", LEVEL) + &upright("b", big, 150.0) + &upright("c", arc, 200.0) + &upright("d", arc, 250.0);
    let (s, _dir, answer) = opened(&most);
    assert_eq!((page_cell(doc(&s), "LineJumpFactorX"), note_count(&answer, "drawio_jump_approximated")), (Some(0.48), 1));
    let tied = edge("a", "", LEVEL) + &upright("b", big, 150.0) + &upright("c", arc, 250.0);
    let (s, _dir, answer) = opened(&tied);
    assert_eq!((page_cell(doc(&s), "LineJumpFactorX"), note_count(&answer, "drawio_jump_approximated")), (Some(1.28), 1), "the first");
}

#[test]
fn a_curved_connector_and_a_block_arrow_never_jump() {
    let (s, _dir, answer) = opened(&crossing("", "jumpStyle=arc;curved=1;"));
    let d = doc(&s);
    let shapes = connectors(d);
    assert_eq!(page_cell(d, "LineJumpCode"), Some(4.0));
    assert_eq!((held(shapes[0]), held(shapes[1])), (NEVER, (Some(1.0), Some(4.0))));
    assert!(shapes.iter().all(|shape| jumps(shape).is_empty()));
    assert_eq!(note_count(&answer, "drawio_jump_approximated"), 0);

    let (s, _dir, _) = opened(&crossing("", "shape=flexArrow;jumpStyle=arc;"));
    let d = doc(&s);
    let shapes = connectors(d);
    assert_eq!(page_cell(d, "LineJumpCode"), Some(0.0), "a block arrow asks for no jump");
    assert_eq!((held(shapes[0]), held(shapes[1])), ((None, None), NEVER), "it keeps its own 1");
}

#[test]
fn a_page_with_no_jump_style_draws_no_jump() {
    let right = |id: &str, ends: Ends| edge(id, "edgeStyle=orthogonalEdgeStyle;", ends);
    let cells = crossing("", "") + &right("c", ((100.0, 120.0), (300.0, 120.0))) + &right("d", ((260.0, 50.0), (260.0, 150.0)));
    let (s, _dir, _) = opened(&cells);
    let d = doc(&s);
    assert_eq!(page_cell(d, "LineJumpCode"), Some(0.0));
    for shape in connectors(d) {
        assert_eq!((jumps(shape), held(shape)), (Vec::new(), (None, None)));
    }
}

/// The `jumpStyle`, `jumpSize` and `noJump` of each edge of a saved file, in its order.
fn jump_keys(xml: &str) -> Vec<String> {
    xml.split("<mxCell ")
        .skip(1)
        .filter(|cell| cell.contains("edge=\"1\""))
        .map(|cell| {
            let style = cell.split("style=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default();
            style
                .split(';')
                .filter(|pair| ["jumpStyle=", "jumpSize=", "noJump="].iter().any(|key| pair.starts_with(key)))
                .collect::<Vec<_>>()
                .join(";")
        })
        .collect()
}

#[test]
fn a_saved_page_keeps_its_jumps_and_opens_with_the_same_cells() {
    let written = [
        ["", ""],
        ["", "jumpStyle=arc"],
        ["jumpStyle=arc", ""],
        ["jumpStyle=sharp", "jumpStyle=gap"],
        ["", "jumpStyle=arc;jumpSize=16"],
        ["", "jumpStyle=arc"],
        ["noJump=1", "jumpStyle=arc"],
        ["", "jumpStyle=gap"],
    ];
    for (row, want) in table().iter().zip(written) {
        let named = format!("{} and {}", row.level, row.upright);
        let (s, _dir, _) = opened(&crossing(row.level, row.upright));
        let (xml, _) = save(doc(&s));
        assert_eq!(jump_keys(&xml), want, "{named}");
        let dir = Dir::new();
        let path = dir.write("again.drawio", xml.as_bytes());
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        is_the_row(doc(&again), row, &named);
    }
}

/// How many of the save's notes of the class there are.
fn saved_count(d: &Document, class: &str) -> u64 {
    save(d).1.written.notes.iter().find(|n| n.class == class).map_or(0, |n| n.count)
}

#[test]
fn a_rule_that_draw_io_cannot_say_is_counted_once_and_a_jump_over_an_earlier_line_is_kept() {
    let (mut s, _dir, _) = opened(&crossing("", ""));
    // Horizontal lines jump: the level one, drawn first, jumps over the upright one drawn after it.
    run(&mut s, "connector.line_jumps", json!({ "code": 1 }));
    assert_eq!(jumps(connectors(doc(&s))[0]).len(), 1);
    let (xml, _) = save(doc(&s));
    assert_eq!(jump_keys(&xml), ["", ""]);
    assert_eq!(saved_count(doc(&s), "drawio_write_jump_dropped"), 1);

    let (mut s, _dir, _) = opened(&(edge("b", "", UPRIGHT) + &edge("a", "", LEVEL)));
    run(&mut s, "connector.line_jumps", json!({ "code": 1 }));
    let (xml, _) = save(doc(&s));
    assert_eq!(jump_keys(&xml), ["", "jumpStyle=arc;jumpSize=8"], "a chord of 2/3 of 0.125 inch, on a line of 1 px");
    assert_eq!(saved_count(doc(&s), "drawio_write_jump_dropped"), 0);
    run(&mut s, "connector.line_jumps", json!({ "code": 0 }));
    let (xml, _) = save(doc(&s));
    assert_eq!(jump_keys(&xml), ["", ""], "no jumps, no key");
}

/// The two upright lines stand 5 px apart, nearer than the chord of 8 px, so the level line takes one jump over both, and what it goes over is asked along the whole of it.
#[test]
fn a_jump_that_two_crossings_share_is_saved_by_all_that_it_goes_over() {
    let upright = |id: &str, x: f64| edge(id, "", ((x, 50.0), (x, 150.0)));
    let level = edge("a", "", LEVEL);
    // Each row: the cells in drawing order, the place of the level line, and the keys a save writes.
    let rows = [
        (upright("b", 198.0) + &level + &upright("c", 203.0), 1, ["", "jumpStyle=arc;jumpSize=8", ""], "one line under it and one over it"),
        (level.clone() + &upright("b", 198.0) + &upright("c", 203.0), 0, ["", "", ""], "both lines over it"),
    ];
    for (cells, place, keys, named) in rows {
        let (mut s, _dir, _) = opened(&cells);
        run(&mut s, "connector.line_jumps", json!({ "code": 1 }));
        assert_eq!(jumps(connectors(doc(&s))[place]).len(), 1, "one jump over both: {named}");
        let (xml, _) = save(doc(&s));
        assert_eq!(jump_keys(&xml), keys, "{named}");
        assert_eq!(saved_count(doc(&s), "drawio_write_jump_dropped"), 1, "a jump over a line drawn after it cannot be said: {named}");
    }
}

#[test]
fn a_copy_as_a_diagram_pasted_on_a_page_keeps_the_pages_rule() {
    let xml = format!("<mxGraphModel><root>{ROOT_CELLS}{}</root></mxGraphModel>", crossing("", "jumpStyle=arc;"));
    let Ok(Read::Content(content)) = external::read(Kind::Text, xml.as_bytes()) else { panic!("the model is read") };
    let content = Arc::from(content);
    let mut s = blank_session();
    let before: Vec<Option<f64>> = ["LineJumpCode", "LineJumpFactorX"].map(|name| page_cell(doc(&s), name)).into();
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
    run(&mut s, "edit.paste_external", json!({}));
    let d = doc(&s);
    assert_eq!(["LineJumpCode", "LineJumpFactorX"].map(|name| page_cell(d, name)).to_vec(), before);
    let shapes = connectors(d);
    assert_eq!((held(shapes[0]), held(shapes[1])), (NEVER, ARC));
}
