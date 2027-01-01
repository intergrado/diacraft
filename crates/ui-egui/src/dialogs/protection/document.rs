//! Protect Document: the five boxes of the drawing's protection. OK sends one `document.protect` with the boxes that changed.

use diacraft_engine::draw::protect::document_protection::DocumentProtection;
use diacraft_i18n::{context_text, nc_, reason, tl};
use egui::{Context, Id, RichText, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};

/// The boxes in the dialog's order: the word `document.protect` takes and the caption. The words of the dialog are here.
const BOXES: [(&str, &str); 5] = [
    ("styles", nc_!("dialog.protectdocument", "Styles")),
    ("backgrounds", nc_!("dialog.protectdocument", "Backgrounds")),
    ("shapes", nc_!("dialog.protectdocument", "Shapes")),
    ("masters", nc_!("dialog.protectdocument", "Master shapes")),
    ("preview", nc_!("dialog.protectdocument", "Preview")),
];

/// The Protect Document dialog while it is open.
pub(crate) struct ProtectDocument {
    start: [bool; 5],
    boxes: [bool; 5],
    error: Option<String>,
}

impl DiacraftApp {
    /// What the dialog shows, for the window state and tests: `null` when it is closed.
    pub(crate) fn protect_document_state(&self) -> Value {
        let Some(d) = &self.ui.protect_document else { return Value::Null };
        Value::Object(BOXES.iter().zip(d.boxes).map(|((word, _), on)| ((*word).to_owned(), json!(on))).collect())
    }

    /// Why the drawing's masters cannot be changed now: Protect Document's Master shapes box.
    pub(crate) fn masters_verdict(&self) -> Result<(), String> {
        if self.session.document().is_some_and(|doc| DocumentProtection::of(doc).masters) {
            return Err(
                "Protect Document protects the master shapes. Turn off Master shapes in Protect Document, on the drawing's row of Drawing Explorer."
                    .to_owned(),
            );
        }
        Ok(())
    }

    /// Opens the dialog on what the drawing holds. An open dialog stays as it is.
    pub(crate) fn open_protect_document(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.protect_document.is_some() {
            return Ok(());
        }
        let held = self.execute("document.protection", &json!({}))?;
        let boxes = BOXES.map(|(word, _)| held.get(word).and_then(Value::as_bool).unwrap_or(false));
        self.ui.protect_document = Some(ProtectDocument { start: boxes, boxes, error: None });
        Ok(())
    }

    pub(crate) fn close_protect_document(&mut self) {
        self.ui.protect_document = None;
    }

    /// OK: one `document.protect` with the boxes that changed, and the dialog closes; nothing changed, nothing is sent. A failure stays in the dialog.
    fn apply_protect_document(&mut self) {
        let Some(dialog) = &self.ui.protect_document else { return };
        let changed: Map<String, Value> = BOXES
            .iter()
            .zip(dialog.boxes.iter().zip(dialog.start))
            .filter(|(_, (now, was))| **now != *was)
            .map(|((word, _), (now, _))| ((*word).to_owned(), json!(now)))
            .collect();
        if changed.is_empty() {
            self.close_protect_document();
            return;
        }
        match self.execute("document.protect", &Value::Object(changed)) {
            Ok(_) => self.close_protect_document(),
            Err(e) => {
                if let Some(d) = self.ui.protect_document.as_mut() {
                    d.error = Some(refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn protect_document_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.protect_document.take() else { return };
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(240.0, 360.0);
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        let mut ok = crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        let mut cancel = false;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("protect_document")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Protect Document"));
            ui.add_space(8.0);
            ui.label(RichText::new(tl!("Protect")).font(theme::font(size::LABEL)).color(t.text_dim));
            for ((word, caption), on) in BOXES.iter().zip(dialog.boxes.iter_mut()) {
                let label = context_text("dialog.protectdocument", caption);
                let r = ui.checkbox(on, RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                seen.push((format!("protectdocument.box.{word}"), r.rect, true));
            }
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(reason(error)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "protect_document", None);
                for (label, key, primary) in [(tl!("OK"), "protectdocument.ok", true), (tl!("Cancel"), "protectdocument.cancel", false)] {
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
        self.ui.protect_document = Some(dialog);
        if cancel {
            self.close_protect_document();
        } else if ok {
            self.apply_protect_document();
        }
    }
}
