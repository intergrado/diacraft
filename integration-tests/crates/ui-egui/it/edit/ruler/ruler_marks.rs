//! The marks on the rulers that show where a moving shape is: on each ruler three dotted lines, for the near edge, the middle and the far edge of the
//! box that is dragged. The pointer and the keys are given to egui as a person's would be; the places are read from the window state (`ruler_marks`, paper inches).

use diacraft_engine::draw::shape_corners;
use diacraft_engine::snap::box_of;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use diacraft_ui_egui::work;
use egui::{Color32, Key, Modifiers, Pos2, Rect, Shape, vec2};
use serde_json::{Value, json};

use crate::edit::guides::guides::{add_guide, bounds, near, page_id, press_and_drag};
use crate::edit::text::editing::{at, click_at, edit_window, hold, key, shape_ids};
use crate::files::fixture;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, button, fast_window, fast_window_with, move_to, run_command};

/// The marks on the two rulers, `x` left, middle, right and `y` bottom, middle, top.
type Marks = ([f64; 3], [f64; 3]);

fn marks(w: &Window) -> Option<Marks> {
    let state = w.state().window_state();
    let of = |axis: &str| -> Option<[f64; 3]> {
        let places: Vec<f64> = state["ruler_marks"][axis].as_array()?.iter().filter_map(Value::as_f64).collect();
        places.try_into().ok()
    };
    Some((of("x")?, of("y")?))
}

#[track_caller]
fn assert_marks(w: &Window, x: [f64; 3], y: [f64; 3], by: f64, what: &str) {
    let got = marks(w).unwrap_or_else(|| panic!("{what}: no marks"));
    let close = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| near(*a, b, by));
    assert!(close(got.0, x) && close(got.1, y), "{what}: {got:?}, not x {x:?} y {y:?}");
}

/// A rectangle 2 by 1 inches whose middle is at (x, y), with no snap on the page.
fn two_by_one(w: &mut Window, x: f64, y: f64) -> u32 {
    run_command(w, "snap.set", json!({"snap": false}));
    let page = page_id(w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    for (cell, formula) in [("Width", "2 in"), ("Height", "1 in")] {
        w.state_mut().execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": formula})).unwrap();
    }
    w.rest();
    id
}

/// Presses at `from`, drags to `to` and stops with the button still down.
fn drag_from(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> Pos2 {
    let (a, b) = (at(w, from.0, from.1), at(w, to.0, to.1));
    press_and_drag(w, a, b);
    b
}

fn release(w: &mut Window, to: Pos2) {
    button(w, to, false);
    w.rest();
}

/// The lowest and the highest x and y of the corners of shape `id`.
fn box_of_corners(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let corners = shape_corners(w.state().session().document().unwrap(), page_id(w), id).unwrap();
    let xs = corners.map(|p| p.0);
    let ys = corners.map(|p| p.1);
    let least = |v: [f64; 4]| v.into_iter().fold(f64::MAX, f64::min);
    let most = |v: [f64; 4]| v.into_iter().fold(f64::MIN, f64::max);
    (least(xs), least(ys), most(xs), most(ys))
}

#[test]
fn a_dragged_rectangle_marks_its_edges_and_middles_and_none_before_the_drag_or_after_the_release() {
    let mut w = edit_window([1280.0, 900.0]);
    two_by_one(&mut w, 3.0, 4.0);
    let from = at(&w, 3.0, 4.0);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    assert_eq!(marks(&w), None, "nothing is dragged");
    button(&mut w, from, true);
    assert_eq!(marks(&w), None, "the press alone is no drag");
    let to = at(&w, 4.0, 4.5);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    assert_marks(&w, [3.0, 4.0, 5.0], [4.0, 4.5, 5.0], 1e-3, "while dragged");
    release(&mut w, to);
    assert_eq!(marks(&w), None, "none after the release");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn escape_takes_the_marks_away() {
    let mut w = edit_window([1280.0, 900.0]);
    two_by_one(&mut w, 3.0, 4.0);
    let to = drag_from(&mut w, (3.0, 4.0), (4.0, 4.5));
    assert!(marks(&w).is_some());
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(marks(&w), None);
    release(&mut w, to);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_shapes_are_marked_by_the_box_of_where_each_really_goes() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = two_by_one(&mut w, 3.0, 4.0);
    let b = two_by_one(&mut w, 6.0, 6.0);
    let page = page_id(&w);
    run_command(&mut w, "shape.protect", json!({"ids": [b], "locks": {"move_x": true}, "page": page}));
    w.state_mut().select(&[a, b]);
    w.rest();
    let to = drag_from(&mut w, (3.0, 4.0), (4.0, 4.5));
    // A goes (1, 0.5) and is at x 3 to 5, y 4 to 5; B is held on x and is at x 5 to 7, y 6 to 7.
    assert_marks(&w, [3.0, 5.0, 7.0], [4.0, 5.5, 7.0], 1e-3, "the box round both");
    release(&mut w, to);
    let (first, second) = (bounds(&w, a), bounds(&w, b));
    assert!(near(first.0.min(second.0), 3.0, 1e-3) && near(first.2.max(second.2), 7.0, 1e-3), "the release is what was marked: {first:?} {second:?}");
}

#[test]
fn a_ctrl_drag_marks_the_copy_which_no_move_lock_holds() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = two_by_one(&mut w, 3.0, 4.0);
    let page = page_id(&w);
    run_command(&mut w, "shape.protect", json!({"ids": [a], "locks": {"move_x": true}, "page": page}));
    let from = at(&w, 3.0, 4.0);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    hold(&mut w, Modifiers::COMMAND);
    let to = at(&w, 4.0, 4.5);
    press_and_drag(&mut w, from, to);
    assert_marks(&w, [3.0, 4.0, 5.0], [4.0, 4.5, 5.0], 1e-3, "the copy goes with the pointer");
    release(&mut w, to);
    hold(&mut w, Modifiers::NONE);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_turned_shape_is_marked_by_the_box_of_its_own_turned_corners() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = two_by_one(&mut w, 3.0, 4.0);
    let page = page_id(&w);
    run_command(&mut w, "shape.rotate", json!({"ids": [id], "angle": 30.0, "page": page}));
    let before = box_of_corners(&w, id);
    let to = drag_from(&mut w, (3.0, 4.0), (4.0, 4.5));
    let middle = |lo: f64, hi: f64| (lo + hi) / 2.0;
    let (x, y) = ((before.0 + 1.0, before.2 + 1.0), (before.1 + 0.5, before.3 + 0.5));
    assert_marks(&w, [x.0, middle(x.0, x.1), x.1], [y.0, middle(y.0, y.1), y.1], 1e-3, "turned");
    release(&mut w, to);
    let after = box_of_corners(&w, id);
    assert!(near(after.0, x.0, 1e-3) && near(after.3, y.1, 1e-3), "{after:?}");
}

#[test]
fn a_snapped_drag_marks_the_place_the_release_sends() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = two_by_one(&mut w, 3.0, 4.0);
    run_command(&mut w, "snap.set", json!({"snap": true, "grid": false, "ruler": false}));
    add_guide(&mut w, "vertical", 6.0);
    let to = drag_from(&mut w, (3.0, 4.0), (4.97, 4.0));
    // By the pointer the right edge is at 5.97; the guide pulls it to 6.
    assert_marks(&w, [4.0, 5.0, 6.0], [3.5, 4.0, 4.5], 1e-6, "snapped");
    let shown = marks(&w).unwrap();
    release(&mut w, to);
    let after = bounds(&w, id);
    assert!(near(after.0, shown.0[0], 1e-9) && near(after.2, shown.0[2], 1e-9), "{after:?} {shown:?}");
}

#[test]
fn a_resize_by_the_right_handle_moves_the_right_mark_and_leaves_the_left() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = two_by_one(&mut w, 3.0, 4.0);
    click_at(&mut w, 3.0, 4.0);
    assert_eq!(w.state().selection(), [id]);
    let to = drag_from(&mut w, (4.0, 4.0), (5.0, 4.0));
    assert!(w.state().drag_preview().is_some_and(|p| p.sized.is_some()), "a resize is on");
    assert_marks(&w, [2.0, 3.5, 5.0], [3.5, 4.0, 4.5], 1e-3, "resized");
    release(&mut w, to);
    assert_eq!(marks(&w), None);
}

#[test]
fn a_master_dragged_over_the_page_is_marked_and_not_over_the_shapes_window() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile is drawn").rect.center();
    let canvas = w.state().element("canvas").unwrap().rect;
    assert!(!canvas.contains(tile), "the tile is not over the drawing area");
    move_to(&mut w, tile);
    button(&mut w, tile, true);
    move_to(&mut w, tile + vec2(20.0, 20.0));
    assert_eq!(marks(&w), None, "still over the Shapes window");
    let to = at(&w, 7.0, 4.0);
    move_to(&mut w, to);
    move_to(&mut w, to);
    let middle = w.state().tile_preview().expect("the ghost is over the page");
    // The Rectangle master is 1.5 by 1 inches.
    let (x, y) = ([middle.0 - 0.75, middle.0, middle.0 + 0.75], [middle.1 - 0.5, middle.1, middle.1 + 0.5]);
    assert_marks(&w, x, y, 1e-6, "the ghost");
    move_to(&mut w, tile);
    move_to(&mut w, tile);
    assert_eq!(marks(&w), None, "over the Shapes window");
    release(&mut w, tile);
    assert_eq!(marks(&w), None);
    assert!(shape_ids(&w).is_empty(), "nothing was dropped");
}

#[test]
fn rulers_off_show_no_marks_and_turning_them_off_during_a_drag_takes_them_away() {
    let mut w = edit_window([1280.0, 900.0]);
    two_by_one(&mut w, 3.0, 4.0);
    run_command(&mut w, "view.rulers", json!({"on": false}));
    let to = drag_from(&mut w, (3.0, 4.0), (4.0, 4.5));
    assert!(w.state().drag_preview().is_some(), "the drag is on");
    assert_eq!(marks(&w), None, "no rulers, no marks");
    release(&mut w, to);
    run_command(&mut w, "view.rulers", json!({"on": true}));
    w.state_mut().select(&[]);
    w.rest();
    let to = drag_from(&mut w, (4.0, 4.5), (5.0, 4.5));
    assert!(marks(&w).is_some());
    w.state_mut().execute("view.rulers", &json!({"on": false})).unwrap();
    w.step();
    assert!(w.state().drag_preview().is_some(), "the drag goes on");
    assert_eq!(marks(&w), None, "gone in the next frame");
    w.state_mut().execute("view.rulers", &json!({"on": true})).unwrap();
    w.step();
    assert!(marks(&w).is_some());
    release(&mut w, to);
}

#[test]
fn a_guide_a_turn_and_the_end_of_a_line_show_no_marks() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = two_by_one(&mut w, 3.0, 4.0);
    add_guide(&mut w, "vertical", 8.0);
    let to = drag_from(&mut w, (8.0, 6.0), (9.0, 6.0));
    assert!(w.state().drag_preview().is_some_and(|p| p.guide_at.is_some()), "a guide is dragged");
    assert_eq!(marks(&w), None, "a guide");
    release(&mut w, to);
    click_at(&mut w, 3.0, 4.0);
    assert_eq!(w.state().selection(), [id]);
    // The rotation handle is 0.375 inch above the top side, which is 0.5 above the middle.
    let to = drag_from(&mut w, (3.0, 4.875), (4.0, 4.0));
    assert!(w.state().drag_preview().is_some_and(|p| p.turned.is_some()), "a turn is on");
    assert_eq!(marks(&w), None, "a turn");
    release(&mut w, to);
    let page = page_id(&w);
    let made = w.state_mut().execute("connector.add", &json!({"from": {"x": 2.0, "y": 2.0}, "to": {"x": 5.0, "y": 2.0}, "page": page})).unwrap();
    let line = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[line]);
    w.rest();
    let to = drag_from(&mut w, (5.0, 2.0), (5.0, 3.0));
    assert!(w.state().drag_preview().is_some_and(|p| p.end.is_some()), "an end is dragged");
    assert_eq!(marks(&w), None, "the end of a line");
    release(&mut w, to);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The boxes of 2,000 shapes are read once for the drag, and a frame moves them.
#[test]
fn two_thousand_shapes_are_walked_once_for_the_drag_and_not_once_a_frame() {
    let dir = TempDir::new("ruler-marks-crowded");
    let path = fixture::write(dir.path(), "drawing.vsdx", &fixture::crowded_vsdx(2_000));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let all: Vec<u32> = (1..=2_000).collect();
    w.state_mut().select(&all);
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    let first = box_of(w.state().session().document().unwrap(), page_id(&w), &[1]).unwrap();
    assert!(near(first.x0, 0.2, 1e-9) && near(first.y0, 0.2, 1e-9), "{first:?}");
    // The middle of a shape in the block, away from the handles of the box round all of them.
    let from = at(&w, 3.24, 0.74);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    work::reset();
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + vec2(8.0 * step as f32, -2.0 * step as f32));
    }
    assert_eq!(work::work().moving_box_walks, 1, "one walk for the drag: {:?}", work::work());
    // 100 columns whose left sides are from 0.2 to 10.1 and 20 rows whose bottoms are from 0.2 to 2.1, squares 0.08 inches across.
    let delta = w.state().drag_preview().unwrap().delta.unwrap();
    let x = [0.2 + delta.0, 5.19 + delta.0, 10.18 + delta.0];
    let y = [0.2 + delta.1, 1.19 + delta.1, 2.18 + delta.1];
    assert_marks(&w, x, y, 1e-6, "the box round all of them");
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, from);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every filled rectangle of `colour` that the last frame painted inside `strip`.
fn painted_in(w: &Window, colour: Color32, strip: Rect) -> Vec<Rect> {
    fn walk(shape: &Shape, colour: Color32, strip: Rect, found: &mut Vec<Rect>) {
        match shape {
            Shape::Rect(r) if r.fill == colour && strip.contains(r.rect.center()) => found.push(r.rect),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, colour, strip, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, colour, strip, &mut found);
    }
    found
}

/// The distinct places of the lines of a mark along the ruler, in screen points, and how many dots each has.
fn lines_at(dots: &[Rect], along: fn(Rect) -> f32) -> Vec<(f32, usize)> {
    let mut lines: Vec<(f32, usize)> = Vec::new();
    for dot in dots {
        let at = along(*dot);
        match lines.iter_mut().find(|(known, _)| (*known - at).abs() < 0.01) {
            Some((_, count)) => *count += 1,
            None => lines.push((at, 1)),
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines
}

/// The three lines stand at the three places on each ruler, one device pixel wide and dotted, the middle one shorter, in the accent colour that reads on both parts of the ruler, at three zooms in both
/// looks. With `RULER_SHOTS` set to a folder, a picture of each is written there for a person to look at.
#[test]
fn the_three_marks_show_on_both_rulers_at_three_zooms_in_both_looks() {
    let shots = std::env::var_os("RULER_SHOTS").map(std::path::PathBuf::from);
    for theme in ["light", "dark"] {
        for percent in [50, 100, 400] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
            let mut w = fast_window_with(app, [1280.0, 900.0], textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            run_command(&mut w, "view.zoom", json!({"percent": percent}));
            let id = two_by_one(&mut w, 5.5, 4.25);
            let page = page_id(&w);
            for (cell, formula) in [("Width", "1 in"), ("Height", "0.5 in")] {
                w.state_mut().execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": formula})).unwrap();
            }
            w.rest();
            let to = drag_from(&mut w, (5.5, 4.25), (5.75, 4.35));
            let what = format!("{theme} {percent}%");
            let (x, y) = marks(&w).unwrap_or_else(|| panic!("{what}: no marks"));
            let tokens = Tokens::get(&w.ctx);
            let top = w.state().element("canvas.ruler.top").expect("the top ruler").rect;
            let left = w.state().element("canvas.ruler.left").expect("the left ruler").rect;
            let ppp = w.output().pixels_per_point;
            let upright = painted_in(&w, tokens.accent, top);
            let level = painted_in(&w, tokens.accent, left);
            assert!(upright.iter().all(|r| near(f64::from(r.width() * ppp), 1.0, 0.01)), "{what}: one device pixel wide: {upright:?}");
            assert!(level.iter().all(|r| near(f64::from(r.height() * ppp), 1.0, 0.01)), "{what}: one device pixel high: {level:?}");
            let across = lines_at(&upright, |r| r.min.x);
            let up = lines_at(&level, |r| r.min.y);
            assert_eq!((across.len(), up.len()), (3, 3), "{what}: {across:?} {up:?}");
            for (line, mark) in across.iter().zip(x) {
                assert!(near(f64::from(line.0), f64::from(at(&w, mark, 0.0).x), 1.5 / f64::from(ppp)), "{what}: x {mark}: {across:?}");
            }
            // Up the screen is up the page, so the lines from the top of the ruler are the top, the middle and the bottom.
            for (line, mark) in up.iter().zip(y.iter().rev()) {
                assert!(near(f64::from(line.0), f64::from(at(&w, 0.0, *mark).y), 1.5 / f64::from(ppp)), "{what}: y {mark}: {up:?}");
            }
            assert!(across[1].1 < across[0].1 && across[1].1 < across[2].1, "{what}: the middle line is shorter: {across:?}");
            assert!(up[1].1 < up[0].1 && up[1].1 < up[2].1, "{what}: the middle line is shorter: {up:?}");
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                save_png(&dir.join(format!("rulers-{theme}-{percent}.png")), paint(&w, &textures));
            }
            release(&mut w, to);
            assert!(painted_in(&w, tokens.accent, top).is_empty(), "{what}: gone with the drag");
        }
    }
}

/// The colour of the marks reads on the ruler over the page and beside it, and is not one of the colours the ticks and numbers are drawn in.
#[test]
fn the_colour_of_the_marks_reads_on_both_parts_of_the_ruler_in_both_looks() {
    let luminance = |c: Color32| {
        let channel = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    };
    for (theme, t) in [("light", Tokens::light()), ("dark", Tokens::dark())] {
        for (ground, fill) in [("beside the page", t.ruler_fill), ("over the page", t.ruler_page_fill)] {
            let (a, b) = (luminance(t.accent), luminance(fill));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(ratio >= 3.0, "{theme} {ground}: {ratio:.2} is under 3");
        }
        assert!(![t.ruler_tick, t.ruler_tick_minor, t.ruler_text].contains(&t.accent), "{theme}");
    }
}
