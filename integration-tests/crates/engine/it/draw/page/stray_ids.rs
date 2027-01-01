//! One live shape with an `ID` far above the others (a stray, above 2,147,483,647) uses up no `ID`s of its page: a new shape takes the `ID` after the
//! highest that counts, the stray is kept, found and saved as it is, no `ID` is given twice, and a page with no room left under the limit refuses a new shape in words.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Shape};
use diacraft_engine::Session;
use diacraft_native::{Ledger, State, WriteOptions};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::{book_glue, package};
use serde_json::{Value, json};

use crate::draw::pictures::pictures::real_png;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The highest `ID` that counts as the highest of its page.
const LIMIT: u32 = 2_147_483_647;
/// The most shapes a page holds: a page with fewer `ID`s left than this has no room for a new shape.
const ROOM: u32 = 1_000_000;
const STRAY: u32 = u32::MAX;
const FULL: &str = "no shape ids are left on the page";

/// A page of a box 1, a line 2 glued at both ends to the box with the `ID` 4294967295, and that box: 2 in by 1 in at (3 in, 5 in), so that the line begins at (2 in, 5 in).
fn stray_file() -> Vec<u8> {
    let stray = book_glue::rectangle().replacen(r#"ID="1""#, r#"ID="4294967295""#, 1);
    let plain = [("PinX", "8"), ("PinY", "2"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let plain = package::shape(1, &plain.map(|(name, value)| package::cell(name, value)).concat());
    let connects = [("BeginX", 9, 1), ("EndX", 12, 3)].map(|(end, part, row)| {
        format!(r#"<Connect FromSheet="2" FromCell="{end}" FromPart="{part}" ToSheet="{STRAY}" ToCell="Connections.X{row}" ToPart="{}"/>"#, 99 + row)
    });
    book_glue::drawing(&[plain, book_glue::line_to(STRAY, 1, 3), stray], Some(&connects.concat()))
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// [`stray_file`] opened.
fn with_a_stray(dir: &Dir) -> Session {
    opened(&dir.write("stray.vsdx", &stray_file()))
}

fn boxed(id: u32, x: f64) -> ShapeBuilder {
    let cells = [("PinX", x), ("PinY", 2.0), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5)];
    cells.iter().fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, &value.to_string()))
}

fn session_with(built: Document) -> Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    s
}

/// A page of a box for each `ID`, side by side.
fn page_of(ids: &[u32]) -> Session {
    let page = ids.iter().zip(1..).fold(PageBuilder::new(), |page, (id, at)| page.shape(boxed(*id, f64::from(at) * 1.5)));
    session_with(DocBuilder::new().page(1, page).build())
}

/// The `ID` of every live shape of page 1, nested ones too, in order.
fn ids(s: &Session) -> Vec<u32> {
    let mut ids: Vec<u32> = doc(s).page(1).unwrap().shapes.walk().filter(|(shape, _)| !shape.del).map(|(shape, _)| shape.id).collect();
    ids.sort_unstable();
    ids
}

/// No two shapes of page 1 have one `ID`, and those above the limit are `strays`.
fn assert_ids(s: &Session, strays: &[u32], after: &str) {
    let ids = ids(s);
    assert!(ids.windows(2).all(|two| two[0] != two[1]), "{after}: an ID twice: {ids:?}");
    assert_eq!(ids.iter().copied().filter(|id| *id > 1_000).collect::<Vec<_>>(), strays, "{after}: a stray is as it was, and no new shape is one");
    check_session(s).unwrap_or_else(|e| panic!("{after}: {e}"));
}

/// The line 2 goes on following the stray: a move of the stray by an inch takes both its ends along.
fn assert_glue_works(s: &mut Session, when: &str) {
    let ends = |s: &Session| (num(doc(s), 2, "BeginX"), num(doc(s), 2, "EndX"));
    let before = ends(s);
    run(s, "shape.move", json!({"ids": [STRAY], "dx": 1.0, "dy": 0.0}));
    let after = ends(s);
    assert!((after.0 - before.0 - 1.0).abs() < 1.0e-6 && (after.1 - before.1 - 1.0).abs() < 1.0e-6, "{when}: {before:?} to {after:?}");
    let to: Vec<u32> = doc(s).page(1).unwrap().connects.iter().filter(|c| c.from_sheet == 2).map(|c| c.to_sheet).collect();
    assert_eq!(to, [STRAY, STRAY], "{when}");
}

fn refusal(s: &mut Session, command: &str, params: &Value) -> String {
    s.execute(command, params).expect_err("the call is refused").to_string()
}

#[test]
fn a_new_shape_takes_the_id_after_the_highest_that_counts() {
    let dir = Dir::new();
    let mut s = with_a_stray(&dir);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 3);
    assert_eq!(drop_shape(&mut s, "ellipse", 6.0, 7.0), 4);
    assert_ids(&s, &[STRAY], "two drops");
    assert_glue_works(&mut s, "after two drops");
}

#[test]
fn everything_that_makes_a_shape_works_beside_a_stray_and_gives_no_id_twice() {
    let dir = Dir::new();
    let mut s = with_a_stray(&dir);
    let picture = dir.write("dot.png", &real_png(8, 8));
    for (command, params) in [
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 6.0})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 7.0})),
        ("connector.add", json!({"from": {"id": 3}, "to": {"id": 4}})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": STRAY}})),
        ("text.box", json!({"page": 1, "x": 5.0, "y": 7.5, "text": "Words"})),
        ("shape.group", json!({"ids": [3, 4]})),
        ("insert.picture", json!({"path": picture, "width": 1.0})),
        ("shape.duplicate", json!({"ids": [1, STRAY]})),
        ("callout.insert", json!({"ids": [STRAY]})),
        ("data_graphic.apply", json!({"design": "reef-beads", "ids": [STRAY]})),
        ("container.add", json!({"ids": [1], "heading": "Held"})),
        ("swimlane.create", json!({})),
    ] {
        let before = ids(&s).len();
        run(&mut s, command, params);
        assert!(ids(&s).len() > before, "{command} makes a shape");
        assert_ids(&s, &[STRAY], command);
    }
    run(&mut s, "edit.copy", json!({"ids": [STRAY]}));
    let before = ids(&s).len();
    run(&mut s, "edit.paste", json!({}));
    assert!(ids(&s).len() > before);
    assert_ids(&s, &[STRAY], "a paste of the stray");
    assert_glue_works(&mut s, "after all of them");
}

#[test]
fn a_stray_in_a_group_and_two_strays_count_for_nothing() {
    let group = boxed(5, 3.0).group().child(boxed(2, 1.0)).child(boxed(LIMIT + 1, 2.0));
    let page = PageBuilder::new().shape(boxed(1, 1.0)).shape(group).shape(boxed(STRAY, 6.0));
    let mut s = session_with(DocBuilder::new().page(1, page).build());
    let strays = [LIMIT + 1, STRAY];
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 6);
    // A group takes its ID from a walk of the page and a drop from the index of its chunks: both say the same.
    assert_eq!(id_of(&run(&mut s, "shape.group", json!({"ids": [1, 6]}))), 7);
    assert_ids(&s, &strays, "a drop and a group");
    // A group that holds both strays, taken apart again.
    assert_eq!(id_of(&run(&mut s, "shape.group", json!({"ids": [5, STRAY]}))), 8);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 4.0), 9);
    run(&mut s, "shape.ungroup", json!({"ids": [8]}));
    assert_ids(&s, &strays, "a group of the strays taken apart");
    // Each is still found by its ID.
    for id in strays {
        assert!(doc(&s).find_shape(Owner::Page(1), id).is_some());
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Found"}));
    }
}

#[test]
fn no_id_is_given_twice_when_a_stray_goes_or_a_step_is_undone() {
    let dir = Dir::new();
    let mut s = with_a_stray(&dir);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 3);
    run(&mut s, "shape.delete", json!({"ids": [3, STRAY]}));
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 4, "3 has been a shape's");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(ids(&s), [1, 2, 3, STRAY], "the undo gives the stray back as it was");
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 5, "4 has been a shape's");
    assert_ids(&s, &[STRAY], "after the undo");
}

#[test]
fn a_page_with_fewer_ids_left_than_a_page_holds_shapes_refuses_a_new_one_and_goes_on_refusing() {
    // The last place with room for a whole page: one shape goes on it.
    let mut s = page_of(&[1, 2, LIMIT - ROOM]);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), LIMIT - ROOM + 1);
    let words = refusal(&mut s, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 4.0}));
    assert!(words.contains(FULL), "{words}");
    // Its ID has been a shape's: with the shape gone, the page holds what it held before, and the ID is still not given again.
    run(&mut s, "shape.delete", json!({"ids": [LIMIT - ROOM + 1]}));
    let words = refusal(&mut s, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 4.0}));
    assert!(words.contains(FULL), "{words}");
    for last in [LIMIT - ROOM + 1, LIMIT - 1, LIMIT] {
        let mut s = page_of(&[1, 2, last]);
        run(&mut s, "edit.copy", json!({"ids": [1]}));
        let before = snapshot(&s).document;
        for (command, params) in [
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 6.0})),
            ("shape.group", json!({"ids": [1, 2]})),
            ("edit.paste", json!({})),
            ("shape.duplicate", json!({"ids": [last]})),
            ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
            ("text.box", json!({"page": 1, "x": 5.0, "y": 7.5, "text": "Words"})),
        ] {
            let words = refusal(&mut s, command, &params);
            assert!(words.contains(FULL), "{last}, {command}: {words}");
        }
        assert_eq!(snapshot(&s).document, before, "{last}: a refusal changes nothing");
    }
    // One above the limit is a stray.
    let mut s = page_of(&[1, 2, LIMIT + 1]);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 3);
}

#[test]
fn a_stray_is_saved_as_it_is_and_the_reopened_page_goes_on_taking_shapes() {
    for name in ["again.vsdx", "again.diacraft"] {
        let dir = Dir::new();
        let mut s = with_a_stray(&dir);
        assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 3);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 4.0), 4, "{name}: after the save");
        let mut t = opened(&dir.path(name));
        assert_eq!(ids(&t), [1, 2, 3, STRAY], "{name}");
        assert_eq!(drop_shape(&mut t, "rectangle", 8.0, 4.0), 4, "{name}: reopened");
        assert_glue_works(&mut t, name);
        run(&mut t, "file.save", json!({}));
        let mut u = opened(&dir.path(name));
        assert_eq!(ids(&u), [1, 2, 3, 4, STRAY], "{name}: the second save");
        assert_eq!(drop_shape(&mut u, "rectangle", 6.0, 7.0), 5, "{name}: reopened again");
        assert_ids(&u, &[STRAY], name);
    }
}

#[test]
fn a_diacraft_file_keeps_the_marks_of_a_page_with_a_stray() {
    let dir = Dir::new();
    let mut s = with_a_stray(&dir);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 3);
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    run(&mut s, "file.save_as", json!({ "path": dir.path("marks.diacraft") }));
    let mut t = opened(&dir.path("marks.diacraft"));
    assert_eq!(drop_shape(&mut t, "rectangle", 8.0, 6.0), 4, "3 was a shape's before the save");
    // A file whose mark is the stray's, as a program that counts it writes: the mark is not taken.
    let state = State { ledger: Ledger([(1, STRAY)].into()), content_stamp: None };
    let bytes = diacraft_native::write(doc(&s), &state, None, &WriteOptions::default()).unwrap().bytes;
    let mut u = opened(&dir.write("counted.diacraft", &bytes));
    assert_eq!(drop_shape(&mut u, "rectangle", 8.0, 6.0), 3);
    assert_ids(&u, &[STRAY], "a mark of a stray");
}

#[test]
fn a_page_that_is_full_is_so_after_a_save_too() {
    let dir = Dir::new();
    let mut s = page_of(&[1, LIMIT - ROOM]);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), LIMIT - ROOM + 1);
    run(&mut s, "shape.delete", json!({"ids": [LIMIT - ROOM + 1]}));
    run(&mut s, "file.save_as", json!({ "path": dir.path("full.diacraft") }));
    let mut t = opened(&dir.path("full.diacraft"));
    let words = refusal(&mut t, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 6.0}));
    assert!(words.contains(FULL), "the ID after the highest was a shape's before the save: {words}");
}

#[test]
fn a_recovered_drawing_with_a_stray_takes_new_shapes_and_gives_no_id_twice() {
    let dir = Dir::new();
    let mut s = with_a_stray(&dir);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 3);
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    let path = dir.path("copy.diacraft");
    let path = std::path::Path::new(&path);
    s.recovery_capture().expect("a drawing with unsaved changes gives a copy").write(path).unwrap();
    let mut t = blank_session();
    t.accept_recovery(diacraft_engine::recovery::read(path).unwrap()).unwrap();
    assert_eq!(drop_shape(&mut t, "rectangle", 8.0, 6.0), 4, "3 was a shape's before the copy");
    assert_ids(&t, &[STRAY], "recovered");
}

/// A master edited in a window of its own, whose group holds a stray: the window's page counts its `ID`s as any page does, and so does the drawing's when the Update refreshes the instance.
#[test]
fn a_master_with_a_stray_member_is_edited_in_its_window() {
    let top = boxed(5, 2.0).group().child(boxed(6, 1.0)).child(boxed(STRAY, 3.0));
    let instance = ShapeBuilder::new(10)
        .group()
        .master(2)
        .cell("PinX", "4")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(11).master_shape(6))
        .child(ShapeBuilder::new(12).master_shape(STRAY));
    let page = PageBuilder::new().shape(instance).shape(boxed(LIMIT + 1, 8.0));
    let mut s = session_with(DocBuilder::new().master(2, MasterBuilder::new().shape(top)).page(1, page).build());
    run(&mut s, "master.edit", json!({"master": 2}));
    let made = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    assert_eq!(made, 7, "the highest that counts in the master is 6");
    run(&mut s, "shape.add_to_group", json!({"group": 5, "ids": [made]}));
    assert_ids(&s, &[STRAY], "the window");
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(ids(&s), [10, 11, 12, 13, LIMIT + 1], "the instance gets a member for the new one");
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 14);
    assert_ids(&s, &[LIMIT + 1], "the drawing");
    assert_eq!(doc(&s).master(2).unwrap().shapes.walk().filter(|(shape, _)| shape.id == STRAY).count(), 1, "the master's stray is as it was");
}

/// The master a data graphic is kept as, with a member that has the highest `ID` there is: its items are changed all the same.
#[test]
fn a_data_graphic_whose_master_holds_a_stray_is_edited() {
    let mut s = page_of(&[1]);
    let item = |field: &str| json!({"type": "text", "field": field});
    run(&mut s, "data_graphic.define", json!({"name": "G", "items": [item("{One}")]}));
    s.edit("a stray member", |d| {
        let at = d.masters.iter().position(|m| m.name.as_deref() == Some("G")).unwrap();
        Arc::make_mut(d.masters.get_mut(at).unwrap()).edit_shapes(|shapes| {
            Arc::make_mut(shapes.get_mut(0).unwrap()).push_member(Arc::new(Shape::new(STRAY)));
        });
        Ok(())
    })
    .unwrap();
    run(&mut s, "data_graphic.edit", json!({"name": "G", "items": [item("{One}"), item("{Two}")]}));
    let master = doc(&s).masters.iter().find(|m| m.name.as_deref() == Some("G")).unwrap();
    let mut held: Vec<u32> = master.shapes.walk().map(|(shape, _)| shape.id).collect();
    held.sort_unstable();
    assert_eq!(held.pop(), Some(STRAY), "the stray member is kept");
    assert!(held.iter().all(|id| *id < 1_000) && held.windows(2).all(|two| two[0] != two[1]), "{held:?}");
}
