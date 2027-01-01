//! Pictures of the docks for a person to look at. No test of anything.

use egui::vec2;
use serde_json::json;

use super::{SIDES, click_on, dock, drawing, hold, inside_the_edge, let_go, open};
use crate::edit::text::editing::drag_tile_to;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, move_to, run_command};

fn window(size: [f32; 2], theme: &str, textures: &Textures) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
    });
    w.rest();
    run_command(&mut w, "window.theme", json!({ "theme": theme }));
    w
}

#[test]
#[ignore = "writes pictures of the docks to DOCKS_DUMP, for a person to look at"]
fn a_look_at_the_docks() {
    let dir = std::path::PathBuf::from(std::env::var_os("DOCKS_DUMP").expect("DOCKS_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        let mut w = window([1280.0, 900.0], theme, &textures);
        drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
        for side in SIDES {
            dock(&mut w, "size_position", side);
            shot(&w, &format!("1-one-pane-{side}"));
        }
        run_command(&mut w, "window.externalData", json!({"shown": true}));
        for (pane, side) in ["size_position", "pan_zoom", "shape_data"].into_iter().zip(SIDES) {
            dock(&mut w, pane, side);
        }
        shot(&w, "2-all-four-sides");
        dock(&mut w, "drawing_explorer", "bottom");
        dock(&mut w, "format_shape", "bottom");
        shot(&w, "3-three-side-by-side-below");
        for pane in ["external_data", "drawing_explorer", "format_shape", "shape_data"] {
            run_command(&mut w, "window.pane", json!({"pane": pane, "shown": false}));
        }
        click_on(&mut w, "pane.size_position.menu");
        shot(&w, "4-the-menu");
        click_on(&mut w, "pane.menu.autohide");
        run_command(&mut w, "window.paneAutoHide", json!({"pane": "pan_zoom", "on": true}));
        let middle = drawing(&w).center();
        move_to(&mut w, middle);
        w.rest();
        shot(&w, "5-folded");
        click_on(&mut w, "panes.strip.size_position");
        shot(&w, "6-open-from-the-strip");
        open(&mut w, "shape_data");
        let to = inside_the_edge(&w, "bottom", 10.0);
        hold(&mut w, "pane.shape_data.title", to);
        shot(&w, "7-held-at-the-bottom");
        let_go(&mut w, to);
        run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
        shot(&w, "7-floating-as-high-as-its-rows");
        run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
        for side in ["top", "bottom", "right"] {
            dock(&mut w, "shapes", side);
            shot(&w, &format!("8-shapes-{side}"));
        }
        dock(&mut w, "shapes", "top");
        click_on(&mut w, "shapes.collapse");
        shot(&w, "9-shapes-minimised-above");
        let mut small = window([480.0, 360.0], theme, &textures);
        for (pane, side) in ["size_position", "pan_zoom", "shape_data", "drawing_explorer"].into_iter().zip(SIDES) {
            dock(&mut small, pane, side);
        }
        shot(&small, "10-small-window");
        small.set_size(vec2(1280.0, 900.0));
        small.rest();
        shot(&small, "11-large-again");
    }
}
