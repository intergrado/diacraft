//! Shapes and views on their way (`canvas/glide.rs`): what is painted at the start, in the middle and at the end, and what ends a glide.
//! The test turns the window's clock.

mod doors;
mod limits;
mod looked_at;
mod setting;
mod shapes;
mod views;

use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Rect, pos2};
use serde_json::{Value, json};

use crate::edit::text::editing::at;
use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, Window, fast_window_with, run_command};

const RED: [f32; 3] = [1.0, 0.0, 0.0];

/// A frame painted in software: its width, its height and its pixels.
type Frame = (usize, usize, Vec<[f32; 4]>);

/// A window on a new drawing at 100% whose shapes glide, drawn into `textures`.
fn gliding_window(size: [f32; 2], textures: &Textures, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let app = build(app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_glides());
    let mut w = fast_window_with(app, size, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// A box of one inch in the colour `fill` with its middle at `(x, y)`: its `ID`.
fn drop_box(w: &mut Window, (x, y): (f64, f64), fill: &str) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(w, "shape.resize", json!({"page": 1, "id": id, "x": x - 0.5, "y": y - 0.5, "width": 1.0, "height": 1.0}));
    run_command(w, "shape.format", json!({"page": 1, "ids": [id], "fill": fill}));
    w.state_mut().select(&[]);
    w.rest();
    id
}

/// A blue box about (2, 6) and a red one about (6, 3), nothing selected.
fn blue_and_red(w: &mut Window) -> [u32; 2] {
    [drop_box(w, (2.0, 6.0), "#0000FF"), drop_box(w, (6.0, 3.0), "#FF0000")]
}

/// Runs `command` as a person's click does, and draws the frame after it.
fn run_and_step(w: &mut Window, command: &str, params: Value) {
    w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("`{command}` failed: {e}"));
    w.step();
}

/// Aligns the second of `ids` to the left of the first, and draws the frame after it.
fn align_left(w: &mut Window, ids: &[u32]) {
    run_and_step(w, "shape.align", json!({"page": 1, "ids": ids, "how": "left"}));
}

/// Lets `millis` pass and draws a frame.
fn after(w: &mut Window, millis: u64) {
    w.advance(Duration::from_millis(millis));
    w.step();
}

fn gliding(w: &Window) -> bool {
    w.state().window_state()["transitions"]["gliding"].as_bool().unwrap()
}

/// The box of the pixels of the colour `rgb` that the frame has in `area`.
fn painted_in(frame: &Frame, area: Rect, rgb: [f32; 3]) -> Option<Rect> {
    let (width, _, pixels) = frame;
    let is_it = |px: &[f32; 4]| px.iter().zip(rgb).all(|(have, want)| (have - want).abs() < 0.02);
    let places = pixels.iter().enumerate().filter(|(_, px)| is_it(px)).map(|(at, _)| pos2((at % width) as f32 + 0.5, (at / width) as f32 + 0.5));
    let found = places.filter(|at| area.contains(*at)).fold(Rect::NOTHING, |all, at| all.union(Rect::from_min_max(at, at)));
    found.is_finite().then_some(found)
}

fn canvas(w: &Window) -> Rect {
    w.state().element("canvas").expect("the drawing area").rect
}

/// Where the middle of the red box is painted, in inches of the page.
fn red_at(w: &Window, textures: &Textures) -> (f64, f64) {
    let red = painted_in(&paint(w, textures), canvas(w), RED).expect("the red box is painted");
    w.state().page_point_at(red.center()).expect("a place on the page")
}

#[track_caller]
fn assert_red_at(w: &Window, textures: &Textures, want: (f64, f64), when: &str) {
    let have = red_at(w, textures);
    assert!((have.0 - want.0).abs() < 0.02 && (have.1 - want.1).abs() < 0.02, "{when}: the red box is painted about {have:?}, not {want:?}");
}

/// How many pixels of the drawing area differ between two frames by more than a person sees.
fn differing(w: &Window, a: &Frame, b: &Frame) -> usize {
    assert_eq!((a.0, a.1), (b.0, b.1));
    let area = canvas(w);
    let inside = |i: usize| area.contains(pos2((i % a.0) as f32 + 0.5, (i / a.0) as f32 + 0.5));
    let differ = |a: &[f32; 4], b: &[f32; 4]| a.iter().zip(b).any(|(a, b)| (a - b).abs() > 0.08);
    a.2.iter().zip(&b.2).enumerate().filter(|(i, (a, b))| inside(*i) && differ(a, b)).count()
}

/// Whether the drawing has the red box's pin where `want` says.
fn pin_of(w: &Window, id: u32) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let corners = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
    (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

/// A place on the page with nothing under it.
fn bare(w: &Window) -> egui::Pos2 {
    at(w, 8.0, 7.0)
}
