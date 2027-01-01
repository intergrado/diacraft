//! The card over a drawing that is being saved, "Saving *name*...": it comes when the save takes longer than a moment, and goes with it.
//!
//! It has no Cancel, as a file that is being written is not cut short. A shade under it takes the pointer from the drawing and its panes. **The title bar and the row of tabs stay free**: the window
//! can be moved, and another drawing can come to the front, which has no card.

use std::time::Duration;

use diacraft_i18n::{filled, tl};
use egui::{Align2, Area, Context, Id, Order, Rect, Sense, Vec2, vec2};
use serde_json::{Value, json};

use crate::app::{DiacraftApp, TOP_BAR_MARGIN, TOP_BAR_ROW_HEIGHT};
use crate::dialogs::ask::keep_centred;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::dialog_help;
use crate::window::widgets::modal_place::modal_area;

/// How long a save runs before its card is drawn, by the window's clock.
const CARD_AFTER: Duration = Duration::from_millis(500);

/// The seconds from which the card says how long the save has taken.
const SECONDS_FROM: u64 = 2;

impl DiacraftApp {
    /// Whether a save stands over the window: that of the drawing in front. A presentation of the drawing goes on.
    pub(crate) fn a_save_is_in_the_way(&self) -> bool {
        self.drawings.front().is_some_and(|id| self.is_saving(id)) && !self.presenting()
    }

    /// The name of the file and the time since the save of the drawing in front began, when one is under way.
    fn front_save(&self) -> Option<(&str, Duration)> {
        let front = self.drawings.front()?;
        let save = self.saving.saves.running.iter().find(|save| save.drawing == front)?;
        Some((&save.ask.name, self.clock.now().saturating_sub(save.started)))
    }

    /// Whether the card of the save is on the screen, or about to be drawn.
    pub fn saving_card_shows(&self) -> bool {
        self.saves_alone_in_the_way() && self.front_save().is_some_and(|(_, taken)| taken >= CARD_AFTER)
    }

    /// Whether a save stands over the window and nothing else does: a dialog that was open when a program's save began keeps its place over the drawing.
    pub(crate) fn saves_alone_in_the_way(&self) -> bool {
        self.a_save_is_in_the_way() && self.ui.splash.is_none() && !self.modal_besides_a_save()
    }

    /// The shade over the drawing in front while it is saved, and the card once that takes longer than a moment.
    pub(crate) fn saving_card(&mut self, ctx: &Context, t: Tokens) {
        if !self.saves_alone_in_the_way() {
            return;
        }
        let Some((name, taken)) = self.front_save().map(|(name, taken)| (name.to_owned(), taken)) else { return };
        let is_late = taken >= CARD_AFTER;
        for (at, rect) in self.shaded(ctx).into_iter().enumerate() {
            let id = Id::unique(("saving_shade", at));
            let sense = Sense::CLICK | Sense::DRAG;
            let area = Area::new(id).order(Order::Foreground).fixed_pos(rect.min).constrain(false).sense(sense).show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
                if is_late {
                    ui.painter().rect_filled(rect, 0.0, t.scrim);
                }
            });
            ctx.move_to_top(area.response.layer_id);
        }
        if !is_late {
            ctx.request_repaint_after(CARD_AFTER.saturating_sub(taken));
            return;
        }
        let words = words(&name, taken.as_secs());
        let width = (ctx.content_rect().width() - 80.0).clamp(160.0, 420.0);
        let card = modal_area(ctx, Id::unique("card_saving"), Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            DiacraftApp::card_frame(&t).show(ui, |ui| {
                ui.set_max_width(width);
                ui.horizontal_top(|ui| {
                    ui.add(egui::Spinner::new().color(t.accent));
                    let label = ui.add(egui::Label::new(egui::RichText::new(&words).font(theme::font(size::TAB)).color(t.text)).wrap());
                    label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
                    crate::window::widgets::dialog_label(ui, &words, label.id);
                });
                ui.add_space(8.0);
                dialog_help(ui, "card_saving", None);
            });
        });
        ctx.move_to_top(card.response.layer_id);
        keep_centred(ctx, card.response.rect);
    }

    /// The parts of the window that the shade covers: all of it but the title bar and, where it is drawn, the row of tabs.
    fn shaded(&self, ctx: &Context) -> Vec<Rect> {
        let window = ctx.content_rect();
        let title = TOP_BAR_ROW_HEIGHT + f32::from(TOP_BAR_MARGIN.top) + f32::from(TOP_BAR_MARGIN.bottom);
        let under = Rect::from_min_max(window.min + vec2(0.0, title), window.max);
        match self.drawings.row_rect().filter(|_| self.ui.backstage.is_none()) {
            Some(row) => around(under, row),
            None => vec![under],
        }
    }

    /// The saves under way as `ui.inspect` lists them: the number of each drawing and the whole seconds since its save began.
    pub(crate) fn saves_state(&self) -> Value {
        let now = self.clock.now();
        let of = |save: &super::SavingNow| json!({"drawing": save.drawing.0, "seconds": now.saturating_sub(save.started).as_secs()});
        Value::Array(self.saving.saves.running.iter().map(of).collect())
    }
}

/// What the card says of the save of the file `name` after `seconds`.
fn words(name: &str, seconds: u64) -> String {
    if seconds < SECONDS_FROM {
        // i18n: {name}: a file's name.
        return tl!("Saving {name}...").replace("{name}", name);
    }
    // i18n: {name}: a file's name; {n}: the seconds the save has taken so far. "s" stands for seconds.
    filled(tl!("Saving {name}... {n} s"), &[("n", &seconds.to_string()), ("name", name)])
}

/// The parts of `whole` around `hole`: over it, at its two sides and under it, but for those with nothing in them.
fn around(whole: Rect, hole: Rect) -> Vec<Rect> {
    let hole = hole.intersect(whole);
    if !hole.is_positive() {
        return vec![whole];
    }
    let beside = |x: egui::Rangef| Rect::from_x_y_ranges(x, hole.y_range());
    let parts = [
        Rect::from_min_max(whole.min, egui::pos2(whole.right(), hole.top())),
        beside(egui::Rangef::new(whole.left(), hole.left())),
        beside(egui::Rangef::new(hole.right(), whole.right())),
        Rect::from_min_max(egui::pos2(whole.left(), hole.bottom()), whole.max),
    ];
    parts.into_iter().filter(|part| part.is_positive()).collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/save/job/card/tests.rs"]
mod tests;
