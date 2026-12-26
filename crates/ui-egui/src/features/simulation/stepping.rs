//! What the window does for the simulation between two frames.

use egui::Context;
use web_time::Instant;

use super::portion::Portion;
use super::{commands, status_words};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Runs before each frame: ends a view that lost its page, reads the check again when what it was read of has changed, and works at the run for a few milliseconds.
    ///
    /// The desktop and the browser go the same way, without a thread. A browser gives a page in the background no frames, so the run waits there until the page is shown.
    pub(crate) fn advance_simulation(&mut self, ctx: &Context) {
        // A file of the results is written whether the view is still on or not.
        self.advance_results_export(ctx);
        if !self.ui.simulation.on() {
            return;
        }
        self.end_view_without_its_page();
        self.simulation_checked();
        let (now, portion, pace) = (self.clock.now(), self.ui.simulation.portion, self.ui.simulation.pace);
        let Some(run) = self.ui.simulation.run.as_mut() else { return };
        run.pace = pace;
        run.dots.expire(now);
        let was_going = run.goes_on();
        if was_going {
            let begun = Instant::now();
            run.pass(portion, now, || begun.elapsed() >= Portion::LONGEST);
        }
        let is_moving = !run.dots.is_empty();
        if was_going && run.has_ended() {
            self.tell_the_end_of_the_run();
        }
        if was_going || is_moving {
            ctx.request_repaint();
        }
    }

    /// What the command `id` of the simulation says of itself, in the place of the notice that it took away: how the run ended that it stopped.
    pub(crate) fn say_simulation_note(&mut self, id: &str) {
        match id {
            commands::RUN => self.tell_the_end_of_the_run(),
            commands::VIEW => {
                if let Some(note) = self.ui.simulation.note.take() {
                    self.set_drawing_notice(&note);
                }
            }
            _ => {}
        }
    }

    /// Says how the run ended, in the status bar and to a screen reader. Nothing while it has not.
    fn tell_the_end_of_the_run(&mut self) {
        let Some(words) = self.ui.simulation.run.as_ref().and_then(status_words::end) else { return };
        self.set_drawing_notice(&words);
        self.ui.simulation.said = words;
        // The end of a run shows its results.
        self.ui.simulation.results.is_shown = true;
    }
}
