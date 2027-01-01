//! What the gallery says where it has no tile to show: that a stencil's file is on its way or could not be had, and the words of an empty gallery.

use diacraft_engine::stencil::store::LoadState;
use diacraft_i18n::{reason, tl};
use egui::{Role, Sense, Ui, WidgetInfo, vec2};
use serde_json::json;

use super::{PAD, Part};
use crate::app::DiacraftApp;
use crate::stencils::{Kind, StencilInfo};
use crate::window::theme::{self, Tokens};

impl DiacraftApp {
    /// What the gallery says of a stencil whose file is on its way, or could not be had: **Loading…** where its tiles will be; or the failure in one sentence, with **Try Again**,
    /// which asks for the file once more, and **Close**, which takes the stencil away.
    pub(super) fn waiting_gallery(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo, file: &LoadState) {
        ui.add_space(PAD);
        match file {
            LoadState::Failed(failure) => {
                gallery_message(ui, width, &reason(&failure.to_string()), t);
                self.note("shapes.failed", ui.min_rect(), true);
                ui.add_space(8.0);
                self.retry_or_close(ui, width, stencil);
            }
            _ => {
                gallery_message(ui, width, tl!("Loading…"), t);
                self.note("shapes.loading", ui.min_rect(), true);
            }
        }
    }

    /// **Try Again** and **Close** side by side, and one under the other where a gallery `width` wide has no room for both.
    fn retry_or_close(&mut self, ui: &mut Ui, width: f32, stencil: &StencilInfo) {
        let beside = PAD + button_width(ui, tl!("Try Again")) + ui.spacing().item_spacing.x + button_width(ui, tl!("Close")) <= width;
        ui.horizontal(|ui| {
            ui.add_space(PAD);
            if beside {
                self.retry_and_close(ui, stencil);
            } else {
                ui.vertical(|ui| self.retry_and_close(ui, stencil));
            }
        });
    }

    /// **Try Again**: what `id` names is asked for once more, a stencil's file or the list of the stencils' shapes.
    fn try_again_button(&mut self, ui: &mut Ui, id: &str) {
        let words = tl!("Try Again");
        let again = ui.button(words);
        again.widget_info(|| WidgetInfo::labeled(Role::Button, true, words));
        self.note("shapes.tryAgain", again.rect, true);
        self.pane_focusable(ui, &again, Part::TryAgain(id.to_owned()));
        if again.clicked() {
            self.execute_or_say("shapes.retryStencil", &json!({ "id": id }));
            ui.ctx().request_repaint();
        }
    }

    /// [`DiacraftApp::try_again_button`] under the words of the gallery.
    pub(super) fn try_again(&mut self, ui: &mut Ui, id: &str) {
        ui.horizontal(|ui| {
            ui.add_space(PAD);
            self.try_again_button(ui, id);
        });
    }

    fn retry_and_close(&mut self, ui: &mut Ui, stencil: &StencilInfo) {
        self.try_again_button(ui, &stencil.id);
        let close = ui.button(tl!("Close"));
        // The accessible name says which stencil, as the title bar's own Close is told apart from it.
        close.widget_info(|| WidgetInfo::labeled(Role::Button, true, tl!("Close {name}").replace("{name}", &stencil.name)));
        self.note("shapes.failedClose", close.rect, true);
        self.pane_focusable(ui, &close, Part::Close(stencil.id.clone()));
        if close.clicked() {
            self.execute_or_say("shapes.closeStencil", &json!({ "id": stencil.id }));
        }
    }

    /// What the gallery says when it has no tile to show.
    pub(super) fn empty_gallery(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo, notes: &[String]) {
        let message = match (stencil.kind, stencil.masters.is_empty()) {
            (Kind::Search, _) => tl!("No matches"),
            (Kind::Quick, true) => tl!("No Quick Shapes yet"),
            (_, true) => tl!("This stencil has no shapes."),
            (..) => tl!("No matching shapes"),
        };
        gallery_message(ui, width, message, t);
        self.note("shapes.empty", ui.min_rect(), false);
        let advice = match (stencil.kind, stencil.masters.is_empty()) {
            (Kind::Search, _) => Some(tl!("Try fewer words, or the other spelling of one.")),
            (Kind::Quick, true) => Some(tl!("Add a shape with its right-click menu.")),
            (_, false) => Some(tl!("Try another name in this stencil.")),
            _ => None,
        };
        for words in advice.into_iter().chain(notes.iter().map(String::as_str)) {
            ui.add_space(6.0);
            gallery_message(ui, width, words, t);
        }
        match (stencil.kind, stencil.masters.is_empty()) {
            (Kind::Quick, true) => self.illustration(ui, crate::Asset::EmptyQuickShapes, 96.0, t),
            (Kind::Search, _) | (_, false) => self.illustration(ui, crate::Asset::EmptySearch, 96.0, t),
            _ => {}
        }
    }
}

/// The words of the gallery, wrapped to a gallery `width` wide.
pub(super) fn gallery_message(ui: &mut Ui, width: f32, message: &str, t: &Tokens) {
    let galley = ui.painter().layout(message.to_owned(), theme::font(12.0), t.text_dim, (width - PAD * 2.0).max(1.0));
    let (r, response) = ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, message));
    ui.painter().galley(r.min + vec2(PAD, 0.0), galley, t.text_dim);
}

/// The width a button with `words` takes on one line.
fn button_width(ui: &Ui, words: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    ui.painter().layout_no_wrap(words.to_owned(), font, ui.visuals().text_color()).size().x + 2.0 * ui.spacing().button_padding.x
}
