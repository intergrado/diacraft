//! Pictures of a master's window for a person to look at. No test of anything: it runs only when it is asked for.

use std::path::PathBuf;

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Vec2};
use serde_json::json;

use super::{a_box, edit};
use crate::drawings::strip::{cross_rect, new_view, show};
use crate::edit::text::editing::key;
use crate::files::saving::ctrl;
use crate::files::stencil_close::draw_a_box;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, fast_window_with, press, run_command};

/// A drawing with two windows and the changed window of its master Box in front.
fn changed_master(size: impl Into<Vec2>, theme: &str, textures: &Textures) -> Window {
    let app = DiacraftApp::new(landscape_session(), None).with_view_drawers(bundled_drawer, true);
    let mut w = fast_window_with(app, size, textures.clone());
    w.rest();
    run_command(&mut w, "window.theme", json!({"theme": theme}));
    let master = a_box(&mut w);
    new_view(&mut w);
    edit(&mut w, master);
    draw_a_box(&mut w);
    w
}

/// The row of tabs, the question as the window closes, the card before a save, and the master beside its drawing, in both themes, in a narrow and in a wide program window. Written to the folder
/// `MASTER_SHOTS` names.
#[test]
#[ignore = "writes pictures of a master's window to MASTER_SHOTS, for a person to look at"]
fn a_look_at_a_masters_window() {
    let dir = PathBuf::from(std::env::var_os("MASTER_SHOTS").expect("MASTER_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for size in [[480.0, 700.0], [1600.0, 900.0]] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let mut w = changed_master(size, theme, &textures);
            let shoot = |w: &mut Window, name: &str| {
                for _ in 0..20 {
                    w.step();
                }
                w.rest();
                save_png(&dir.join(format!("{name}-{theme}-{}.png", size[0])), paint(w, &textures));
            };
            shoot(&mut w, "row");
            let master = w.state().window_state()["views"]["active"].as_u64().unwrap();
            let cross = cross_rect(&w, master).center();
            click(&mut w, cross);
            shoot(&mut w, "question");
            press(&mut w, "prompt.cancel");
            key(&mut w, Key::S, ctrl());
            shoot(&mut w, "save");
            key(&mut w, Key::Escape, egui::Modifiers::NONE);
            show(&mut w, master);
            run_command(&mut w, "window.arrangeAll", json!({}));
            shoot(&mut w, "beside");
            show(&mut w, 1);
            shoot(&mut w, "beside-drawing");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
