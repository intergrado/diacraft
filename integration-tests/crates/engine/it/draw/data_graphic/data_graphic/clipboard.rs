//! Data graphic links across the native shape-fragment boundary, including the same numeric ID in two different drawings.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, ColorEntry, Document, Master, RowKey, Shape, ShapeList, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::saved_form::{named, top};
use super::{apply_to, close, doc, drawn_share, graphics, host, num};
use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::{blank_session, check_session, run, snapshot};

const GAUGE: &str = "estuary-gauge";

// ---- a definition keeps what its file held -------------------------------------------------------------------------

/// The name of the data graphic of the tests that hold rows of their own.
const HELD: &str = "Graphic A";

#[test]
fn a_transferred_host_and_graphic_follow_the_new_host_and_its_field() {
    let mut source = blank_session();
    let source_host = host(&mut source, 3.0, 5.0);
    let source_graphic = apply_to(&mut source, GAUGE, source_host);
    run(&mut source, "edit.copy", json!({"ids": [source_host]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    let unrelated = host(&mut dest, 1.0, 2.0);
    assert_eq!(unrelated, source_host);
    let before = snapshot(&dest);
    paste_from(&mut dest, &fragment);
    assert_eq!(snapshot(&dest).undo_steps, before.undo_steps + 1);

    let [(graphic, copied_host)] = graphics(&mut dest)[..] else { panic!("one attached graphic should arrive") };
    assert_ne!(copied_host, unrelated);
    assert_ne!(graphic, copied_host);
    run(&mut dest, "shapedata.set", json!({"id": copied_host, "row": "Progress", "value": "25"}));
    run(&mut dest, "shapedata.set", json!({"id": unrelated, "row": "Progress", "value": "90"}));
    close(drawn_share(&dest, GAUGE, graphic), 0.25, "the copied host's field");
    close(drawn_share(&source, GAUGE, source_graphic), 0.4, "the original drawing");

    let gap_below = |s: &diacraft_engine::Session| {
        num(s, copied_host, "PinY") - num(s, copied_host, "Height") / 2.0 - num(s, graphic, "PinY") - num(s, graphic, "Height") / 2.0
    };
    let gap = gap_below(&dest);
    run(&mut dest, "shape.move", json!({"ids": [copied_host], "dx": 1.0, "dy": -0.5}));
    close(num(&dest, graphic, "PinX"), num(&dest, copied_host, "PinX"), "the graphic follows its pasted host");
    run(&mut dest, "shape.resize", json!({"id": copied_host, "x": 3.0, "y": 4.0, "width": 3.0, "height": 2.0}));
    close(gap_below(&dest), gap, "the original paper gap below the resized host");
    check_session(&dest).unwrap();
}

#[test]
fn a_graphic_transferred_without_its_host_keeps_its_value_beside_an_unrelated_identical_id() {
    let mut source = blank_session();
    let source_host = host(&mut source, 3.0, 5.0);
    let graphic = apply_to(&mut source, GAUGE, source_host);
    run(&mut source, "edit.copy", json!({"ids": [graphic]}));
    let fragment = fragment_of(&source);

    let mut dest = blank_session();
    let unrelated = host(&mut dest, 6.0, 2.0);
    assert_eq!(unrelated, source_host);
    run(&mut dest, "shapedata.set", json!({"id": unrelated, "row": "Progress", "value": "80"}));
    let before = snapshot(&dest);
    let result = paste_from(&mut dest, &fragment);
    let pasted = u32::try_from(result["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(snapshot(&dest).undo_steps, before.undo_steps + 1);

    let listed = run(&mut dest, "data_graphic.list", json!({}));
    let info = &listed["graphics"][0];
    assert_eq!(info["graphic"], pasted);
    assert!(info["shape"].is_null());
    assert_eq!(info["linked"], false);
    let at = (num(&dest, pasted, "PinX"), num(&dest, pasted, "PinY"));
    run(&mut dest, "shapedata.set", json!({"id": unrelated, "row": "Progress", "value": "10"}));
    run(&mut dest, "shape.move", json!({"ids": [unrelated], "dx": 2.0, "dy": 1.0}));
    close(drawn_share(&dest, GAUGE, pasted), 0.4, "the original value after changing the unrelated host");
    close(num(&dest, pasted, "PinX"), at.0, "the independent horizontal position");
    close(num(&dest, pasted, "PinY"), at.1, "the independent vertical position");
    check_session(&dest).unwrap();
}

#[test]
fn a_session_paste_of_a_graphic_on_its_own_page_keeps_the_original_binding() {
    let mut drawing = blank_session();
    let original_host = host(&mut drawing, 3.0, 5.0);
    let original_graphic = apply_to(&mut drawing, GAUGE, original_host);
    run(&mut drawing, "edit.copy", json!({"ids": [original_graphic]}));
    let result = run(&mut drawing, "edit.paste", json!({"page": 1}));
    let pasted = u32::try_from(result["ids"][0].as_u64().unwrap()).unwrap();
    assert_ne!(original_graphic, pasted);
    let links = graphics(&mut drawing);
    assert_eq!(links.len(), 2);
    assert!(links.contains(&(original_graphic, original_host)));
    assert!(links.contains(&(pasted, original_host)));
    run(&mut drawing, "shapedata.set", json!({"id": original_host, "row": "Progress", "value": "80"}));
    for id in [original_graphic, pasted] {
        close(drawn_share(&drawing, GAUGE, id), 0.8, "the two graphics follow the same field");
    }
    check_session(&drawing).unwrap();
}

/// The graphics of page `page`: `(graphic, host)`.
fn graphics_on(s: &mut diacraft_engine::Session, page: u32) -> Vec<(u32, u32)> {
    let said = run(s, "data_graphic.list", json!({ "page": page }));
    said["graphics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (u32::try_from(g["graphic"].as_u64().unwrap()).unwrap(), u32::try_from(g["shape"].as_u64().unwrap()).unwrap()))
        .collect()
}

#[test]
fn a_move_to_another_page_takes_the_graphic_with_its_host_and_a_copy_leaves_each_page_its_own() {
    let mut s = blank_session();
    let host_id = host(&mut s, 3.0, 5.0);
    let graphic = apply_to(&mut s, GAUGE, host_id);
    let page = u32::try_from(run(&mut s, "page.add", json!({"name": "Other"}))["id"].as_u64().unwrap()).unwrap();
    let before = snapshot(&s);
    // A copy: the host and its graphic on the new page, bound to each other, and the originals keep theirs.
    let copied = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [host_id], "copy": true}));
    assert_eq!(copied["ids"].as_array().unwrap().len(), 2, "the host and its graphic");
    let [(copy, copy_host)] = graphics_on(&mut s, page)[..] else { panic!("one graphic should be on the new page") };
    assert!(copied["ids"].as_array().unwrap().iter().all(|id| [copy, copy_host].contains(&u32::try_from(id.as_u64().unwrap()).unwrap())));
    assert_eq!(graphics_on(&mut s, 1), [(graphic, host_id)], "the original graphic still shows the original host");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step");
    // A move: the host and its graphic leave the page, bound to each other on the other one.
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [host_id]}));
    assert!(graphics_on(&mut s, 1).is_empty());
    assert!(
        run(&mut s, "data_graphic.list", json!({"page": 1}))["shapes"].as_array().unwrap().is_empty(),
        "no shape of the page names a data graphic"
    );
    let [(moved, moved_host)] = graphics_on(&mut s, page)[..] else { panic!("one graphic should be on the new page") };
    assert_ne!(moved, moved_host);
    check_session(&s).unwrap();
}

/// Puts a `User` row `name` of the value `value` into a sheet that a shape or a page holds.
fn put_user(sheet: &mut Arc<diacraft_doc::Sheet>, name: &str, value: &str) {
    let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
    Arc::make_mut(sheet).set_cell(&addr, Cell::constant(Value::from_text(value))).unwrap();
}

/// Changes the one top shape of the master called `name` in `d` with `change`.
fn change_top(d: &mut Document, name: &str, change: impl FnOnce(&mut Shape)) {
    let at = d.masters.iter().position(|m| m.name_u.as_deref() == Some(name)).unwrap();
    let mut master = Master::clone(d.masters.get(at).unwrap());
    let mut top = (**master.shapes.get(0).unwrap()).clone();
    change(&mut top);
    master.edit_shapes(|list| *list = ShapeList::from_vec(vec![Arc::new(top)]));
    d.masters.set(at, Arc::new(master)).unwrap();
}

/// A drawing whose shape has the data graphic [`HELD`] (a Text callout and a Progress bar) as a file of another program holds it: a row of its page sheet, of its top group and of a
/// member that DiaCraft does not read, and the Text callout style drawn another way. → the drawing and the shape's `ID`.
fn held_source() -> (Session, u32) {
    let mut s = blank_session();
    let id = host(&mut s, 3.0, 5.0);
    let items = json!([{"type": "text", "field": "{Owner}"}, {"type": "data_bar", "field": "{Progress}"}]);
    run(&mut s, "data_graphic.define", json!({"name": HELD, "items": items}));
    run(&mut s, "data_graphic.apply", json!({"graphic": HELD, "ids": [id]}));
    s.edit("test: rows of another program", |d| {
        let at = d.masters.iter().position(|m| m.name_u.as_deref() == Some(HELD)).unwrap();
        let mut master = Master::clone(d.masters.get(at).unwrap());
        put_user(&mut master.sheet, "TheirSheet", "page");
        d.masters.set(at, Arc::new(master)).unwrap();
        change_top(d, HELD, |top| {
            put_user(&mut top.sheet, "TheirGroup", "group");
            let mut members: Vec<Arc<Shape>> = top.children.iter().cloned().collect();
            put_user(&mut Arc::make_mut(&mut members[0]).sheet, "TheirMember", "member");
            top.edit_members(|list| *list = ShapeList::from_vec(members));
        });
        change_top(d, "Text callout", |top| {
            put_user(&mut top.sheet, "TheirStyle", "style");
            let mut members: Vec<Arc<Shape>> = top.children.iter().cloned().collect();
            put_user(&mut Arc::make_mut(&mut members[0]).sheet, "TheirDrawing", "drawing");
            top.edit_members(|list| *list = ShapeList::from_vec(members));
        });
        Ok(())
    })
    .unwrap();
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    (s, id)
}

/// Every cell of two shapes and of what is inside them: the same names, kinds, texts and sheets (the `ID`s of the shapes of a master are its own and stay).
#[track_caller]
fn same_shape(a: &Shape, b: &Shape, what: &str) {
    assert_eq!((a.id, &a.name_u, &a.kind), (b.id, &b.name_u, &b.kind), "{what}: a shape of the master");
    assert_eq!(a.sheet, b.sheet, "{what}: the cells of shape {}", a.id);
    assert_eq!(a.text, b.text, "{what}: the text of shape {}", a.id);
    assert_eq!(a.children.len(), b.children.len(), "{what}: the shapes inside shape {}", a.id);
    for (x, y) in a.children.iter().zip(b.children.iter()) {
        same_shape(x, y, what);
    }
}

/// Every cell of two masters but their `ID`s and names.
#[track_caller]
fn same_master(a: &Master, b: &Master, what: &str) {
    assert_eq!(a.sheet, b.sheet, "{what}: the page sheet");
    assert_eq!(a.shapes.len(), b.shapes.len(), "{what}: the shapes");
    for (x, y) in a.shapes.iter().zip(b.shapes.iter()) {
        same_shape(x, y, what);
    }
}

/// The name of the data graphic each shape of page 1 has, in drawing order.
fn hosted(s: &mut Session) -> Vec<String> {
    let said = run(s, "data_graphic.list", json!({"page": 1}));
    said["shapes"].as_array().unwrap().iter().filter_map(|h| h["definition"].as_str().map(str::to_owned)).collect()
}

fn definition_names(s: &mut Session) -> Vec<String> {
    let said = run(s, "data_graphic.list", json!({"page": 1}));
    said["definitions"].as_array().unwrap().iter().map(|d| d["name"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn a_pasted_data_graphic_brings_the_rows_and_the_style_drawing_its_file_held() {
    let (source, _) = held_source();
    let fragment = fragment_of(&source);
    let mut dest = blank_session();
    let before = snapshot(&dest);
    paste_from(&mut dest, &fragment);
    check_session(&dest).unwrap();
    assert_eq!(hosted(&mut dest), [HELD]);
    same_master(named(doc(&source), HELD), named(doc(&dest), HELD), "the data graphic");
    same_master(named(doc(&source), "Text callout"), named(doc(&dest), "Text callout"), "the style master");
    // The pasted data graphic is edited like any other.
    run(&mut dest, "data_graphic.edit", json!({"name": HELD, "show_border": true}));
    check_session(&dest).unwrap();
    assert_eq!(hosted(&mut dest), [HELD]);
    let found = top(named(doc(&dest), HELD));
    assert!(found.sheet.section(&diacraft_doc::SectionKey::new("User", None)).unwrap().row(&RowKey::name("TheirGroup")).is_some());
    for _ in 0..2 {
        run(&mut dest, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&dest).document, before.document, "undo takes all of it away");
}

#[test]
fn a_pasted_data_graphic_under_a_taken_name_is_brought_whole_under_a_free_one() {
    let (source, _) = held_source();
    let fragment = fragment_of(&source);
    let mut dest = blank_session();
    run(&mut dest, "data_graphic.define", json!({"name": HELD, "items": [{"type": "data_bar", "field": "{Load}"}]}));
    let own = named(doc(&dest), HELD).clone();
    paste_from(&mut dest, &fragment);
    check_session(&dest).unwrap();
    let [brought] = &hosted(&mut dest)[..] else { panic!("one shape with a data graphic should arrive") };
    assert_ne!(brought, HELD, "the drawing keeps its own of that name");
    assert_eq!(*named(doc(&dest), HELD), own, "the drawing's own is as it was");
    same_master(named(doc(&source), HELD), named(doc(&dest), brought), "the data graphic brought");
    same_master(named(doc(&source), "Text callout"), named(doc(&dest), "Text callout"), "its style master");
    let ids: Vec<_> = [HELD, brought.as_str()].iter().map(|n| named(doc(&dest), n).unique_id.clone().unwrap()).collect();
    assert_ne!(ids[0].to_ascii_lowercase(), ids[1].to_ascii_lowercase(), "two data graphics, two UniqueIDs");
    assert_eq!(definition_names(&mut dest).len(), 2);
}

#[test]
fn a_drawing_that_has_the_same_data_graphic_is_given_no_second_one_by_a_paste() {
    let (source, _) = held_source();
    let fragment = fragment_of(&source);
    let mut dest = blank_session();
    paste_from(&mut dest, &fragment);
    let masters = doc(&dest).masters.len();
    paste_from(&mut dest, &fragment);
    check_session(&dest).unwrap();
    assert_eq!(definition_names(&mut dest), [HELD]);
    assert_eq!(doc(&dest).masters.len(), masters, "no master is added a second time");
    assert_eq!(hosted(&mut dest), [HELD, HELD]);
}

#[test]
fn a_data_graphic_whose_master_cannot_be_brought_is_made_from_its_items_and_the_paste_says_so() {
    let (mut source, id) = held_source();
    // A colour of its own that the drawing it is pasted into has no number for: the master cannot be brought.
    source
        .edit("test: a colour of its own", |d| {
            Arc::make_mut(&mut d.colors).push(ColorEntry { ix: 24, rgb: Arc::from("#123456") });
            change_top(d, HELD, |top| {
                let cell = Cell::constant(Value::from_text("24"));
                Arc::make_mut(&mut top.sheet).set_cell(&CellAddr::direct("FillForegnd"), cell).unwrap();
            });
            Ok(())
        })
        .unwrap();
    run(&mut source, "edit.copy", json!({"ids": [id]}));
    let fragment = fragment_of(&source);
    let mut dest = blank_session();
    dest.edit("test: a full colour table", |d| {
        let held: Vec<u32> = d.colors.iter().map(|c| c.ix).collect();
        let full = (24..=253).filter(|ix| !held.contains(ix)).map(|ix| ColorEntry { ix, rgb: Arc::from(format!("#{ix:06x}").as_str()) });
        Arc::make_mut(&mut d.colors).extend(full);
        Ok(())
    })
    .unwrap();
    let answer = paste_from(&mut dest, &fragment);
    check_session(&dest).unwrap();
    let notes = answer["notes"].to_string();
    assert!(notes.contains(HELD) && notes.contains("made from its items"), "{notes}");
    assert_eq!(hosted(&mut dest), [HELD], "the shape has the data graphic all the same");
}
