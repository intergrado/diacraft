//! Pictures of the scroll bars for a person to look at, and how long the frames take while a page of 5,000 shapes scrolls. No test of anything: each runs only when it is asked for.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Vec2, pos2, vec2};
use serde_json::json;

use crate::canvas::touch::{Hand, settle};
use crate::edit::text::editing::at;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::large_page::LargePage;
use crate::support::{Rest, Window, button, fast_window, fast_window_with, move_to, run_command};

fn shots() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("SCROLL_SHOTS").expect("SCROLL_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn window(size: impl Into<Vec2>, textures: &Textures) -> Window {
    let app = DiacraftApp::new(landscape_session(), None).with_view_drawers(bundled_drawer, true);
    let mut w = fast_window_with(app, size, textures.clone());
    w.rest();
    w
}

/// The window with its bars in both themes, at 1400 by 900 and 640 by 480, with two windows side by side, and with a finger's wider bars.
#[test]
#[ignore = "writes pictures of the scroll bars to SCROLL_SHOTS, for a person to look at"]
fn a_look_at_the_bars() {
    let dir = shots();
    for (name, size) in [("wide", [1400.0, 900.0]), ("small", [640.0, 480.0])] {
        let textures = Textures::default();
        let mut w = window(size, &textures);
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
        for theme in ["light", "dark"] {
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            save_png(&dir.join(format!("bars-{name}-{theme}.png")), paint(&w, &textures));
        }
    }
    for (name, windows, size) in [("two", 2, [1400.0, 900.0]), ("five", 5, [1600.0, 1000.0])] {
        let textures = Textures::default();
        let mut w = window(size, &textures);
        for _ in 1..windows {
            run_command(&mut w, "window.newView", json!({}));
        }
        run_command(&mut w, "window.arrangeAll", json!({}));
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        for theme in ["light", "dark"] {
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            save_png(&dir.join(format!("bars-{name}-windows-{theme}.png")), paint(&w, &textures));
        }
    }
    let textures = Textures::default();
    let mut w = window([1400.0, 900.0], &textures);
    let at = w.state().element("canvas").unwrap().rect.center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, at);
    hand.up(&mut w, 1, at);
    settle(&mut w);
    for theme in ["light", "dark"] {
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        save_png(&dir.join(format!("bars-finger-{theme}.png")), paint(&w, &textures));
    }
}

/// The times of the frames while a drag held at the right edge scrolls a page of 5,000 rectangles, each frame 16 ms of the window's time: with one window, and with four side by side, each
/// of a drawing of 5,000 of its own.
#[test]
#[ignore = "measures frames of a scroll over 5,000 shapes and says their times"]
fn how_long_the_frames_of_a_scroll_take() {
    for windows in [1, 4] {
        let first = LargePage::of_rectangles(5_000);
        let app = DiacraftApp::new(first.session, None).with_view_drawers(bundled_drawer, false);
        let mut w = fast_window(app, [1920.0, 1080.0]);
        w.rest();
        for _ in 1..windows {
            let other = LargePage::of_rectangles(5_000);
            w.state_mut().open_beside(other.session).unwrap();
            w.rest();
        }
        if windows > 1 {
            run_command(&mut w, "window.arrangeAll", json!({}));
        }
        say(windows, frames_of_a_scroll(&mut w));
    }
}

/// How far, in inches, a drag held at the right edge of the window in front scrolled in 300 frames, and their times, sorted.
fn frames_of_a_scroll(w: &mut Window) -> (f64, Vec<Duration>) {
    run_command(w, "view.zoom", json!({"percent": 100}));
    let canvas = w.state().element("canvas").unwrap().rect;
    let from = at(w, 0.75, 7.0);
    let from = if canvas.contains(from) { from } else { canvas.center() };
    let to = pos2(canvas.right() - 5.0, from.y);
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    move_to(w, from + vec2(40.0, 0.0));
    move_to(w, to);
    let was = w.state().shown_view().unwrap().0.center;
    let mut times: Vec<Duration> = (0..300)
        .map(|_| {
            w.advance(Duration::from_millis(16));
            let began = Instant::now();
            w.step();
            began.elapsed()
        })
        .collect();
    let now = w.state().shown_view().unwrap().0.center;
    button(w, to, false);
    times.sort_unstable();
    (now.0 - was.0, times)
}

fn say(windows: u32, (scrolled, times): (f64, Vec<Duration>)) {
    let ms = |place: usize| times[place.min(times.len() - 1)].as_secs_f64() * 1000.0;
    eprintln!(
        "{windows} window(s) of 5,000 shapes scrolled {scrolled:.1} in: median {:.2} ms, 9 of 10 under {:.2} ms, longest {:.2} ms",
        ms(150),
        ms(270),
        ms(299)
    );
}
