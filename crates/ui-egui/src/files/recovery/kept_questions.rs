//! The questions before the kept versions are taken away: when the box of File, Options, Save is cleared, and for Discard All in the list. A copy of a crash stays.
//!
//! In the browser that page has AutoRecover's box alone. Clearing it takes the copies of this page's drawings away, and asks about those that the list has: on a computer that several people use,
//! that is why somebody clears it.

use std::io;
use std::path::Path;

use diacraft_engine::file_access::{Access, ScopeHandle, allow_entry};
use diacraft_i18n::{tl, tn};
use egui::Context;

use super::Finished;
use super::store;
use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

/// Which question is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Question {
    /// The box was cleared: Remove or Keep.
    ClearBox,
    /// Discard All was pressed.
    DiscardAll,
    /// AutoRecover's box was cleared in the browser: Remove or Keep, for every copy of the list.
    ClearPageBox,
}

impl DiacraftApp {
    /// The box was cleared: asks what becomes of the versions that are kept, when there are any.
    pub(crate) fn ask_about_the_kept_versions(&mut self) {
        if self.kept_versions() > 0 {
            self.recovery.question = Some(Question::ClearBox);
        }
    }

    /// AutoRecover's box was cleared: asks a person in the browser what becomes of the copies that the list has, when it has any.
    pub(crate) fn ask_about_the_page_copies(&mut self) {
        if self.recovery.page().is_some() && self.recovery_available() {
            self.recovery.question = Some(Question::ClearPageBox);
        }
    }

    /// How many versions of drawings closed without saving the list holds.
    pub(super) fn kept_versions(&self) -> usize {
        self.recovery.records.iter().filter(|record| record.closed.is_some()).count()
    }

    pub(super) fn kept_question_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(question) = self.recovery.question else { return };
        let count = u64::try_from(self.kept_versions()).unwrap_or(u64::MAX);
        let pressed = match question {
            Question::ClearPageBox => self.page_copies_question(ctx, t),
            Question::ClearBox => {
                let detail = tn!(
                    count,
                    "DiaCraft keeps {n} version of a drawing you closed without saving. Remove deletes it now, and Keep leaves it until it is 7 days old.",
                    "DiaCraft keeps {n} versions of drawings you closed without saving. Remove deletes them now, and Keep leaves them until they are 7 days old."
                );
                let buttons = [(tl!("Remove"), "recovery.ask.remove", true), (tl!("Keep"), "recovery.ask.keep", true)];
                let heading = tl!("Remove the kept versions?");
                self.show_card(ctx, t, &Card { id: "card_kept_remove", heading, detail: &detail, buttons: &buttons, cancel: 1, enter: false })
            }
            Question::DiscardAll => {
                let detail = tn!(
                    count,
                    "This deletes {n} version of a drawing you closed without saving. Copies made after a crash stay.",
                    "This deletes {n} versions of drawings you closed without saving. Copies made after a crash stay."
                );
                let buttons = [(tl!("Discard All"), "recovery.ask.discard", true), (tl!("Cancel"), "recovery.ask.cancel", true)];
                let heading = tl!("Discard all kept versions?");
                self.show_card(ctx, t, &Card { id: "card_kept_discard", heading, detail: &detail, buttons: &buttons, cancel: 1, enter: false })
            }
        };
        match pressed {
            Some(0) if question == Question::ClearPageBox => {
                self.recovery.question = None;
                self.discard_listed_page_copies();
                ctx.request_repaint();
            }
            Some(0) => {
                self.recovery.question = None;
                // The thread works under the automation roots of the press: a program's reaches only the copies inside them.
                self.recovery.remove_kept = Some(ScopeHandle::capture());
                ctx.request_repaint();
            }
            Some(_) => self.recovery.question = None,
            None => {}
        }
    }

    /// The card of [`Question::ClearPageBox`]. → the button that was pressed.
    fn page_copies_question(&mut self, ctx: &Context, t: Tokens) -> Option<usize> {
        let count = u64::try_from(self.recovery.records.len()).unwrap_or(u64::MAX);
        let detail = tn!(
            count,
            "File, Recover lists {n} copy of a drawing that was not saved. Remove deletes it now, and Keep leaves it in this browser until it is 30 days old.",
            "File, Recover lists {n} copies of drawings that were not saved. Remove deletes them now, and Keep leaves them in this browser until they are 30 days old."
        );
        let buttons = [(tl!("Remove"), "recovery.ask.remove", true), (tl!("Keep"), "recovery.ask.keep", true)];
        let heading = tl!("Remove the recovery copies this browser keeps too?");
        self.show_card(ctx, t, &Card { id: "card_kept_remove", heading, detail: &detail, buttons: &buttons, cancel: 1, enter: false })
    }

    /// Takes the kept versions away on the worker, once it is free: whether there was one asked for.
    pub(super) fn remove_the_kept_versions(&mut self, ctx: &Context, root: &Path) -> bool {
        if self.recovery.worker.is_some() {
            return false;
        }
        let Some(scope) = self.recovery.remove_kept.take() else { return false };
        let root = root.to_path_buf();
        self.recovery_work(ctx, move || scope.run(|| Finished::KeptRemoved(remove_kept(&root).map_err(|why| why.to_string()))));
        true
    }
}

/// Takes every kept version that no window holds away, on the worker. The first that cannot go is the `Err`, after the others have gone.
fn remove_kept(root: &Path) -> io::Result<()> {
    let mut failed = None;
    for record in store::list(root)?.into_iter().filter(|record| record.closed.is_some()) {
        let done = allow_entry(&record.drawing, Access::Write)
            .map_err(|refusal| io::Error::other(refusal.to_string()))
            .and_then(|_| store::discard(root, &record));
        if let Err(why) = done {
            failed.get_or_insert(why);
        }
    }
    failed.map_or(Ok(()), Err)
}
