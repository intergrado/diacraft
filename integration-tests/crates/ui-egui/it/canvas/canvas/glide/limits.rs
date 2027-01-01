//! What is too much for a glide, or too late: the shapes jump, and the page is there as it is without one.

use std::sync::mpsc::{Receiver, Sender, channel};

use diacraft_render::Rendered;
use diacraft_ui_egui::render_worker::{Apart, Drawer, Drawn, Job, MakeDrawer};
use serde_json::json;

use super::*;
use crate::support::fast_window;
use crate::support::large_page::LargePage;

/// The window's own drawer, but for the parts of a page: `None` gives none, and else they wait for the test's word.
struct Parts {
    inner: Box<dyn Drawer>,
    gate: Option<Receiver<()>>,
}

impl Drawer for Parts {
    fn draw(&mut self, job: &Job) -> Rendered {
        self.inner.draw(job)
    }

    fn draw_apart(&mut self, job: &Job, apart: &Apart) -> Option<Drawn> {
        self.gate.as_ref()?.recv().ok()?;
        self.inner.draw_apart(job, apart)
    }
}

fn drawer(gate: Option<Receiver<()>>) -> MakeDrawer {
    Box::new(move || Box::new(Parts { inner: bundled_drawer()(), gate }))
}

fn asked(w: &Window) -> u64 {
    w.state().picture_state()["requested"].as_u64().unwrap()
}

#[test]
fn parts_that_cannot_be_drawn_leave_the_shapes_to_jump_in_the_same_frame() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app.with_inline_pictures(drawer(None)));
    let ids = blue_and_red(&mut w);
    align_left(&mut w, &ids);
    assert!(!gliding(&w));
    assert_red_at(&w, &textures, (2.0, 3.0), "at once");
}

#[test]
fn parts_that_are_late_are_waited_for_50_milliseconds_and_the_page_shows_what_it_showed() {
    let (word, gate): (Sender<()>, Receiver<()>) = channel();
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app.with_threaded_pictures(drawer(Some(gate))));
    let ids = blue_and_red(&mut w);
    let requested = asked(&w);
    align_left(&mut w, &ids);
    after(&mut w, 49);
    assert!(gliding(&w), "it waits");
    assert_red_at(&w, &textures, (6.0, 3.0), "the page as it was");
    assert_eq!(asked(&w), requested, "the page's own picture waits too");
    after(&mut w, 1);
    assert!(!gliding(&w), "it does not wait longer");
    assert_eq!(asked(&w), requested + 1, "the page's own picture is asked for in that frame");
    word.send(()).unwrap();
    w.rest();
    assert_red_at(&w, &textures, (2.0, 3.0), "the page as it is, with no glide");
}

#[test]
fn after_late_pictures_as_many_shapes_jump_at_once_until_fewer_come_in_time() {
    let (word, gate): (Sender<()>, Receiver<()>) = channel();
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app.with_threaded_pictures(drawer(Some(gate))));
    let [blue, red] = blue_and_red(&mut w);
    let green = drop_box(&mut w, (8.0, 5.0), "#00FF00");
    let two_move = [blue, red, green];
    align_left(&mut w, &two_move);
    assert!(gliding(&w), "it waits");
    after(&mut w, 50);
    assert!(!gliding(&w), "the pictures of two shapes are late");
    word.send(()).unwrap();
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    let requested = asked(&w);
    align_left(&mut w, &two_move);
    assert!(!gliding(&w), "as many shapes jump at once");
    assert_eq!(asked(&w), requested + 1, "the page's own picture is asked for in the frame of the command");
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    align_left(&mut w, &[blue, red]);
    assert!(gliding(&w), "fewer shapes try");
    word.send(()).unwrap();
    w.rest();
    assert!(gliding(&w), "their pictures are here, and the clock stood still");
    after(&mut w, 200);
    w.rest();
    assert!(!gliding(&w));
    run_command(&mut w, "edit.undo", json!({}));
    align_left(&mut w, &two_move);
    assert!(gliding(&w), "it is forgotten that they were late");
    word.send(()).unwrap();
    w.rest();
}

#[test]
fn a_command_that_moves_more_than_100_shapes_in_view_jumps() {
    // Rows of 50 rectangles: aligned to the left of the first, all but those of the first column move.
    for (count, glides) in [(100, true), (150, false)] {
        let made = LargePage::of_rectangles(count);
        let (page, ids) = (made.page, made.shapes.clone());
        let app = DiacraftApp::new(made.session, None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window(app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_glides(), [1280.0, 900.0]);
        w.rest();
        run_command(&mut w, "view.fitPage", json!({}));
        run_and_step(&mut w, "shape.align", json!({"page": page, "ids": ids, "how": "left"}));
        assert_eq!(gliding(&w), glides, "{count} shapes");
    }
}
