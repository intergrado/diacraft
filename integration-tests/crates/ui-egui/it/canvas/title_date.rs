//! In the window: a dropped Title/Date card paints its date at once. The frame painted after the drop is the frame painted after **Update Fields**, which has nothing left to show.
//!
//! Set `TITLEDATE_SHOTS` to a folder to have the painted window written there as `title-date.png`.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::Rect;
use serde_json::json;

use crate::edit::text::editing::at;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, run_command};

/// 2030-04-05 12:00 UTC.
const NOW: i64 = 1_901_620_800;

/// The pixels of the painted frame inside `area` (screen points at one pixel a point).
fn pixels_in(frame: &(usize, usize, Vec<[f32; 4]>), area: Rect) -> Vec<[f32; 4]> {
    let (width, height, pixels) = frame;
    let (x0, y0) = (area.min.x.max(0.0) as usize, area.min.y.max(0.0) as usize);
    let (x1, y1) = ((area.max.x.max(0.0) as usize).min(*width), (area.max.y.max(0.0) as usize).min(*height));
    (y0..y1).flat_map(|y| (x0..x1).filter_map(move |x| pixels.get(y * width + x).copied())).collect()
}

/// A new drawing whose clock stands at [`NOW`], shown at 200 %.
fn window(textures: &Textures) -> Window {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({"units": "us"})).expect("a new drawing");
    session.pin_clock(Some(NOW));
    session.pin_zone(None);
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let builder = egui_kittest::Harness::builder().with_size([1280.0, 900.0]).with_pixels_per_point(1.0).renderer(textures.clone());
    let mut w = builder.build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    w.rest();
    w
}

#[test]
fn a_dropped_title_date_paints_its_date_at_once() {
    let textures = Textures::default();
    let mut w = window(&textures);
    let (x, y) = (4.25, 5.5);
    run_command(&mut w, "shape.drop", json!({"master": "orgchart.title-date", "stencil": "orgchart", "page": 1, "x": x, "y": y}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let area = Rect::from_two_pos(at(&w, x - 1.2, y + 0.45), at(&w, x + 1.2, y - 0.45));
    let dropped = paint(&w, &textures);
    if let Some(dir) = std::env::var_os("TITLEDATE_SHOTS") {
        save_png(&std::path::Path::new(&dir).join("title-date.png"), dropped.clone());
    }
    run_command(&mut w, "text.update_fields", json!({}));
    let updated = paint(&w, &textures);
    assert!(pixels_in(&dropped, area).len() > 1_000, "the card is on the screen ({area:?})");
    assert!(pixels_in(&dropped, area) == pixels_in(&updated, area), "the card painted after the drop already shows its date");
}
