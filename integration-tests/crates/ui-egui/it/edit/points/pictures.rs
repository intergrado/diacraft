//! Pictures of the Pencil's marks on what is not a straight path, for a person to look at. Not a test of anything.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Modifiers, vec2};
use serde_json::json;

use crate::edit::points::curve_marks::{marks_of, pencil_on, place, point_mark};
use crate::edit::points::edit_points::{WIDE, draw};
use crate::edit::text::editing::{at, click_at, hold};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, move_to, run_command};

/// A window on a new drawing painted in software, at 100 percent.
fn painted(textures: &Textures) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder().with_size(WIDE).with_pixels_per_point(1.0).renderer(textures.clone()).build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

#[test]
#[ignore = "writes pictures of the Pencil's marks to EDIT_POINTS_SHOTS, for a person to look at"]
fn a_look_at_the_pencil_marks_on_curves_ellipses_connectors_and_groups() {
    let dir = std::path::PathBuf::from(std::env::var_os("EDIT_POINTS_SHOTS").expect("EDIT_POINTS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut w = painted(&textures);
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let wave = draw(
            &mut w,
            json!({"page": 1, "tool": "freeform", "points": [[2, 5], [2.5, 5.8], [3, 6], [3.5, 5.7], [4, 5], [4.5, 4.3], [5, 4], [5.5, 4.3], [6, 5]]}),
        );
        pencil_on(&mut w, wave);
        let from = point_mark(&w, 2, 2);
        click_at(&mut w, from.0, from.1);
        save_png(&dir.join(format!("curve-marks-one-selected-{theme}.png")), paint(&w, &textures));
        let (from, to) = (at(&w, from.0, from.1), at(&w, from.0 + 0.3, from.1 + 0.7));
        hold(&mut w, Modifiers::ALT);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        button(&mut w, from, true);
        for step in 1..=5 {
            move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
        }
        save_png(&dir.join(format!("curve-drag-preview-{theme}.png")), paint(&w, &textures));
        button(&mut w, to, false);
        hold(&mut w, Modifiers::NONE);
        w.rest();
        let ellipse = draw(&mut w, json!({"page": 1, "tool": "ellipse", "points": [[7, 4], [9, 5]]}));
        pencil_on(&mut w, ellipse);
        save_png(&dir.join(format!("ellipse-four-marks-{theme}.png")), paint(&w, &textures));
        let (from, to) = (at(&w, 9.0, 4.5), at(&w, 9.0, 5.25));
        hold(&mut w, Modifiers::ALT);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        button(&mut w, from, true);
        for step in 1..=5 {
            move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
        }
        button(&mut w, to, false);
        hold(&mut w, Modifiers::NONE);
        w.rest();
        save_png(&dir.join(format!("ellipse-dragged-{theme}.png")), paint(&w, &textures));
        let a = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]}));
        let b = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[5, 2], [6, 3]]}));
        let link = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap()["id"].as_u64().unwrap() as u32;
        pencil_on(&mut w, link);
        save_png(&dir.join(format!("connector-three-marks-{theme}.png")), paint(&w, &textures));
        let middle = place(&marks_of(&w, "leg")[0]);
        let from = at(&w, middle.0, middle.1);
        hold(&mut w, Modifiers::ALT);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        button(&mut w, from, true);
        for step in 1..=5 {
            move_to(&mut w, from + vec2(0.0, -20.0 * step as f32 / 5.0));
        }
        save_png(&dir.join(format!("connector-leg-drag-{theme}.png")), paint(&w, &textures));
        button(&mut w, from + vec2(0.0, -20.0), false);
        hold(&mut w, Modifiers::NONE);
        w.rest();
        let c = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[7, 1], [8, 2]]}));
        let d = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[8.5, 1], [9.5, 2]]}));
        let group = w.state_mut().execute("shape.group", &json!({"ids": [c, d]})).unwrap()["id"].as_u64().unwrap() as u32;
        pencil_on(&mut w, group);
        save_png(&dir.join(format!("group-selected-with-pencil-{theme}.png")), paint(&w, &textures));
    }
}

#[test]
#[ignore = "writes pictures of the drawing tools' marks to EDIT_POINTS_SHOTS, for a person to look at"]
fn a_look_at_the_marks_of_the_drawing_tools() {
    let dir = std::path::PathBuf::from(std::env::var_os("EDIT_POINTS_SHOTS").expect("EDIT_POINTS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut w = painted(&textures);
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let path = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 6], [4, 6]]}));
        draw(&mut w, json!({"page": 1, "tool": "line", "points": [[4, 6], [4, 7]], "continue": path}));
        let wave = draw(&mut w, json!({"page": 1, "tool": "freeform", "points": [[5, 6], [6, 7], [7, 6], [8, 5], [9, 6]]}));
        let ring = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]}));
        for (id, tool, name) in [
            (path, "tool.line", "line-tool-corners"),
            (wave, "tool.freeform", "freeform-tool-marks"),
            (ring, "tool.rectangle", "rectangle-tool-handles"),
        ] {
            w.state_mut().select(&[id]);
            run_command(&mut w, tool, json!({}));
            w.rest();
            save_png(&dir.join(format!("{name}-{theme}.png")), paint(&w, &textures));
        }
        w.state_mut().select(&[path, ring]);
        run_command(&mut w, "tool.line", json!({}));
        w.rest();
        save_png(&dir.join(format!("two-shapes-outlines-{theme}.png")), paint(&w, &textures));
    }
}
