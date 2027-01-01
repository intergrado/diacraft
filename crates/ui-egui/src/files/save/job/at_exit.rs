//! The window ends while a save is under way: it waits for the save, so that the file is whole and what follows a save is done.

use std::time::{Duration, Instant};

use super::SavingNow;
use crate::app::DiacraftApp;

/// How long a window that ends waits for its saves, all of them together. A drawing whose save has not ended by then keeps its recovery copy.
const EXIT_WAIT: Duration = Duration::from_secs(10);

impl DiacraftApp {
    /// Takes in the saves that end within the limit. Those that do not stay under way: their threads may still write their files, as each file is put in its place in one step. It comes
    /// before the recovery copies are let go, which asks what is saved.
    pub(crate) fn finish_saves_at_exit(&mut self) {
        // The window may end while a drawing behind is in its fields for a moment.
        self.end_visit();
        if self.saving.saves.running.is_empty() {
            return;
        }
        let ctx = self.board.context().unwrap_or_default();
        let limit = self.saving.saves.exit_wait.unwrap_or(EXIT_WAIT);
        let begun = Instant::now();
        for save in std::mem::take(&mut self.saving.saves.running) {
            match save.rx.recv_timeout(limit.saturating_sub(begun.elapsed())) {
                Ok(made) => {
                    let SavingNow { drawing, ask, .. } = save;
                    self.take_in_save(&ctx, drawing, ask, None, made);
                }
                Err(_) => {
                    log::warn!("a save had not ended when the window closed: the recovery copy of its drawing stays");
                    self.saving.saves.running.push(save);
                }
            }
        }
    }
}
