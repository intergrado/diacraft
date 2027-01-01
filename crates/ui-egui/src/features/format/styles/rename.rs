//! The Rename Style dialog over Define Styles: OK sends `style.rename`.

use diacraft_engine::undo_label;
use diacraft_i18n::{reason, tl};
use egui::{Context, Id, RichText, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};

/// The Rename Style dialog while it is open.
pub(crate) struct Rename {
    id: u32,
    name: String,
    error: Option<String>,
}

impl DiacraftApp {
    pub(super) fn start_rename_style(&mut self) {
        let Some(d) = self.ui.define_styles.as_mut() else { return };
        let Some((id, name)) = d.chosen().filter(|s| !s.built_in).map(|s| (s.id, s.name.clone())) else { return };
        d.rename = Some(Rename { id, name, error: None });
    }

    pub(super) fn rename_style_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut rename) = self.ui.define_styles.as_mut().and_then(|d| d.rename.take()) else { return };
        let mut ok = crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        let mut cancel = false;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("rename_style")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(260.0);
            crate::window::widgets::dialog_title(ui, &t, tl!("Rename Style"));
            ui.add_space(8.0);
            ui.label(RichText::new(tl!("Name")).font(theme::font(size::LABEL)).color(t.text));
            let r = ui.add(egui::TextEdit::singleline(&mut rename.name).desired_width(240.0).char_limit(255).font(theme::font(size::LABEL)));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
            seen.push(("renamestyle.name".to_owned(), r.rect, true));
            if let Some(error) = &rename.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(reason(error)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "rename_style", None);
                for (label, key, primary) in [(tl!("OK"), "renamestyle.ok", true), (tl!("Cancel"), "renamestyle.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if primary { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
        if cancel {
            return;
        }
        if ok {
            // Renaming is a step of Define Styles, like the dialog's other changes.
            let steps = json!([{"command": "style.rename", "params": {"id": rename.id, "name": rename.name}}]);
            match self.execute("command.batch", &json!({"commands": steps, "label": undo_label::DEFINE_STYLES})) {
                Ok(_) => {
                    self.refresh_styles();
                    if let Some(d) = self.ui.define_styles.as_mut() {
                        d.name = rename.name.trim().to_owned();
                    }
                    return;
                }
                Err(e) => rename.error = Some(refusal_words(&e)),
            }
        }
        if let Some(d) = self.ui.define_styles.as_mut() {
            d.rename = Some(rename);
        }
    }
}
