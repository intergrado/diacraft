//! The panes in windows of their own under the picture of a start: it goes by its time, and nobody touches the mouse or a key.

use std::sync::Arc;
use std::time::Duration;

use egui::ViewportId;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::MemoryHost;
use diacraft_ui_egui::splash::SHOWN_FOR;

use super::pane_quit::{BOTH, both_outside};
use super::pane_window::{close, start, start_as, two_screens};
use crate::support::{Rest, Window};

/// Whether the window asked for another frame at once.
fn asks_for_a_frame(w: &Window) -> bool {
    w.output().viewport_output.get(&ViewportId::ROOT).is_some_and(|out| out.repaint_delay.is_zero())
}

#[test]
fn panes_outside_are_free_in_the_frame_after_the_start_picture_has_gone_by_its_time() {
    for over in [true, false] {
        let host = Arc::new(MemoryHost::default());
        let (mut w, _) = start(&host, &two_screens());
        both_outside(&mut w, over);
        close(w);

        let (mut w, desktop) = start_as(&host, &two_screens(), DiacraftApp::with_start_splash, |_| {});
        assert!(w.state().splash_kind().is_some(), "the picture is up");
        for pane in BOTH {
            assert_eq!(desktop.shows(&w, pane), !over, "{pane}, over the program: {over}");
        }
        w.advance(SHOWN_FOR + Duration::from_millis(100));
        // The frame that was asked for when the picture's time ends, then those that are asked for at once.
        w.step();
        assert!(w.state().splash_kind().is_none(), "the picture has gone");
        assert!(asks_for_a_frame(&w), "the panes come back or lose their cover in a frame of their own, over the program: {over}");
        let mut left = 4;
        while asks_for_a_frame(&w) && left > 0 {
            w.step();
            left -= 1;
        }
        for pane in BOTH {
            assert!(desktop.shows(&w, pane), "{pane} is there, over the program: {over}");
        }
    }
}
