//! The block of a connector's label in a VSDX file for other programs (of `docs/commands/connectors.md`): drawings with
//! two boxes and a label between them, what their files hold, and where the label stands.

pub(crate) mod another_frame;
pub(crate) mod in_the_file;
pub(crate) mod labels;
pub(crate) mod native_trip;
pub(crate) mod older_files;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, Shape, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::text_block_place;
use serde_json::{Value as Json, json};

use crate::run;
use crate::support::native_common::{Dir, pinned};

/// The connector of [`joined`].
pub(crate) const LINE: u32 = 3;

pub(crate) const UPRIGHT: &str = "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)";

/// The rows in which a file says what the drawing held.
pub(crate) const ROWS: [&str; 3] = ["DiaCraftWasTxtWidth", "DiaCraftWasTxtHeight", "DiaCraftWasTxtAngle"];

/// Where the two boxes of a drawing stand, by the way the connector goes.
pub(crate) const WAYS: [(&str, [f64; 4]); 6] = [
    ("right", [2.0, 5.0, 6.0, 5.0]),
    ("left", [6.0, 5.0, 2.0, 5.0]),
    ("up", [3.0, 2.0, 3.0, 7.0]),
    ("down", [3.0, 7.0, 3.0, 2.0]),
    ("up to the right", [2.0, 2.0, 7.0, 6.5]),
    ("down to the left", [7.0, 6.5, 2.0, 2.0]),
];

pub(crate) const STYLES: [&str; 3] = ["straight", "right_angle", "curved"];

/// Two boxes on the page `page` at the places `at`, and the connector from the first to the second with the text `words`. → its `ID`.
pub(crate) fn join(s: &mut Session, page: u32, at: [f64; 4], words: &str) -> u32 {
    let [x0, y0, x1, y1] = at;
    let mut drop = |x: f64, y: f64| run(s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": x, "y": y }))["id"].clone();
    let (from, to) = (drop(x0, y0), drop(x1, y1));
    let line = run(s, "connector.add", json!({ "page": page, "from": { "id": from }, "to": { "id": to } }))["id"].clone();
    if !words.is_empty() {
        run(s, "shape.set_text", json!({ "id": line, "page": page, "text": words }));
    }
    u32::try_from(line.as_u64().unwrap()).unwrap()
}

/// A new drawing with [`join`] on its page: the boxes are the shapes 1 and 2 and the connector is [`LINE`].
pub(crate) fn joined(at: [f64; 4], words: &str) -> Session {
    let mut s = pinned();
    assert_eq!(join(&mut s, 1, at, words), LINE);
    s
}

/// Gives the connector the size cells that it had before its block went by its words: as wide and as high as the connector.
pub(crate) fn make_older(s: &mut Session, line: u32) {
    for (cell, formula) in [("TxtWidth", "Width*1"), ("TxtHeight", "Height*1")] {
        run(s, "sheet.set_cell", json!({ "id": line, "cell": cell, "formula": formula }));
    }
}

/// [`joined`] with a connector of an older drawing.
pub(crate) fn joined_before(at: [f64; 4], words: &str) -> Session {
    let mut s = joined(at, words);
    make_older(&mut s, LINE);
    s
}

pub(crate) fn save_as(dir: &Dir, s: &mut Session, name: &str) -> Json {
    run(s, "file.save_as", json!({ "path": dir.path(name) }))
}

/// The drawing as the file `name` holds it, read with nothing taken off.
pub(crate) fn in_the_file(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

pub(crate) fn at_of(doc: &Document, page: u32, id: u32) -> ShapeRef {
    doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("page {page} has no shape {id}"))
}

pub(crate) fn shape_of(doc: &Document, page: u32, id: u32) -> &Shape {
    doc.shape(&at_of(doc, page, id)).unwrap()
}

/// What the connector's own cell `name` says: its formula, or its number, and "" for no cell.
pub(crate) fn said(doc: &Document, id: u32, name: &str) -> String {
    said_on(doc, 1, id, name)
}

pub(crate) fn said_on(doc: &Document, page: u32, id: u32, name: &str) -> String {
    let Some(cell) = shape_of(doc, page, id).sheet.cell(name) else { return String::new() };
    cell.formula.text().map_or_else(|| cell.value.as_ref().map(|value| value.text().to_owned()).unwrap_or_default(), str::to_owned)
}

pub(crate) fn number(doc: &Document, id: u32, name: &str) -> f64 {
    let cell = shape_of(doc, 1, id).sheet.cell(name);
    cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap_or_else(|| panic!("{name} of shape {id} holds no number"))
}

/// Whether the connector holds one of [`ROWS`].
pub(crate) fn has_a_row(doc: &Document, page: u32, id: u32) -> bool {
    let sheet = &shape_of(doc, page, id).sheet;
    ROWS.iter().any(|row| matches!(sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(row), "Value")), diacraft_doc::Lookup::Found(_)))
}

/// The number that a width of the file wraps the words at.
pub(crate) fn wraps_at(width: &str) -> Option<f64> {
    width.strip_prefix("MIN(TEXTWIDTH(TheText),")?.strip_suffix(" in)")?.parse().ok()
}

/// Whether a width of the file goes by the words.
pub(crate) fn goes_by_the_words(width: &str) -> bool {
    width == "TEXTWIDTH(TheText)" || wraps_at(width).is_some()
}

/// Where the label's words stand on the page: the middle of the block and the way it reads, in radians.
pub(crate) fn stands(doc: &Document, id: u32) -> ((f64, f64), f64) {
    let place = text_block_place(doc, 1, id).unwrap();
    let [a, _, c, _] = place.corners;
    (((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0), place.direction)
}

#[track_caller]
pub(crate) fn assert_stands(what: &str, found: ((f64, f64), f64), wanted: ((f64, f64), f64)) {
    let (((x, y), way), ((to_x, to_y), wanted_way)) = (found, wanted);
    let turn = (way - wanted_way).rem_euclid(std::f64::consts::TAU);
    let turn = turn.min(std::f64::consts::TAU - turn);
    assert!((x - to_x).abs() < 1e-6 && (y - to_y).abs() < 1e-6 && turn < 1e-6, "{what}: the label stands at {found:?} and not at {wanted:?}");
}

/// The picture of the page, as SVG.
pub(crate) fn picture(dir: &Dir, s: &mut Session) -> Vec<u8> {
    run(s, "file.export", json!({ "path": dir.path("picture.svg") }));
    dir.read("picture.svg")
}

/// The number that `formula` gives on the connector [`LINE`] of the drawing `doc`, a length in inches or an angle in radians.
pub(crate) fn worked_out(dir: &Dir, doc: &Document, formula: &str, unit: &str) -> f64 {
    dir.write("asked.vsdx", &diacraft_vsdx::write(doc, None).unwrap());
    let mut s = crate::support::native_common::opened(&dir.path("asked.vsdx"));
    let answer = run(&mut s, "sheet.evaluate", json!({ "id": LINE, "formula": format!("({formula})/(1 {unit})") }));
    answer["value"].as_f64().unwrap_or_else(|| panic!("{formula}: {answer}"))
}

/// Writes the number `n` into the cell `name` of the connector, whose formula stays where `keeps` says so.
pub(crate) fn put(doc: &mut Document, name: &str, n: f64, keeps: bool) {
    let sheet = SheetRef::Shape(at_of(doc, 1, LINE));
    let held = shape_of(doc, 1, LINE).sheet.cell(name).cloned().unwrap_or_default();
    let cell = if keeps { Cell { value: Value::from_number(n), ..held } } else { Cell::constant(Value::from_number(n).unwrap()) };
    doc.counted_mut(&sheet).unwrap().set_cell(&CellAddr::direct(name), cell).unwrap();
}
