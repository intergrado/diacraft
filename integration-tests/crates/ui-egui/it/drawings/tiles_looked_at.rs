//! Pictures of the windows side by side for a person to look at, and how long their frames take. No test of anything: each runs only when it is asked for.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::Vec2;
use serde_json::{Value, json};

use super::side_by_side::tiles;
use super::strip::{beside, show};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::large_page::LargePage;
use crate::support::{Rest, Window, drawing_window, fast_window, fast_window_with, run_command};

/// Built-in samples, with much and with little on their pages.
const SAMPLES: [&str; 5] = ["order_process", "organization_chart", "office_floor_plan", "system_overview", "office_network"];

/// The ways the windows stand, by the names of their pictures.
const WAYS: [(&str, &str, Option<&str>); 3] =
    [("side-by-side", "window.arrangeAll", None), ("stacked", "window.arrangeAll", Some("stacked")), ("cascade", "window.cascade", None)];

fn shots() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("ARRANGE_SHOTS").expect("ARRANGE_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A window with `count` windows of drawings: the samples, each in a tab, and from three on a second window of the first.
fn samples(size: impl Into<Vec2>, count: usize, textures: &Textures) -> Window {
    let app = DiacraftApp::new(landscape_session(), None).with_view_drawers(bundled_drawer, true);
    let mut w = fast_window_with(app, size, textures.clone());
    w.rest();
    if count == 1 {
        return w;
    }
    for (at, id) in SAMPLES.iter().take(if count > 2 { count - 1 } else { count }).enumerate() {
        w.state_mut().execute("window.openDrawing", &json!({"sample": id})).unwrap();
        w.rest();
        if at == 0 && count > 2 {
            run_command(&mut w, "window.newView", json!({}));
        }
    }
    // The drawing of the start is no sample.
    run_command(&mut w, "window.closeDrawing", json!({"drawing": 1, "discard": true}));
    w
}

fn arrange(w: &mut Window, command: &str, tiling: Option<&str>) {
    run_command(w, command, tiling.map_or_else(|| json!({}), |tiling| json!({"tiling": tiling})));
    for _ in 0..20 {
        w.step();
    }
    w.rest();
}

/// Two, three and five windows in each way and in both themes, and four in a program window of 640 by 480. Written to the folder `ARRANGE_SHOTS` names.
#[test]
#[ignore = "writes pictures of the windows side by side to ARRANGE_SHOTS, for a person to look at"]
fn a_look_at_the_tiles() {
    let dir = shots();
    for (count, size) in [(2, [1400.0, 900.0]), (3, [1400.0, 900.0]), (5, [1600.0, 1000.0]), (5, [640.0, 480.0])] {
        let textures = Textures::default();
        let mut w = samples(size, count, &textures);
        for theme in ["light", "dark"] {
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            for (name, command, tiling) in WAYS {
                arrange(&mut w, command, tiling);
                save_png(&dir.join(format!("{count}-{name}-{theme}-{}.png", size[0])), paint(&w, &textures));
            }
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The window as it is with no windows side by side, at a few sizes and with one, two and three tabs: the pictures of this program and of the one before it are the same bytes.
#[test]
#[ignore = "writes pictures of the window without tiles to ARRANGE_SHOTS, to be compared with those of another build"]
fn a_look_at_the_window_without_tiles() {
    let dir = shots();
    for (count, size) in [(1, [1400.0, 900.0]), (2, [1100.0, 700.0]), (3, [640.0, 480.0])] {
        let textures = Textures::default();
        let mut w = samples(size, count, &textures);
        for theme in ["light", "dark"] {
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            run_command(&mut w, "edit.selectAll", json!({}));
            save_png(&dir.join(format!("no-tiles-{count}-{theme}.png")), paint(&w, &textures));
            // What egui was given, to the last figure: a picture rounds.
            let shapes: String = w.output().shapes.iter().map(|clipped| format!("{clipped:?}\n")).collect();
            std::fs::write(dir.join(format!("no-tiles-{count}-{theme}.txt")), shapes).unwrap();
        }
    }
}

/// The times of `count` frames in which the pointer moves over the drawing in front, sorted.
fn frames(w: &mut Window, count: usize) -> Vec<Duration> {
    let middle = w.state().canvas_middle().unwrap();
    let mut times: Vec<Duration> = (0..count)
        .map(|at| {
            w.input_mut().events.push(egui::Event::PointerMoved(middle + egui::vec2(at as f32 % 40.0, 0.0)));
            let began = Instant::now();
            w.step();
            began.elapsed()
        })
        .collect();
    times.sort_unstable();
    times
}

fn say(what: &str, times: &[Duration]) {
    let ms = |at: usize| times.get(at.min(times.len() - 1)).unwrap().as_secs_f64() * 1000.0;
    eprintln!("{what}: median {:.2} ms, 9 of 10 under {:.2} ms, longest {:.2} ms", ms(times.len() / 2), ms(times.len() * 9 / 10), ms(times.len()));
}

/// How long the frames take with one, two and four windows of a drawing of 5,000 shapes, at rest and after an edit, and with 20 small drawings. The pictures are drawn on their threads.
#[test]
#[ignore = "measures frames and says their times"]
fn how_long_the_frames_of_the_tiles_take() {
    let large = LargePage::of_rectangles(5_000);
    let (page, shape) = (large.page, large.shapes[0]);
    let app = DiacraftApp::new(large.session, None).with_view_drawers(bundled_drawer, false);
    let mut w = fast_window(app, [1920.0, 1080.0]);
    w.rest();
    for count in [1, 2, 4] {
        while w.state().window_state()["views"]["list"].as_array().unwrap().len() < count {
            run_command(&mut w, "window.newView", json!({}));
        }
        if count > 1 {
            run_command(&mut w, "window.arrangeAll", json!({}));
            assert_eq!(tiles(&w).len(), count);
        }
        frames(&mut w, 50);
        say(&format!("5,000 shapes, {count} windows, at rest"), &frames(&mut w, 200));
        let edits: Vec<Duration> = (0..20)
            .flat_map(|at| {
                let by = if at % 2 == 0 { 0.1 } else { -0.1 };
                w.state_mut().execute("shape.move_by", &json!({"ids": [shape], "page": page, "dx": by, "dy": 0.0})).unwrap();
                let first = (0..3).map(|_| {
                    let began = Instant::now();
                    w.step();
                    began.elapsed()
                });
                let first: Vec<Duration> = first.collect();
                w.rest();
                first
            })
            .collect();
        let mut edits = edits;
        edits.sort_unstable();
        say(&format!("5,000 shapes, {count} windows, the three frames after an edit"), &edits);
    }
    let mut w = drawing_window([1920.0, 1080.0]);
    for _ in 1..20 {
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
        beside(&mut w);
    }
    say("20 small drawings, in their tabs", &frames(&mut w, 200));
    run_command(&mut w, "window.arrangeAll", json!({}));
    assert_eq!(tiles(&w).len(), 20);
    say("20 small drawings, side by side", &frames(&mut w, 200));
    let presses: Vec<Value> = (1..=20).map(|view| json!({ "view": view })).collect();
    let mut times: Vec<Duration> = presses
        .iter()
        .map(|view| {
            let began = Instant::now();
            show(&mut w, view["view"].as_u64().unwrap());
            began.elapsed()
        })
        .collect();
    times.sort_unstable();
    say("20 small drawings, another comes to the front", &times);
}
