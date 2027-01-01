//! The panes in windows of their own when the program ends: a Mac's Quit asks every window to close in one frame, and with changes the program asks first and closes itself afterwards.

use std::sync::Arc;

use egui::{ViewportCommand, ViewportEvent};
use serde_json::json;

use diacraft_ui_egui::prefs_host::MemoryHost;

use super::pane_window::{PANE, close, start, two_screens};
use crate::edit::text::editing::drag_tile_to;
use crate::support::pretended_desktop::{Desktop, program};
use crate::support::{Rest, Window, click, commands, run_command};

pub(super) const BOTH: [&str; 2] = ["shapes", PANE];

/// The Shapes window and a pane outside, `over` the program's window or beside it.
pub(super) fn both_outside(w: &mut Window, over: bool) {
    let x = if over { 500.0 } else { 1300.0 };
    run_command(w, "window.paneFloat", json!({"pane": "shapes", "outside": true, "x": x, "y": 40.0, "width": 220.0, "height": 640.0}));
    run_command(w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": x + 240.0, "y": 60.0, "width": 300.0, "height": 400.0}));
}

fn answer(w: &mut Window, name: &str) {
    let button = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, button);
}

/// Quits with a change that is let go, after `cancelled` quits that are called off.
fn quit_without_saving(w: &mut Window, desktop: &Desktop, cancelled: usize) {
    for turn in 0..=cancelled {
        desktop.close_all(w, &BOTH);
        assert!(commands(w).contains(&ViewportCommand::CancelClose), "the program asks first");
        w.rest();
        if turn < cancelled {
            answer(w, "prompt.cancel");
            w.rest();
            assert!(BOTH.iter().all(|pane| desktop.shows(w, pane)), "both are there after Cancel");
        }
    }
    answer(w, "prompt.dont_save");
    assert!(commands(w).contains(&ViewportCommand::Close), "the program closes itself");
    // Its own close comes to the program's window alone.
    program(w, |info| info.events.push(ViewportEvent::Close));
    w.step();
    assert!(!commands(w).contains(&ViewportCommand::CancelClose));
}

#[test]
fn a_quit_without_saving_keeps_the_panes_outside_for_the_next_start() {
    for over in [false, true] {
        for cancelled in [0, 1] {
            let host = Arc::new(MemoryHost::default());
            let (mut w, desktop) = start(&host, &two_screens());
            drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
            both_outside(&mut w, over);
            let stood = BOTH.map(|pane| desktop.rect(pane));
            quit_without_saving(&mut w, &desktop, cancelled);
            close(w);

            let (w, desktop) = start(&host, &two_screens());
            let what = format!("over the program: {over}, called off before: {cancelled}");
            assert!(BOTH.iter().all(|pane| desktop.shows(&w, pane)), "{what}: both are outside again");
            assert_eq!(BOTH.map(|pane| desktop.rect(pane)), stood, "{what}");
            assert_eq!(w.state().window_state()["shapesCollapsed"], json!(false), "{what}");
        }
    }
}
