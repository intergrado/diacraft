//! The Print view's Edit Header & Footer dialog: the drawing's six print texts, their margins, font and colour. Only OK sends a partial change.

use diacraft_engine::doc::print_header_footer::{MAX_FACE_CHARS, MAX_FONT_POINTS, MAX_MARGIN, MAX_SLOT_CHARS, PrintHeaderFooter, rgb_hex};
use diacraft_i18n::{n_, text, tl};
use egui::{Context, Id, Key, Modifiers, Rect, RichText, TextEdit, Ui};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::panes::measure::drag_value;
use crate::window::theme::{self, Tokens, size};

const KEYS: [[&str; 3]; 2] = [["header_left", "header_center", "header_right"], ["footer_left", "footer_center", "footer_right"]];

// i18n: The three places of a print header or footer, each above or below the page: left, centred and right.
const POSITIONS: [&str; 3] = [n_!("Left"), n_!("Center"), n_!("Right")];

/// The names of the fields of the menu Insert Field, and the codes a file keeps for them, in the same order.
const FIELD_NAMES: [&str; 7] =
    [n_!("Page number"), n_!("Total sheets"), n_!("Page name"), n_!("File name"), n_!("Date"), n_!("Long date"), n_!("Time")];
const FIELD_CODES: [&str; 7] = ["&p", "&P", "&n", "&f&e", "&d", "&D", "&t"];

pub(crate) struct Dialog {
    generation: u64,
    original: PrintHeaderFooter,
    draft: PrintHeaderFooter,
    error: Option<String>,
}

/// What the buttons and keys asked for in one frame.
#[derive(Default)]
struct Asked {
    ok: bool,
    cancel: bool,
}

/// The controls drawn this frame, for the window's element list: name, place and whether they take input.
type Seen = Vec<(String, Rect, bool)>;

impl Dialog {
    /// What OK sends: only the settings the person changed.
    fn params(&self) -> Value {
        let mut out = Map::new();
        for ((keys, row), old) in KEYS.iter().zip(&self.draft.text).zip(&self.original.text) {
            for ((key, text), before) in keys.iter().zip(row).zip(old) {
                if text != before {
                    out.insert((*key).to_owned(), json!(text));
                }
            }
        }
        let (a, b) = (&self.draft, &self.original);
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
    /// Opens the dialog on the drawing's settings (`window.headerFooter`).
    pub(crate) fn open_print_header_footer(&mut self) {
        let Some(doc) = self.session().document() else { return };
        let settings = doc.print_header_footer();
        self.ui.print.header_footer = Some(Dialog { generation: self.ui.generation, draft: settings.clone(), original: settings, error: None });
    }

    /// Closes the dialog and sends nothing (`window.headerFooter {close: true}`).
    pub(crate) fn close_print_header_footer(&mut self) {
        self.ui.print.header_footer = None;
    }

    pub(crate) fn print_header_footer_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.print.header_footer.take() else { return };
        if dialog.generation != self.ui.generation || self.session().document().is_none() {
            return;
        }
        let typing = ctx.text_edit_focused();
        let mut seen = Seen::new();
        let mut asked = Asked::default();
        let modal = crate::modal(ctx, Id::unique("print_header_footer_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            let available = crate::dialog_room(ctx).width();
            ui.set_width(450.0_f32.min((available - 36.0).max(190.0)));
            crate::window::widgets::dialog_title(ui, &t, tl!("Edit Header & Footer"));
            crate::card_scroll((ctx.content_rect().height() - 150.0).max(120.0)).show(ui, |ui| {
                texts_and_margins(ui, &mut dialog.draft, &mut seen);
                ui.separator();
                font_rows(ui, &mut dialog.draft, &mut seen);
            });
            if let Some(error) = &dialog.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            buttons(ui, &mut asked, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        // With the Insert Field menu or the colour picker open the keys are theirs.
        let own_keys = !modal.any_popup_open && !egui::Popup::is_any_open(ctx);
        if own_keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            asked.cancel = true;
        }
        if own_keys && !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            asked.ok = true;
        }
        if asked.cancel {
            return;
        }
        if asked.ok {
            match self.execute("file.set_print_header_footer", &dialog.params()) {
                Ok(_) => return,
                Err(error) => dialog.error = Some(diacraft_engine::shown(&refusal_words(&error), 300)),
            }
        }
        self.ui.print.header_footer = Some(dialog);
    }
}

/// The Header and Footer groups: three texts each, and the margin.
fn texts_and_margins(ui: &mut Ui, draft: &mut PrintHeaderFooter, seen: &mut Seen) {
    for (i, ((which, names), row)) in [n_!("Header"), n_!("Footer")].into_iter().zip(KEYS).zip(&mut draft.text).enumerate() {
        ui.separator();
        ui.label(RichText::new(text(which)).strong());
        for ((key, position), value) in names.into_iter().zip(POSITIONS).zip(row) {
            ui.push_id(key, |ui| slot(ui, position, key, value, seen));
        }
        ui.horizontal(|ui| {
            let (caption, key) = if i == 0 { (tl!("Top margin"), "header_margin") } else { (tl!("Bottom margin"), "footer_margin") };
            let description = ui.label(caption);
            if let Some(value) = draft.margins.get_mut(i) {
                let field = egui::DragValue::new(value).speed(0.01).range(0.0..=MAX_MARGIN).suffix(" in");
                let margin = ui.add(drag_value(field)).labelled_by(description.id);
                seen.push((format!("print.headerFooter.{key}"), margin.rect, true));
            }
        });
    }
}

/// The shared font, its size and style, and the text colour.
fn font_rows(ui: &mut Ui, draft: &mut PrintHeaderFooter, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        let caption = ui.label(tl!("Font"));
        let family = ui
            .add(TextEdit::singleline(&mut draft.font_family).char_limit(MAX_FACE_CHARS).desired_width(140.0).hint_text(tl!("Default font")))
            .labelled_by(caption.id);
        seen.push(("print.headerFooter.font_family".to_owned(), family.rect, true));
        let field = egui::DragValue::new(&mut draft.font_points).range(1..=MAX_FONT_POINTS).suffix(" pt");
        let points = ui.add(drag_value(field)).on_hover_text(tl!("Font size"));
        seen.push(("print.headerFooter.font_points".to_owned(), points.rect, true));
    });
    ui.horizontal_wrapped(|ui| {
        let bold = ui.checkbox(&mut draft.bold, tl!("Bold"));
        seen.push(("print.headerFooter.bold".to_owned(), bold.rect, true));
        let italic = ui.checkbox(&mut draft.italic, tl!("Italic"));
        seen.push(("print.headerFooter.italic".to_owned(), italic.rect, true));
        let label = ui.label(tl!("Text color"));
        let mut rgb = [draft.color.r, draft.color.g, draft.color.b];
        let colour = ui.color_edit_button_srgb(&mut rgb).labelled_by(label.id);
        if colour.changed() {
            let [r, g, b] = rgb;
            (draft.color.r, draft.color.g, draft.color.b, draft.color.a) = (r, g, b, 255);
        }
        seen.push(("print.headerFooter.color".to_owned(), colour.rect, true));
    });
}

/// Help, OK and Cancel.
fn buttons(ui: &mut Ui, asked: &mut Asked, seen: &mut Seen) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "print_header_footer", None);
        let accept = ui.button(tl!("OK"));
        let close = ui.button(tl!("Cancel"));
        seen.push(("print.headerFooter.ok".to_owned(), accept.rect, true));
        seen.push(("print.headerFooter.cancel".to_owned(), close.rect, true));
        asked.ok |= accept.clicked();
        asked.cancel |= close.clicked();
    });
}

/// One position: its caption, its text and the Insert Field menu that adds a field code at the end.
fn slot(ui: &mut Ui, position: &str, key: &str, value: &mut String, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        let caption = ui.label(text(position));
        let width = (ui.available_width() - 104.0).clamp(90.0, 265.0);
        let edit = ui.add(TextEdit::singleline(value).char_limit(MAX_SLOT_CHARS).desired_width(width)).labelled_by(caption.id);
        seen.push((format!("print.headerFooter.{key}"), edit.rect, true));
        let menu = ui.menu_button(tl!("Insert Field"), |ui| {
            let written = value.chars().count();
            for (name, code) in FIELD_NAMES.into_iter().zip(FIELD_CODES) {
                let button = ui.add_enabled(written + code.len() <= MAX_SLOT_CHARS, egui::Button::new(text(name)));
                if button.clicked() {
                    value.push_str(code);
                    ui.close();
                }
            }
        });
        seen.push((format!("print.headerFooter.field.{key}"), menu.response.rect, true));
    });
}
