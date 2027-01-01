//! The ticks and numbers of the rulers as the window paints them (`canvas/grid.rs`): a number touches no other number and no tick, the ticks are kept while the view stands still, and
//! a scroll makes them again.

use diacraft_ui_egui::canvas::grid::RULER_THICKNESS;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, work};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, Shape, TextureId, TouchPhase, vec2};
use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, fast_window_at, in_region, move_to, run_command};

/// Words painted on a ruler, each with its rectangle.
type Painted = Vec<(String, Rect)>;

/// The top ruler's strip and the left one's.
fn strips(w: &Window) -> [Rect; 2] {
    let area = w.state().element("canvas").unwrap().rect;
    let top = Rect::from_min_max(egui::pos2(area.left(), area.top() - RULER_THICKNESS), egui::pos2(area.right(), area.top()));
    let left = Rect::from_min_max(egui::pos2(area.left() - RULER_THICKNESS, area.top()), egui::pos2(area.left(), area.bottom()));
    [top, left]
}

/// The rectangles of the ticks of the two rulers: each four corners of the mesh that a ruler paints inside its strip.
fn ticks(w: &Window) -> Vec<Rect> {
    let strips = strips(w);
    let mut lines = Vec::new();
    for clipped in &w.output().shapes {
        if let Shape::Mesh(mesh) = &clipped.shape
            && mesh.texture_id == TextureId::default()
            && strips.iter().any(|strip| strip.contains_rect(clipped.clip_rect))
        {
            lines.extend(mesh.vertices.chunks(4).map(|quad| quad.iter().fold(Rect::NOTHING, |all, v| all.union(Rect::from_min_max(v.pos, v.pos)))));
        }
    }
    lines
}

/// The rectangles of the words painted on the top ruler and on the left one.
fn numbers(w: &Window) -> (Painted, Painted) {
    fn walk(shape: &Shape, into: &mut Painted) {
        match shape {
            Shape::Text(text) => into.push((text.galley.text().to_owned(), text.visual_bounding_rect())),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, into)),
            _ => {}
        }
    }
    let mut words = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut words));
    let [top, left] = strips(w);
    let in_strip = |strip: Rect| words.iter().filter(|(_, rect)| strip.contains(rect.center())).cloned().collect::<Vec<_>>();
    (in_strip(top), in_strip(left))
}

#[test]
fn the_numbers_of_the_rulers_never_touch_at_any_zoom_or_unit() {
    let mut w = edit_window([1600.0, 900.0]);
    for units in ["IN_F", "MM", "F_I", "IN"] {
        run_command(&mut w, "page.units", json!({"units": units}));
        for percent in [25, 50, 100, 200, 400] {
            run_command(&mut w, "view.zoom", json!({"percent": percent}));
            w.rest();
            let (mut top, mut left) = numbers(&w);
            assert!(top.len() >= 2 && left.len() >= 2, "{units} at {percent}%: {top:?} {left:?}");
            top.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
            left.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
            for pair in top.windows(2) {
                assert!(pair[0].1.right() < pair[1].1.left(), "{units} at {percent}%: {:?} touches {:?}", pair[0], pair[1]);
            }
            for pair in left.windows(2) {
                assert!(pair[0].1.bottom() < pair[1].1.top(), "{units} at {percent}%: {:?} touches {:?}", pair[0], pair[1]);
            }
        }
    }
}

/// A number keeps its place and size, and no tick touches it, whichever its rank: in every unit, at the zooms from 25 to 400 %, on displays of 1, 1.25, 1.5 and 2 pixels to a
/// point, with a point and with a comma for the decimal mark (a comma reaches below the digits).
#[test]
fn no_tick_of_a_ruler_touches_a_number() {
    let mut touching = Vec::new();
    for region in ["en-US", "de-DE"] {
        for scaling in [1.0_f32, 1.25, 1.5, 2.0] {
            let mut w = in_region(region, || {
                let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
                fast_window_at(app, [1280.0, 900.0], scaling)
            });
            w.rest();
            for units in ["IN_F", "IN", "F_I", "MM"] {
                run_command(&mut w, "page.units", json!({"units": units}));
                for percent in [25, 33, 50, 66, 75, 90, 100, 125, 150, 200, 300, 400] {
                    run_command(&mut w, "view.zoom", json!({"percent": percent}));
                    w.rest();
                    let (top, left) = numbers(&w);
                    let lines = ticks(&w);
                    assert!(
                        top.len() >= 2 && left.len() >= 2 && lines.len() >= top.len() + left.len(),
                        "{units} at {percent}%: {top:?} {left:?} {}",
                        lines.len()
                    );
                    for (word, number) in top.iter().chain(&left) {
                        if let Some(tick) = lines.iter().find(|tick| tick.intersects(*number)) {
                            touching.push(format!("{region} x{scaling} {units} {percent}%: {word:?} {number:?} {tick:?}"));
                        }
                    }
                }
            }
        }
    }
    assert!(touching.is_empty(), "{} numbers are touched, the first: {:#?}", touching.len(), &touching[..touching.len().min(12)]);
}

#[test]
fn a_still_view_keeps_the_ticks_and_a_scroll_makes_them_again() {
    let mut w = edit_window([1600.0, 900.0]);
    w.rest();
    work::reset();
    for _ in 0..4 {
        w.step();
    }
    assert_eq!(work::work().ruler_builds, 0, "a still view paints the ticks it has");
    let middle = w.state().element("canvas").unwrap().rect.center();
    move_to(&mut w, middle);
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, -3.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    // egui spreads a wheel's three lines over 14 frames: the view moves until then.
    for _ in 0..30 {
        w.step();
    }
    assert!(work::work().ruler_builds >= 1, "a scroll moves the ticks: {:?}", work::work());
    work::reset();
    for _ in 0..3 {
        w.step();
    }
    assert_eq!(work::work().ruler_builds, 0, "and still again, they are kept");
}
