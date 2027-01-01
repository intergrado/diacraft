//! A member of a turned group and a shape outside it are sized and turned together, by one box
//! turned as the shape selected first lies. Every expected place is worked out here from the shapes' corners on the page, not by the code under test.

use diacraft_engine::draw::{shape_corners, shape_frame};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::{Tokens, select};
use diacraft_ui_egui::work;
use egui::epaint::ColorMode;
use egui::{CursorIcon, Pos2, Shape};
use serde_json::json;

use crate::edit::draw::lock_ghost::{press_and_move, select as select_ids};
use crate::edit::select_look::selection_look::{handles, painted};
use crate::edit::text::editing::{at, edit_window, edit_window_on};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::large_page::plain_page;
use crate::support::{Rest, Window, button, fast_window_at_with, move_to, run_command};

/// How close what the release made is to what was worked out, in inches: the pointer's place on the screen is a small `f32`.
const BY_POINTER: f64 = 0.02;

struct Scene {
    member: u32,
    other: u32,
    group: u32,
    outside: u32,
}

/// A box turned by `degrees`: its lower-left and upper-right corners in the axes turned back by that angle.
#[derive(Clone, Copy)]
struct Turned {
    degrees: f64,
    low: P,
    high: P,
}

type P = (f64, f64);

impl Turned {
    /// The joint box of the shapes `ids` turned by `degrees`.
    fn of(w: &Window, ids: &[u32], degrees: f64) -> Turned {
        let points: Vec<P> = ids.iter().flat_map(|id| corners(w, *id)).map(|p| about((0.0, 0.0), -degrees, p)).collect();
        let low = points.iter().fold((f64::INFINITY, f64::INFINITY), |a, p| (a.0.min(p.0), a.1.min(p.1)));
        let high = points.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |a, p| (a.0.max(p.0), a.1.max(p.1)));
        Turned { degrees, low, high }
    }

    /// The page point at (`fx`, `fy`) of the box, (0, 0) its lower left, grown by `margin` inches on every side.
    fn place(self, (fx, fy): P, margin: f64) -> P {
        let (low, high) = ((self.low.0 - margin, self.low.1 - margin), (self.high.0 + margin, self.high.1 + margin));
        about((0.0, 0.0), self.degrees, (low.0 + fx * (high.0 - low.0), low.1 + fy * (high.1 - low.1)))
    }
}

/// A window at 100% with Snap off, large enough that no drag of these tests leaves the drawing.
fn window() -> Window {
    let mut w = edit_window([2200.0, 1500.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    w
}

fn drawn(w: &mut Window, from: P, to: P) -> u32 {
    let params = json!({"page": 1, "tool": "rectangle", "points": [[from.0, from.1], [to.0, to.1]]});
    u32::try_from(w.state_mut().execute("shape.draw", &params).unwrap()["id"].as_u64().unwrap()).unwrap()
}

/// The vector's drawing: a group of 4 by 1 in with its middle at (4, 5), two rectangles of 1.25 by 1 in at its ends, turned by 30 degrees; and a rectangle of the same size
/// outside, its middle at (7, 6.625).
fn scene(w: &mut Window) -> Scene {
    let member = drawn(w, (2.0, 4.5), (3.25, 5.5));
    let other = drawn(w, (4.75, 4.5), (6.0, 5.5));
    let group = w.state_mut().execute("shape.group", &json!({"page": 1, "ids": [member, other]})).unwrap()["id"].as_u64().unwrap();
    let group = u32::try_from(group).unwrap();
    w.state_mut().execute("shape.rotate", &json!({"page": 1, "ids": [group], "angle": 30.0})).unwrap();
    let outside = drawn(w, (6.375, 6.125), (7.625, 7.125));
    w.rest();
    Scene { member, other, group, outside }
}

fn corners(w: &Window, id: u32) -> [P; 4] {
    let doc = w.state().session().document().unwrap();
    shape_corners(doc, doc.pages.get(0).unwrap().id, id).unwrap()
}

fn angle(w: &Window, id: u32) -> f64 {
    let doc = w.state().session().document().unwrap();
    shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap().angle.to_degrees()
}

fn pin(w: &Window, id: u32) -> P {
    let doc = w.state().session().document().unwrap();
    let frame = shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap();
    (frame.pin_x, frame.pin_y)
}

fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// `p` turned counterclockwise by `degrees` about `c`.
fn about(c: P, degrees: f64, p: P) -> P {
    let (s, k) = degrees.to_radians().sin_cos();
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (c.0 + x * k - y * s, c.1 + x * s + y * k)
}

/// How many inches of the page one screen point is.
fn inches_per_point(w: &Window) -> f64 {
    1.0 / f64::from((at(w, 1.0, 0.0) - at(w, 0.0, 0.0)).length())
}

/// The screen place of the handle at `f` of the box drawn, `margin` points off the joint box.
fn handle_place(w: &Window, b: Turned, f: P) -> Pos2 {
    let p = b.place(f, f64::from(select::BOX_MARGIN) * inches_per_point(w));
    at(w, p.0, p.1)
}

/// The turning handle: above the middle of the box's top, turned with it.
fn turning_place(w: &Window, b: Turned) -> P {
    let k = inches_per_point(w);
    let margin = f64::from(select::BOX_MARGIN) * k;
    let top = b.place((0.5, 1.0), margin);
    about(top, b.degrees, (top.0, top.1 + f64::from(select::ROTATE_CENTRE) * k))
}

fn assert_handles_round(w: &Window, b: Turned, what: &str) {
    let drawn = handles(w);
    assert_eq!(drawn.len(), 8, "{what}: eight handles: {drawn:?}");
    for f in [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (1.0, 1.0), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)] {
        let want = handle_place(w, b, f);
        assert!(drawn.iter().any(|(centre, _)| centre.distance(want) <= 1.0), "{what}: no handle at {f:?} = {want:?} of {drawn:?}");
    }
}

fn cursor_at(w: &mut Window, p: Pos2) -> CursorIcon {
    for _ in 0..3 {
        move_to(w, p);
    }
    w.output().platform_output.cursor_icon
}

/// Whether a thin grey outline with a corner at each of `corners` is drawn.
fn outline_drawn(w: &Window, corners: [P; 4]) -> bool {
    let t = Tokens::light();
    let want: Vec<Pos2> = corners.iter().map(|p| at(w, p.0, p.1)).collect();
    painted(w).into_iter().any(|s| match s {
        Shape::Path(path) if matches!(path.stroke.color, ColorMode::Solid(c) if c == t.select_box) => {
            want.iter().all(|w| path.points.iter().any(|p| p.distance(*w) <= 1.0))
        }
        _ => false,
    })
}

fn assert_near(what: &str, got: P, want: P, within: f64) {
    assert!((got.0 - want.0).abs() <= within && (got.1 - want.1).abs() <= within, "{what}: {got:?}, want {want:?}");
}

fn release(w: &mut Window, to: Pos2) {
    button(w, to, false);
    w.rest();
}

#[test]
fn the_box_round_a_member_and_a_shape_outside_is_turned_as_the_member_and_the_group_shows_thin() {
    for percent in [50, 100, 200] {
        let mut w = window();
        let s = scene(&mut w);
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        select_ids(&mut w, &[s.member, s.outside]);
        let b = Turned::of(&w, &[s.member, s.outside], 30.0);
        assert_handles_round(&w, b, &format!("{percent} %"));
        assert!(outline_drawn(&w, corners(&w, s.group)), "{percent} %: the group's own frame shows");
        let glyph = turning_place(&w, b);
        let glyph = at(&w, glyph.0, glyph.1);
        assert_eq!(cursor_at(&mut w, glyph), CursorIcon::Grab, "{percent} %: the turning handle");
    }
}

#[test]
fn the_box_is_turned_as_the_shape_selected_first() {
    let mut w = window();
    let s = scene(&mut w);
    select_ids(&mut w, &[s.outside, s.member]);
    let b = Turned::of(&w, &[s.member, s.outside], 0.0);
    assert_handles_round(&w, b, "the shape of the page first");
}

#[test]
fn a_corner_dragged_grows_both_shapes_alike_about_the_opposite_corner_and_is_size_objects() {
    let mut w = window();
    let s = scene(&mut w);
    select_ids(&mut w, &[s.member, s.outside]);
    let ids = [s.member, s.outside];
    let before: Vec<[P; 4]> = ids.iter().map(|id| corners(&w, *id)).collect();
    let kept = corners(&w, s.other);
    let b = Turned::of(&w, &ids, 30.0);
    let (anchor, dragged) = (b.place((0.0, 1.0), 0.0), b.place((1.0, 0.0), 0.0));
    let from = handle_place(&w, b, (1.0, 0.0));
    let by = ((dragged.0 - anchor.0) * 0.5, (dragged.1 - anchor.1) * 0.5);
    let to = from + (at(&w, by.0, by.1) - at(&w, 0.0, 0.0));
    press_and_move(&mut w, from, to);
    let preview = w.state().drag_preview().expect("a drag is on").sized.expect("it sizes");
    let width = b.high.0 - b.low.0;
    assert!((preview.2 - 1.5 * width).abs() < BY_POINTER, "{preview:?}");
    release(&mut w, to);
    for (id, was) in ids.iter().zip(&before) {
        for (got, was) in corners(&w, *id).into_iter().zip(was) {
            let want = (anchor.0 + (was.0 - anchor.0) * 1.5, anchor.1 + (was.1 - anchor.1) * 1.5);
            assert_near("about the opposite corner", got, want, BY_POINTER);
        }
    }
    for (got, was) in corners(&w, s.other).into_iter().zip(kept) {
        assert_near("the other member stays", got, was, 1.0e-6);
    }
    assert!((angle(&w, s.group) - 30.0).abs() < 1.0e-6, "the group's angle stays");
    assert_eq!(last_step(&w).as_deref(), Some("Size Objects"));
}

#[test]
fn a_side_handle_sizes_one_direction_where_the_shapes_lie_along_the_box_and_both_where_one_does_not() {
    for (turn_outside, uniform) in [(30.0, false), (0.0, true)] {
        let mut w = window();
        let s = scene(&mut w);
        w.state_mut().execute("shape.rotate", &json!({"page": 1, "ids": [s.outside], "angle": turn_outside})).unwrap();
        w.rest();
        select_ids(&mut w, &[s.member, s.outside]);
        let ids = [s.member, s.outside];
        let before: Vec<[P; 4]> = ids.iter().map(|id| corners(&w, *id)).collect();
        let b = Turned::of(&w, &ids, 30.0);
        let width = b.high.0 - b.low.0;
        let middle_left = b.place((0.0, 0.5), 0.0);
        let from = handle_place(&w, b, (1.0, 0.5));
        let along = about((0.0, 0.0), 30.0, (width * 0.5, 0.0));
        let to = from + (at(&w, along.0, along.1) - at(&w, 0.0, 0.0));
        press_and_move(&mut w, from, to);
        release(&mut w, to);
        for (id, was) in ids.iter().zip(&before) {
            for (got, was) in corners(&w, *id).into_iter().zip(was) {
                let q = about((0.0, 0.0), -30.0, *was);
                let m = about((0.0, 0.0), -30.0, middle_left);
                let v = if uniform { m.1 + (q.1 - m.1) * 1.5 } else { q.1 };
                let want = about((0.0, 0.0), 30.0, (m.0 + (q.0 - m.0) * 1.5, v));
                assert_near(&format!("outside at {turn_outside}"), got, want, BY_POINTER);
            }
        }
    }
}

#[test]
fn the_turning_handle_turns_the_whole_group_with_the_shape_outside() {
    let mut w = window();
    let s = scene(&mut w);
    select_ids(&mut w, &[s.member, s.outside]);
    let ids = [s.member, s.other, s.outside];
    let before: Vec<[P; 4]> = ids.iter().map(|id| corners(&w, *id)).collect();
    let cells = (pin(&w, s.member), angle(&w, s.member), pin(&w, s.other));
    let b = Turned::of(&w, &[s.member, s.outside], 30.0);
    let middle = b.place((0.5, 0.5), 0.0);
    let grab = turning_place(&w, b);
    let swung = about(middle, -30.0, grab);
    let (from, to) = (at(&w, grab.0, grab.1), at(&w, swung.0, swung.1));
    press_and_move(&mut w, from, to);
    release(&mut w, to);
    assert_eq!(last_step(&w).as_deref(), Some("Rotate Shape"));
    assert!(angle(&w, s.group).abs() < 1.0e-3, "the group's angle: {}", angle(&w, s.group));
    assert!((angle(&w, s.outside) + 30.0).abs() < 1.0e-3, "{}", angle(&w, s.outside));
    assert_eq!((pin(&w, s.member), angle(&w, s.member), pin(&w, s.other)), cells, "the members keep their cells");
    for (id, was) in ids.iter().zip(&before) {
        for (got, was) in corners(&w, *id).into_iter().zip(was) {
            assert_near("as one piece", got, about(middle, -30.0, *was), BY_POINTER);
        }
    }
}

#[test]
fn members_of_one_group_alone_turn_by_themselves() {
    let mut w = window();
    let s = scene(&mut w);
    select_ids(&mut w, &[s.member, s.other]);
    let b = Turned::of(&w, &[s.member, s.other], 30.0);
    assert_handles_round(&w, b, "two members");
    let middle = b.place((0.5, 0.5), 0.0);
    let grab = turning_place(&w, b);
    let swung = about(middle, -30.0, grab);
    let (from, to) = (at(&w, grab.0, grab.1), at(&w, swung.0, swung.1));
    press_and_move(&mut w, from, to);
    release(&mut w, to);
    assert!((angle(&w, s.group) - 30.0).abs() < 1.0e-6, "the group stays");
    assert!((angle(&w, s.member) + 30.0).abs() < 1.0e-3, "the member turns: {}", angle(&w, s.member));
}

#[test]
fn a_member_and_its_own_group_are_the_box_of_the_group() {
    let mut w = window();
    let s = scene(&mut w);
    select_ids(&mut w, &[s.member, s.group]);
    let b = Turned::of(&w, &[s.group], 30.0);
    assert_handles_round(&w, b, "the group counts");
}

#[test]
fn a_set_of_shapes_of_the_page_keeps_its_box_square_to_the_page() {
    let mut w = window();
    let a = drawn(&mut w, (2.0, 3.0), (3.0, 4.0));
    let other = drawn(&mut w, (5.0, 5.0), (6.0, 6.0));
    w.state_mut().execute("shape.rotate", &json!({"page": 1, "ids": [other], "angle": 30.0})).unwrap();
    w.rest();
    select_ids(&mut w, &[other, a]);
    let b = Turned::of(&w, &[a, other], 0.0);
    assert_handles_round(&w, b, "no member");
}

/// A selection of more shapes than have frames of their own has the turned box too, and it is read once for them and kept.
#[test]
fn a_selection_of_more_than_a_thousand_shapes_with_such_a_member_has_the_turned_box_and_reads_it_once() {
    let (session, ids) = plain_page(1_003);
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    let group = w.state_mut().execute("shape.group", &json!({"page": 1, "ids": [ids[0], ids[1]]})).unwrap()["id"].as_u64().unwrap();
    w.state_mut().execute("shape.rotate", &json!({"page": 1, "ids": [group], "angle": 30.0})).unwrap();
    w.rest();
    let mut chosen = vec![ids[0]];
    chosen.extend_from_slice(&ids[2..]);
    select_ids(&mut w, &chosen);
    let b = Turned::of(&w, &chosen, 30.0);
    assert_handles_round(&w, b, "1002 shapes");
    work::reset();
    w.step();
    assert_eq!(work::work().frame_takes, 0, "a frame at rest reads nothing for the box round the selection");
}

#[test]
#[ignore = "writes pictures of the box of a member and a shape outside to MIXED_LOOK_DUMP, for a person to look at"]
fn a_look_at_a_member_and_a_shape_outside() {
    let out = std::path::PathBuf::from(std::env::var_os("MIXED_LOOK_DUMP").expect("MIXED_LOOK_DUMP names the folder to write to"));
    std::fs::create_dir_all(&out).unwrap();
    for theme in ["light", "dark"] {
        for percent in [100, 200] {
            let textures = Textures::default();
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
            let mut w = fast_window_at_with(app, [2200.0, 1500.0], 1.0, textures.clone());
            w.rest();
            w.state_mut().execute("window.theme", &json!({"theme": theme})).unwrap();
            run_command(&mut w, "snap.set", json!({"snap": false}));
            run_command(&mut w, "view.zoom", json!({"percent": 100}));
            let s = scene(&mut w);
            run_command(&mut w, "view.zoom", json!({"percent": percent}));
            select_ids(&mut w, &[s.member, s.outside]);
            save_png(&out.join(format!("selected-{percent}-{theme}.png")), paint(&w, &textures));
            let b = Turned::of(&w, &[s.member, s.outside], 30.0);
            let (anchor, dragged) = (b.place((0.0, 1.0), 0.0), b.place((1.0, 0.0), 0.0));
            let from = handle_place(&w, b, (1.0, 0.0));
            let by = ((dragged.0 - anchor.0) * 0.25, (dragged.1 - anchor.1) * 0.25);
            let to = from + (at(&w, by.0, by.1) - at(&w, 0.0, 0.0));
            press_and_move(&mut w, from, to);
            save_png(&out.join(format!("corner-drag-{percent}-{theme}.png")), paint(&w, &textures));
            release(&mut w, to);
            let b = Turned::of(&w, &[s.member, s.outside], 30.0);
            let middle = b.place((0.5, 0.5), 0.0);
            let grab = turning_place(&w, b);
            let swung = about(middle, -30.0, grab);
            let (from, to) = (at(&w, grab.0, grab.1), at(&w, swung.0, swung.1));
            press_and_move(&mut w, from, to);
            save_png(&out.join(format!("turn-drag-{percent}-{theme}.png")), paint(&w, &textures));
            release(&mut w, to);
        }
    }
}
