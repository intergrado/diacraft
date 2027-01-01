//! Two shapes of a page that hold one id, as another program can write them: a name means the first shape that holds it. A save that changes the order of the page leaves every reference on the shape
//! it meant, by an id of its own for each shape that would now stand before that one.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_odg::{WriteError, Written};

use super::super::write_glue::glue_end;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real};

/// A place on the page for an end, centimetres from its lower left.
const PLACE: (f64, f64) = (6.0, 20.0);

/// The words of the refusal of a glue that the file would give to another shape.
const HELD: &str = "an earlier shape of the page holds";

/// A shape of the name `name`, whose ids are `ids` as written, `x` centimetres from the left.
fn shape(name: &str, ids: &str, x: u32) -> String {
    format!(
        r#"<draw:custom-shape {ids} draw:name="{name}" svg:x="{x}cm" svg:y="3cm" svg:width="3cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#
    )
}

fn both(id: &str) -> String {
    format!(r#"xml:id="{id}" draw:id="{id}""#)
}

/// The connector `name`, glued from the right side of the shape `from` to the left side of the shape `to`.
fn joining(name: &str, from: &str, to: &str) -> String {
    format!(
        r#"<draw:connector draw:name="{name}" draw:start-shape="{from}" draw:start-glue-point="1" draw:end-shape="{to}" draw:end-glue-point="3" svg:x1="4cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" svg:d="M 4000 4000 h 3000" svg:viewBox="0 0 3001 1"/>"#
    )
}

/// A (`s`), B (`b`), C (`s` again) and the connector from A to B: the shapes 1 to 4.
fn repeated() -> String {
    [shape("A", &both("s"), 1), shape("B", &both("b"), 7), shape("C", &both("s"), 13), joining("c", "s", "b")].concat()
}

/// Puts the shape `id` of the page at the place `to` among its shapes.
fn put(doc: &mut Document, id: u32, to: usize) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let shape = page.shapes.remove(at).unwrap();
    page.shapes.insert(to, shape).unwrap();
}

fn take_away(doc: &mut Document, id: u32) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    page.shapes.remove(at);
}

/// The connections of the page: the connector's name, the cell of its end, the name of the shape and the part.
fn glue(doc: &Document) -> Vec<(String, String, String, Option<u32>)> {
    let page = doc.pages.get(0).unwrap();
    let mut names = std::collections::HashMap::new();
    let mut rest: Vec<_> = page.shapes.iter().collect();
    while let Some(shape) = rest.pop() {
        names.insert(shape.id, shape.name.as_deref().unwrap_or("none").to_owned());
        rest.extend(shape.children.iter());
    }
    let name = |id: u32| names.get(&id).cloned().unwrap_or_else(|| "none".to_owned());
    let mut rows: Vec<_> =
        page.connects.iter().map(|c| (name(c.from_sheet), c.from_cell.as_deref().unwrap_or("").to_owned(), name(c.to_sheet), c.to_part)).collect();
    rows.sort();
    rows
}

/// The value of the attribute `attribute` on the start tag of the element of the name `name`.
fn attribute(content: &str, name: &str, attribute: &str) -> Option<String> {
    let at = content.find(&format!(r#"draw:name="{name}""#)).unwrap();
    let open = content[..at].rfind('<').unwrap();
    let tag = &content[open..open + content[open..].find('>').unwrap()];
    let from = tag.find(&format!(r#" {attribute}=""#))? + attribute.len() + 3;
    Some(tag[from..].split('"').next().unwrap().to_owned())
}

/// Both ids of the element of the name `name`, one value when they are equal.
#[track_caller]
fn id_of(saved: &Written, name: &str) -> String {
    let content = part(&saved.bytes, "content.xml");
    let ids = ["xml:id", "draw:id"].map(|id| attribute(&content, name, id));
    assert_eq!(ids[0], ids[1], "{name}");
    ids[0].clone().unwrap()
}

/// Saves the drawing and holds the file to its glue; a save of the same drawing, or of the file read again, is no edit.
#[track_caller]
fn keeps(case: &str, o: &Open) -> Written {
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{case}: {refused}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(glue(&back.doc), glue(&o.doc), "{case}");
    let again = real(&o.doc, &saved.bytes, &saved.index).unwrap_or_else(|refused| panic!("{case}, saved again: {refused}"));
    assert!(!again.edited && again.bytes == saved.bytes, "{case}: the same drawing, saved into the file it made");
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited, "{case}: the file read again is no edit");
    saved
}

#[track_caller]
fn refused(case: &str, o: &Open) {
    match real(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert!(words.contains(HELD), "{case}: {words}"),
        other => panic!("{case}: {:?}", other.map(|saved| saved.edited)),
    }
}

/// **The shape that a connector is glued to is brought to the front**, behind which the other holder of its id then stands: the connector stays on it, with its glue as it was, and with an end glued
/// anew in the same save.
#[test]
fn a_shape_brought_to_the_front_keeps_its_connector() {
    for (case, to, own) in [
        ("the glue as it was", None, "id1"),
        // (A save counts one id for each end that it glues, whether the shape has one or not.)
        ("glued anew to another point", Some((1, 101)), "id2"),
        ("glued anew to the whole shape", Some((1, 3)), "id2"),
    ] {
        let mut o = open(&Drawing::a4().page(&repeated()));
        if to.is_some() {
            glue_end(&mut o.doc, 4, true, to, PLACE);
        }
        put(&mut o.doc, 1, 3);
        let saved = keeps(case, &o);
        assert_eq!(["A", "B", "C"].map(|name| id_of(&saved, name)), ["s", "b", own], "{case}");
        assert_eq!(attribute(&part(&saved.bytes, "content.xml"), "c", "draw:start-shape").as_deref(), Some("s"), "{case}");
    }
}

/// The other holder of the id is sent to the back, alone and before a third holder; and a new connector is glued to the first in the same save.
#[test]
fn a_shape_sent_to_the_back_does_not_take_the_connector_of_another() {
    let mut o = open(&Drawing::a4().page(&repeated()));
    put(&mut o.doc, 3, 0);
    let saved = keeps("one other", &o);
    assert_eq!(["A", "C"].map(|name| id_of(&saved, name)), ["s", "id1"]);

    let mut o = open(&Drawing::a4().page(&[repeated(), shape("D", &both("s"), 17), shape("E", &both("s"), 21)].concat()));
    put(&mut o.doc, 5, 0);
    put(&mut o.doc, 3, 0);
    let saved = keeps("two of three others", &o);
    assert_eq!(["A", "C", "D", "E"].map(|name| id_of(&saved, name)), ["s", "id1", "id2", "s"], "the last stays behind A, and keeps the id");
}

/// The first holder is a member of a group that is brought to the front, or the other is a member of one that is sent to the back.
#[test]
fn a_member_of_a_group_that_changes_its_place_keeps_its_connector() {
    let group = |members: &str| format!(r#"<draw:g draw:name="G">{members}{}</draw:g>"#, shape("M", "", 17));
    let [a, b, c] = [shape("A", &both("s"), 1), shape("B", &both("b"), 7), shape("C", &both("s"), 13)];
    let mut o = open(&Drawing::a4().page(&[&group(&a), &b, &c, &joining("c", "s", "b")].map(String::as_str).concat()));
    put(&mut o.doc, 1, 3);
    let saved = keeps("the first", &o);
    assert_eq!(["A", "C"].map(|name| id_of(&saved, name)), ["s", "id1"]);

    let mut o = open(&Drawing::a4().page(&[&a, &b, &group(&c), &joining("c", "s", "b")].map(String::as_str).concat()));
    put(&mut o.doc, 3, 0);
    let saved = keeps("the other", &o);
    assert_eq!(["A", "C"].map(|name| id_of(&saved, name)), ["s", "id1"]);
}

/// **The first holder is taken away**: the other holds the id alone, and an end is glued to it by that id in the same save, for no shape of the file made holds it before.
#[test]
fn the_other_holder_is_named_by_the_id_when_the_first_is_taken_away() {
    for (case, to) in [("the end is free", None), ("the end is glued to the other", Some((3, 101)))] {
        let mut o = open(&Drawing::a4().page(&repeated()));
        glue_end(&mut o.doc, 4, true, to, PLACE);
        take_away(&mut o.doc, 1);
        let saved = keeps(case, &o);
        assert_eq!(id_of(&saved, "C"), "s", "{case}");
        assert_eq!(attribute(&part(&saved.bytes, "content.xml"), "c", "draw:start-shape").as_deref(), to.map(|_| "s"), "{case}");
    }
}

/// An order that leaves the first holder first, or one with no connector on it, changes no id; and so does an order that `draw:z-index` says, for the elements stay where they are.
#[test]
fn an_order_that_puts_no_other_holder_first_changes_no_id() {
    let z = |markup: String| {
        let mut at = 0;
        markup
            .split("draw:name=")
            .enumerate()
            .map(|(i, piece)| {
                if i == 0 {
                    piece.to_owned()
                } else {
                    at += 1;
                    format!(r#"draw:z-index="{}" draw:name={piece}"#, at - 1)
                }
            })
            .collect::<String>()
    };
    let unglued = [shape("A", &both("s"), 1), shape("B", &both("b"), 7), shape("C", &both("s"), 13), joining("c", "b", "b")].concat();
    for (case, markup, id, to) in [
        ("another shape to the front", repeated(), 2, 3),
        ("the first before the other", repeated(), 1, 1),
        ("no connector on it", unglued, 1, 3),
        ("by its z-index", z(repeated()), 1, 3),
    ] {
        let mut o = open(&Drawing::a4().page(&markup));
        put(&mut o.doc, id, to);
        let saved = keeps(case, &o);
        assert_eq!(["A", "B", "C"].map(|name| id_of(&saved, name)), ["s", "b", "s"], "{case}");
    }
}

/// **A page with no repeated id**: the element moves, and every element keeps its ids and the names it says.
#[test]
fn a_page_with_no_repeated_id_keeps_every_id_and_every_name() {
    let pieces = [shape("A", &both("a"), 1), shape("B", &both("b"), 7), shape("C", &both("c"), 13), joining("c", "a", "b")];
    let mut o = open(&Drawing::a4().page(&pieces.concat()));
    put(&mut o.doc, 1, 3);
    let saved = keeps("no id twice", &o);
    let [a, b, c, connector] = &pieces;
    // (A shape that a connector names and whose place moves is given its number, on a style of its own.)
    let content = part(&saved.bytes, "content.xml").replace(r#" draw:style-name="gr1""#, "").replace(r#" draw:style-name="gr2""#, "");
    let from = content.find("<draw:custom-shape ").unwrap();
    assert_eq!(content[from..].split("</draw:page>").next(), Some([b.as_str(), c, connector, a].concat().as_str()));
}

/// The id of its own is one that nothing in the package holds, in either part and on another page.
#[test]
fn the_id_given_is_free_in_the_whole_file() {
    let drawing = Drawing::a4().page(&[repeated(), shape("D", &both("id3"), 17)].concat()).page(&shape("E", r#"draw:id="id5""#, 1));
    let mut o = open(&drawing);
    put(&mut o.doc, 1, 3);
    assert_eq!(id_of(&keeps("in the content", &o), "C"), "id6");

    let empty = r#"style:page-layout-name="PM1"/>"#;
    assert!(drawing.masters.contains(empty));
    let master = drawing.masters.replacen(empty, &format!(r#"style:page-layout-name="PM1">{}</style:master-page>"#, shape("M", &both("id8"), 1)), 1);
    let mut o = open(&Drawing { masters: master, ..drawing });
    put(&mut o.doc, 1, 3);
    assert_eq!(id_of(&keeps("in the styles", &o), "C"), "id9");
}

/// A shape is named by its `xml:id`, or by its `draw:id` where it has no other: the attributes that hold the shared id are written, and no more.
#[test]
fn the_attributes_that_hold_the_shared_id_are_written_and_no_other() {
    for (case, ids, want) in [
        ("an xml:id alone", r#"xml:id="s""#, [Some("id1"), None]),
        ("a draw:id alone", r#"draw:id="s""#, [None, Some("id1")]),
        ("a draw:id of its own", r#"xml:id="s" draw:id="t""#, [Some("id1"), Some("t")]),
        ("named by another", r#"xml:id="t" draw:id="s""#, [Some("t"), Some("s")]),
    ] {
        let markup = [shape("A", &both("s"), 1), shape("B", &both("b"), 7), shape("C", ids, 13), joining("c", "s", "b")].concat();
        let mut o = open(&Drawing::a4().page(&markup));
        put(&mut o.doc, 1, 3);
        let content = part(&keeps(case, &o).bytes, "content.xml");
        assert_eq!(["xml:id", "draw:id"].map(|id| attribute(&content, "C", id)), want.map(|id| id.map(str::to_owned)), "{case}");
    }
}

/// **What refers to a shape by its id beside a connector**: an animation and an event stay on the shape they meant, with a connector on it and with none.
#[test]
fn an_animation_or_an_event_stays_on_the_shape_it_meant() {
    let moving = r#"<anim:par xmlns:anim="urn:oasis:names:tc:opendocument:xmlns:animation:1.0" xmlns:smil="urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0"><anim:animateMotion smil:targetElement="s"/></anim:par>"#;
    let unglued = [shape("A", &both("s"), 1), shape("B", &both("b"), 7), shape("C", &both("s"), 13)].concat();
    for (case, markup) in [("a connector and an animation", repeated()), ("an animation alone", unglued)] {
        let mut o = open(&Drawing::a4().page(&[markup, moving.to_owned()].concat()));
        put(&mut o.doc, 1, 2);
        let saved = keeps(case, &o);
        assert_eq!(["A", "C"].map(|name| id_of(&saved, name)), ["s", "id1"], "{case}");
        assert!(part(&saved.bytes, "content.xml").contains(moving), "{case}");
    }
}

/// **A reference that nothing says how to read** (another program's attribute, a link into the drawing, or the package's metadata): with a connector on the shape the save is refused in words, and with none it is as the
/// file had it.
#[test]
fn a_reference_that_cannot_be_placed_refuses_the_save_of_a_connector_on_the_shape() {
    let of_another = |markup: String| markup.replacen(r#"draw:name="B""#, r#"xmlns:their="urn:their" their:beside="s" draw:name="B""#, 1);
    let linked = |markup: String| {
        let at = markup.find("<draw:custom-shape xml:id=\"b\"").unwrap();
        let end = at + markup[at..].find("</draw:custom-shape>").unwrap() + "</draw:custom-shape>".len();
        format!(r##"{}<draw:a xlink:href="#s">{}</draw:a>{}"##, &markup[..at], &markup[at..end], &markup[end..])
    };
    let unglued = [shape("A", &both("s"), 1), shape("B", &both("b"), 7), shape("C", &both("s"), 13)].concat();
    let of_the_package = |markup: &str| {
        let about = r##"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="content.xml#s"/></rdf:RDF>"##;
        let mut drawing = Drawing::a4().page(markup);
        drawing.files.push(("manifest.rdf".to_owned(), about.as_bytes().to_vec()));
        drawing
    };
    let page = |markup: &str| Drawing::a4().page(markup);
    for (case, glued, alone) in [
        ("another program's attribute", page(&of_another(repeated())), page(&of_another(unglued.clone()))),
        ("a link into the drawing", page(&linked(repeated())), page(&linked(unglued.clone()))),
        ("the metadata of the package", of_the_package(&repeated()), of_the_package(&unglued)),
    ] {
        let mut o = open(&glued);
        put(&mut o.doc, 1, 3);
        refused(case, &o);
        let mut o = open(&alone);
        put(&mut o.doc, 1, 2);
        let saved = keeps(case, &o);
        assert_eq!(["A", "C"].map(|name| id_of(&saved, name)), ["s", "s"], "{case}");
    }
}
