//! A `GUARD` on a cell of a shape's place, size or turn holds that cell and nothing else. The rest of a move, a placing, a size, a resize, a turn and the
//! rest happens, and the answer names what was held.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, assert_box, boxed as box_of, members};
use crate::draw::container::lanes::swimlane::codes;
use crate::draw::place::panels::assert_unchanged;
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::{blank_session, run, snapshot};

/// The four shapes of the acceptance table: `PinX`, `Width` and `Angle` guarded, and one free.
struct Table {
    s: Session,
    pinned: u32,
    free: u32,
    wide: u32,
    turned: u32,
}

/// A box 1.5 by 1 inch with its pin at (`x`, `y`).
fn boxed(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "legacy.rectangle", x, y);
    run(s, "shape.size", json!({"ids": [id], "width": 1.5, "height": 1.0}));
    id
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

fn table() -> Table {
    let mut s = blank_session();
    let pinned = boxed(&mut s, 3.0, 6.0);
    let free = boxed(&mut s, 6.0, 6.0);
    let wide = boxed(&mut s, 3.0, 3.0);
    let turned = boxed(&mut s, 6.0, 3.0);
    set(&mut s, pinned, "PinX", "GUARD(3 in)");
    set(&mut s, wide, "Width", "GUARD(1.5 in)");
    set(&mut s, turned, "Angle", "GUARD(0 deg)");
    Table { s, pinned, free, wide, turned }
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1.0e-6, "{what}: got {got}, want {want}");
}

fn at(s: &Session, id: u32, x: f64, y: f64) {
    near(&format!("PinX of {id}"), num(doc(s), id, "PinX"), x);
    near(&format!("PinY of {id}"), num(doc(s), id, "PinY"), y);
}

/// The formula of the cell of shape `id` of page 1, as written.
fn formula(s: &Session, id: u32, cell: &str) -> String {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match &shape.sheet.cell(cell).unwrap().formula {
        FormulaSlot::Local(formula) => formula.source.to_string(),
        other => format!("{other:?}"),
    }
}

/// The answer's `guarded`: the cells of each shape, by `id`.
fn guarded(answer: &Json, id: u32) -> Vec<String> {
    let Some(list) = answer["guarded"].as_array() else { return Vec::new() };
    let Some(shape) = list.iter().find(|shape| shape["id"] == json!(id)) else { return Vec::new() };
    shape["cells"].as_array().unwrap().iter().map(|cell| cell.as_str().unwrap().to_owned()).collect()
}

fn says_nothing(answer: &Json) {
    for key in ["says", "locked", "notes"] {
        assert!(answer.get(key).is_none(), "`{key}` in {answer}");
    }
}

// ---- the table --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drag_goes_only_the_way_the_guard_leaves() {
    let mut t = table();
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.move", json!({"ids": [t.pinned], "dx": 1.0, "dy": 1.0}));
    at(&t.s, t.pinned, 3.0, 7.0);
    assert_eq!(guarded(&r, t.pinned), ["PinX"]);
    says_nothing(&r);
    assert_eq!(formula(&t.s, t.pinned, "PinX"), "GUARD(3 in)");
    run(&mut t.s, "edit.undo", json!({}));
    assert_eq!(doc(&t.s), before.document.as_ref().unwrap(), "one undo step");
}

#[test]
fn arrow_keys_move_the_free_way_and_nothing_the_held_way() {
    let mut t = table();
    let before = snapshot(&t.s);
    for _ in 0..5 {
        let r = run(&mut t.s, "shape.move", json!({"ids": [t.pinned], "dx": 0.03125, "dy": 0.0}));
        assert_eq!(r["moved"], json!(0), "{r}");
        assert_eq!(guarded(&r, t.pinned), ["PinX"]);
    }
    assert_unchanged(&t.s, &before, "the held way");
    for _ in 0..5 {
        run(&mut t.s, "shape.move", json!({"ids": [t.pinned], "dx": 0.0, "dy": 0.03125}));
    }
    at(&t.s, t.pinned, 3.0, 6.15625);
}

#[test]
fn a_place_typed_for_a_held_axis_changes_nothing_and_says_nothing() {
    let mut t = table();
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.place", json!({"ids": [t.pinned], "x": 5.0}));
    assert_eq!(guarded(&r, t.pinned), ["PinX"]);
    says_nothing(&r);
    assert_unchanged(&t.s, &before, "all held");
    // Both coordinates: the free one is taken.
    let r = run(&mut t.s, "shape.place", json!({"ids": [t.pinned], "x": 5.0, "y": 4.0}));
    assert_eq!(guarded(&r, t.pinned), ["PinX"]);
    at(&t.s, t.pinned, 3.0, 4.0);
}

#[test]
fn a_selection_moves_whole_but_for_the_held_cell() {
    let mut t = table();
    let r = run(&mut t.s, "shape.move", json!({"ids": [t.pinned, t.free], "dx": 1.0, "dy": 1.0}));
    at(&t.s, t.pinned, 3.0, 7.0);
    at(&t.s, t.free, 7.0, 7.0);
    assert_eq!(r["moved"], json!(2), "{r}");
    assert_eq!(guarded(&r, t.pinned), ["PinX"]);
    assert_eq!(guarded(&r, t.free), Vec::<String>::new());
}

#[test]
fn aligning_to_a_guarded_shape_leaves_it_and_moves_the_others() {
    let mut t = table();
    run(&mut t.s, "shape.align", json!({"ids": [t.pinned, t.free], "how": "left"}));
    at(&t.s, t.pinned, 3.0, 6.0);
    at(&t.s, t.free, 3.0, 6.0);
    let mut t = table();
    run(&mut t.s, "shape.align", json!({"ids": [t.pinned, t.free], "how": "right"}));
    at(&t.s, t.pinned, 3.0, 6.0);
    at(&t.s, t.free, 3.0, 6.0);
}

#[test]
fn aligning_the_free_one_first_leaves_the_guarded_shape_where_its_guard_has_it() {
    let mut t = table();
    let r = run(&mut t.s, "shape.align", json!({"ids": [t.free, t.pinned], "how": "left"}));
    at(&t.s, t.pinned, 3.0, 6.0);
    assert_eq!(guarded(&r, t.pinned), ["PinX"]);
    says_nothing(&r);
}

#[test]
fn a_corner_handle_sizes_the_free_side_and_the_pin_follows_it_alone() {
    let mut t = table();
    let r = run(&mut t.s, "shape.resize", json!({"id": t.wide, "x": 2.25, "y": 2.5, "width": 2.0, "height": 1.49}));
    near("Width", num(doc(&t.s), t.wide, "Width"), 1.5);
    near("Height", num(doc(&t.s), t.wide, "Height"), 1.49);
    at(&t.s, t.wide, 3.0, 3.245);
    assert_eq!(guarded(&r, t.wide), ["Width"]);
    says_nothing(&r);
    assert_eq!(formula(&t.s, t.wide, "Width"), "GUARD(1.5 in)");
}

#[test]
fn a_side_handle_along_the_held_size_changes_nothing() {
    let mut t = table();
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.resize", json!({"id": t.wide, "x": 2.25, "y": 2.5, "width": 2.0, "height": 1.0}));
    assert_eq!(guarded(&r, t.wide), ["Width"]);
    says_nothing(&r);
    assert_unchanged(&t.s, &before, "all held");
}

#[test]
fn a_width_typed_for_a_guarded_width_changes_nothing() {
    let mut t = table();
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.size", json!({"ids": [t.wide], "width": 2.0}));
    assert_eq!(r["sized"], json!(0), "{r}");
    assert_eq!(guarded(&r, t.wide), ["Width"]);
    says_nothing(&r);
    assert_unchanged(&t.s, &before, "all held");
    // Both sizes given: the free one is taken.
    let r = run(&mut t.s, "shape.size", json!({"ids": [t.wide], "width": 2.0, "height": 2.0}));
    near("Width", num(doc(&t.s), t.wide, "Width"), 1.5);
    near("Height", num(doc(&t.s), t.wide, "Height"), 2.0);
    assert_eq!(guarded(&r, t.wide), ["Width"]);
}

#[test]
fn a_size_given_to_several_changes_each_of_them_but_for_the_held_size() {
    let mut t = table();
    let r = run(&mut t.s, "shape.size", json!({"ids": [t.wide, t.free], "width": 2.0, "height": 2.0}));
    near("Width", num(doc(&t.s), t.wide, "Width"), 1.5);
    near("Height", num(doc(&t.s), t.wide, "Height"), 2.0);
    near("Width", num(doc(&t.s), t.free, "Width"), 2.0);
    near("Height", num(doc(&t.s), t.free, "Height"), 2.0);
    assert_eq!(guarded(&r, t.wide), ["Width"]);
}

#[test]
fn the_round_handle_and_the_quarter_turn_leave_a_guarded_angle() {
    let mut t = table();
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.rotate", json!({"ids": [t.turned], "angle": 30.0}));
    assert_eq!(guarded(&r, t.turned), ["Angle"]);
    says_nothing(&r);
    assert_unchanged(&t.s, &before, "all held");
    let r = run(&mut t.s, "shape.rotate", json!({"ids": [t.turned], "by": -90.0}));
    assert_eq!(guarded(&r, t.turned), ["Angle"]);
    assert_unchanged(&t.s, &before, "all held");
    assert_eq!(formula(&t.s, t.turned, "Angle"), "GUARD(0 deg)");
}

// ---- guards that meet --------------------------------------------------------------------------------------------------------------

#[test]
fn of_three_shapes_one_held_on_both_axes_two_move() {
    let mut t = table();
    set(&mut t.s, t.pinned, "PinY", "GUARD(6 in)");
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.move", json!({"ids": [t.pinned, t.free, t.turned], "dx": 1.0, "dy": 1.0}));
    at(&t.s, t.pinned, 3.0, 6.0);
    at(&t.s, t.free, 7.0, 7.0);
    at(&t.s, t.turned, 7.0, 4.0);
    assert_eq!(r["moved"], json!(2), "{r}");
    assert_eq!(guarded(&r, t.pinned), ["PinX", "PinY"]);
    says_nothing(&r);
    run(&mut t.s, "edit.undo", json!({}));
    assert_eq!(doc(&t.s), before.document.as_ref().unwrap(), "one undo step");
}

#[test]
fn a_resize_with_both_sizes_held_changes_nothing() {
    let mut t = table();
    set(&mut t.s, t.wide, "Height", "GUARD(1 in)");
    let before = snapshot(&t.s);
    let r = run(&mut t.s, "shape.resize", json!({"id": t.wide, "x": 2.25, "y": 2.5, "width": 2.0, "height": 2.0}));
    assert_eq!(guarded(&r, t.wide), ["Width", "Height"]);
    assert_unchanged(&t.s, &before, "all held");
}

#[test]
fn a_turned_shape_with_a_guarded_width_grows_along_its_own_height() {
    let mut s = blank_session();
    let id = boxed(&mut s, 3.0, 3.0);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 30.0}));
    set(&mut s, id, "Width", "GUARD(1.5 in)");
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    // The corner at (0, 0) of the shape's frame, on the page.
    let corner = (3.0 - 0.75 * cos + 0.5 * sin, 3.0 - 0.75 * sin - 0.5 * cos);
    let r = run(&mut s, "shape.resize", json!({"id": id, "x": corner.0, "y": corner.1, "width": 2.0, "height": 1.5}));
    near("Width", num(doc(&s), id, "Width"), 1.5);
    near("Height", num(doc(&s), id, "Height"), 1.5);
    at(&s, id, 3.0 - 0.25 * sin, 3.0 + 0.25 * cos);
    assert_eq!(guarded(&r, id), ["Width"]);
}

#[test]
fn an_end_of_a_line_holds_each_of_its_two_cells_by_itself() {
    let mut s = blank_session();
    let line = u32::try_from(run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 3.0}, "to": {"x": 4.0, "y": 3.0}}))["id"].as_u64().unwrap())
        .unwrap();
    set(&mut s, line, "BeginX", "GUARD(2 in)");
    let r = run(&mut s, "shape.set_end", json!({"id": line, "end": "begin", "x": 1.0, "y": 4.0}));
    near("BeginX", num(doc(&s), line, "BeginX"), 2.0);
    near("BeginY", num(doc(&s), line, "BeginY"), 4.0);
    assert_eq!(guarded(&r, line), ["BeginX"]);
    let r = run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"x": 0.5, "y": 5.0}}));
    near("BeginX", num(doc(&s), line, "BeginX"), 2.0);
    near("BeginY", num(doc(&s), line, "BeginY"), 5.0);
    assert_eq!(guarded(&r, line), ["BeginX"]);
    assert_eq!(formula(&s, line, "BeginX"), "GUARD(2 in)");
    // A move of the line: the held end goes up only, the free end goes both ways.
    let r = run(&mut s, "shape.move", json!({"ids": [line], "dx": 1.0, "dy": 1.0}));
    near("BeginX", num(doc(&s), line, "BeginX"), 2.0);
    near("BeginY", num(doc(&s), line, "BeginY"), 6.0);
    near("EndX", num(doc(&s), line, "EndX"), 5.0);
    near("EndY", num(doc(&s), line, "EndY"), 4.0);
    assert_eq!(guarded(&r, line), ["BeginX"]);
}

#[test]
fn a_group_keeps_its_guarded_width_and_its_members_go_with_the_height() {
    let mut s = blank_session();
    let a = boxed(&mut s, 2.0, 3.0);
    let b = boxed(&mut s, 4.0, 3.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    let width = num(doc(&s), group, "Width");
    set(&mut s, group, "Width", &format!("GUARD({width} in)"));
    let (pin_x, height) = (num(doc(&s), group, "PinX"), num(doc(&s), group, "Height"));
    let member_width = num(doc(&s), a, "Width");
    let r = run(&mut s, "shape.resize", json!({"id": group, "x": pin_x - width, "y": 2.5, "width": width * 2.0, "height": height * 2.0}));
    near("the group's width", num(doc(&s), group, "Width"), width);
    near("the group's height", num(doc(&s), group, "Height"), height * 2.0);
    near("its pin along the width", num(doc(&s), group, "PinX"), pin_x);
    near("a member's width", num(doc(&s), a, "Width"), member_width);
    assert_eq!(guarded(&r, group), ["Width"]);
}

/// A container 5 by 3 inches with its middle at (4, 6), round G1 at (3, 6) and F at (5, 6), with `guards` on G1. → the session, G1, F and the container.
fn held_in_a_container(guards: &[(&str, &str)]) -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let g1 = boxed(&mut s, 3.0, 6.0);
    let f = boxed(&mut s, 5.0, 6.0);
    let c = add_container(&mut s, json!({"ids": [g1, f]}));
    run(&mut s, "shape.resize", json!({"id": c, "x": 1.5, "y": 4.5, "width": 5.0, "height": 3.0}));
    for (cell, formula) in guards {
        set(&mut s, g1, cell, formula);
    }
    (s, g1, f, c)
}

/// A move of a container, twice: each member goes by its own cells, the container keeps its size, and the held member stays a member wherever it then stands.
#[test]
fn a_container_that_moves_holds_a_members_guarded_cells_and_keeps_its_size_and_its_members() {
    let one: &[(&str, &str)] = &[("PinX", "GUARD(3 in)")];
    let both: &[(&str, &str)] = &[("PinX", "GUARD(3 in)"), ("PinY", "GUARD(6 in)")];
    for (guards, up, cells) in [(one, 1.0, &["PinX"][..]), (both, 0.0, &["PinX", "PinY"][..])] {
        let (mut s, g1, f, c) = held_in_a_container(guards);
        assert_box("as made", box_of(doc(&s), c), (1.5, 4.5, 6.5, 7.5));
        for step in 1..=2 {
            let k = f64::from(step);
            let r = run(&mut s, "shape.move", json!({"ids": [c], "dx": 1.0, "dy": 1.0}));
            let what = format!("{cells:?}, step {step}");
            assert_box(&what, box_of(doc(&s), c), (1.5 + k, 4.5 + k, 6.5 + k, 7.5 + k));
            at(&s, f, 5.0 + k, 6.0 + k);
            at(&s, g1, 3.0, 6.0 + up * k);
            assert_eq!(guarded(&r, g1), cells, "{what}: {r}");
            says_nothing(&r);
            let mut held = members(&mut s, c);
            held.sort_unstable();
            assert_eq!(held, [g1, f], "{what}: both are members still");
            assert_eq!(codes(doc(&s), g1).get(&4), Some(&vec![c]), "{what}: the member names its container");
        }
    }
}

/// A member of a group is in the group's frame: a move of the group writes none of its cells, so a guard on one holds nothing back.
#[test]
fn a_group_that_moves_takes_a_member_with_a_guarded_pin_with_it() {
    let mut s = blank_session();
    let g1 = boxed(&mut s, 3.0, 6.0);
    let f = boxed(&mut s, 5.0, 6.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [g1, f], "page": 1}))["id"].as_u64().unwrap()).unwrap();
    set(&mut s, g1, "PinX", "GUARD(0.75 in)");
    let r = run(&mut s, "shape.move", json!({"ids": [group], "dx": 1.0, "dy": 1.0}));
    assert!(r.get("guarded").is_none(), "{r}");
    for (id, want) in [(g1, (3.25, 6.5)), (f, (5.25, 6.5))] {
        let corner = shape_corners(doc(&s), 1, id).unwrap()[0];
        near(&format!("left of {id}"), corner.0, want.0);
        near(&format!("bottom of {id}"), corner.1, want.1);
    }
}

#[test]
fn a_saved_drawing_still_says_guard_after_every_change() {
    let mut t = table();
    crate::for_a_sweep(&mut t.s);
    run(&mut t.s, "shape.move", json!({"ids": [t.pinned], "dx": 1.0, "dy": 1.0}));
    run(&mut t.s, "shape.size", json!({"ids": [t.wide], "width": 2.0, "height": 2.0}));
    run(&mut t.s, "shape.rotate", json!({"ids": [t.turned], "angle": 30.0}));
    run(&mut t.s, "file.save_as", json!({"path": "/mem/held.vsdx"}));
    let mut again = blank_session();
    crate::for_a_sweep(&mut again);
    run(&mut again, "file.open", json!({"path": "/mem/held.vsdx"}));
    assert_eq!(formula(&again, t.pinned, "PinX"), "GUARD(3 in)");
    assert_eq!(formula(&again, t.wide, "Width"), "GUARD(1.5 in)");
    assert_eq!(formula(&again, t.turned, "Angle"), "GUARD(0 deg)");
}

/// A flip that a guard holds leaves one shape where it is, also with a local pin off its middle. In a set it goes to its mirrored place and does not turn over.
#[test]
fn a_held_flip_goes_to_the_mirrored_place_and_does_not_turn_over() {
    let mut s = blank_session();
    let held = boxed(&mut s, 3.0, 6.0);
    let free = boxed(&mut s, 6.0, 6.0);
    set(&mut s, held, "LocPinX", "Width*0.25");
    set(&mut s, held, "FlipX", "GUARD(FALSE)");
    let middle = |s: &Session, id: u32| {
        let c = shape_corners(doc(s), 1, id).unwrap();
        (c[0].0 + c[2].0) / 2.0
    };
    let was = (middle(&s, held), middle(&s, free));
    let r = run(&mut s, "shape.flip", json!({"ids": [held], "axis": "horizontal"}));
    assert_eq!(guarded(&r, held), ["FlipX"]);
    near("the box of the held shape alone", middle(&s, held), was.0);
    run(&mut s, "shape.flip", json!({"ids": [held, free], "axis": "horizontal"}));
    // Both boxes are 1.5 wide, so the two change places about the middle of the set.
    near("the box of the held one", middle(&s, held), was.1);
    near("the box of the free one", middle(&s, free), was.0);
    assert_eq!(formula(&s, held, "FlipX"), "GUARD(FALSE)");
}
