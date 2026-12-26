//! Words that a file places nowhere along the height, through the engine: a save says where they stand only when a person did
//! something that would move them.

use diacraft_doc::Shape;
use diacraft_engine::Session;
use serde_json::json;

use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing};
use crate::{check_session, run};

/// The `B`, and a default graphic style that says nothing.
const B: &str = r#"<style:style style:name="B" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" fo:wrap-option="wrap" fo:padding-top="0.5cm" fo:padding-bottom="0.2cm" fo:padding-left="0.3cm" fo:padding-right="0.4cm" draw:auto-grow-height="false" draw:auto-grow-width="false"/></style:style>"#;

/// The text box with words, and an empty rectangle beside it, both of `B`.
fn drawing() -> Drawing {
    let at = |x: u32| format!(r#"draw:style-name="B" svg:x="{x}cm" svg:y="2cm" svg:width="4cm" svg:height="6cm""#);
    let shapes = format!(
        r#"<draw:frame {}><draw:text-box><text:p>Alpha beta</text:p></draw:text-box></draw:frame><draw:rect {}><text:p/></draw:rect>"#,
        at(2),
        at(8)
    );
    Drawing { auto: B.to_owned(), ..Drawing::new() }
        .common(r#"<style:default-style style:family="graphic"><style:graphic-properties/></style:default-style>"#)
        .page(&shapes)
}

fn shapes(s: &Session) -> Vec<Shape> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| Shape::clone(shape)).collect()
}

/// The shape's own `VerticalAlign`, -1 for no cell.
fn align(shape: &Shape) -> f64 {
    shape.sheet.cell("VerticalAlign").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(-1.0)
}

/// The drawing saved as `name`, the content it wrote and that file opened.
fn saved(dir: &Dir, s: &mut Session, name: &str) -> (String, Session) {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    check_session(&t).unwrap();
    (content_of(&dir.read(name)), t)
}

/// The attributes `draw:textarea-vertical-align` of the file, in order.
fn said(content: &str) -> Vec<&str> {
    content.split("draw:textarea-vertical-align=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect()
}

fn type_words(s: &mut Session, id: u32, words: &str) {
    run(s, "shape.set_text", json!({ "id": id, "text": words }));
}

#[test]
fn odg_unplaced_words_saved_with_no_edit_keep_the_bytes_of_the_file() {
    let dir = Dir::new();
    let drawing = drawing();
    let mut s = open_drawing(&dir, &drawing);
    assert_eq!(align(&shapes(&s)[0]), 0.0);
    let before = dir.read("a.odg");
    let (content, t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(content, content_of(&before));
    assert!(said(&content).is_empty(), "{content}");
    assert_eq!(align(&shapes(&t)[0]), 0.0);
}

#[test]
fn odg_unplaced_words_that_are_only_changed_say_nothing_of_their_place() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let id = shapes(&s)[0].id;
    type_words(&mut s, id, "gamma");
    let (content, t) = saved(&dir, &mut s, "b.odg");
    assert!(said(&content).is_empty(), "{content}");
    assert_eq!(align(&shapes(&t)[0]), 0.0);
}

#[test]
fn odg_unplaced_words_that_a_person_places_in_the_middle_say_middle() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let id = shapes(&s)[0].id;
    run(&mut s, "sheet.set_cells", json!({ "id": id, "writes": [{ "cell": "VerticalAlign", "formula": "1" }] }));
    let (content, t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(said(&content), ["middle"], "{content}");
    assert_eq!(align(&shapes(&t)[0]), 1.0);
}

#[test]
fn odg_unplaced_words_typed_into_an_empty_shape_of_the_file_stand_in_the_middle() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let empty = shapes(&s)[1].id;
    assert_eq!(align(&shapes(&s)[1]), -1.0, "no words to place");
    type_words(&mut s, empty, "Beta");
    let (content, t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(said(&content), ["middle"], "{content}");
    let read = shapes(&t);
    assert_eq!(align(&read[1]), 1.0);
    assert_eq!(align(&read[0]), 0.0, "the words that stood at the top stay there");
}

#[test]
fn odg_unplaced_words_of_a_shape_drawn_into_the_file_stand_in_the_middle() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let new = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 5.0], [2.5, 6.0]] }))["id"].as_u64().unwrap();
    type_words(&mut s, u32::try_from(new).unwrap(), "Beta");
    let (content, t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(said(&content), ["middle"], "{content}");
    assert_eq!(align(&shapes(&t)[2]), 1.0);
}

#[test]
fn odg_unplaced_words_of_a_drawing_made_here_stay_in_the_middle() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let new = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 5.0], [2.5, 6.0]] }))["id"].as_u64().unwrap();
    type_words(&mut s, u32::try_from(new).unwrap(), "Beta");
    let (_, t) = saved(&dir, &mut s, "b.odg");
    assert_ne!(align(&shapes(&t)[0]), 0.0);
    let root =
        t.document().unwrap().style(0).unwrap().sheet.cell("VerticalAlign").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    assert_eq!(root, Some(1.0));
}

#[test]
fn odg_unplaced_words_taken_out_are_saved_at_the_top() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let id = shapes(&s)[0].id;
    type_words(&mut s, id, "");
    let (content, t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(said(&content), ["top"], "{content}");
    assert_eq!(align(&shapes(&t)[0]), 0.0);
}

/// A copy is a new element with data of its own: the save says the top on it, or a read of the file would take it for a shape of an older build.
#[test]
fn odg_unplaced_words_of_a_shape_that_is_copied_stay_at_the_top() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let id = shapes(&s)[0].id;
    run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    let (content, t) = saved(&dir, &mut s, "b.odg");
    let read = shapes(&t);
    assert_eq!((align(&read[0]), align(&read[2])), (0.0, 0.0), "{content}");
}

/// The style `standard` places the words of a shape that names no style of its own, for a read of the file: it gives such a shape no top. The copy of a shape that
/// stands on `standard` names none, and says the top itself.
#[test]
fn odg_words_at_the_top_by_the_style_standard_stay_there_on_a_copy() {
    let dir = Dir::new();
    let on_standard = B.replace(r#"style:family="graphic""#, r#"style:family="graphic" style:parent-style-name="standard""#);
    let standard =
        r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="top"/></style:style>"#;
    let mut s = open_drawing(&dir, &Drawing { auto: on_standard, ..drawing() }.common(standard));
    let id = shapes(&s)[0].id;
    run(&mut s, "edit.copy", json!({ "ids": [id] }));
    run(&mut s, "edit.paste", json!({ "x": 3.6, "y": 3 }));
    let shown = |s: &mut Session, at: usize| {
        let id = shapes(s)[at].id;
        run(s, "sheet.cell", json!({ "id": id, "cell": "VerticalAlign" }))["value"].clone()
    };
    let before = [shown(&mut s, 0), shown(&mut s, 2)];
    let (content, mut t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(before, [shown(&mut t, 0), shown(&mut t, 2)], "{content}");
    assert_eq!(before[0], before[1]);
}

/// A shape that a person changes to a master is saved with that master in DiaCraft's data, which a read takes for a shape that we drew: the save names the top
/// on it.
#[test]
fn odg_unplaced_words_of_a_shape_changed_to_a_master_stay_at_the_top() {
    let dir = Dir::new();
    let shape = r#"<draw:rect draw:style-name="B" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm"><text:p>Alpha beta</text:p></draw:rect>"#;
    let mut s = open_drawing(&dir, &Drawing { auto: B.to_owned(), ..Drawing::new() }.page(shape));
    let id = shapes(&s)[0].id;
    run(&mut s, "shape.change", json!({ "ids": [id], "master": "ellipse" }));
    let (content, again) = saved(&dir, &mut s, "b.odg");
    assert!(content.contains("diacraft:master="), "{content}");
    assert_eq!(shapes(&again).iter().map(align).collect::<Vec<_>>(), [0.0], "{content}");
}
