//! The list of what the check found in the Simulation pane.

use diacraft_i18n::{reason, tl, tn};
use egui::{Color32, Label, RichText, Sense, Ui, pos2, vec2};
use serde_json::json;

use super::checked::{Checked, Found, MOST_ROWS};
use super::signs;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// What stands left of a row's words: the sign and the room round it.
const SIGN_W: f32 = 28.0;
/// The room over and under a row's words.
const PAD: f32 = 5.0;

impl DiacraftApp {
    /// The things found, what stops a run first. A click or Enter on one shows its page and selects its shape.
    pub(super) fn simulation_findings(&mut self, ui: &mut Ui, t: &Tokens, checked: &Checked) {
        // i18n: The heading of the list of what a check of a process found.
        widgets::dim_heading(ui, t, tl!("Findings"));
        if let Some(error) = &checked.error {
            line(ui, error, t.notice_text);
            return;
        }
        if checked.found.is_empty() {
            // i18n: A check of a process found nothing that keeps it from running and no value that is missing.
            line(ui, tl!("Nothing is missing for this level."), t.text_dim);
            return;
        }
        let mut chosen = None;
        for (at, found) in checked.found.iter().take(MOST_ROWS).enumerate() {
            if self.finding_row(ui, t, at, found) {
                chosen = found.shape;
            }
        }
        let more = u64::try_from(checked.found.len().saturating_sub(MOST_ROWS)).unwrap_or(u64::MAX);
        if more > 0 {
            // i18n: Under a list that shows the first 300 things that a check of a process found.
            line(ui, &tn!(more, "And {n} more.", "And {n} more."), t.text_dim);
        }
        if let Some((page, id)) = chosen {
            self.show_the_shape(page, id);
        }
    }

    /// One thing found: its sign, the word for its weight and what is wrong. → whether it was chosen. A thing about no shape has nothing to show and is no button.
    fn finding_row(&mut self, ui: &mut Ui, t: &Tokens, at: usize, found: &Found) -> bool {
        let is_button = found.shape.is_some();
        let words = format!("{}: {}", signs::word(found.weight), reason(&found.words));
        let width = ui.available_width();
        let galley = ui.painter().layout(words.clone(), theme::font(size::LABEL), label_colour(t, true), (width - SIGN_W - PAD).max(1.0));
        let height = galley.size().y.max(signs::SIDE) + PAD * 2.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), if is_button { Sense::click() } else { Sense::hover() });
        if is_button {
            widgets::name_button(&response, true, &words);
            paint_button_bg(ui, rect, &response, true, self.shows_the_shape(found), t, 3);
        } else {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
        }
        signs::paint(ui.painter(), t, pos2(rect.left() + SIGN_W * 0.5, rect.top() + PAD + signs::SIDE * 0.5), found.weight);
        ui.painter().galley(pos2(rect.left() + SIGN_W, rect.top() + PAD), galley, label_colour(t, true));
        self.note(format!("simulation.finding.{at}"), rect, is_button);
        let clicked = response.clicked();
        if clicked {
            response.request_focus();
        }
        clicked
    }

    /// Whether the shape of `found` is the one selected on the page on view.
    fn shows_the_shape(&self, found: &Found) -> bool {
        found.shape.is_some_and(|(page, id)| self.ui.edit.selection_page() == Some(page) && self.ui.edit.selection() == [id])
    }

    /// Shows the page and selects the shape, moved into view where it is not.
    pub(super) fn show_the_shape(&mut self, page: u32, id: u32) {
        if self.current_page() != Some(page) {
            self.execute_or_say("page.select", &json!({"id": page}));
        }
        self.select(&[id]);
        self.reveal_selection_clear_of(None);
    }
}

/// A line of the pane in the colour `ink`.
pub(super) fn line(ui: &mut Ui, words: &str, ink: Color32) {
    ui.add(Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(ink)).wrap());
}
