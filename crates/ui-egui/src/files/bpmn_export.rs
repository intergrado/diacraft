//! The Export Process Model card: what Export asks, after the name of a `.bpmn` file is chosen, before the engine's `file.export` writes the
//! processes of the drawing as a BPMN file.
//!
//! The twin of the Save as Web Page card (`web_export.rs`), whose choice of pages it shares (`pages_choice.rs`): Pages to export, Include shape data, Simulation scenarios, OK and
//! Cancel; Escape is Cancel and Enter is OK while no box has the keyboard, and the choices are kept for the session ([`BpmnOptions`]). **The window only asks**: OK sends `file.export`
//! the parameters the card made ([`params_for`]), and the export runs as every export does (`export.rs`). The engine answers what is greyed: `bpmn.graph` whether the page on view
//! holds a BPMN shape, `simulation.scenarios` whether the drawing has a scenario.

use std::path::{Path, PathBuf};

use diacraft_i18n::{n_, reason, text, tl};
use egui::{Context, Id, RichText};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::files::card_buttons::ok_cancel;
use crate::files::pages_choice::{PagesFields, PagesLook, PagesToPublish, Seen, Which, pages_group, say_why_off, words};
use crate::window::theme::{self, Tokens, size};

/// The words of a greyed Current page.
const NO_SHAPE: &str = n_!("This page holds no BPMN shape.");

/// The words of a greyed tick of the simulation.
const NO_SCENARIO: &str = n_!("This drawing has no simulation scenario.");

/// What the card keeps for the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BpmnOptions {
    pub(crate) pages: PagesToPublish,
    /// Include shape data.
    pub(crate) details: bool,
    /// Simulation scenarios.
    pub(crate) simulation: bool,
}

/// The card while it is open.
pub(crate) struct BpmnCard {
    /// The file the model is written to.
    path: PathBuf,
    options: BpmnOptions,
    from: String,
    to: String,
    /// Whether the page on view holds no BPMN shape, which greys Current page.
    no_shape_on_view: bool,
    /// Whether the drawing has a simulation scenario, without which the tick is greyed.
    has_scenario: bool,
    error: Option<String>,
}

/// What the window keeps of exporting a process model.
#[derive(Default)]
pub(crate) struct BpmnExport {
    card: Option<BpmnCard>,
    kept: BpmnOptions,
}

impl DiacraftApp {
    /// Whether the Export Process Model card is on the screen.
    pub(crate) fn bpmn_card_open(&self) -> bool {
        self.exporting.bpmn.card.is_some()
    }

    /// Opens the card for the model to be written at `path`: the choices of the last card, less what this drawing greys, and every page from 1 to the last.
    pub(crate) fn open_bpmn_card(&mut self, ctx: &Context, path: PathBuf) {
        let count = self.numbered_foreground_ids().len();
        let no_shape_on_view = self.page_on_view_holds_no_bpmn_shape();
        let has_scenario = self.session.execute("simulation.scenarios", &json!({})).is_ok_and(|answer| holds_a_scenario(&answer));
        let mut options = self.exporting.bpmn.kept.clone();
        // A choice that is greyed here is not the one that is on; a drawing of backgrounds alone has no range to name.
        if (no_shape_on_view && options.pages == PagesToPublish::Current) || (count == 0 && options.pages == PagesToPublish::Range) {
            options.pages = PagesToPublish::All;
        }
        let (from, to) = ("1".to_owned(), count.max(1).to_string());
        self.exporting.bpmn.card = Some(BpmnCard { path, options, from, to, no_shape_on_view, has_scenario, error: None });
        ctx.request_repaint();
    }

    pub(crate) fn close_bpmn_card(&mut self) {
        self.exporting.bpmn.card = None;
    }

    /// The Export Process Model card over the window.
    pub(crate) fn bpmn_card(&mut self, ctx: &Context, t: Tokens) {
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(260.0, 400.0);
        let typing = ctx.text_edit_focused();
        let count = self.numbered_foreground_ids().len();
        let Some(mut card) = self.exporting.bpmn.card.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("bpmn_export")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            card_body(ui, &mut card, count, &t, &mut seen);
            ui.horizontal(|ui| {
                // The card's help button and F1 open the topic's section on the card (`help/context.rs`).
                crate::window::widgets::dialog_help(ui, "bpmn_export", None);
                (ok, cancel) = ok_cancel(ui, "bpmn", &mut seen);
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
        ok |= !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        self.exporting.bpmn.card = Some(card);
        if cancel {
            self.close_bpmn_card();
        } else if ok {
            self.apply_bpmn_card(ctx);
        }
    }

    /// OK: checks the range, keeps the choices for the session and runs the export. A range that is not one is said in words and the card stays.
    fn apply_bpmn_card(&mut self, ctx: &Context) {
        let Some(card) = self.exporting.bpmn.card.as_ref() else { return };
        let (options, from, to, path, has_scenario) =
            (card.options.clone(), card.from.clone(), card.to.clone(), card.path.clone(), card.has_scenario);
        let asked = self.pages_chosen(options.pages, &from, &to).and_then(|which| {
            let text = path.to_str().map(str::to_owned).ok_or_else(|| "That file name is not text DiaCraft can use.".to_owned())?;
            Ok((which, text))
        });
        let (which, text) = match asked {
            Ok(asked) => asked,
            Err(words) => {
                if let Some(card) = self.exporting.bpmn.card.as_mut() {
                    card.error = Some(words);
                }
                return;
            }
        };
        let params = params_for(&text, &options, has_scenario, &which);
        self.exporting.bpmn.kept = options;
        self.close_bpmn_card();
        self.export_run(ctx, &text, params, false);
    }

    /// Whether the engine's reading of the page on view finds no BPMN element on it. Without that query (or when it fails) nobody can tell, and the choice stays: the writer says
    /// what it finds.
    fn page_on_view_holds_no_bpmn_shape(&mut self) -> bool {
        let Some(page) = self.current_page() else { return false };
        self.session.execute("bpmn.graph", &json!({"page": page})).is_ok_and(|answer| holds_no_element(&answer))
    }
}

impl Default for BpmnOptions {
    fn default() -> BpmnOptions {
        BpmnOptions { pages: PagesToPublish::All, details: true, simulation: true }
    }
}

/// Whether `path` names a BPMN process model: it ends in `.bpmn`, in any case.
pub(crate) fn is_model(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(crate::files::save_kinds::BPMN_EXTENSION))
}

/// The parameters of `file.export` for the model at `path`: the pages, the shape data and, when the drawing has a scenario, whether it goes in.
pub(crate) fn params_for(path: &str, options: &BpmnOptions, has_scenario: bool, which: &Which) -> Value {
    let mut params = json!({ "path": path, "details": options.details });
    match which {
        Which::All => params["pages"] = json!("all"),
        Which::One(id) => params["page"] = json!(id),
        Which::Ids(ids) => params["pages"] = json!(ids),
    }
    if has_scenario {
        params["simulation"] = json!(options.simulation);
    }
    params
}

/// Whether the answer of `bpmn.graph` lists no element.
fn holds_no_element(answer: &Value) -> bool {
    answer.get("elements").and_then(Value::as_array).is_some_and(Vec::is_empty)
}

/// Whether the answer of `simulation.scenarios` lists a scenario.
fn holds_a_scenario(answer: &Value) -> bool {
    answer.get("scenarios").and_then(Value::as_array).is_some_and(|scenarios| !scenarios.is_empty())
}

/// The title, the pages, the two ticks and the refusal of the card, above its buttons.
fn card_body(ui: &mut egui::Ui, card: &mut BpmnCard, count: usize, t: &Tokens, seen: &mut Seen) {
    ui.label(RichText::new(tl!("Export Process Model")).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    let look = PagesLook {
        prefix: "bpmn",
        heading: n_!("Pages to export"),
        all: n_!("All pages with BPMN shapes"),
        boxes: [n_!("From page"), n_!("To page")],
        current_off: card.no_shape_on_view.then_some(NO_SHAPE),
    };
    let fields = PagesFields { pages: &mut card.options.pages, from: &mut card.from, to: &mut card.to, count };
    if pages_group(ui, &look, fields, t, seen) {
        card.error = None;
    }
    ui.add_space(6.0);
    ticks_group(ui, card, t, seen);
    ui.add_space(8.0);
    if let Some(error) = &card.error {
        let said = ui.add(egui::Label::new(RichText::new(reason(error)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("bpmn.error".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
}

/// Include shape data and Simulation scenarios, the second greyed for a drawing with no scenario.
fn ticks_group(ui: &mut egui::Ui, card: &mut BpmnCard, t: &Tokens, seen: &mut Seen) {
    let details = ui.checkbox(&mut card.options.details, words(t, tl!("Include shape data")));
    seen.push(("bpmn.details".to_owned(), details.rect, true));
    ui.add_space(2.0);
    let on = card.has_scenario;
    let simulation = ui.add_enabled(on, egui::Checkbox::new(&mut card.options.simulation, words(t, tl!("Simulation scenarios"))));
    seen.push(("bpmn.simulation".to_owned(), simulation.rect, on));
    if !on {
        say_why_off(ui, &simulation, text(NO_SCENARIO), t);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/bpmn_export/tests.rs"]
mod tests;
