//! The handles of a member of a turned or a flipped group: where they stand, what a drag previews, and that the release makes what the preview showed.
//! What is expected is worked out here from the frames of the shapes (subtract the local pin, flip, turn, add the pin), not by the code under test.

use diacraft_engine::Session;
use diacraft_engine::draw::{shape_corners, shape_frame};
use diacraft_testkit::package::{cell, shape};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::{Tokens, select};
use egui::epaint::ColorMode;
use egui::{CursorIcon, Key, Modifiers, Pos2, Rect, Shape, vec2};
use serde_json::json;

use crate::edit::draw::lock_ghost::select as select_ids;
use crate::edit::select_look::selection_look::{handles, painted};
use crate::edit::text::editing::{at, click_at, edit_window, key, shape_ids};
use crate::files::fixture::{self, group, page_with, posed, rectangle};
use crate::files::saving::ctrl;
use crate::panes::panes::{is_enabled, open, shown_in, type_in};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, button, fast_window, fast_window_at_with, move_to, run_command};

/// How close a number the pointer made is to the one worked out: a pointer's place on the screen is a small `f32`.
const BY_POINTER: f64 = 0.01;

/// How close what the release made is to what the preview showed, in inches.
const AS_SHOWN: f64 = 1.0e-6;

/// Where a shape is in its parent's frame.
#[derive(Clone, Copy)]
struct Frame {
    pin: (f64, f64),
    size: (f64, f64),
    loc: (f64, f64),
    degrees: f64,
    flip: (bool, bool),
}

impl Frame {
    /// A box of `size` whose local pin is at its middle, with its pin at `pin`.
    fn middled(pin: (f64, f64), size: (f64, f64)) -> Frame {
        Frame { pin, size, loc: (size.0 / 2.0, size.1 / 2.0), degrees: 0.0, flip: (false, false) }
    }

    fn turned(self, degrees: f64) -> Frame {
        Frame { degrees, ..self }
    }

    fn flipped(self, x: bool, y: bool) -> Frame {
        Frame { flip: (x, y), ..self }
    }

    fn cells(&self) -> String {
        let mut cells = posed(self.pin.0, self.pin.1, self.size.0, self.size.1, self.loc, self.degrees.to_radians());
        for (name, on) in [("FlipX", self.flip.0), ("FlipY", self.flip.1)] {
            if on {
                cells.push_str(&cell(name, "1"));
            }
        }
        cells
    }

    /// A point of this frame in the parent's.
    fn up(&self, p: (f64, f64)) -> (f64, f64) {
        let (mut x, mut y) = (p.0 - self.loc.0, p.1 - self.loc.1);
        (x, y) = (if self.flip.0 { -x } else { x }, if self.flip.1 { -y } else { y });
        let (s, c) = self.degrees.to_radians().sin_cos();
        (x * c - y * s + self.pin.0, x * s + y * c + self.pin.1)
    }
}

/// A point of the innermost frame on the page: `frames` are the member's own and then its groups', the innermost first.
fn on_page(frames: &[Frame], p: (f64, f64)) -> (f64, f64) {
    frames.iter().fold(p, |p, frame| frame.up(p))
}

/// The four corners of the member (frames as for [`on_page`]) on the page, in the order of its own frame.
fn page_corners(frames: &[Frame]) -> [(f64, f64); 4] {
    let (w, h) = frames[0].size;
    [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(|p| on_page(frames, p))
}

/// The way up on the page of the member, however its groups are flipped: the side the turning handle stands beyond.
fn page_up(frames: &[Frame]) -> (f64, f64) {
    let degrees =
        frames.iter().skip(1).fold(frames[0].degrees, |angle, group| group.degrees + if group.flip.0 != group.flip.1 { -angle } else { angle });
    let (s, c) = degrees.to_radians().sin_cos();
    (-s, c)
}

/// A group of two squares of an inch, side by side, as V26 has it: the group's frame as given, its members' ids 11 (left) and 12 (right).
fn two_squares(frame: Frame) -> (Vec<u8>, [Frame; 2]) {
    let (left, right) = (Frame::middled((0.5, 0.5), (1.0, 1.0)), Frame::middled((1.5, 0.5), (1.0, 1.0)));
    let members = [shape(11, &[left.cells(), rectangle(1.0, 1.0)].concat()), shape(12, &[right.cells(), rectangle(1.0, 1.0)].concat())];
    (page_with(&group(10, &frame.cells(), "", &members.concat())), [right, frame])
}

fn turned_by_30() -> Frame {
    Frame::middled((6.0, 4.0), (2.0, 1.0)).turned(30.0)
}

fn flipped_top_to_bottom() -> Frame {
    Frame::middled((6.0, 4.0), (2.0, 1.0)).flipped(false, true)
}

/// A window at 100% on the drawing `bytes`, with Snap off, so that a drag lands where the pointer is.
fn window_of(dir: &TempDir, bytes: &[u8]) -> Window {
    let mut w = snapping_window_of(dir, bytes);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    w
}

/// A window at 100% on the drawing `bytes`, with Snap as it is at first.
fn snapping_window_of(dir: &TempDir, bytes: &[u8]) -> Window {
    let path = fixture::write(dir.path(), "turned.vsdx", bytes);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// A click on the group and one on the member 12: the second click reaches it. The frames between them are more than half a second, so that they are no double click.
fn click_to_member(w: &mut Window, frames: &[Frame]) {
    let middle = on_page(frames, (frames[0].size.0 / 2.0, frames[0].size.1 / 2.0));
    click_at(w, middle.0, middle.1);
    assert_eq!(w.state().selection(), [10], "the first click takes the group");
    for _ in 0..40 {
        w.step();
    }
    click_at(w, middle.0, middle.1);
    assert_eq!(w.state().selection(), [12], "the second click reaches the member");
}

/// A screen point of the handle of the member at `(fx, fy)` of its box (0, 0 at its own lower left).
fn handle_point(w: &Window, frames: &[Frame], (fx, fy): (f64, f64)) -> Pos2 {
    let p = on_page(frames, (frames[0].size.0 * fx, frames[0].size.1 * fy));
    at(w, p.0, p.1)
}

/// The place on the page of the turning handle: the theme's distance in screen points beyond the member's upper side.
fn turning_place(w: &Window, frames: &[Frame]) -> (f64, f64) {
    let middle = on_page(frames, (frames[0].size.0 / 2.0, frames[0].size.1 / 2.0));
    let up = page_up(frames);
    let per_inch = f64::from((at(w, 1.0, 0.0) - at(w, 0.0, 0.0)).length());
    let out = frames[0].size.1 / 2.0 + f64::from(select::ROTATE_CENTRE) / per_inch;
    (middle.0 + up.0 * out, middle.1 + up.1 * out)
}

fn turning_handle(w: &Window, frames: &[Frame]) -> Pos2 {
    let p = turning_place(w, frames);
    at(w, p.0, p.1)
}

/// The handles drawn are the eight of the box with these corners on the page (in the order of its own frame), each within a point.
fn assert_handles_on_corners(w: &Window, corners: [(f64, f64); 4]) {
    let drawn = handles(w);
    assert_eq!(drawn.len(), 8, "eight handles: {drawn:?}");
    for (n, corner) in corners.iter().enumerate() {
        let next = corners[(n + 1) % 4];
        for p in [*corner, ((corner.0 + next.0) / 2.0, (corner.1 + next.1) / 2.0)] {
            let want = at(w, p.0, p.1);
            assert!(drawn.iter().any(|(centre, _)| centre.distance(want) <= 1.0), "no handle at {p:?} = {want:?} of {drawn:?}");
        }
    }
}

/// The handles drawn are the eight of the member's box, as [`page_corners`] works it out from the frames.
fn assert_eight_handles_on(w: &Window, frames: &[Frame]) {
    assert_handles_on_corners(w, page_corners(frames));
}

fn cursor_at(w: &mut Window, p: Pos2) -> CursorIcon {
    for _ in 0..3 {
        move_to(w, p);
    }
    w.output().platform_output.cursor_icon
}

/// Presses on `from` and moves to `to`, leaving the button down. A drag keeps the window repainting, so it is stepped and not brought to rest; the snap reads on the test's thread.
fn press_and_move(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    for _ in 0..3 {
        w.step();
    }
}

/// Cancels the drag: Escape, then the button comes up.
fn cancel(w: &mut Window, at: Pos2) {
    key(w, Key::Escape, Modifiers::NONE);
    button(w, at, false);
    w.rest();
}

/// The box a resize drag previews: the corner at (0, 0) of the member's own frame on the page, and the size along its axes.
fn sized(w: &Window) -> (f64, f64, f64, f64) {
    w.state().drag_preview().expect("a drag is on").sized.expect("it sizes")
}

fn turned_preview(w: &Window) -> f64 {
    w.state().drag_preview().expect("a drag is on").turned.expect("it turns")
}

fn near(got: f64, want: f64, within: f64) -> bool {
    (got - want).abs() <= within
}

fn near_point(got: (f64, f64), want: (f64, f64), within: f64) -> bool {
    near(got.0, want.0, within) && near(got.1, want.1, within)
}

fn corners_of(w: &Window, id: u32) -> [(f64, f64); 4] {
    let doc = w.state().session().document().unwrap();
    shape_corners(doc, doc.pages.get(0).unwrap().id, id).unwrap()
}

fn frame_of_shape(w: &Window, id: u32) -> diacraft_engine::draw::Frame {
    let doc = w.state().session().document().unwrap();
    shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap()
}

/// The name of the step Undo would take back.
fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The point `p` turned counterclockwise by `degrees` about `centre`.
fn about(centre: (f64, f64), degrees: f64, p: (f64, f64)) -> (f64, f64) {
    let (s, c) = degrees.to_radians().sin_cos();
    let (x, y) = (p.0 - centre.0, p.1 - centre.1);
    (centre.0 + x * c - y * s, centre.1 + x * s + y * c)
}

/// The screen box of the outline a drag previews: what is drawn in the edit line's colour and width.
fn previewed_box(w: &Window) -> Rect {
    let t = Tokens::light();
    let paths = painted(w).into_iter().filter_map(|s| match s {
        Shape::Path(p) if matches!(p.stroke.color, ColorMode::Solid(c) if c == t.edit_line) && (p.stroke.width - 1.5).abs() < 1e-3 => {
            Some(Rect::from_points(&p.points))
        }
        _ => None,
    });
    paths.reduce(Rect::union).expect("the drag draws an outline")
}

fn screen_box(w: &Window, corners: &[(f64, f64)]) -> Rect {
    let points: Vec<Pos2> = corners.iter().map(|p| at(w, p.0, p.1)).collect();
    Rect::from_points(&points)
}

fn assert_box(got: Rect, want: Rect) {
    assert!((got.min - want.min).length() < 1.5 && (got.max - want.max).length() < 1.5, "{got:?} is not {want:?}");
}

// ---- the handles ------------------------------------------------------------------------------------------------------------------------------

/// A second click selects the member of a group turned by 30 degrees; eight handles sit on its own sides, tilted with the group.
#[test]
fn a_member_of_a_turned_group_has_its_eight_handles_on_its_tilted_box() {
    let dir = TempDir::new("turned-handles");
    let (bytes, frames) = two_squares(turned_by_30());
    let mut w = window_of(&dir, &bytes);
    click_to_member(&mut w, &frames);
    assert_eight_handles_on(&w, &frames);
}

/// The turning handle stands beyond the upper side of the member as it lies on the page.
#[test]
fn the_turning_handle_of_a_member_of_a_turned_group_stands_beyond_its_upper_side() {
    let dir = TempDir::new("turned-glyph");
    let (bytes, frames) = two_squares(turned_by_30());
    let mut w = window_of(&dir, &bytes);
    click_to_member(&mut w, &frames);
    let glyph = turning_handle(&w, &frames);
    assert_eq!(cursor_at(&mut w, glyph), CursorIcon::Grab, "the hand is over the turning handle");
}

/// In a flipped group the member shows the handles upright, and the turning handle is on top, whichever way the group is flipped.
#[test]
fn a_member_of_a_flipped_group_has_upright_handles_and_the_turning_handle_on_top() {
    for flip in [(false, true), (true, false), (true, true)] {
        let dir = TempDir::new("flipped-handles");
        let group_frame = Frame::middled((6.0, 4.0), (2.0, 1.0)).flipped(flip.0, flip.1);
        let (bytes, frames) = two_squares(group_frame);
        let mut w = window_of(&dir, &bytes);
        click_to_member(&mut w, &frames);
        assert_eight_handles_on(&w, &frames);
        let middle = on_page(&frames, (0.5, 0.5));
        let glyph = at(&w, middle.0, middle.1 + 0.5) - vec2(0.0, select::ROTATE_CENTRE);
        assert_eq!(cursor_at(&mut w, glyph), CursorIcon::Grab, "above the member, flipped {flip:?}");
    }
}

/// The frames go through every group: a turned one holding a flipped one.
#[test]
fn the_handles_and_the_turning_handle_go_through_every_group() {
    let dir = TempDir::new("nested-handles");
    let outer = Frame::middled((6.0, 4.0), (2.0, 1.0)).turned(30.0);
    let inner = Frame::middled((1.5, 0.5), (1.0, 1.0)).flipped(true, false);
    let member = Frame::middled((0.5, 0.5), (0.8, 0.4)).turned(20.0);
    let left = Frame::middled((0.5, 0.5), (1.0, 1.0));
    let shapes = [
        shape(11, &[left.cells(), rectangle(1.0, 1.0)].concat()),
        group(20, &inner.cells(), "", &shape(12, &[member.cells(), rectangle(0.8, 0.4)].concat())),
    ];
    let mut w = window_of(&dir, &page_with(&group(10, &outer.cells(), "", &shapes.concat())));
    select_ids(&mut w, &[12]);
    let frames = [member, inner, outer];
    assert_eight_handles_on(&w, &frames);
    let glyph = turning_handle(&w, &frames);
    assert_eq!(cursor_at(&mut w, glyph), CursorIcon::Grab, "beyond its upper side, turned twice and flipped once");
}

// ---- what a drag previews -------------------------------------------------------------------------------------------------------------------

/// The handle in the middle of the right side, dragged by 0.5 in along the direction of 30 degrees, widens the member and leaves its left side.
#[test]
fn a_side_drag_previews_along_the_members_own_side() {
    let dir = TempDir::new("side-drag");
    let (bytes, frames) = two_squares(turned_by_30());
    let mut w = window_of(&dir, &bytes);
    click_to_member(&mut w, &frames);
    let from = handle_point(&w, &frames, (1.0, 0.5));
    let east = on_page(&frames, (1.0, 0.5));
    let (s, c) = 30.0_f64.to_radians().sin_cos();
    let to = at(&w, east.0 + 0.5 * c, east.1 + 0.5 * s);
    press_and_move(&mut w, from, to);
    let corner = on_page(&frames, (0.0, 0.0));
    let got = sized(&w);
    assert!(near_point((got.0, got.1), corner, BY_POINTER), "the corner across stays: {got:?} {corner:?}");
    assert!(near(got.2, 1.5, BY_POINTER) && near(got.3, 1.0, BY_POINTER), "{got:?}");
    cancel(&mut w, to);
}

/// A corner keeps the proportions, as for any shape, along the member's own diagonal.
#[test]
fn a_corner_drag_keeps_the_proportions_along_the_members_own_diagonal() {
    let dir = TempDir::new("corner-drag");
    let (bytes, frames) = two_squares(turned_by_30());
    let mut w = window_of(&dir, &bytes);
    click_to_member(&mut w, &frames);
    let from = handle_point(&w, &frames, (1.0, 1.0));
    let to = handle_point(&w, &frames, (1.5, 1.5));
    press_and_move(&mut w, from, to);
    let got = sized(&w);
    let corner = on_page(&frames, (0.0, 0.0));
    assert!(near_point((got.0, got.1), corner, BY_POINTER), "{got:?} {corner:?}");
    assert!(near(got.2, 1.5, BY_POINTER) && near(got.3, 1.5, BY_POINTER), "{got:?}");
    cancel(&mut w, to);
}

/// The preview turns the member the way the pointer goes, and its number is the member's own angle: in a mirrored group it runs the other way.
#[test]
fn the_turning_handle_turns_the_way_the_pointer_goes() {
    for (frame, own) in [(turned_by_30(), -90.0), (flipped_top_to_bottom(), 90.0)] {
        let dir = TempDir::new("turn-drag");
        let (bytes, frames) = two_squares(frame);
        let mut w = window_of(&dir, &bytes);
        click_to_member(&mut w, &frames);
        let pin = on_page(&frames, (0.5, 0.5));
        let glyph = turning_handle(&w, &frames);
        let swung = about(pin, -90.0, turning_place(&w, &frames));
        let to = at(&w, swung.0, swung.1);
        press_and_move(&mut w, glyph, to);
        assert!(near(turned_preview(&w), own, 0.001), "{} is not {own}", turned_preview(&w));
        let turned = page_corners(&frames).map(|p| about(pin, -90.0, p));
        assert_box(previewed_box(&w), screen_box(&w, &turned));
        cancel(&mut w, to);
    }
}

// ---- a line with a height -------------------------------------------------------------------------------------------------------------------

/// A line with a height that is a member of a turned group has a handle in the middle of each long side, and a drag of one changes the height about the line,
/// both ends staying.
#[test]
fn a_side_handle_of_a_line_with_a_height_in_a_turned_group_changes_its_height_and_its_ends_stay() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let execute = |w: &mut Window, command: &str, params: serde_json::Value| w.state_mut().execute(command, &params).unwrap();
    execute(&mut w, "shape.drop", json!({"master": "arrows.block-single", "page": 1, "x": 4.0, "y": 5.0}));
    let arrow = shape_ids(&w)[0];
    for (end, x) in [("begin", 3.0), ("end", 5.0)] {
        execute(&mut w, "shape.set_end", json!({"id": arrow, "end": end, "x": x, "y": 5.0, "page": 1}));
    }
    execute(&mut w, "sheet.set_cell", json!({"id": arrow, "cell": "Height", "formula": "0.5 in", "page": 1}));
    execute(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 3.5}));
    let other = shape_ids(&w)[1];
    let group = execute(&mut w, "shape.group", json!({"ids": [arrow, other], "page": 1}))["id"].as_u64().unwrap();
    execute(&mut w, "shape.rotate", json!({"ids": [group], "by": 30.0, "page": 1}));
    w.rest();
    select_ids(&mut w, &[arrow]);
    let ends = |w: &mut Window| execute(w, "shape.placement", json!({"ids": [arrow], "page": 1}))["shapes"][0].clone();
    let before = ends(&mut w);
    let [c0, c1, c2, c3] = corners_of(&w, arrow);
    let north = ((c2.0 + c3.0) / 2.0, (c2.1 + c3.1) / 2.0);
    let south = ((c0.0 + c1.0) / 2.0, (c0.1 + c1.1) / 2.0);
    let across = (north.0 - south.0).hypot(north.1 - south.1);
    let up = ((north.0 - south.0) / across, (north.1 - south.1) / across);
    let from = at(&w, north.0, north.1);
    let to = at(&w, north.0 + 0.25 * up.0, north.1 + 0.25 * up.1);
    press_and_move(&mut w, from, to);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(last_step(&w).as_deref(), Some("Size Object"));
    assert!(near(frame_of_shape(&w, arrow).height, 1.0, BY_POINTER), "{:?}", frame_of_shape(&w, arrow));
    let after = ends(&mut w);
    for end in ["begin", "end"] {
        for axis in ["x", "y"] {
            let (was, now) = (before[end][axis].as_f64().unwrap(), after[end][axis].as_f64().unwrap());
            assert!(near(now, was, AS_SHOWN), "the {end} stays: {axis} {was} {now}");
        }
    }
}

// ---- Size & Position ------------------------------------------------------------------------------------------------------------------------

/// The pane takes the member's own Width, Height and Angle.
#[test]
fn size_and_position_takes_the_members_angle() {
    let dir = TempDir::new("pane-angle");
    let (bytes, frames) = two_squares(turned_by_30());
    let mut w = window_of(&dir, &bytes);
    click_to_member(&mut w, &frames);
    open(&mut w, "size_position");
    for name in ["pane.size.width", "pane.size.height", "pane.size.angle"] {
        assert!(is_enabled(&w, name), "{name} takes a number");
    }
    assert_eq!(shown_in(&w, "pane.size.angle"), "0 deg", "its own angle, not the page's 30");
}

// ---- the release makes what the preview showed -----------------------------------------------------------------------------------------------

/// The member's corners on the page after the release of a resize are those of the box the preview showed, along its own axes; the other member does not move.
#[test]
fn released_resize_is_what_the_preview_showed_and_nothing_else_moves() {
    for frame in [turned_by_30(), flipped_top_to_bottom()] {
        for handle in [(1.0, 0.5), (1.0, 1.0)] {
            let dir = TempDir::new("release-resize");
            let (bytes, frames) = two_squares(frame);
            let mut w = snapping_window_of(&dir, &bytes);
            click_to_member(&mut w, &frames);
            let others = corners_of(&w, 11);
            let origin = on_page(&frames, (0.0, 0.0));
            let along = |x: f64, y: f64| {
                let p = on_page(&frames, (x, y));
                (p.0 - origin.0, p.1 - origin.1)
            };
            let (ex, ey) = (along(1.0, 0.0), along(0.0, 1.0));
            let from = handle_point(&w, &frames, handle);
            let to = handle_point(&w, &frames, (handle.0 + 0.5, handle.1 + if handle.1 > 0.5 { 0.5 } else { 0.0 }));
            press_and_move(&mut w, from, to);
            let (x, y, width, height) = sized(&w);
            button(&mut w, to, false);
            w.rest();
            let want = [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].map(|(u, v)| (x + u * ex.0 + v * ey.0, y + u * ex.1 + v * ey.1));
            for (got, want) in corners_of(&w, 12).into_iter().zip(want) {
                assert!(near_point(got, want, AS_SHOWN), "{got:?} is not {want:?} ({handle:?})");
            }
            for (got, was) in corners_of(&w, 11).into_iter().zip(others) {
                assert!(near_point(got, was, AS_SHOWN), "the other member stays: {got:?} {was:?}");
            }
        }
    }
}

/// The release of a turn makes the turn the preview showed: the member's own angle and the corners on the page, the group's angle staying.
#[test]
fn released_turn_is_what_the_preview_showed() {
    for (frame, own) in [(turned_by_30(), -90.0), (flipped_top_to_bottom(), 90.0)] {
        let dir = TempDir::new("release-turn");
        let (bytes, frames) = two_squares(frame);
        let mut w = window_of(&dir, &bytes);
        click_to_member(&mut w, &frames);
        let before = corners_of(&w, 12);
        let angle = frame_of_shape(&w, 10).angle;
        let pin = on_page(&frames, (0.5, 0.5));
        let glyph = turning_handle(&w, &frames);
        let swung = about(pin, -90.0, turning_place(&w, &frames));
        let to = at(&w, swung.0, swung.1);
        press_and_move(&mut w, glyph, to);
        button(&mut w, to, false);
        w.rest();
        assert!(near(frame_of_shape(&w, 12).angle.to_degrees(), own, 0.001), "its own angle: {}", frame_of_shape(&w, 12).angle);
        assert!(near(frame_of_shape(&w, 10).angle, angle, 1.0e-9), "the group's stays");
        for (got, was) in corners_of(&w, 12).into_iter().zip(before) {
            let want = about(pin, -90.0, was);
            assert!(near_point(got, want, AS_SHOWN), "{got:?} is not {want:?}");
        }
    }
}

/// Ctrl+L turns the member a quarter to the left as it is seen, also in a flipped group, and Ctrl+H flips it. What the window shows after the flip is what the command made.
#[test]
fn released_keys_turn_and_flip_the_member() {
    for frame in [turned_by_30(), flipped_top_to_bottom()] {
        let dir = TempDir::new("ctrl-l");
        let (bytes, frames) = two_squares(frame);
        let mut w = window_of(&dir, &bytes);
        click_to_member(&mut w, &frames);
        let before = corners_of(&w, 12);
        let pin = on_page(&frames, (0.5, 0.5));
        key(&mut w, Key::L, ctrl());
        assert_eq!(last_step(&w).as_deref(), Some("Rotate Shape"));
        for (got, was) in corners_of(&w, 12).into_iter().zip(before) {
            let want = about(pin, 90.0, was);
            assert!(near_point(got, want, AS_SHOWN), "{got:?} is not {want:?}");
        }
        let (member, group) = (frame_of_shape(&w, 12), frame_of_shape(&w, 10));
        key(&mut w, Key::H, ctrl());
        assert_eq!(last_step(&w).as_deref(), Some("Flip Shape"));
        assert_ne!(frame_of_shape(&w, 12).flip_x, member.flip_x, "the member's own flip changes");
        let after = frame_of_shape(&w, 10);
        assert!(after.flip_x == group.flip_x && near(after.angle, group.angle, 1.0e-9), "the group stays: {after:?}");
        assert_handles_on_corners(&w, corners_of(&w, 12));
    }
}

/// An angle typed in the pane is the member's own.
#[test]
fn released_angle_typed_in_the_pane_is_the_members_own() {
    let dir = TempDir::new("pane-typed");
    let (bytes, frames) = two_squares(turned_by_30());
    let mut w = window_of(&dir, &bytes);
    click_to_member(&mut w, &frames);
    open(&mut w, "size_position");
    type_in(&mut w, "pane.size.angle", "45");
    assert!(near(frame_of_shape(&w, 12).angle.to_degrees(), 45.0, 1.0e-6), "{:?}", frame_of_shape(&w, 12));
    assert!(near(frame_of_shape(&w, 10).angle.to_degrees(), 30.0, 1.0e-6));
}

// ---- pictures for a person -------------------------------------------------------------------------------------------------------------------

/// Pictures of a member selected, in a turned group and in a flipped one, light and dark: the handles, and a corner drag's preview.
#[test]
#[ignore = "writes pictures of the handles of a member to TURNED_LOOK_DUMP, for a person to look at"]
fn a_look_at_the_handles_of_a_member() {
    let out = std::path::PathBuf::from(std::env::var_os("TURNED_LOOK_DUMP").expect("TURNED_LOOK_DUMP names the folder to write to"));
    std::fs::create_dir_all(&out).unwrap();
    for (name, frame) in [("turned-30", turned_by_30()), ("flipped", flipped_top_to_bottom())] {
        for theme in ["light", "dark"] {
            let dir = TempDir::new("turned-look");
            let (bytes, frames) = two_squares(frame);
            let path = fixture::write(dir.path(), "turned.vsdx", &bytes);
            let mut session = Session::new();
            session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
            let textures = Textures::default();
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
            let mut w = fast_window_at_with(app, [900.0, 640.0], 1.0, textures.clone());
            w.rest();
            w.state_mut().execute("window.theme", &json!({"theme": theme})).unwrap();
            run_command(&mut w, "view.zoom", json!({"percent": 200}));
            select_ids(&mut w, &[12]);
            save_png(&out.join(format!("{name}-{theme}-selected.png")), paint(&w, &textures));
            let from = handle_point(&w, &frames, (1.0, 1.0));
            let to = handle_point(&w, &frames, (1.5, 1.5));
            press_and_move(&mut w, from, to);
            save_png(&out.join(format!("{name}-{theme}-corner-drag.png")), paint(&w, &textures));
            cancel(&mut w, to);
        }
    }
}
