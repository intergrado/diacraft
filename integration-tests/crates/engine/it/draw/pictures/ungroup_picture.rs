//! Ungroup of a picture that holds shapes: the shapes Convert to Group makes of an EMF, WMF, StarView
//! or SVG picture, or of an object that shows one, stand loose on the page in one step named Ungroup, with no question. A bitmap holds no shapes and is refused in the words of Convert to Group. Every file is built in code.

use diacraft_doc::{Document, ShapeType, TextPart};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, shape_with};
use diacraft_testkit::picture::SVG_GROUPED;
use serde_json::{Value, json};

use crate::draw::group::group::end_on_page;
use crate::draw::group::metafile_convert::{
    self, convert, group_id, insert_at, inserted, near, number, object_parts, polygon, red_brush, shape_of, v30_emf, with_object,
};
use crate::draw::group::stencil_picture::{PNG_WORDS, opened};
use crate::draw::pictures::pictures::real_png;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::emf_build::*;
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

/// A filled rectangle, an ellipse, a dashed line and a text, as the program that saved it drew them.
fn four_shapes() -> Vec<u8> {
    let mut records = red_brush();
    records.push(polygon(&[[2, 2], [22, 2], [22, 14], [2, 14]]));
    records.push(r(42, &i32s(&[30, 2, 50, 14])));
    let mut dashed = u32s(&[2, 1]);
    dashed.extend(i32s(&[1, 0]));
    dashed.extend(u32s(&[0]));
    records.extend([r(38, &dashed), r(37, &u32s(&[2])), r(27, &i32s(&[2, 30])), r(54, &i32s(&[60, 30]))]);
    records.extend([font_record(3, -8, "Arial", 0, 0), r(37, &u32s(&[3])), r(22, &u32s(&[24])), r(18, &u32s(&[1]))]);
    records.push(text_record([40, 36], "abc", &[5, 5, 5], 0));
    emf(&records)
}

fn top(d: &Document) -> Vec<u32> {
    d.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn ids_of(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn words_of(shape: &diacraft_doc::Shape) -> String {
    let text = shape.text.as_ref().expect("the text");
    text.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect()
}

fn pattern(shape: &diacraft_doc::Shape, name: &str) -> f64 {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a number")
}

fn ungroup(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "shape.ungroup", json!({"ids": ids}))
}

fn last_step(s: &Session) -> Option<&str> {
    s.history().and_then(|h| h.next_undo_label())
}

/// The words Ungroup is refused in, with nothing changed and no undo step.
fn refused(s: &mut Session, ids: &[u32]) -> String {
    let before = snapshot(s);
    let words = match s.execute("shape.ungroup", &json!({"ids": ids})).expect_err("the call is refused") {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => other.to_string(),
    };
    let after = snapshot(s);
    assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps), "{words}: nothing changed");
    words
}

#[test]
fn ungroup_of_an_emf_picture_leaves_its_four_shapes_loose_on_the_page_in_one_step() {
    let (mut s, _dir, id) = inserted(&four_shapes());
    let picture = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;
    let answer = ungroup(&mut s, &[id]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    let loose = ids_of(&answer);
    assert_eq!(loose.len(), 4, "{answer}");
    assert_eq!(top(doc(&s)), loose, "the shapes stand on the page where the picture was, in their order, and the picture is gone");
    let shapes: Vec<_> = loose.iter().map(|id| shape_of(doc(&s), *id)).collect();
    assert!(shapes.iter().all(|shape| shape.kind == ShapeType::Shape && shape.children.is_empty()), "{answer}");
    assert_eq!(words_of(&shapes[3]), "abc");
    assert!((pattern(&shapes[2], "LinePattern") - 1.0).abs() > 0.5 && pattern(&shapes[2], "LinePattern") != 0.0, "the line is dashed");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one step");
    assert_eq!(last_step(&s), Some("Ungroup"));
    assert_eq!(check_session(&s), Ok(()));
    let loose_drawing = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &picture, "one Undo gives the picture back with its size");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &loose_drawing);

    // The shapes are the ones Convert to Group and then Ungroup make.
    let (mut two, _other, id) = inserted(&four_shapes());
    let made = convert(&mut two, &[id]);
    ungroup(&mut two, &[group_id(&made, 0)]);
    assert_eq!(doc(&two).pages.get(0).unwrap().shapes, doc(&s).pages.get(0).unwrap().shapes);
}

#[test]
fn a_picture_among_groups_is_taken_apart_with_them_in_one_step() {
    let (mut s, dir, first) = inserted(&v30_emf());
    let a = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let b = drop_shape(&mut s, "rectangle", 1.0, 3.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let second = insert_at(&mut s, &dir, "second.emf", &v30_emf(), (8.0, 2.0));
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;
    let answer = ungroup(&mut s, &[first, g, second]);
    assert_eq!(answer["ungrouped"], 3, "{answer}");
    let loose = ids_of(&answer);
    assert_eq!(loose.len(), 6, "{answer}");
    assert_eq!(top(doc(&s)).len(), 6, "nothing is left in a group");
    assert!([a, b].iter().all(|id| loose.contains(id)), "{answer}");
    assert!(![first, second].iter().any(|id| top(doc(&s)).contains(id)), "the pictures are gone");
    assert_eq!((snapshot(&s).undo_steps, last_step(&s)), (steps + 1, Some("Ungroup")));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

#[test]
fn a_picture_inside_a_group_gives_its_shapes_to_that_group() {
    let (mut s, _dir, id) = inserted(&v30_emf());
    let other = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [id, other]})));
    let answer = ungroup(&mut s, &[id]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    assert_eq!(top(doc(&s)), [g], "the group stays");
    let members: Vec<u32> = shape_of(doc(&s), g).children.iter().map(|shape| shape.id).collect();
    assert_eq!(members.len(), 3, "the rectangle and the two shapes of the picture");
    assert!(ids_of(&answer).iter().all(|loose| members.contains(loose)) && members.contains(&other), "{answer}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_svg_picture_is_taken_apart_as_a_metafile_is() {
    let (mut s, dir, emf) = inserted(&v30_emf());
    let svg = insert_at(&mut s, &dir, "grouped.svg", SVG_GROUPED, (8.0, 2.0));
    let steps = snapshot(&s).undo_steps;
    let answer = ungroup(&mut s, &[emf, svg]);
    assert_eq!(answer["ungrouped"], 2, "{answer}");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one step");
    assert!(![emf, svg].iter().any(|id| top(doc(&s)).contains(id)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_png_holds_no_shapes_and_is_refused_in_the_words_of_convert_to_group() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let png = insert_at(&mut s, &dir, "picture.png", &real_png(4, 2), (4.0, 5.0));
    let words = refused(&mut s, &[png]);
    assert!(words.ends_with(PNG_WORDS) && words.starts_with("the picture "), "{words}");

    let emf = insert_at(&mut s, &dir, "picture.emf", &v30_emf(), (2.0, 2.0));
    let rectangle = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    let words = refused(&mut s, &[png, rectangle]);
    assert!(words.ends_with(PNG_WORDS), "nothing is taken apart, so the picture's words are the answer: {words}");

    let answer = ungroup(&mut s, &[png, emf]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    assert_eq!(answer["skipped"][0]["id"], png, "{answer}");
    assert!(answer["skipped"][0]["says"].as_str().unwrap().ends_with(PNG_WORDS), "{answer}");
    assert!(top(doc(&s)).contains(&png), "the PNG stays as it is");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_picture_on_a_locked_layer_is_left_and_said() {
    let (mut s, dir, frozen) = inserted(&v30_emf());
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [frozen], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let words = refused(&mut s, &[frozen]);
    assert!(words.contains("Frozen"), "{words}");
    let open = insert_at(&mut s, &dir, "open.emf", &v30_emf(), (8.0, 2.0));
    let answer = ungroup(&mut s, &[frozen, open]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    assert_eq!(answer["skipped"][0]["id"], frozen, "{answer}");
    assert!(answer["skipped"][0]["says"].as_str().unwrap().contains("Frozen"), "{answer}");
    assert!(top(doc(&s)).contains(&frozen) && !top(doc(&s)).contains(&open));
}

#[test]
fn a_picture_that_cannot_be_deleted_is_left_and_said() {
    let (mut s, _dir, id) = inserted(&v30_emf());
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "LockDelete", "formula": "1"}));
    let words = refused(&mut s, &[id]);
    assert!(words.contains("locked against deletion"), "{words}");
}

#[test]
fn a_picture_of_a_master_is_taken_apart_only_with_break_master() {
    let (mut s, _dir) = opened();
    let words = refused(&mut s, &[3]);
    assert!(words.contains("break_master") && words.contains("Ungroup"), "{words}");
    let steps = snapshot(&s).undo_steps;
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [3], "break_master": true}));
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    assert_eq!((snapshot(&s).undo_steps, last_step(&s)), (steps + 1, Some("Ungroup")));
    assert!(!top(doc(&s)).contains(&3));
    let shapes: Vec<_> = ids_of(&answer).iter().map(|id| shape_of(doc(&s), *id)).collect();
    assert!(shapes.iter().all(|shape| shape.master.is_none()), "no link to a master is left");
    assert!(shapes.iter().any(|shape| shape.text.is_some() && words_of(shape) == "Caption"), "the words the master gave the picture stay: {answer}");
    assert_eq!(check_session(&s), Ok(()));
}

/// The page: a rectangle, the picture 2 by 1 with its pin at (4, 5), another rectangle and a connector's end glued to the whole of the picture.
fn v85() -> (Session, Dir, [u32; 4]) {
    let dir = Dir::new();
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let rectangle =
        |s: &mut Session, x: f64| id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 2.0]]})));
    let first = rectangle(&mut s, 1.0);
    let picture = insert_at(&mut s, &dir, "picture.emf", &v30_emf(), (4.0, 5.0));
    let last = rectangle(&mut s, 8.0);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 7.0}, "to": {"id": picture}})));
    (s, dir, [first, picture, last, line])
}

/// Where a loose shape stands: its size, its pin and its angle in radians.
#[track_caller]
fn stands(shape: &diacraft_doc::Shape, size: (f64, f64), pin: (f64, f64), angle: f64) {
    for (cell, want) in [("Width", size.0), ("Height", size.1), ("PinX", pin.0), ("PinY", pin.1), ("Angle", angle)] {
        near(cell, number(shape, cell), want);
    }
}

#[test]
fn v85_the_shapes_take_the_pictures_place_and_the_glued_end_stays_where_it_was() {
    let (mut s, _dir, [first, picture, last, line]) = v85();
    let end = end_on_page(doc(&s), line, "End");
    let answer = ungroup(&mut s, &[picture]);
    let loose = ids_of(&answer);
    let [red, blue] = loose.as_slice() else { panic!("two shapes: {answer}") };
    assert_eq!(top(doc(&s)), [first, *red, *blue, last, line], "in the picture's place, the first at the back");
    stands(&shape_of(doc(&s), *red), (1.0, 0.5), (3.75, 5.0), 0.0);
    near("the line's pin", number(&shape_of(doc(&s), *blue), "PinX"), 4.5);
    near("the line's pin", number(&shape_of(doc(&s), *blue), "PinY"), 5.0);
    for id in [red, blue] {
        let shape = shape_of(doc(&s), *id);
        assert_eq!((shape.kind.clone(), shape.master), (ShapeType::Shape, None), "{id}");
    }
    assert_eq!(end_on_page(doc(&s), line, "End"), end, "the end stays where it was");
    assert!(doc(&s).pages.get(0).unwrap().connects.is_empty(), "no glue is left: the connector was glued to the picture alone");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v85_a_turned_picture_gives_its_turn_to_each_shape() {
    let (mut s, _dir, [_, picture, ..]) = v85();
    run(&mut s, "shape.rotate", json!({"ids": [picture], "angle": 90.0}));
    let answer = ungroup(&mut s, &[picture]);
    let loose = ids_of(&answer);
    let [red, blue] = loose.as_slice() else { panic!("two shapes: {answer}") };
    stands(&shape_of(doc(&s), *red), (1.0, 0.5), (4.0, 4.75), std::f64::consts::FRAC_PI_2);
    near("the line's pin", number(&shape_of(doc(&s), *blue), "PinX"), 4.0);
    near("the line's pin", number(&shape_of(doc(&s), *blue), "PinY"), 5.5);
}

#[test]
fn v85_words_of_the_picture_are_left_on_one_more_shape_in_front() {
    let (mut s, _dir, [first, picture, last, line]) = v85();
    run(&mut s, "shape.set_text", json!({"id": picture, "text": "Plan"}));
    let answer = ungroup(&mut s, &[picture]);
    let loose = ids_of(&answer);
    let [red, blue, words] = loose.as_slice() else { panic!("three shapes: {answer}") };
    assert_eq!(top(doc(&s)), [first, *red, *blue, *words, last, line]);
    let shape = shape_of(doc(&s), *words);
    assert_eq!((shape.kind.clone(), words_of(&shape).as_str()), (ShapeType::Shape, "Plan"));
    stands(&shape, (2.0, 1.0), (4.0, 5.0), 0.0);
    assert_eq!(check_session(&s), Ok(()));
}

/// An object of another program (a part of a spreadsheet, say) is taken apart as a picture is, by the picture it shows, and goes with it: no question, one step, and one Undo gives it back whole.
#[test]
fn an_object_that_shows_a_metafile_is_taken_apart_as_a_picture_is_and_one_undo_gives_it_back_whole() {
    let dir = Dir::new();
    let mut s = metafile_convert::opened(&dir, &with_object(&four_shapes(), "image1.emf", "image/x-emf"));
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;
    let answer = ungroup(&mut s, &[8]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    let loose = ids_of(&answer);
    assert_eq!((loose.len(), top(doc(&s))), (4, loose.clone()), "its shapes stand loose and the object is gone: {answer}");
    let shapes: Vec<_> = loose.iter().map(|id| shape_of(doc(&s), *id)).collect();
    assert!(shapes.iter().all(|shape| shape.kind == ShapeType::Shape && shape.foreign.is_none()), "{answer}");
    assert_eq!(words_of(&shapes[3]), "abc", "a text of the object is a shape of its own");
    assert!(answer["notes"].as_array().unwrap().iter().any(|note| note.as_str().unwrap().contains("is gone: its picture became shapes")), "{answer}");
    assert_eq!((snapshot(&s).undo_steps, last_step(&s)), (steps + 1, Some("Ungroup")), "one step");
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(object_parts(&mut s, &dir, "without.vsdx"), Vec::<String>::new(), "a save holds no part of the object");

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).pages.get(0).unwrap().shapes, before.pages.get(0).unwrap().shapes, "the object stands where it stood");
    let held = object_parts(&mut s, &dir, "with.vsdx");
    assert!(held.iter().any(|name| name.ends_with(".bin")), "a save after the Undo holds it again: {held:?}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("with.vsdx")}));
    let object = |s: &Session| doc(s).parts.iter().find(|part| part.name.ends_with("oleObject1.bin")).map(|part| part.bytes.to_vec());
    assert_eq!(object(&again), Some(crate::io::across::across::compound()), "with the data it had");
    assert_eq!(ids_of(&ungroup(&mut again, &[8])).len(), 4, "and it is taken apart as before");
}

#[test]
fn an_object_among_pictures_is_taken_apart_with_them_in_one_step() {
    let dir = Dir::new();
    let mut s = metafile_convert::opened(&dir, &with_object(&v30_emf(), "image1.emf", "image/x-emf"));
    let emf = insert_at(&mut s, &dir, "other.emf", &v30_emf(), (8.0, 2.0));
    let answer = ungroup(&mut s, &[8, emf]);
    assert_eq!(answer["ungrouped"], 2, "{answer}");
    assert_eq!(ids_of(&answer).len(), 4, "{answer}");
    assert!(answer.get("skipped").is_none(), "nothing is left: {answer}");
}

#[test]
fn an_object_that_shows_a_bitmap_is_refused_as_a_bitmap_is() {
    let dir = Dir::new();
    let mut s = metafile_convert::opened(&dir, &with_object(&real_png(96, 48), "image1.png", "image/png"));
    let words = refused(&mut s, &[8]);
    assert!(words.starts_with("the object in ") && words.contains("shows a PNG"), "{words}");
}

/// A `.vsdx` whose page holds ink of another program that shows the EMF of V30.
fn with_ink() -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="1"/>"#;
    let ink = shape_with(8, r#" Type="Foreign""#, &format!(r#"{cells}<ForeignData ForeignType="Ink"><Rel r:id="rId1"/></ForeignData>"#));
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/><Cell N="DrawingResizeType" V="2"/>"#)
        .shapes(&ink);
    let media = Pkg::new().part(&format!("{DIR}/media/ink.emf"), "image/x-emf", v30_emf());
    VsdxBuilder::new().page(page.rel("rId1", &format!("{OD}image"), "../media/ink.emf")).with(media).build()
}

/// Ink stays: what the reference application makes of it was not read, and Ungroup would lose it with no question.
#[test]
fn ink_is_left_in_words_that_name_convert_to_group() {
    let dir = Dir::new();
    let mut s = metafile_convert::opened(&dir, &with_ink());
    let words = refused(&mut s, &[8]);
    assert!(
        words.starts_with("the ink in ") && words.contains("would be lost, so Ungroup leaves it") && words.contains("Convert to Group"),
        "{words}"
    );
    let emf = insert_at(&mut s, &dir, "other.emf", &v30_emf(), (8.0, 2.0));
    let answer = ungroup(&mut s, &[8, emf]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    assert_eq!(answer["skipped"][0]["id"], 8, "{answer}");
    assert!(top(doc(&s)).contains(&8), "the ink stays");
}

#[test]
fn a_picture_in_a_locked_group_is_listed_in_skipped() {
    let (mut s, dir, inner) = inserted(&v30_emf());
    let other = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [inner, other]})));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": g, "cell": "LockGroup", "formula": "1"}));
    let open = insert_at(&mut s, &dir, "open.emf", &v30_emf(), (8.0, 2.0));
    let answer = ungroup(&mut s, &[inner, open]);
    assert_eq!(answer["ungrouped"], 1, "{answer}");
    assert_eq!(answer["skipped"][0]["id"], inner, "{answer}");
    assert_eq!(answer["locked"], json!([inner]), "{answer}");
}

#[test]
fn a_picture_named_twice_is_taken_apart_once() {
    let (mut s, _dir, id) = inserted(&v30_emf());
    let answer = ungroup(&mut s, &[id, id]);
    assert_eq!((answer["ungrouped"].clone(), ids_of(&answer).len()), (json!(1), 2), "{answer}");
    assert_eq!(top(doc(&s)).len(), 2);
    assert_eq!(check_session(&s), Ok(()));
}
