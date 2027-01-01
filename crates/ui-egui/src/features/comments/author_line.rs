//! "Commenting as", at the foot of the Comments pane: the name and initials new comments are given.

use diacraft_i18n::{filled, tc, tl};
use egui::{RichText, TextEdit, Ui};
use serde_json::json;

use super::text_button;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// "Commenting as": the name and initials new comments are given, and the way to change them (`comment.author`).
    pub(super) fn author_line(&mut self, ui: &mut Ui, t: &Tokens) {
        let current = self.session.comment_author();
        if let Some((mut name, mut initials)) = self.ui.comments.author.take() {
            ui.label(RichText::new(tl!("Commenting as")).font(theme::font(size::LABEL)).color(t.text_dim));
            let name_box = ui.add(
                TextEdit::singleline(&mut name).desired_width(f32::INFINITY).char_limit(255).font(theme::font(size::LABEL)).hint_text(tl!("Name")),
            );
            name_box.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Author name")));
            let initials_box = ui
                .add(TextEdit::singleline(&mut initials).desired_width(80.0).char_limit(8).font(theme::font(size::LABEL)).hint_text(tl!("Initials")));
            initials_box.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Author initials")));
            let (mut ok, mut cancel) = (false, false);
            ui.horizontal(|ui| {
                let s = text_button(ui, t, tl!("OK"), !name.trim().is_empty());
                ok = s.clicked();
                let c = text_button(ui, t, tl!("Cancel"), true);
                cancel = c.clicked();
            });
            if ok {
                let mut params = json!({ "name": name });
                if let (false, Some(map)) = (initials.trim().is_empty(), params.as_object_mut()) {
                    map.insert("initials".to_owned(), json!(initials));
                }
                if let Err(e) = self.execute("comment.author", &params) {
                    self.say_failure(&e);
                    self.ui.comments.author = Some((name, initials));
                }
            } else if !cancel {
                self.ui.comments.author = Some((name, initials));
            }
            return;
        }
        ui.horizontal(|ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(filled(tl!("Commenting as {name} ({initials})"), &[("name", &current.0), ("initials", &current.1)]))
                        .font(theme::font(size::LABEL))
                        .color(t.text_dim),
                )
                .truncate(),
            );
            let b = text_button(ui, t, tc!("comments.pane", "Change"), true);
            self.note("comments.author", b.rect, true);
            if b.clicked() {
                self.ui.comments.author = Some(current.clone());
            }
        });
    }
}
