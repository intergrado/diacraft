//! Pictures of the Simulation pane's list, of the badges of a run and of the cards of a process, for a person to look at.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use super::{END, Process, START, act, open_the_view, to_the_end};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, elements_named, fast_window_with, press, run_command};

/// The cards: the name of the picture and the command that opens the card, with the task selected.
const CARDS: [(&str, &str); 7] = [
    ("resources", "window.resources"),
    ("documentation", "window.documentation"),
    ("process-document", "window.processDocument"),
    ("process-properties", "window.processProperties"),
    ("scenario-settings", "window.scenarioSettings"),
    ("protection", "window.protection"),
    ("select-by-type", "window.selectByType"),
];

/// A window of `size` on a process of one task, in the colours `theme`, and its task.
fn look(size: [f32; 2], theme: &str) -> (Window, Textures, u32) {
    let mut p = Process::with_arrivals(3);
    p.level(2);
    let task = p.task;
    let textures = Textures::default();
    let app = DiacraftApp::new(p.s, None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_with(app, size, textures.clone());
    w.rest();
    run_command(&mut w, "window.theme", json!({"theme": theme}));
    run_command(&mut w, "edit.select", json!({"ids": [task]}));
    w.rest();
    (w, textures, task)
}

#[test]
#[ignore = "writes pictures of the Simulation pane and of the cards of a process to PROCESS_LOOK, for a person to look at"]
fn a_look_at_the_pane_and_the_cards_of_a_process() {
    let dir = std::path::PathBuf::from(std::env::var_os("PROCESS_LOOK").expect("PROCESS_LOOK names the folder to write to"));
    for theme in ["light", "dark"] {
        let save = |w: &Window, textures: &Textures, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, textures));
        let (mut w, textures, task) = look([1400.0, 900.0], theme);
        open_the_view(&mut w);
        run_command(&mut w, "edit.select", json!({"ids": [task]}));
        w.rest();
        press(&mut w, "simulation.value.time.kind");
        save(&w, &textures, "kinds-of-a-time");
        press(&mut w, "simulation.value.time.kind.user");
        w.rest();
        save(&w, &textures, "user-distribution");
        let (mut w, textures, _) = look([1400.0, 900.0], theme);
        open_the_view(&mut w);
        act(&mut w, "start");
        to_the_end(&mut w);
        let badges: Vec<f64> = elements_named(&w, "simulation.counter.").iter().map(|(_, at, _)| f64::from(at.center().x)).collect();
        let across = badges.iter().copied().fold(f64::MIN, f64::max) - badges.iter().copied().fold(f64::MAX, f64::min);
        let scale = across / (END.0 - START.0);
        save(&w, &textures, &format!("badges-of-a-run-at-{scale:.0}-points-to-an-inch"));
        for (size, room) in [([1280.0, 860.0], "wide"), ([760.0, 480.0], "low")] {
            for (name, command) in CARDS {
                let (mut w, textures, _) = look(size, theme);
                run_command(&mut w, command, json!({}));
                w.rest();
                save(&w, &textures, &format!("{name}-{room}"));
            }
            let (mut w, textures, task) = look(size, theme);
            run_command(&mut w, "window.resources", json!({"ids": [task]}));
            w.rest();
            save(&w, &textures, &format!("resources-of-an-activity-{room}"));
        }
    }
}
