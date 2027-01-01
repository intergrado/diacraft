//! What shows while shapes are dragged: a pale copy of them goes with the pointer, a gray line stands for each connector they pull, and the
//! page stays as it is until the button is let go. The pointer is given to egui as a person's would be; what is checked is what the last frame painted.

mod late;
mod looked_at;
mod shapes;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use diacraft_render::Rendered;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::render_worker::{Apart, Drawer, Drawn, Job, MakeDrawer, bundled_drawer};
use diacraft_ui_egui::theme::Tokens;
use egui::{Pos2, Shape, vec2};
use serde_json::{Value, json};

use crate::edit::draw::lock_ghost::{execute, ghosts, press_and_move, release, select};
use crate::edit::text::editing::{at, frame_of};
use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, Window, fast_window_with, move_to, run_command};

const RED: [f32; 3] = [1.0, 0.0, 0.0];
const PALE_RED: [f32; 3] = [1.0, 0.5, 0.5];
const BLUE: [f32; 3] = [0.0, 0.0, 1.0];
const PALE_BLUE: [f32; 3] = [0.5, 0.5, 1.0];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

/// A gate that a test shuts and opens in front of the window's drawer. It is open at first.
#[derive(Default)]
struct Gate {
    shut: Mutex<bool>,
    opened: Condvar,
}

/// What a test knows of the drawer of its window.
#[derive(Clone, Default)]
struct Watched {
    /// How often shapes alone were asked for.
    copies: Arc<AtomicUsize>,
    /// In front of the pictures of shapes alone, and in front of those of the page.
    copy_gate: Arc<Gate>,
    page_gate: Arc<Gate>,
}

/// The window's own drawer, behind the gates of a test.
struct WatchedDrawer {
    inner: Box<dyn Drawer>,
    watched: Watched,
}

impl Gate {
    fn shut(&self) {
        *self.shut.lock().unwrap() = true;
    }

    fn open(&self) {
        *self.shut.lock().unwrap() = false;
        self.opened.notify_all();
    }

    fn pass(&self) {
        let shut = self.shut.lock().unwrap();
        drop(self.opened.wait_while(shut, |shut| *shut).unwrap());
    }
}

impl Watched {
    fn copies(&self) -> usize {
        self.copies.load(Ordering::SeqCst)
    }

    fn drawer(&self) -> MakeDrawer {
        let watched = self.clone();
        Box::new(move || Box::new(WatchedDrawer { inner: bundled_drawer()(), watched }))
    }
}

impl Drawer for WatchedDrawer {
    fn draw(&mut self, job: &Job) -> Rendered {
        self.watched.page_gate.pass();
        self.inner.draw(job)
    }

    fn draw_apart(&mut self, job: &Job, apart: &Apart) -> Option<Drawn> {
        self.watched.copies.fetch_add(1, Ordering::SeqCst);
        self.watched.copy_gate.pass();
        self.inner.draw_apart(job, apart)
    }
}

/// A window whole page 1 of a new drawing is seen in, with no grid and no snap, that shows what a drag moves as the application does.
fn drag_window(textures: &Textures, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let app = build(app.with_clock(Clock::manual()).with_glides());
    let mut w = fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "view.grid", json!({"on": false}));
    run_command(&mut w, "view.fitPage", json!({}));
    w
}

/// A square of an inch in the colour `fill`, with no line, about `(x, y)`. Its connection points are 0 below, 1 at the right, 2 above and 3 at the left.
fn square(w: &mut Window, (x, y): (f64, f64), fill: &str) -> u32 {
    let id = id_of(&execute(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y})));
    execute(w, "shape.resize", json!({"page": 1, "id": id, "x": x - 0.5, "y": y - 0.5, "width": 1.0, "height": 1.0}));
    execute(w, "shape.format", json!({"page": 1, "ids": [id], "fill": fill, "line": "none"}));
    id
}

fn boxed(w: &mut Window, corners: [[f64; 2]; 2], fill: &str) -> u32 {
    let id = id_of(&execute(w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": corners})));
    execute(w, "shape.format", json!({"page": 1, "ids": [id], "fill": fill, "line": "none"}));
    id
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A connector in blue from shape `from` to shape `to`, in the style `style`.
fn joined(w: &mut Window, from: u32, to: u32, style: &str) -> u32 {
    joined_at(w, json!({"id": from}), json!({"id": to}), style)
}

/// A straight blue connector from the right side of the square `from` to the left side of the square `to`.
fn straight(w: &mut Window, from: u32, to: u32) -> u32 {
    joined_at(w, json!({"id": from, "point": 1}), json!({"id": to, "point": 3}), "straight")
}

fn joined_at(w: &mut Window, from: Value, to: Value, style: &str) -> u32 {
    let id = id_of(&execute(w, "connector.add", json!({"page": 1, "from": from, "to": to})));
    execute(w, "connector.style", json!({"page": 1, "ids": [id], "style": style}));
    execute(w, "shape.format", json!({"page": 1, "ids": [id], "line": "#0000FF", "weight": 4}));
    id
}

/// Two boxes in a container, joined to each other, the red one with a callout and the blue one joined to a box outside: the container and the callout.
fn container(w: &mut Window) -> (u32, u32) {
    let (red, blue, outside) = (square(w, (3.0, 6.0), "#FF0000"), square(w, (6.0, 6.0), "#0000FF"), square(w, (9.0, 2.0), "#FFFF00"));
    straight(w, red, blue);
    straight(w, blue, outside);
    let holder = id_of(&execute(w, "container.add", json!({"page": 1, "ids": [red, blue]})));
    let callout = id_of(&execute(w, "callout.insert", json!({"page": 1, "ids": [red], "style": "speech_box"})));
    execute(w, "shape.format", json!({"page": 1, "ids": [callout], "fill": "#FF0000", "line": "none"}));
    (holder, callout)
}

/// Where a selected container is taken to be moved: at its outline, since one without a fill is not taken inside, and away from the handles at its corners and in the middle of its sides.
fn grip_of(w: &Window, container: u32) -> (f64, f64) {
    let (left, bottom, _, tall) = frame_of(w, container);
    (left, bottom + 0.3 * tall)
}

/// Selects `ids`, presses at `from` and moves to `to`, in inches, with the button still down.
fn hold_at(w: &mut Window, ids: &[u32], from: (f64, f64), to: (f64, f64)) {
    select(w, ids);
    let (from, to) = (at(w, from.0, from.1), at(w, to.0, to.1));
    press_and_move(w, from, to);
}

/// The colour that the last frame has at `(x, y)` of the page.
#[track_caller]
fn assert_colour(w: &Window, textures: &Textures, place: (f64, f64), want: [f32; 3], what: &str) {
    let (width, height, pixels) = paint(w, textures);
    let on = at(w, place.0, place.1);
    let (x, y) = (on.x as usize, on.y as usize);
    assert!(x < width && y < height, "{what}: {place:?} is on the screen");
    let have = pixels[y * width + x];
    assert!(have.iter().zip(want).all(|(have, want)| (have - want).abs() < 0.03), "{what}: at {place:?} the frame has {have:?}, not {want:?}");
}

/// The gray lines that the last frame painted: open lines with the pen of the box round a selection, longer than those of the rotation handle.
fn gray_lines(w: &Window) -> Vec<Vec<Pos2>> {
    fn walk(shape: &Shape, gray: egui::Color32, out: &mut Vec<Vec<Pos2>>) {
        match shape {
            Shape::Path(path) if !path.closed && path.stroke.color == egui::epaint::ColorMode::Solid(gray) => out.push(path.points.clone()),
            Shape::LineSegment { points, stroke } if stroke.color == gray => out.push(points.to_vec()),
            Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, gray, out)),
            _ => {}
        }
    }
    let gray = Tokens::get(&w.ctx).select_box;
    let mut out = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, gray, &mut out));
    out.retain(|line| line.first().zip(line.last()).is_some_and(|(first, last)| first.distance(*last) > 60.0));
    out
}

/// Draws frames until the window's threads have answered. A window with a button held down asks for one frame after the other, and never comes to rest.
#[track_caller]
fn until_drawn(w: &mut Window) {
    for _ in 0..6_000 {
        w.step();
        if !w.state().picture_state()["busy"].as_bool().unwrap() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the window's threads did not answer");
}

/// Whether two lines have the same corners on the screen.
fn same_line(have: &[Pos2], want: &[Pos2]) -> bool {
    have.len() == want.len() && have.iter().zip(want).all(|(have, want)| have.distance(*want) < 1.0)
}
