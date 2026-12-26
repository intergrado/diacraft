//! An angle other than 0 typed for a shape with no 3-D rotation (`RotationType` 0) gives it the parallel view, so that it turns at once (
//! `docs/commands/format.md`), through `Session::execute` as the control channel calls it, with the cells a file holds and the picture the renderer draws.

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Rendered, View};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::formatting::effects::effects_commands::{held, look, near, put, rectangle, undo_steps};
use crate::{run, snapshot};

/// The keys of the three angles and their cells.
const ANGLES: [(&str, &str); 3] = [("x", "RotationXAngle"), ("y", "RotationYAngle"), ("z", "RotationZAngle")];

/// `shape.rotation_3d` of the shapes `ids` with the fields `fields`.
fn turn(s: &mut Session, ids: &[u32], fields: &Value) -> Value {
    let mut params = fields.clone();
    params["ids"] = json!(ids);
    run(s, "shape.rotation_3d", params)
}

/// What `shape.formatting` says of the rotation of shape `id`.
fn rotation(s: &mut Session, id: u32) -> Value {
    look(s, id)["rotation_3d"].clone()
}

/// A cell of the style sheet 0, which every shape with no nearer style reads.
fn put_root_style(s: &mut Session, cell: &str, text: &str) {
    s.edit("test: a style cell", |d: &mut Document| {
        d.write_cell(&SheetRef::Style(0), &CellAddr::direct(cell), CellEdit::Value(CellValue::from_text(text)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// Page 1 drawn at 100 pixels to the inch with no paper, so that a pixel's alpha is what the shapes put there.
fn render(s: &Session) -> Rendered {
    let d = doc(s);
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(None);
    renderer.render(d, 1, &View::fit_page(d, 1, 100.0).unwrap())
}

/// The width and the height in pixels of the box of what is drawn.
fn ink(pic: &Rendered) -> (usize, usize) {
    let (w, h) = (pic.width as usize, pic.height as usize);
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for y in 0..h {
        for x in 0..w {
            if pic.rgba_premul[(y * w + x) * 4 + 3] > 127 {
                let (x0, y0, x1, y1) = found.unwrap_or((x, y, x, y));
                found = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
            }
        }
    }
    let (x0, y0, x1, y1) = found.expect("something is drawn");
    (x1 - x0 + 1, y1 - y0 + 1)
}

#[test]
fn an_angle_given_for_a_flat_rectangle_gives_it_the_parallel_view_in_one_step() {
    for (key, cell) in ANGLES {
        let (mut s, id) = rectangle();
        assert!(rotation(&mut s, id).is_null(), "{key}: flat to begin with");
        let before = snapshot(&s);
        assert_eq!(turn(&mut s, &[id], &json!({ (key): 40 })), json!({"page": 1, "formatted": 1}), "{key}");
        assert_eq!(held(&s, id, "RotationType"), Some(1.0), "{key}: the parallel view");
        assert!(near(held(&s, id, cell).unwrap(), 40_f64.to_radians()), "{key}: {:?}", held(&s, id, cell));
        let shown = rotation(&mut s, id);
        assert_eq!(shown["type"], json!(1), "{key}: {shown}");
        assert!((shown[key].as_f64().unwrap() - 40.0).abs() < 1.0e-4, "{key}: {shown}");
        assert_eq!(held(&s, id, "Perspective"), None, "{key}: a perspective is not given");
        assert_eq!(undo_steps(&s), before.undo_steps + 1, "{key}: one step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{key}: undone");
    }
}

/// 45 degrees for X on a flat rectangle leaves the other rotation cells at 0.
#[test]
fn forty_five_degrees_for_x_give_the_parallel_view_with_the_other_rotation_cells_at_0() {
    let (mut s, id) = rectangle();
    turn(&mut s, &[id], &json!({"x": 45}));
    assert_eq!(held(&s, id, "RotationType"), Some(1.0));
    assert!(near(held(&s, id, "RotationXAngle").unwrap(), 45_f64.to_radians()));
    for cell in ["RotationYAngle", "RotationZAngle", "Perspective", "DistanceFromGround"] {
        assert_eq!(held(&s, id, cell).unwrap_or(0.0), 0.0, "{cell}");
    }
}

#[test]
fn the_picture_of_a_rectangle_turned_by_a_typed_angle_is_narrower_by_its_cosine() {
    let (mut s, id) = rectangle();
    let flat = render(&s);
    turn(&mut s, &[id], &json!({"x": 40}));
    let turned = render(&s);
    assert!(turned.rgba_premul != flat.rgba_premul, "the turn is drawn");
    let ((wide, high), (turned_wide, turned_high)) = (ink(&flat), ink(&turned));
    // X turns about the vertical axis: the width shrinks to cos 40 of it, 0.766, and the height stays.
    let share = f64::from(u32::try_from(turned_wide).unwrap()) / f64::from(u32::try_from(wide).unwrap());
    assert!((share - 40_f64.to_radians().cos()).abs() < 0.03, "width {turned_wide} of {wide}");
    assert!(turned_high.abs_diff(high) <= 2, "height {turned_high} of {high}");
}

#[test]
fn the_angles_back_at_zero_leave_the_parallel_view_which_draws_flat() {
    let (mut s, id) = rectangle();
    let flat = render(&s);
    turn(&mut s, &[id], &json!({"x": 40, "y": 20, "z": 10}));
    turn(&mut s, &[id], &json!({"x": 0, "y": 0, "z": 0}));
    assert_eq!(held(&s, id, "RotationType"), Some(1.0));
    assert!(render(&s).rgba_premul == flat.rgba_premul, "no turn is left to draw");
}

/// An angle of 0 is none, and so is a whole turn, though its cell is held to 359.9; a negative angle is held to 0.
#[test]
fn an_angle_of_zero_or_a_whole_turn_gives_no_type() {
    for fields in [json!({"x": 0}), json!({"y": 0}), json!({"z": 0}), json!({"x": 360}), json!({"y": 720}), json!({"z": -30})] {
        let (mut s, id) = rectangle();
        turn(&mut s, &[id], &fields);
        assert_eq!(held(&s, id, "RotationType"), None, "{fields}");
    }
    // An angle past a turn is held to 359.9, which turns the shape.
    let (mut s, id) = rectangle();
    turn(&mut s, &[id], &json!({"x": 400}));
    assert_eq!(held(&s, id, "RotationType"), Some(1.0));
}

#[test]
fn a_distance_or_keep_text_flat_gives_no_type() {
    for fields in [json!({"distance_from_ground": 36}), json!({"keep_text_flat": true})] {
        let (mut s, id) = rectangle();
        turn(&mut s, &[id], &fields);
        assert_eq!(held(&s, id, "RotationType"), None, "{fields}");
    }
}

/// "No Rotation" and Reset give the type 0: the angle given beside them is kept, and shows nothing.
#[test]
fn a_type_given_in_the_call_holds_over_an_angle() {
    for fields in [json!({"x": 40, "preset": "none"}), json!({"x": 40, "reset": true})] {
        let (mut s, id) = rectangle();
        turn(&mut s, &[id], &fields);
        assert_eq!(held(&s, id, "RotationType"), Some(0.0), "{fields}");
        assert!(near(held(&s, id, "RotationXAngle").unwrap(), 40_f64.to_radians()), "{fields}: the angle is kept");
        assert!(rotation(&mut s, id).is_null(), "{fields}: and shows nothing");
    }
}

#[test]
fn a_shape_that_has_a_type_keeps_it() {
    for kind in 1..=6 {
        let (mut s, id) = rectangle();
        put(&mut s, id, "RotationType", &kind.to_string());
        turn(&mut s, &[id], &json!({"x": 40}));
        assert_eq!(held(&s, id, "RotationType"), Some(f64::from(kind)), "type {kind}");
    }
}

#[test]
fn a_type_that_the_style_gives_is_not_written_over() {
    let (mut s, id) = rectangle();
    put_root_style(&mut s, "RotationType", "3");
    put_root_style(&mut s, "RotationXAngle", "0");
    assert_eq!(rotation(&mut s, id)["type"], json!(3), "the shape reads the style's type");
    turn(&mut s, &[id], &json!({"x": 40}));
    assert_eq!(held(&s, id, "RotationType"), None, "the shape holds no type of its own");
    assert_eq!(rotation(&mut s, id)["type"], json!(3));
}

#[test]
fn a_perspective_given_with_an_angle_makes_a_perspective_view_and_none_leaves_the_parallel_one() {
    for (perspective, want) in [(30, 2.0), (0, 1.0)] {
        let (mut s, id) = rectangle();
        turn(&mut s, &[id], &json!({"x": 40, "perspective": perspective}));
        assert_eq!(held(&s, id, "RotationType"), Some(want), "perspective {perspective}");
    }
}

/// A parallel view has no perspective: one that a flat shape holds goes to 0 with the type.
#[test]
fn a_perspective_a_flat_shape_holds_goes_to_none_with_the_parallel_view() {
    let (mut s, id) = rectangle();
    put(&mut s, id, "RotationType", "0");
    put(&mut s, id, "Perspective", "0.5");
    turn(&mut s, &[id], &json!({"x": 40}));
    assert_eq!((held(&s, id, "RotationType"), held(&s, id, "Perspective")), (Some(1.0), Some(0.0)));
}

#[test]
fn each_shape_of_a_call_is_asked_for_its_own_type_in_one_step() {
    let (mut s, flat) = rectangle();
    let oblique = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    put(&mut s, oblique, "RotationType", "4");
    let steps = undo_steps(&s);
    assert_eq!(turn(&mut s, &[flat, oblique], &json!({"x": 40}))["formatted"], 2);
    assert_eq!((held(&s, flat, "RotationType"), held(&s, oblique, "RotationType")), (Some(1.0), Some(4.0)));
    assert_eq!(undo_steps(&s), steps + 1);
}

/// A group is written itself: its own sheet takes the type, and no member's cell changes.
#[test]
fn a_group_takes_the_parallel_view_on_its_own_sheet() {
    let (mut s, a) = rectangle();
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    turn(&mut s, &[g], &json!({"x": 40}));
    assert_eq!(held(&s, g, "RotationType"), Some(1.0));
    for member in [a, b] {
        assert_eq!((held(&s, member, "RotationType"), held(&s, member, "RotationXAngle")), (None, None), "member {member}");
    }
}
