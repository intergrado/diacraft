//! The File Print view's document header/footer editor. Only OK sends a partial change.

use diacraft_engine::doc::print_header_footer::{MAX_FACE_CHARS, MAX_FONT_POINTS, MAX_MARGIN, MAX_SLOT_CHARS, PrintHeaderFooter, rgb_hex};
use egui::{Context, Id, Key, Modifiers, Rect, TextEdit, Ui};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

const KEYS: [[&str; 3]; 2] = [["header_left", "header_center", "header_right"], ["footer_left", "footer_center", "footer_right"]];
const FIELDS: [(&str, &str); 7] =
    [("Page number", "&p"), ("Total sheets", "&P"), ("Page name", "&n"), ("File name", "&f&e"), ("Date", "&d"), ("Long date", "&D"), ("Time", "&t")];

pub(crate) struct Dialog {
    generation: u64,
    original: PrintHeaderFooter,
    draft: PrintHeaderFooter,
    error: Option<String>,
}

impl Dialog {
    fn params(&self) -> Value {
        let mut out = Map::new();
        for ((keys, row), old) in KEYS.iter().zip(&self.draft.text).zip(&self.original.text) {
            for ((key, text), before) in keys.iter().zip(row).zip(old) {
                if text != before {
                    out.insert((*key).to_owned(), json!(text));
                }
            }
        }
        let a = &self.draft;
        let b = &self.original;
        for (name, value, old) in [("header_margin", a.margins[0], b.margins[0]), ("footer_margin", a.margins[1], b.margins[1])] {
            if value != old {
                out.insert(name.to_owned(), json!(value));
            }
        }
        if a.font_family != b.font_family {
            out.insert("font_family".to_owned(), json!(a.font_family));
        }
        if a.font_points != b.font_points {
            out.insert("font_points".to_owned(), json!(a.font_points));
        }
        if a.color != b.color {
            out.insert("color".to_owned(), json!(rgb_hex(a.color)));
        }
        if a.bold != b.bold {
            out.insert("bold".to_owned(), json!(a.bold));
        }
        if a.italic != b.italic {
            out.insert("italic".to_owned(), json!(a.italic));
        }
        Value::Object(out)
    }
}

impl DiacraftApp {
    pub(crate) fn open_print_header_footer(&mut self) {
        let Some(doc) = self.session().document() else { return };
        let settings = doc.print_header_footer();
        self.ui.print.header_footer = Some(Dialog { generation: self.ui.generation, draft: settings.clone(), original: settings, error: None });
    }

    pub(crate) fn print_header_footer_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.print.header_footer.take() else { return };
        if dialog.generation != self.ui.generation || self.session().document().is_none() {
            return;
        }
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let mut ok = false;
        let mut cancel = false;
        let modal = egui::Modal::new(Id::unique("print-header-footer")).show(ctx, |ui| {
            let available = ctx.content_rect().width();
            ui.set_width(450.0_f32.min((available - 36.0).max(190.0)));
            ui.heading(egui::RichText::new("Edit Header & Footer").font(theme::font(size::TAB)).color(t.text));
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 150.0).max(120.0)).show(ui, |ui| {
                for (i, ((which, names), row)) in ["Header", "Footer"].into_iter().zip(KEYS).zip(&mut dialog.draft.text).enumerate() {
                    ui.separator();
                    ui.label(egui::RichText::new(which).strong());
                    for ((key, position), text) in names.into_iter().zip(["Left", "Centre", "Right"]).zip(row) {
                        ui.push_id(key, |ui| slot(ui, position, key, text, &mut seen));
                    }
                    ui.horizontal(|ui| {
                        let description = ui.label(if i == 0 { "Top margin" } else { "Bottom margin" });
                        if let Some(value) = dialog.draft.margins.get_mut(i) {
                            let margin =
                                ui.add(egui::DragValue::new(value).speed(0.01).range(0.0..=MAX_MARGIN).suffix(" in")).labelled_by(description.id);
                            seen.push((format!("print.headerFooter.{}", if i == 0 { "header_margin" } else { "footer_margin" }), margin.rect, true));
                        }
                    });
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let caption = ui.label("Font");
                    let family = ui
                        .add(
                            TextEdit::singleline(&mut dialog.draft.font_family)
                                .char_limit(MAX_FACE_CHARS)
                                .desired_width(140.0)
                                .hint_text("Default font"),
                        )
                        .labelled_by(caption.id);
                    seen.push(("print.headerFooter.font_family".to_owned(), family.rect, true));
                    let points = ui
                        .add(egui::DragValue::new(&mut dialog.draft.font_points).range(1..=MAX_FONT_POINTS).suffix(" pt"))
                        .on_hover_text("Font size");
                    seen.push(("print.headerFooter.font_points".to_owned(), points.rect, true));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut dialog.draft.bold, "Bold");
                    ui.checkbox(&mut dialog.draft.italic, "Italic");
                    let label = ui.label("Text colour");
                    let rgb = dialog.draft.color;
                    let mut rgb = [rgb.r, rgb.g, rgb.b];
                    let colour = ui.color_edit_button_srgb(&mut rgb).labelled_by(label.id);
                    if colour.changed() {
                        let [r, g, b] = rgb;
                        dialog.draft.color.r = r;
                        dialog.draft.color.g = g;
                        dialog.draft.color.b = b;
                        dialog.draft.color.a = 255;
                    }
                    seen.push(("print.headerFooter.color".to_owned(), colour.rect, true));
                });
            });
            if let Some(error) = &dialog.error {
                ui.label(egui::RichText::new(error).color(t.text));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let accept = ui.button("OK");
                let close = ui.button("Cancel");
                seen.push(("print.headerFooter.ok".to_owned(), accept.rect, true));
                seen.push(("print.headerFooter.cancel".to_owned(), close.rect, true));
                ok = accept.clicked();
                cancel = close.clicked();
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(&name, rect, enabled);
        }
        if cancel || (!modal.any_popup_open && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))) {
            return;
        }
        if ok {
            match self.execute("file.set_print_header_footer", &dialog.params()) {
                Ok(_) => return,
                Err(error) => dialog.error = Some(diacraft_engine::shown(&error.to_string(), 300)),
            }
        }
        self.ui.print.header_footer = Some(dialog);
    }
}

fn slot(ui: &mut Ui, position: &str, key: &str, text: &mut String, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        let caption = ui.label(position);
        let width = (ui.available_width() - 104.0).clamp(90.0, 265.0);
        let edit = ui.add(TextEdit::singleline(text).char_limit(MAX_SLOT_CHARS).desired_width(width)).labelled_by(caption.id);
        seen.push((format!("print.headerFooter.{key}"), edit.rect, true));
        let menu = ui.menu_button("Insert Field", |ui| {
            let written = text.chars().count();
            for (name, code) in FIELDS {
                let button = ui.add_enabled(written + code.len() <= MAX_SLOT_CHARS, egui::Button::new(name));
                if button.clicked() {
                    text.push_str(code);
                    ui.close();
                }
            }
        });
        seen.push((format!("print.headerFooter.field.{key}"), menu.response.rect, true));
    });
}
