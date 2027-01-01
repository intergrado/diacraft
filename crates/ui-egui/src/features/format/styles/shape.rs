//! The Style Shape dialog over Define Styles: the line and fill of a style, typed as the Format Shape pane types them. OK sends one `style.set` with what changed.

mod fields;

use diacraft_engine::doc::Document;
use diacraft_i18n::{context_text, reason, tc, tl};
use diacraft_units::Unit;
use egui::{Context, Id, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use self::fields::Fields;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::panes::format_fx::words::PATTERNS;
use crate::panes::measure::{parse_length, read_number};
use crate::ribbon::spec::{self, DASH_ITEMS};
use crate::window::theme::{self, Tokens, size};

/// The Style Shape dialog while it is open.
pub(crate) struct StyleShape {
    id: u32,
    start: Fields,
    draft: Fields,
    error: Option<String>,
}

/// What was drawn: the names, places and states of the controls, for the tests.
type Seen = Vec<(String, egui::Rect, bool)>;

impl StyleShape {
    /// The dialog on the style `id`, its rows holding what the style's line and fill are.
    pub(super) fn of(doc: &Document, id: u32) -> StyleShape {
        let start = Fields::of(doc, id);
        StyleShape { id, draft: start.clone(), start, error: None }
    }

    /// The `shape_format` keys of the rows that changed, or why a typed value cannot be read.
    fn params(&self) -> Result<Map<String, Value>, String> {
        let (now, was) = (&self.draft, &self.start);
        let mut p = Map::new();
        if now.line_color != was.line_color {
            p.insert("line".to_owned(), json!(now.line_color.trim()));
        }
        if now.weight != was.weight {
            let inches = parse_length(&now.weight, Unit::Point)?;
            p.insert("weight".to_owned(), json!((Unit::Point.from_internal(inches) * 1000.0).round() / 1000.0));
        }
        if now.line_pattern != was.line_pattern {
            p.insert("pattern".to_owned(), json!(now.line_pattern));
        }
        if now.line_transparency != was.line_transparency {
            p.insert("line_transparency".to_owned(), json!(percent(&now.line_transparency)?));
        }
        if now.fill_color != was.fill_color {
            p.insert("fill".to_owned(), json!(now.fill_color.trim()));
        }
        if now.fill_pattern != was.fill_pattern {
            match now.fill_pattern {
                // No fill is the colour none, which `shape.format` writes as pattern 0.
                Some(0) => p.insert("fill".to_owned(), json!("none")),
                other => p.insert("fill_pattern".to_owned(), json!(other)),
            };
        }
        if now.fill_transparency != was.fill_transparency {
            p.insert("fill_transparency".to_owned(), json!(percent(&now.fill_transparency)?));
        }
        Ok(p)
    }
}

impl DiacraftApp {
    pub(super) fn style_shape_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.define_styles.as_mut().and_then(|d| d.shape.take()) else { return };
        let mut ok = crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        let mut cancel = false;
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("style_shape")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(300.0);
            crate::window::widgets::dialog_title(ui, &t, tl!("Style Shape"));
            ui.add_space(8.0);
            line_rows(ui, &t, &mut dialog.draft, &mut seen);
            ui.add_space(6.0);
            fill_rows(ui, &t, &mut dialog.draft, &mut seen);
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(reason(error)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "style_shape", None);
                for (label, key, primary) in [(tl!("OK"), "styleshape.ok", true), (tl!("Cancel"), "styleshape.cancel", false)] {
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
            match self.send_style_shape(&dialog) {
                Ok(()) => return,
                Err(words) => dialog.error = Some(words),
            }
        }
        if let Some(d) = self.ui.define_styles.as_mut() {
            d.shape = Some(dialog);
        }
    }

    fn send_style_shape(&mut self, dialog: &StyleShape) -> Result<(), String> {
        let format = dialog.params()?;
        if format.is_empty() {
            return Ok(());
        }
        self.execute("style.set", &json!({"id": dialog.id, "shape_format": format})).map(|_| ()).map_err(|e| refusal_words(&e))
    }
}

/// A transparency typed as a number of percent.
fn percent(text: &str) -> Result<f64, String> {
    read_number(text.trim().trim_end_matches('%')).ok_or_else(|| "Transparency is a number from 0 to 100 percent.".to_owned())
}

/// A row of a caption and a box that takes what is typed.
fn typed(ui: &mut Ui, t: &Tokens, label: &str, name: &str, value: &mut String, seen: &mut Seen) {
    ui.horizontal(|ui| {
        caption(ui, t, label);
        let r = ui.add(egui::TextEdit::singleline(value).desired_width(150.0).char_limit(64).font(theme::font(size::LABEL)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
        seen.push((name.to_owned(), r.rect, true));
    });
}

fn caption(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add_sized(vec2(100.0, 22.0), egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)));
}

/// A row of a caption and a list of numbered patterns.
fn listed(ui: &mut Ui, t: &Tokens, label: &str, name: &str, value: &mut Option<u8>, rows: &[(u8, &str)], seen: &mut Seen) {
    ui.horizontal(|ui| {
        caption(ui, t, label);
        let shown = rows.iter().find(|(n, _)| Some(*n) == *value).map_or("", |(_, words)| words);
        let combo = egui::ComboBox::from_id_salt(name).width(150.0).selected_text(shown).show_ui(ui, |ui| {
            for (n, words) in rows {
                let r = ui.add(egui::Button::selectable(*value == Some(*n), RichText::new(*words).font(theme::font(size::LABEL))));
                seen.push((format!("{name}.item.{n}"), r.rect, true));
                if r.clicked() {
                    *value = Some(*n);
                }
            }
        });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label));
        seen.push((name.to_owned(), combo.response.rect, true));
    });
}

fn line_rows(ui: &mut Ui, t: &Tokens, draft: &mut Fields, seen: &mut Seen) {
    ui.label(RichText::new(tc!("ribbon", "Line")).font(theme::font(size::LABEL)).color(t.text_dim));
    typed(ui, t, tl!("Color"), "styleshape.line.color", &mut draft.line_color, seen);
    typed(ui, t, tc!("ribbon", "Width"), "styleshape.line.weight", &mut draft.weight, seen);
    let mut dashes: Vec<(u8, &str)> = vec![(0, tl!("No line"))];
    dashes.extend(DASH_ITEMS.iter().filter_map(|item| match item.sample {
        spec::Sample::Dash(n) => Some((n, item.caption())),
        _ => None,
    }));
    listed(ui, t, tl!("Dash type"), "styleshape.line.pattern", &mut draft.line_pattern, &dashes, seen);
    typed(ui, t, tl!("Transparency"), "styleshape.line.transparency", &mut draft.line_transparency, seen);
}

fn fill_rows(ui: &mut Ui, t: &Tokens, draft: &mut Fields, seen: &mut Seen) {
    ui.label(RichText::new(tc!("ribbon", "Fill")).font(theme::font(size::LABEL)).color(t.text_dim));
    typed(ui, t, tl!("Color"), "styleshape.fill.color", &mut draft.fill_color, seen);
    let mut patterns: Vec<(u8, &str)> = vec![(0, tl!("No fill")), (1, tl!("Solid fill"))];
    patterns.extend(PATTERNS.iter().map(|(n, words)| (*n, context_text("ribbon", words))));
    listed(ui, t, tl!("Pattern"), "styleshape.fill.pattern", &mut draft.fill_pattern, &patterns, seen);
    typed(ui, t, tl!("Transparency"), "styleshape.fill.transparency", &mut draft.fill_transparency, seen);
}
