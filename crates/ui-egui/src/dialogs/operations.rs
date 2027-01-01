//! The Offset and Fit Curve dialogs (`shape-operations.md`): the two shape operations that take a number, asked for in the page's
//! measurement unit.
//!
//! R40 gives Offset's one distance, which opens with the last one used (0 until then), selected, and R43 Fit Curve's tolerance and its three flags.
//! No public source describes Fit Curve's dialog, so its captions, order and default tolerance are ours. Nothing is sent until OK,
//! which reads the typed length in the page's unit (`measure::parse_length`) and carries it through the page's drawing scale, as Size &
//! Position's fields do, into the cells' own units; then it runs the window's `operations.offset {distance}` or `operations.fitCurve
//! {tolerance, flags}` on the shapes selected. A refusal stays in the dialog in the engine's words, and the dialog stays open; Cancel and
//! Escape change nothing, and Enter is OK while no box has the keyboard. `docs/commands/window.md` gives the commands.

use diacraft_i18n::tl;
use diacraft_units::Unit;
use egui::text::CCursorRange;
use egui::{Context, Id, RichText, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageSettings;
use crate::commands::refusal::refusal_words;
use crate::panes::measure::{length_text, parse_length};
use crate::window::theme::{self, Tokens, size};

/// The most characters a number box takes: a length with its unit, and no more than the text of one the window could use.
const FIELD_CHARS: usize = 40;

/// The tolerance a Fit Curve starts with (ours): a hundredth of an inch, a quarter of a millimetre on a metric page.
const DEFAULT_TOLERANCE_INCHES: f64 = 0.01;
const DEFAULT_TOLERANCE_MM: f64 = 0.25;

/// The Offset dialog while it is open.
pub(crate) struct OffsetDialog {
    /// What the box holds.
    text: String,
    /// The page's settings the box is read with, taken when the dialog opened.
    settings: PageSettings,
    error: Option<String>,
    /// Whether the box is yet to take the keyboard with its number selected.
    fresh: bool,
}

/// The Fit Curve dialog while it is open.
pub struct FitCurveDialog {
    text: String,
    settings: PageSettings,
    /// `visSplinePeriodic`, `visSplineDoCircles` and `visSplineAbrupt`.
    periodic: bool,
    circles: bool,
    abrupt: bool,
    error: Option<String>,
}

impl FitCurveDialog {
    /// The flags the boxes say: a sum of 1, 2 and 4.
    fn flags(&self) -> u32 {
        u32::from(self.periodic) + 2 * u32::from(self.circles) + 4 * u32::from(self.abrupt)
    }
}

impl DiacraftApp {
    /// The settings of the page the shapes selected are on (the page's own defaults when there is none).
    fn selection_page_settings(&self) -> PageSettings {
        let page = self.ui.edit.selection_page().or(self.ui.page);
        page.and_then(|page| self.page_settings_now(page)).unwrap_or_default()
    }

    /// The distance the Offset dialog is showing (`None`: it is closed). For the window state, tests and agents.
    pub(crate) fn offset_dialog_text(&self) -> Option<&str> {
        self.ui.offset_dialog.as_ref().map(|d| d.text.as_str())
    }

    /// The tolerance and the flags the Fit Curve dialog is showing (`None`: it is closed).
    pub(crate) fn fit_curve_dialog_state(&self) -> Option<(&str, u32)> {
        self.ui.fit_dialog.as_ref().map(|d| (d.text.as_str(), d.flags()))
    }

    /// Opens the Offset dialog with the last distance used in the box, 0 until one was, to be typed over; one that is open stays as it is.
    pub(crate) fn open_offset_dialog(&mut self) {
        if self.ui.offset_dialog.is_none() {
            let settings = self.selection_page_settings();
            let text = shown(self.ui.offset_last, settings.ruler_unit);
            self.ui.offset_dialog = Some(OffsetDialog { text, settings, error: None, fresh: true });
        }
    }

    pub(crate) fn close_offset_dialog(&mut self) {
        self.ui.offset_dialog = None;
    }

    /// Opens the Fit Curve dialog with the default tolerance and no flag; one that is open stays as it is.
    pub(crate) fn open_fit_curve_dialog(&mut self) {
        if self.ui.fit_dialog.is_none() {
            let settings = self.selection_page_settings();
            let inches = if is_metric(settings.ruler_unit) { DEFAULT_TOLERANCE_MM / 25.4 } else { DEFAULT_TOLERANCE_INCHES };
            self.ui.fit_dialog = Some(FitCurveDialog {
                text: shown(inches, settings.ruler_unit),
                settings,
                periodic: false,
                circles: false,
                abrupt: false,
                error: None,
            });
        }
    }

    pub(crate) fn close_fit_curve_dialog(&mut self) {
        self.ui.fit_dialog = None;
    }

    /// OK of the Offset dialog: the window's `operations.offset` with the distance in the cells' own units. A refusal is shown in the dialog, which stays open.
    fn apply_offset_dialog(&mut self) {
        let Some((text, settings)) = self.ui.offset_dialog.as_ref().map(|d| (d.text.clone(), d.settings)) else { return };
        let result = cells_of(&text, &settings).and_then(|distance| {
            self.execute("operations.offset", &json!({ "distance": distance })).map(|_| distance).map_err(|e| refusal_words(&e))
        });
        match result {
            Ok(distance) => {
                // The length that made the copies, not the cells it came to on a scaled page.
                self.ui.offset_last = distance / settings.drawing_scale;
                self.close_offset_dialog();
            }
            Err(words) => {
                if let Some(dialog) = self.ui.offset_dialog.as_mut() {
                    dialog.error = Some(words);
                }
            }
        }
    }

    /// OK of the Fit Curve dialog: the window's `operations.fitCurve` with the tolerance in the cells' own units and the flags the boxes say.
    fn apply_fit_curve_dialog(&mut self) {
        let Some((text, settings, flags)) = self.ui.fit_dialog.as_ref().map(|d| (d.text.clone(), d.settings, d.flags())) else { return };
        let result = cells_of(&text, &settings).and_then(|tolerance| {
            self.execute("operations.fitCurve", &json!({ "tolerance": tolerance, "flags": flags })).map(|_| ()).map_err(|e| refusal_words(&e))
        });
        match result {
            Ok(()) => self.close_fit_curve_dialog(),
            Err(words) => {
                if let Some(dialog) = self.ui.fit_dialog.as_mut() {
                    dialog.error = Some(words);
                }
            }
        }
    }

    /// The Offset dialog over the window: a number box with the page's unit, OK and Cancel.
    pub(crate) fn offset_dialog(&mut self, ctx: &Context, t: Tokens) {
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(240.0, 340.0);
        let typing = ctx.text_edit_focused();
        let Some(mut dialog) = self.ui.offset_dialog.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("offset_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Offset"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tl!("Distance:")).font(theme::font(size::LABEL)).color(t.text));
                let edit = distance_box(ui, &mut dialog);
                edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "offset.distance"));
                seen.push(("offset.distance".to_owned(), edit.rect, true));
                if edit.changed() {
                    dialog.error = None;
                }
            });
            ui.add_space(6.0);
            buttons_and_error(ui, &t, ("offset", "offset"), dialog.error.as_deref(), &mut seen, &mut ok, &mut cancel);
        });
        self.finish_dialog(ctx, modal.response.rect, seen, typing, &mut ok, &mut cancel);
        self.ui.offset_dialog = Some(dialog);
        if cancel {
            self.close_offset_dialog();
        } else if ok {
            self.apply_offset_dialog();
        }
    }

    /// The Fit Curve dialog over the window: a tolerance box with the page's unit, the three boxes of the flags, OK and Cancel.
    pub(crate) fn fit_curve_dialog(&mut self, ctx: &Context, t: Tokens) {
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(260.0, 360.0);
        let typing = ctx.text_edit_focused();
        let Some(mut dialog) = self.ui.fit_dialog.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("fit_curve_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Fit Curve"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tl!("Tolerance:")).font(theme::font(size::LABEL)).color(t.text));
                let edit =
                    ui.add(egui::TextEdit::singleline(&mut dialog.text).desired_width(120.0).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
                edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "fit.tolerance"));
                seen.push(("fit.tolerance".to_owned(), edit.rect, true));
                if edit.changed() {
                    dialog.error = None;
                }
            });
            ui.add_space(4.0);
            for (name, caption, flag) in [
                ("fit.periodic", tl!("Periodic splines"), &mut dialog.periodic),
                ("fit.circles", tl!("Circular arcs"), &mut dialog.circles),
                ("fit.abrupt", tl!("Break at abrupt changes"), &mut dialog.abrupt),
            ] {
                let r = ui.checkbox(flag, RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
                seen.push((name.to_owned(), r.rect, true));
            }
            ui.add_space(6.0);
            buttons_and_error(ui, &t, ("fit", "fit_curve"), dialog.error.as_deref(), &mut seen, &mut ok, &mut cancel);
        });
        self.finish_dialog(ctx, modal.response.rect, seen, typing, &mut ok, &mut cancel);
        self.ui.fit_dialog = Some(dialog);
        if cancel {
            self.close_fit_curve_dialog();
        } else if ok {
            self.apply_fit_curve_dialog();
        }
    }

    /// What every dialog of these two does after its card is drawn: keeps it centred, notes the controls, and takes Escape (Cancel) and Enter (OK, while no box has the keyboard).
    fn finish_dialog(
        &mut self,
        ctx: &Context,
        card: egui::Rect,
        seen: Vec<(String, egui::Rect, bool)>,
        typing: bool,
        ok: &mut bool,
        cancel: &mut bool,
    ) {
        crate::dialogs::ask::keep_centred(ctx, card);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            *cancel = true;
        }
        if !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            *ok = true;
        }
    }
}

/// The Offset dialog's number box. When the dialog has just opened it takes the keyboard with its number selected, so that a typed distance takes its place.
fn distance_box(ui: &mut egui::Ui, dialog: &mut OffsetDialog) -> egui::Response {
    let mut out = egui::TextEdit::singleline(&mut dialog.text).desired_width(120.0).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)).show(ui);
    if std::mem::take(&mut dialog.fresh) {
        out.response.request_focus();
        out.state.cursor.set_char_range(Some(CCursorRange::select_all_str(&dialog.text)));
        out.state.store(ui.ctx(), out.response.id);
    }
    out.response.response
}

/// Whether the unit is a metric length, for the defaults.
pub(crate) fn is_metric(unit: Unit) -> bool {
    matches!(unit, Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre)
}

/// What a length typed in `text` is, in the cells' own units on a page with `settings`: the text read in the page's unit (a number with no unit takes it), as the drawing's length,
/// and carried through the drawing scale as the panes' fields do. The refusal is the measure's own words, or says the number is not one the command can use.
pub fn cells_of(text: &str, settings: &PageSettings) -> Result<f64, String> {
    let drawing = parse_length(text, settings.ruler_unit)?;
    let cells = drawing * settings.drawing_scale;
    if cells.is_finite() { Ok(cells) } else { Err("That is too large to be a length on this page.".to_owned()) }
}

/// The text a length of `inches` is shown as in the page's unit.
fn shown(inches: f64, unit: Unit) -> String {
    length_text(inches, unit)
}

/// The engine's words when the command was refused, then OK and Cancel, each noted as `<prefix>.ok` and `<prefix>.cancel`.
fn buttons_and_error(
    ui: &mut egui::Ui,
    t: &Tokens,
    (prefix, help): (&str, &'static str),
    error: Option<&str>,
    seen: &mut Vec<(String, egui::Rect, bool)>,
    ok: &mut bool,
    cancel: &mut bool,
) {
    if let Some(error) = error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push((format!("{prefix}.error"), said.rect, true));
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, help, None);
        for (label, key, primary) in [(tl!("OK"), "ok", true), (tl!("Cancel"), "cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((format!("{prefix}.{key}"), b.rect, true));
            if b.clicked() {
                if primary {
                    *ok = true;
                } else {
                    *cancel = true;
                }
            }
        }
    });
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/operations/tests.rs"]
mod tests;
