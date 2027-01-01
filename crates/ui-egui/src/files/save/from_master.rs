//! Save and Save As with the window of a master in front: what is saved is the drawing, without the changes in that window, which a card says first.
//!
//! **The drawing's own window is in front while it is saved**, so that the save, its dialog and every question that it asks are of the drawing as in any save. The master's window comes back when
//! the save has ended, whatever came of it.

use diacraft_engine::file_access::ScopeHandle;
use diacraft_i18n::{filled, tl};
use egui::Context;

use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::state::drawings::DrawingId;
use crate::window::drawing_views::{ViewDocument, ViewId, title_as_read};
use crate::window::theme::Tokens;

/// What the window keeps of a Save that was asked for with a master in front.
#[derive(Default)]
pub(crate) struct FromMaster {
    /// The save that waits for the OK of the card.
    told: Option<Told>,
    /// The window to come back to when the save has ended.
    back: Option<Back>,
}

/// A save that leaves out the changes of the window in front.
struct Told {
    /// Save As, and not Save.
    as_new: bool,
    /// What the master is called.
    master: String,
    /// The automation roots it was asked for under.
    scope: ScopeHandle,
}

/// The window of a master that gave way to that of its drawing.
struct Back {
    drawing: DrawingId,
    master: ViewId,
    /// The window of the drawing that is in front meanwhile. Once another one is, the person has gone on.
    meanwhile: ViewId,
}

impl FromMaster {
    /// Whether the card is up.
    pub(crate) fn is_telling(&self) -> bool {
        self.told.is_some()
    }
}

impl DiacraftApp {
    /// A Save, or a Save As (`as_new`), begins. With a master in front whose window has changes, the card says that they are left out. With one that has none, its window gives way to that of
    /// the drawing. → whether the save waits, for the card or because that window cannot come to the front now.
    pub(super) fn waits_for_the_card(&mut self, ctx: &Context, as_new: bool) -> bool {
        if !self.ui.drawing_views.shows_a_master() {
            return false;
        }
        let changed =
            self.session.master_windows().find(|window| window.in_front && window.unsaved).map(|window| (title_as_read(&window), window.id));
        let Some((title, id)) = changed else { return !self.leave_the_master() };
        let master = self.session.master_window_name(&id).unwrap_or(title);
        self.saving.from_master.told = Some(Told { as_new, master, scope: ScopeHandle::capture() });
        ctx.request_repaint();
        true
    }

    /// The card: what the save leaves out, with OK alone, which Enter and Escape press too.
    pub(crate) fn leaves_out_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(told) = &self.saving.from_master.told else { return };
        // i18n: Said when a drawing is saved while the window in which one of its masters is edited has changes. A master is the pattern that shapes are made from. {name}: the master's name.
        let heading = filled(tl!("This save leaves out the changes to {name}, whose window is still open."), &[("name", &told.master)]);
        let card = Card {
            id: "card_save_leaves_out",
            heading: &heading,
            detail: tl!("Close that window and save again to keep them."),
            buttons: &[(tl!("OK"), "save_leaves_out.ok", true)],
            cancel: 0,
            enter: true,
        };
        if self.show_card(ctx, t, &card).is_none() {
            return;
        }
        let Some(told) = self.saving.from_master.told.take() else { return };
        told.scope.run_beneath(|| match (self.leave_the_master(), told.as_new) {
            (false, _) => {}
            (true, true) => self.save_as(ctx),
            (true, false) => self.save(ctx),
        });
    }

    /// The window of the drawing that was in front last comes to the front in place of the master's, which is remembered. → whether it is there; the status bar says why not.
    fn leave_the_master(&mut self) -> bool {
        let views = &self.ui.drawing_views;
        let (Some(drawing), Some(meanwhile)) = (self.drawings.front(), views.window_of(ViewDocument::Drawing)) else { return false };
        let master = views.active();
        if let Err(why) = self.bring_to_front(meanwhile) {
            self.set_notice(&why);
            return false;
        }
        self.saving.from_master.back = Some(Back { drawing, master, meanwhile });
        true
    }

    /// The window of the master comes back once nothing of the save is under way, asked or being chosen.
    pub(crate) fn come_back_to_the_master(&mut self, ctx: &Context) {
        if self.saving.from_master.back.is_none() {
            return;
        }
        let is_choosing = self.save_dialog_open() || self.name_card_open();
        if is_choosing || self.a_card_waits() || self.saving_now() || self.save_delivery_pending() || self.switch_verdict().is_err() {
            return;
        }
        let Some(back) = self.saving.from_master.back.take() else { return };
        if self.drawings.front() == Some(back.drawing) && self.ui.drawing_views.active() == back.meanwhile {
            if let Err(why) = self.bring_to_front(back.master) {
                self.set_notice(&why);
            }
            ctx.request_repaint();
        }
    }
}
