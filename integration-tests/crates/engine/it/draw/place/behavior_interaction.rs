//! The Interaction style of the Behavior dialog: a box made a line has its ends at the middles of its left and right sides and is drawn
//! as it was, turned, flipped, with its pin off the middle, taller than wide, grouped or in a group; a glued connector lets go; the shapes that keep the way
//! they are handled are refused in words; a stencil's line is made a box; one step; and all three file types keep it.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

fn set(s: &mut Session, id: u32, kind: &str) -> Json {
    run(s, "shape.set_behavior", json!({"ids": [id], "interaction": kind}))
}

fn read(s: &mut Session, id: u32) -> Json {
    run(s, "shape.behavior", json!({"ids": [id]}))["shapes"][0].clone()
}

fn corners(s: &Session, id: u32) -> [(f64, f64); 4] {
    shape_corners(doc(s), 1, id).expect("the corners")
}

/// Whether two sets of corners are one place, corner for corner, within `room` inches.
fn same(a: [(f64, f64); 4], b: [(f64, f64); 4], room: f64) -> bool {
    a.iter().zip(b.iter()).all(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) < room)
}

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).expect("the shape")).expect("the shape")
}

fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    shape_of(doc(s), id).sheet.cell(name)?.formula.text().map(str::to_owned)
}

fn number(s: &Session, id: u32, name: &str) -> f64 {
    shape_of(doc(s), id).sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no {name}"))
}

fn ends(s: &Session, id: u32) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| number(s, id, name))
}

fn put(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
}

/// A box of `width` by `height` inches with its middle at (3, 5), turned by `angle`, flipped as said, its pin at `loc` times its width.
fn posed((width, height): (f64, f64), angle: &str, (flip_x, flip_y): (bool, bool), loc: f64) -> (Session, u32) {
    let mut s = blank_session();
    let id = box_at(&mut s, 3.0, 5.0);
    for (cell, value) in [
        ("Width", format!("{width} in")),
        ("Height", format!("{height} in")),
        ("LocPinX", format!("Width*{loc}")),
        ("Angle", angle.to_owned()),
        ("FlipX", u8::from(flip_x).to_string()),
        ("FlipY", u8::from(flip_y).to_string()),
    ] {
        put(&mut s, id, cell, &value);
    }
    (s, id)
}

fn near(got: [f64; 4], want: [f64; 4]) {
    assert!(got.iter().zip(want.iter()).all(|(g, w)| (g - w).abs() < 1.0e-3), "{got:?} and not {want:?}");
}

/// The rule's example: 2 by 1 inches at (3, 5) turned by 30 degrees, its ends at the middles of the short sides, the begin at the left.
#[test]
fn a_turned_box_made_a_line_has_its_ends_at_the_middles_of_its_short_sides() {
    let (mut s, id) = posed((2.0, 1.0), "30 deg", (false, false), 0.5);
    set(&mut s, id, "line");
    near(ends(&s, id), [2.134, 4.5, 3.866, 5.5]);
    assert_eq!(formula(&s, id, "PinX").as_deref(), Some("(BeginX+EndX)/2"));
    assert_eq!(formula(&s, id, "Angle").as_deref(), Some("ATAN2(EndY-BeginY,EndX-BeginX)"));
    assert_eq!(formula(&s, id, "LocPinY").as_deref(), Some("Height*0.5"));
    assert_eq!(read(&mut s, id)["interaction"], json!("line"));
}

/// A shape higher than wide is a line of its `Width` all the same, its ends at the middles of its left and right sides.
#[test]
fn a_tall_box_takes_its_ends_at_the_middles_of_its_left_and_right_sides() {
    let (mut s, id) = posed((1.0, 2.0), "0 deg", (false, false), 0.5);
    set(&mut s, id, "line");
    near(ends(&s, id), [2.5, 5.0, 3.5, 5.0]);
}

#[test]
fn a_box_made_a_line_and_back_is_drawn_as_it_was() {
    for (size, angle, flips, loc) in [
        ((2.0, 1.0), "0 deg", (false, false), 0.5),
        ((2.0, 1.0), "30 deg", (false, false), 0.5),
        ((2.0, 1.0), "0 deg", (true, false), 0.5),
        ((2.0, 1.0), "0 deg", (false, true), 0.5),
        ((2.0, 1.0), "135 deg", (true, true), 0.5),
        ((2.0, 1.0), "30 deg", (false, false), 0.25),
        ((1.0, 3.0), "250 deg", (true, false), 0.75),
    ] {
        let case = format!("{size:?} {angle} {flips:?} {loc}");
        let (mut s, id) = posed(size, angle, flips, loc);
        let before = corners(&s, id);
        let steps = snapshot(&s).undo_steps;
        assert_eq!(set(&mut s, id, "line")["changed"], json!(1), "{case}");
        assert!(same(corners(&s, id), before, 1.0e-6), "a line: {case}: {:?} and {before:?}", corners(&s, id));
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{case}");
        assert_eq!(set(&mut s, id, "line")["changed"], json!(0), "already a line: {case}");
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "no step for it: {case}");
        set(&mut s, id, "box");
        assert!(same(corners(&s, id), before, 1.0e-6), "a box again: {case}: {:?} and {before:?}", corners(&s, id));
        assert_eq!((formula(&s, id, "PinX"), formula(&s, id, "BeginX"), formula(&s, id, "Angle")), (None, None, None), "{case}");
        assert_eq!(read(&mut s, id)["interaction"], json!("box"), "{case}");
    }
}

/// The step is the one the whole OK makes, named Behavior Properties, with the other boxes of the call in it.
#[test]
fn the_step_is_named_behavior_properties_and_holds_the_whole_call() {
    let (mut s, id) = posed((2.0, 1.0), "0 deg", (false, false), 0.5);
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shape.set_behavior", json!({"ids": [id], "interaction": "line", "non_printing": true}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(s.history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Behavior Properties"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(formula(&s, id, "BeginX"), None);
    assert_eq!(read(&mut s, id)["non_printing"], json!(false));
}

#[test]
fn a_group_and_a_member_of_a_group_are_made_lines_where_they_stand() {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 5.0);
    let b = box_at(&mut s, 5.0, 5.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    put(&mut s, g, "Angle", "30 deg");
    let (group_before, member_before) = (corners(&s, g), corners(&s, a));
    set(&mut s, a, "line");
    assert!(same(corners(&s, a), member_before, 1.0e-6), "the member");
    set(&mut s, g, "line");
    assert!(same(corners(&s, g), group_before, 1.0e-6), "the group");
    assert!(same(corners(&s, a), member_before, 1.0e-6), "its member is where it was");
    set(&mut s, g, "box");
    set(&mut s, a, "box");
    assert!(same(corners(&s, g), group_before, 1.0e-6) && same(corners(&s, a), member_before, 1.0e-6));
}

/// The `Connect` rows that name `to`, and the rows of the connector `from`.
fn rows(s: &Session, from: u32, to: u32) -> (usize, usize) {
    let connects: Vec<_> = doc(s).pages.get(0).expect("the page").connects.iter().collect();
    (connects.iter().filter(|c| c.to_sheet == to).count(), connects.iter().filter(|c| c.from_sheet == from).count())
}

#[test]
fn a_connector_glued_to_the_shape_lets_go_and_stays_where_it_was_both_ways() {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 6.0);
    let b = box_at(&mut s, 6.0, 3.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    assert_eq!(rows(&s, c, a), (1, 2));
    let was = ends(&s, c);
    set(&mut s, a, "line");
    assert_eq!(rows(&s, c, a), (0, 1), "the end at a lets go, the end at b stays");
    near(ends(&s, c), was);
    assert!(formula(&s, c, "BeginX").is_none_or(|f| !f.contains(&format!("Sheet.{a}!"))), "no formula names a");
    set(&mut s, a, "box");
    assert_eq!(rows(&s, c, a), (0, 1), "the way back glues nothing again");
}

#[test]
fn a_line_made_a_box_loses_the_glue_of_its_own_ends() {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 6.0);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 3.0], [5.0, 3.0]]})));
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": a}}));
    assert_eq!(rows(&s, line, a), (1, 1), "the line is glued to a");
    let before = corners(&s, line);
    set(&mut s, line, "box");
    assert_eq!(rows(&s, line, a).1, 0);
    assert!(same(corners(&s, line), before, 1.0e-6), "place, size and angle stay");
}

#[test]
fn a_connector_a_guide_and_a_box_that_a_guard_holds_keep_their_way() {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 6.0);
    let b = box_at(&mut s, 6.0, 3.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0})));
    put(&mut s, a, "Width", "GUARD(1.5 in)");
    for (id, why, words) in [(c, Some("connector"), "connector"), (a, Some("GUARD"), "GUARD"), (guide, None, "guide")] {
        let said = read(&mut s, id)["interaction_why"].as_str().map(str::to_owned);
        assert_eq!(said.is_some(), why.is_some(), "shape {id}: {said:?}");
        assert!(why.is_none_or(|w| said.is_some_and(|said| said.contains(w))), "shape {id}");
        let before = snapshot(&s);
        let other = if id == c { "box" } else { "line" };
        let e = s.execute("shape.set_behavior", &json!({"ids": [id], "interaction": other})).expect_err("refused");
        assert!(e.to_string().contains(words), "{e}");
        let now = snapshot(&s);
        assert_eq!((now.document, now.undo_steps), (before.document, before.undo_steps), "nothing changes");
    }
}

/// The ends a line takes from its master can be taken away, and the shape then says `No Formula` for each of them. Undo brings the line back.
#[test]
fn a_line_of_a_master_made_a_box_says_no_formula_for_its_ends() {
    let held = ShapeBuilder::new(1)
        .cell("BeginX", "1")
        .cell("BeginY", "1")
        .cell("EndX", "3")
        .cell("EndY", "1")
        .cell("PinX", "2")
        .cell("PinY", "1")
        .cell("Width", "2")
        .cell("Height", "0.5");
    let master = MasterBuilder::new().name("Arrow").shape(held);
    let built = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1))).build();
    let mut s = blank_session();
    s.edit("Open", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    assert_eq!(read(&mut s, 10)["interaction"], json!("line"));
    assert_eq!(read(&mut s, 10)["interaction_why"], Json::Null, "nothing holds the line to its way");
    set(&mut s, 10, "box");
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert_eq!(formula(&s, 10, name).as_deref(), Some("No Formula"), "{name}");
    }
    assert_eq!(read(&mut s, 10)["interaction"], json!("box"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(read(&mut s, 10)["interaction"], json!("line"));
}

/// A stencil's wall and pipe, turned by 30 degrees, made boxes, stand where they were with their size and their angle, under `GUARD`s and all, and
/// are boxes still in all three file types.
#[test]
fn a_wall_and_a_pipe_of_a_stencil_made_boxes_stand_where_they_were_and_stay_boxes_in_all_three_file_types() {
    for master in ["walls-shell-structure.wall", "dwv-fittings.pipe"] {
        for extension in ["diacraft", "vsdx", "odg"] {
            let dir = Dir::new();
            let mut s = blank_session();
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0})));
            run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 30.0}));
            assert_eq!(read(&mut s, id)["interaction"], json!("line"), "{master}");
            assert_eq!(read(&mut s, id)["interaction_why"], Json::Null, "{master}: a line can always become a box");
            let before = corners(&s, id);
            set(&mut s, id, "box");
            assert_eq!(read(&mut s, id)["interaction"], json!("box"), "{master}");
            assert!(same(corners(&s, id), before, 1.0e-3), "{master}: {:?} and {before:?}", corners(&s, id));
            let path = dir.path(&format!("box.{extension}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": path }));
            let shape = doc(&again).pages.get(0).expect("the page").shapes.iter().next().expect("the shape").id;
            assert_eq!(read(&mut again, shape)["interaction"], json!("box"), "{master} {extension}");
            assert!(same(corners(&again, shape), before, 2.0e-3), "{master} {extension}: {:?} and {before:?}", corners(&again, shape));
        }
    }
}

#[test]
fn a_line_made_from_a_box_is_read_back_from_all_three_file_types() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let (mut s, id) = posed((2.0, 1.0), "30 deg", (false, false), 0.5);
        set(&mut s, id, "line");
        let (before, at) = (corners(&s, id), ends(&s, id));
        let path = dir.path(&format!("line.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let shape = doc(&again).pages.get(0).expect("the page").shapes.iter().next().expect("the shape").id;
        assert_eq!(read(&mut again, shape)["interaction"], json!("line"), "{extension}");
        assert!(same(corners(&again, shape), before, 2.0e-3), "{extension}: {:?} and {before:?}", corners(&again, shape));
        near(ends(&again, shape), at);
    }
}
