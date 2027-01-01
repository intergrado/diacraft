//! A text of a scene opens in the lines of its file, though a face that stands in for the file's is wider, and a save gives its width back.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_render::Renderer;
use diacraft_text::ShownText;
use serde_json::{Value, json};

use super::excalidraw_write::{Saved, font, rect_px, saved};
use crate::io::formats::drawiofile::drawio_save_shapes::{letter, one_page};
use crate::{run, support::native_common::Dir};

/// The share of a text element's width that its words may reach before they are broken.
const ALLOWANCE: f64 = 1.15;

/// A text element of `words` in family `family`, `width` px wide, `id`, in the container `container` or on its own.
fn text(id: &str, at: [f64; 2], width: f64, family: u8, words: &str, container: Option<&str>, resizes: bool) -> Value {
    let lines = words.split('\n').count();
    json!({"id":id,"type":"text","x":at[0],"y":at[1],"width":width,"height":25 * lines,"text":words,"originalText":words,"fontSize":20,
        "fontFamily":family,"textAlign":if container.is_some() { "center" } else { "left" },"verticalAlign":if container.is_some() { "middle" } else { "top" },
        "containerId":container,"autoResize":resizes,"lineHeight":1.25})
}

/// A box that holds the text `label`, `width` px wide, at `top`.
fn holder(id: &str, label: &str, width: f64, top: f64) -> Value {
    json!({"id":id,"type":"rectangle","x":0,"y":top,"width":width,"height":60,"boundElements":[{"type":"text","id":label}]})
}

/// Labels and free texts as the source editor saves them: each text is as wide as its longest line in the editor's own face, which is narrower than the face that stands in for it.
/// Comic Shanns (8) is 0.55 of the size wide per letter, Nunito (6) and Excalifont (5) are narrower by a few pixels.
fn scene() -> Vec<Value> {
    vec![
        holder("r1", "t1", 120.0, 0.0),
        text("t1", [5.0, 17.5], 110.0, 8, "PostgreSQL", Some("r1"), true),
        json!({"id":"a1","type":"arrow","x":200,"y":30,"width":300,"height":0,"points":[[0,0],[300,0]],"boundElements":[{"type":"text","id":"t2"}]}),
        text("t2", [267.5, 17.5], 165.0, 8, "Redirect Writes", Some("a1"), true),
        text("t3", [0.0, 120.0], 110.0, 8, "PostgreSQL", None, false),
        holder("r2", "t4", 120.0, 200.0),
        text("t4", [9.5, 217.5], 101.0, 6, "PostgreSQL", Some("r2"), true),
        holder("r3", "t5", 120.0, 280.0),
        text("t5", [22.0, 297.5], 76.0, 5, "PostgreSQL", Some("r3"), true),
        holder("r4", "t6", 140.0, 360.0),
        text("t6", [9.5, 368.0], 121.0, 8, "Faster\nLocal Reads", Some("r4"), true),
        text("t7", [200.0, 120.0], 121.0, 8, "Faster\nLocal Reads", None, true),
    ]
}

/// The scene opened as a drawing.
fn opened() -> Session {
    let file = json!({"type":"excalidraw","version":2,"elements":scene()});
    opened_from(&serde_json::to_vec(&file).unwrap())
}

/// The drawing that the scene file `bytes` opens as, its formulas worked out.
fn opened_from(bytes: &[u8]) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let path = dir.write("wrap.excalidraw", bytes);
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The shapes of the text elements of the scene, which the reader numbers from 1 in the order of the file, with the element.
fn texts() -> Vec<(u32, Value)> {
    (1..).zip(scene()).filter(|(_, e)| e["type"] == "text").collect()
}

/// The lines that the text of shape `id` of the first page is drawn in.
fn drawn(doc: &Document, id: u32) -> Vec<String> {
    let page = doc.first_foreground_page().expect("a page").id;
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    let made = renderer.shape_text_at(doc, page, &at).expect("a text");
    let shown = ShownText::new(&made.runs);
    made.laid.lines.iter().map(|line| shown.of(line.chars.clone()).trim_end().to_owned()).collect()
}

/// The element of a save that the element `id` of the source became.
fn element<'a>(written: &'a Saved, id: &str) -> &'a Value {
    written.elements().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("no element {id}"))
}

#[test]
fn a_text_is_drawn_in_the_lines_of_its_file() {
    let s = opened();
    let doc = s.document().unwrap();
    for (id, e) in texts() {
        let lines: Vec<&str> = e["text"].as_str().unwrap().split('\n').collect();
        assert_eq!(drawn(doc, id), lines, "{}", e["id"]);
    }
}

/// Whether two scenes say the same, their numbers within a thousandth of a pixel.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-3,
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(name, a)| b.get(name).is_some_and(|b| same(a, b))),
        _ => a == b,
    }
}

/// Two saves without a change give the same file, with the widths of the source, and a free text with a fixed width keeps it.
#[test]
fn a_save_keeps_the_width_of_a_label_and_of_a_fixed_text() {
    let s = opened();
    let first = saved(s.document().unwrap());
    for (_, e) in texts() {
        let written = element(&first, e["id"].as_str().unwrap());
        assert!((written["width"].as_f64().unwrap() - e["width"].as_f64().unwrap()).abs() < 1e-3, "{written}");
        assert_eq!(written["text"], e["text"], "{written}");
        assert_eq!(written["originalText"], e["text"], "{written}");
        // Only a free text that resizes itself does so again: a label and a text with a fixed width are written without.
        let resizes = e["containerId"].is_null() && e["autoResize"] == json!(true);
        assert_eq!(written["autoResize"], json!(resizes), "{written}");
    }
    assert_eq!(element(&first, "t3")["containerId"], Value::Null);
    let again = saved(opened_from(&first.bytes).document().unwrap());
    assert!(same(&first.scene, &again.scene), "{}\n{}", first.scene, again.scene);
}

/// A longer text that a person types wraps within the share of the element's width that its words may reach, and is written as it is drawn.
#[test]
fn a_longer_label_that_is_typed_wraps() {
    let mut s = opened();
    let typed = "A much longer label that a person types";
    run(&mut s, "shape.set_text", json!({"page": 1, "id": 2, "text": typed}));
    let doc = s.document().unwrap();
    let lines = drawn(doc, 2);
    assert!(lines.len() > 2, "{lines:?}");
    let written = saved(doc);
    let label = element(&written, "t1");
    assert_eq!(label["originalText"], json!(typed), "{label}");
    assert_eq!(label["text"].as_str().unwrap().split('\n').count(), lines.len(), "{label}");
    assert!(label["width"].as_f64().unwrap() <= 110.0 * ALLOWANCE, "{label}");
}

/// The block follows its shape when the shape is made narrower, and when it is made wider.
#[test]
fn the_block_of_a_label_follows_its_shape() {
    let mut s = opened();
    for (width, lines) in [("0.5 in", 3), ("3 in", 1)] {
        run(&mut s, "sheet.set_cell", json!({"id": 2, "cell": "Width", "formula": width}));
        assert_eq!(drawn(s.document().unwrap(), 2).len(), lines, "{width}");
    }
}

/// Stencils and readers of other formats make a block that grows with its words for a label that does not wrap. In the element of its box such a text is as wide as
/// its lines, not as its shape.
#[test]
fn a_boxs_own_text_is_written_as_wide_as_its_lines() {
    let shape = font(rect_px(1, 0.0, 0.0, 200.0, 100.0), "DejaVu Sans", 12.0)
        .text("Hi")
        .formula("TxtWidth", "MAX(Width,TEXTWIDTH(TheText))", "2.083333333")
        .formula("TxtPinX", "Width*0.5", "1.041666667")
        .formula("TxtLocPinX", "TxtWidth*0.5", "1.041666667");
    let written = saved(&one_page(letter().shape(shape)));
    let text = written.at(1, "text");
    assert!(text["width"].as_f64().unwrap() < 100.0, "{text}");
}
