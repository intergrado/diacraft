//! **Words that are hidden here are not in the file another program draws**. A label that a data graphic hides, a text hidden in a drawing opened from an `.odg` and
//! the own text of a group leave the paragraphs of the file with the save, are there and hidden when DiaCraft opens it, and are in the paragraphs again once they are shown. The drawings are
//! built by commands or written by hand from the standard (`odg_build.rs`).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Owner, Shape, SheetRef, TextPart, Value, WriteOrigin};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::io::formats::odgfile::odg_file::{four, refused, save};
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, rect};
use crate::{blank_session, run};

/// The words that are hidden. No other text of the drawings holds them.
const QUIET: &str = "quiet label";

/// The drawing part of a file's markup: what a program that knows nothing of DiaCraft draws. (The data of a shape is on its style, which stands before it.)
fn body(markup: &str) -> &str {
    &markup[markup.find("<office:body").expect("a body")..]
}

fn drawn(dir: &Dir, name: &str) -> String {
    body(&content_of(&dir.read(name))).to_owned()
}

/// `body` without the names of the graphic styles and with an empty paragraph in one form, whichever way it was written: what is left is the file's own.
fn unstyled(body: &str) -> String {
    let mut parts = body.split(" draw:style-name=\"");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str(part.split_once('"').map_or("", |(_, rest)| rest));
    }
    out.replace("></text:p>", "/>")
}

/// The file `name` opened in a session of its own.
fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

/// The shape `id` of the first page, at any depth.
#[track_caller]
fn shape(doc: &Document, id: u32) -> &Shape {
    let mut stack: Vec<&Arc<Shape>> = doc.pages.get(0).unwrap().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return shape;
        }
        stack.extend(shape.children.iter());
    }
    panic!("no shape {id}")
}

fn plain(shape: &Shape) -> String {
    shape.text.iter().flat_map(|text| text.parts.iter()).filter_map(|part| if let TextPart::Chars(c) = part { Some(&**c) } else { None }).collect()
}

/// Whether the own `HideText` of `shape` is there and not 0.
fn hidden(shape: &Shape) -> bool {
    shape.sheet.cell("HideText").and_then(|c| c.value.as_ref()?.number()).is_some_and(|n| n != 0.0)
}

/// Hides the text of the shape `id` of the first page, or shows it, as a file or a data graphic does: the cell is written straight, for `sheet.set_cell` refuses it.
fn hide(s: &mut Session, id: u32, hidden: bool) {
    s.edit("test: the text hidden", |doc| {
        let page = Owner::Page(doc.pages.get(0).unwrap().id);
        let shape = SheetRef::Shape(doc.find_shape(page, id).unwrap());
        let edit = CellEdit::Cell(Cell::constant(Value::from_text(if hidden { "1" } else { "0" })));
        doc.write_batch(vec![(shape, CellWrite { addr: CellAddr::direct("HideText"), edit, origin: WriteOrigin::AutomationForce })]).unwrap();
        Ok(())
    })
    .unwrap();
}

/// The words of shape `id` in the session and in the file `name` opened again, and whether each hides them.
#[track_caller]
fn assert_words(what: &str, s: &Session, dir: &Dir, name: &str, (id, is_hidden): (u32, bool)) {
    let again = opened(dir, name);
    for (whose, s) in [("the session", s), ("the file opened again", &again)] {
        let shape = shape(doc(s), id);
        assert_eq!((plain(shape).as_str(), hidden(shape)), (QUIET, is_hidden), "{what}: {whose}");
    }
}

/// **A label that a data graphic hides**: the shape is a group from then on, and no paragraph of the file holds its words, in the drawing's own file and in one saved anew. The graphic
/// set to show the text again brings them back.
#[test]
fn a_label_that_a_data_graphic_hides_is_in_no_paragraph_until_the_graphic_shows_it() {
    let dir = Dir::new();
    let mut s = blank_session();
    let made = run(&mut s, "shape.drop", json!({ "master": "process", "stencil": "flowchart", "page": 1, "x": 3.0, "y": 5.0 }));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": QUIET }));
    run(&mut s, "shapedata.define", json!({ "id": id, "fields": [{ "label": "Cost", "type": "number", "value": "3" }] }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(drawn(&dir, "a.odg").matches(QUIET).count(), 1, "the label shows");
    run(&mut s, "data_graphic.define", json!({ "name": "Quiet", "hides_text": true, "items": [{ "type": "text", "field": "{Cost}" }] }));
    run(&mut s, "data_graphic.apply", json!({ "graphic": "Quiet", "ids": [id] }));
    assert!(hidden(shape(doc(&s), id)) && !shape(doc(&s), id).children.is_empty(), "the graphic hides the label of a group");
    save(&mut s);
    assert!(!drawn(&dir, "a.odg").contains(QUIET), "saved into the file: {}", drawn(&dir, "a.odg"));
    assert_words("saved into the file", &s, &dir, "a.odg", (id, true));
    run(&mut s, "data_graphic.edit", json!({ "name": "Quiet", "hides_text": false }));
    save(&mut s);
    assert_eq!(drawn(&dir, "a.odg").matches(QUIET).count(), 1, "shown again: {}", drawn(&dir, "a.odg"));
    assert_words("shown again", &s, &dir, "a.odg", (id, false));
    run(&mut s, "data_graphic.edit", json!({ "name": "Quiet", "hides_text": true }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    assert!(!drawn(&dir, "b.odg").contains(QUIET), "a file of its own: {}", drawn(&dir, "b.odg"));
    assert_words("a file of its own", &s, &dir, "b.odg", (id, true));
}

/// **A text hidden in a drawing another program wrote**: the save in place empties its paragraph, and the save that shows it again writes the paragraph as it was; the rest of the drawing is the
/// file's own. The check after each save finds no difference.
#[test]
fn a_text_hidden_in_an_opened_drawing_leaves_its_paragraph_and_comes_back_to_it() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&[rect("Q", (2.0, 3.0, 4.0, 2.0), QUIET), rect("N", (12.0, 3.0, 4.0, 2.0), "loud")].concat());
    let mut s = open_drawing(&dir, &drawing);
    let was = drawn(&dir, "a.odg");
    let id = id_of(doc(&s), 0, "Q");
    hide(&mut s, id, true);
    save(&mut s);
    assert_eq!(unstyled(&drawn(&dir, "a.odg")), unstyled(&was.replace(QUIET, "")), "the words are gone, and nothing else");
    assert_words("hidden", &s, &dir, "a.odg", (id, true));
    hide(&mut s, id, false);
    save(&mut s);
    assert_eq!(unstyled(&drawn(&dir, "a.odg")), unstyled(&was), "the paragraph as at first");
    assert_words("shown", &s, &dir, "a.odg", (id, false));
    // A session that opens the file with the words hidden shows them as well.
    hide(&mut s, id, true);
    save(&mut s);
    let mut other = opened(&dir, "a.odg");
    hide(&mut other, id, false);
    save(&mut other);
    assert_eq!(unstyled(&drawn(&dir, "a.odg")), unstyled(&was), "the paragraph as at first, by another session");
    assert_words("shown by another session", &other, &dir, "a.odg", (id, false));
}

/// **A group's own text in an opened drawing**, hidden, shown and hidden again by saves in place; a hidden text of a member goes the same way.
#[test]
fn the_text_of_a_group_and_of_its_member_leave_the_file_when_they_are_hidden() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let ids = [id_of(doc(&s), 0, "B"), id_of(doc(&s), 0, "D")];
    run(&mut s, "shape.set_text", json!({ "id": ids[0], "text": "quiet member" }));
    let group = u32::try_from(run(&mut s, "shape.group", json!({ "ids": ids }))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.rename", json!({ "id": group, "name": "Pumps" }));
    run(&mut s, "shape.set_text", json!({ "id": group, "text": QUIET }));
    save(&mut s);
    assert_eq!(drawn(&dir, "a.odg").matches("quiet").count(), 2, "both show: {}", drawn(&dir, "a.odg"));
    for is_hidden in [true, false, true] {
        let what = format!("hidden {is_hidden}");
        hide(&mut s, group, is_hidden);
        hide(&mut s, ids[0], is_hidden);
        save(&mut s);
        let markup = content_of(&dir.read("a.odg"));
        let shown = if is_hidden { 0 } else { 2 };
        assert_eq!(body(&markup).matches("quiet").count(), shown, "{what}: {markup}");
        assert_eq!(markup.matches(":face=\"text\"").count(), usize::from(!is_hidden), "{what}: a face only for words that show: {markup}");
        assert_words(&what, &s, &dir, "a.odg", (group, is_hidden));
        assert_eq!(plain(shape(doc(&opened(&dir, "a.odg")), ids[0])), "quiet member", "{what}: the member's words");
        let bytes = dir.read("a.odg");
        save(&mut s);
        assert_eq!(dir.read("a.odg"), bytes, "{what}: the session saves again");
    }
}

/// **A cell that a master gives hides a text too**: a Class whose menu shows its stereotype and hides it again writes the keyword and takes it out.
#[test]
fn a_keyword_that_a_master_hides_again_leaves_the_file() {
    const KEYWORD: &str = "\u{ab}Stereotype\u{bb}";
    let dir = Dir::new();
    let mut s = blank_session();
    let made = run(&mut s, "shape.drop", json!({ "master": "uml-class.class", "stencil": "uml-class", "page": 1, "x": 4.0, "y": 6.0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    for (formula, shown) in [("TRUE", 1), ("FALSE", 0)] {
        run(&mut s, "sheet.set_cell", json!({ "id": made["id"], "page": 1, "cell": "User.StereoType", "formula": formula }));
        run(&mut s, "file.save", json!({}));
        assert_eq!(drawn(&dir, "a.odg").matches(KEYWORD).count(), shown, "{formula}: {}", drawn(&dir, "a.odg"));
        let again = opened(&dir, "a.odg");
        let class = shape(doc(&again), u32::try_from(made["id"].as_u64().unwrap()).unwrap());
        let mut stack: Vec<&Shape> = vec![class];
        let mut words = Vec::new();
        while let Some(shape) = stack.pop() {
            words.push(plain(shape));
            stack.extend(shape.children.iter().map(|s| &**s));
        }
        assert!(words.iter().any(|w| w == KEYWORD), "{formula}: the keyword is the shape's: {words:?}");
    }
}

/// **A flat file**: the words of a hidden shape go to the data on its style, as in a package. A group has no place there for words it hides, and the save says so and writes nothing.
#[test]
fn a_flat_file_keeps_the_hidden_words_of_a_shape_and_refuses_those_of_a_group() {
    let dir = Dir::new();
    let group = format!("<draw:g draw:name=\"Pump\">{}{}</draw:g>", rect("A", (2.0, 8.0, 2.0, 1.0), ""), rect("B", (6.0, 8.0, 2.0, 1.0), ""));
    let drawing = Drawing::new().page(&format!("{}{group}", rect("Q", (2.0, 3.0, 4.0, 2.0), QUIET)));
    let mut s = open_bytes_in(&dir, "a.fodg", &drawing.flat_bytes());
    let flat = |dir: &Dir| String::from_utf8(dir.read("a.fodg")).unwrap();
    let was = flat(&dir);
    let (id, pump) = (id_of(doc(&s), 0, "Q"), id_of(doc(&s), 0, "Pump"));
    hide(&mut s, id, true);
    save(&mut s);
    assert!(!body(&flat(&dir)).contains(QUIET), "{}", flat(&dir));
    assert_words("a flat file", &s, &dir, "a.fodg", (id, true));
    hide(&mut s, id, false);
    save(&mut s);
    assert_eq!(unstyled(body(&flat(&dir))), unstyled(body(&was)), "the paragraph as at first");
    run(&mut s, "shape.set_text", json!({ "id": pump, "text": "pump house" }));
    save(&mut s);
    let bytes = dir.read("a.fodg");
    hide(&mut s, pump, true);
    let said = refused(&mut s);
    assert!(said.contains("the group \"Pump\"") && said.contains("a flat file keeps none of it") && said.ends_with("Nothing was written."), "{said}");
    assert_eq!(dir.read("a.fodg"), bytes, "nothing was written");
}
