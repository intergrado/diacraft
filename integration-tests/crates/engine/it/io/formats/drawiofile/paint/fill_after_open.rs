//! A draw.io shape whose style takes its fill or its line away (and vector) shows a fill or a line that a person sets
//! later, and is saved as it was when nothing is set.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, number, opened};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, save, style_of};
use crate::run;

const RED: [u8; 3] = [0xff, 0x00, 0x00];
const BLUE: [u8; 3] = [0x00, 0x00, 0xff];
const PAPER: [u8; 3] = [0xff, 0xff, 0xff];
const BLACK: [u8; 3] = [0x00, 0x00, 0x00];
/// What a style that takes a fill and a line away says.
const NO_PAINT: &str = "fillColor=none;strokeColor=none;";

/// The shapes that the file holds with no fill and no line.
const SHAPES: [Unpainted; 6] = [
    ("box", (0.2, 0.5), (0.0, 0.5)),
    ("tri", (0.2, 0.5), (0.0, 0.5)),
    // The header of a lane, which draw.io alone fills, and its left side under the header.
    ("lane", (0.1, 0.12), (0.0, 0.7)),
    ("cell", (0.1, 0.5), (0.0, 0.5)),
    // A connector's label with no border, whose words, at its top left, stand on a white background of their own, and one with a border and no background.
    ("one", (0.9, 0.8), (0.0, 0.8)),
    // (Its words stand at its top left, so its fill is looked at to their right, clear of the line.)
    ("two", (0.7, 0.5), (0.0, 0.5)),
];

/// A shape with no fill and no line: its text, and the places, in shares of its own box, that a fill and a line would reach.
type Unpainted = (&'static str, (f64, f64), (f64, f64));

/// A label cell of the connector `e` that stands `y` px beside it at the share `x` of -1 to 1 along it, 80 px by 30 px.
fn label(id: &str, value: &str, keys: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"edgeLabel;html=1;resizable=0;points=[];{keys}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"80\" height=\"30\" relative=\"1\" as=\"geometry\"/></mxCell>"
    )
}

/// A file with the shapes of [`SHAPES`]: a box, a triangle, a lane, a cell of a table and two labels of a connector, all with no fill and no line.
fn unpainted() -> Vec<u8> {
    let cells = [
        lab("box", NO_PAINT, "box", 40.0, 40.0, 100.0, 60.0),
        lab("tri", &format!("shape=triangle;{NO_PAINT}"), "tri", 200.0, 40.0, 100.0, 60.0),
        lab("lane", &format!("swimlane;startSize=30;{NO_PAINT}"), "lane", 40.0, 160.0, 100.0, 120.0),
        lab("cell", &format!("shape=partialRectangle;whiteSpace=wrap;{NO_PAINT}"), "cell", 200.0, 160.0, 100.0, 40.0),
        lab("p", "", "", 100.0, 500.0, 100.0, 50.0),
        lab("q", "", "", 700.0, 500.0, 100.0, 50.0),
        // The connector has a text of its own, so that each label is a shape.
        "<mxCell id=\"e\" value=\"main\" style=\"exitX=1;exitY=0.5;entryX=0;entryY=0.5;\" edge=\"1\" parent=\"1\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>".to_owned(),
        label("a", "one", "", -0.5, -60.0),
        label("b", "two", "labelBorderColor=#000000;labelBackgroundColor=none;", 0.5, -60.0),
    ]
    .concat();
    file_of(&cells)
}

fn said(shape: &Shape) -> String {
    let text = shape.text.as_deref().map(|text| {
        text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect::<String>()
    });
    text.unwrap_or_default().trim().to_owned()
}

/// The shape of the first page that says `text`.
fn saying(doc: &Document, text: &str) -> Arc<Shape> {
    let page = doc.first_foreground_page().expect("a page");
    page.shapes.iter().find(|shape| said(shape) == text).cloned().unwrap_or_else(|| panic!("no shape says {text}"))
}

/// The box of the shape on the page, as px of the file: left, top, width and height. None of these shapes is turned.
fn frame(doc: &Document, shape: &Shape) -> (f64, f64, f64, f64) {
    let page = doc.first_foreground_page().expect("a page");
    let tall = page.sheet.cells.get("PageHeight").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a height");
    let [pin_x, pin_y, loc_x, loc_y, width, height] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"].map(|name| number(shape, name));
    let (left, bottom) = (pin_x - loc_x, pin_y - loc_y);
    (left * 100.0, (tall - bottom - height) * 100.0, width * 100.0, height * 100.0)
}

/// The colours of the page of `session` at the places `(x, y)` in px of the file.
fn drawn(session: &Session, places: &[(f64, f64)]) -> Vec<[u8; 3]> {
    let doc = session.document().expect("a document");
    let page = doc.first_foreground_page().expect("a page").id;
    let view = View::fit_page(doc, page, 100.0).expect("a view");
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let out = renderer.render(doc, page, &view);
    let at = |&(x, y): &(f64, f64)| {
        let (x, y) = (x.round() as usize, y.round() as usize);
        assert!(x < view.width as usize && y < view.height as usize, "the pixel ({x}, {y}) is on the page");
        let at = (y * view.width as usize + x) * 4;
        [out.rgba_premul[at], out.rgba_premul[at + 1], out.rgba_premul[at + 2]]
    };
    places.iter().map(at).collect()
}

/// The place at `share` of the box of the shape that says `text`.
fn place(doc: &Document, text: &str, (across, down): (f64, f64)) -> (f64, f64) {
    let (left, top, width, height) = frame(doc, &saying(doc, text));
    (left + across * width, top + down * height)
}

#[test]
fn v129_a_fill_and_a_line_set_on_a_shape_that_came_without_them_are_painted() {
    let (mut session, _dir, _) = opened("unpainted.drawio", &unpainted());
    let doc = session.document().expect("a document");
    let places: Vec<(f64, f64)> = SHAPES.iter().flat_map(|(text, fill, line)| [place(doc, text, *fill), place(doc, text, *line)]).collect();
    // The line of the last label is the border that the file gives it.
    let mut as_opened = vec![PAPER; places.len() - 1];
    as_opened.push(BLACK);
    assert_eq!(drawn(&session, &places), as_opened, "as opened, nothing else is painted");
    let ids: Vec<u32> = SHAPES.iter().map(|(text, ..)| saying(doc, text).id).collect();
    run(&mut session, "shape.format", json!({"ids": ids, "fill": "#ff0000", "line": "#0000ff", "weight": 6}));
    let after = drawn(&session, &places);
    let mut bare = Vec::new();
    for ((text, ..), colours) in SHAPES.iter().zip(after.chunks(2)) {
        if colours != [RED, BLUE] {
            bare.push((*text, colours.to_vec()));
        }
    }
    assert!(bare.is_empty(), "each shows its fill and its line: {bare:?}");
    // The save takes the new fill and line with it.
    let doc = session.document().expect("a document");
    let (xml, _) = save(doc);
    for text in ["box", "tri", "lane", "cell"] {
        let name = format!("s{}", saying(doc, text).id);
        assert_eq!(key_of(&xml, &name, "fillColor").as_deref(), Some("#FF0000"), "{text}: {}", style_of(&xml, &name));
        assert_eq!(key_of(&xml, &name, "strokeColor").as_deref(), Some("#0000FF"), "{text}: {}", style_of(&xml, &name));
    }
    for text in ["one", "two"] {
        let name = format!("s{}", saying(doc, text).id);
        assert_eq!(key_of(&xml, &name, "labelBackgroundColor").as_deref(), Some("#FF0000"), "{text}: {}", style_of(&xml, &name));
        assert_eq!(key_of(&xml, &name, "labelBorderColor").as_deref(), Some("#0000FF"), "{text}: {}", style_of(&xml, &name));
    }
}

/// A guard: a save without an edit says what the file said.
#[test]
fn v129_a_shape_that_came_without_a_fill_and_a_line_is_saved_without_them() {
    let (session, _dir, _) = opened("unpainted.drawio", &unpainted());
    let doc = session.document().expect("a document");
    let (xml, _) = save(doc);
    for text in ["box", "tri", "lane", "cell"] {
        let name = format!("s{}", saying(doc, text).id);
        let style = style_of(&xml, &name);
        assert_eq!(key_of(&xml, &name, "fillColor").as_deref(), Some("none"), "{text}: {style}");
        assert_eq!(key_of(&xml, &name, "strokeColor").as_deref(), Some("none"), "{text}: {style}");
    }
    // A lane with no line at all is not written as draw.io's own lane.
    let name = format!("s{}", saying(doc, "lane").id);
    assert!(!style_of(&xml, &name).contains("swimlane;"), "{}", style_of(&xml, &name));
    let one = format!("s{}", saying(doc, "one").id);
    assert_eq!(key_of(&xml, &one, "labelBorderColor"), None, "{}", style_of(&xml, &one));
    let two = format!("s{}", saying(doc, "two").id);
    assert_eq!(key_of(&xml, &two, "labelBorderColor").as_deref(), Some("#000000"), "{}", style_of(&xml, &two));
    assert_eq!(key_of(&xml, &two, "labelBackgroundColor").as_deref(), Some("none"), "{}", style_of(&xml, &two));
}

/// A table's row whose line pattern is 0 draws no line on its box, whatever the box's section says.
#[test]
fn a_table_row_whose_line_pattern_is_none_is_still_written_as_a_row() {
    let row = lab("r", "shape=tableRow;fillColor=#ffffff;strokeColor=#000000;", "row", 40.0, 40.0, 180.0, 30.0);
    let (mut session, _dir, _) = opened("row.drawio", &file_of(&row));
    let doc = session.document().expect("a document");
    let (id, page) = (saying(doc, "row").id, doc.first_foreground_page().expect("a page").id);
    run(&mut session, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Geometry1.NoLine", "formula": "0"}));
    run(&mut session, "shape.format", json!({"ids": [id], "line": "none"}));
    let doc = session.document().expect("a document");
    let (xml, _) = save(doc);
    let name = format!("s{id}");
    assert_eq!(key_of(&xml, &name, "shape").as_deref(), Some("tableRow"), "{}", style_of(&xml, &name));
    assert_eq!(key_of(&xml, &name, "strokeColor").as_deref(), Some("none"), "{}", style_of(&xml, &name));
}
