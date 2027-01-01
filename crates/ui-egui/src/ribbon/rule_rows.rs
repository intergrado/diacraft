//! The rows of Process, Diagram Validation, **Rules to Check** and **Import Rules From**.
//!
//! **Rules to Check** lists the drawing's rule sets that are not hidden (`process.rule_sets`), each with a tick while it is checked; a row turns the set on or off (`process.rule_set_enable`, one undo
//! step). A set with a rule DiaCraft cannot run says so after its name: it is kept and listed, and the check leaves its issues as they are. While the drawing holds rules that DiaCraft cannot
//! read, the last line says so. **Import Rules From** lists the sets DiaCraft ships, one row for each other open drawing that holds rule sets (with the name its tab shows), then **From a
//! Drawing...** (`window.importRules`, `features/import_rules.rs`). A row imports the sets (`process.import_rules {from}`), each of which replaces the set the drawing holds under the same universal name.

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::validate::rule_sets;
use diacraft_i18n::{n_, tc};
use egui::{Align2, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{self, Cx};
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::features::import_rules::imported_words;
use crate::window::drawing_views::cut_name;
use crate::window::i18n::ribbon_label;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, paint_button_bg, text_width};

/// The width of both sub-menus: room for "DiaCraft Rule Set" and "(some rules are not run)".
pub(crate) const WIDTH: f32 = 260.0;

/// The most rows a list of rule sets draws: a file holds at most 1,000 sets.
const MAX_ROWS: usize = 200;

/// Where a row's words begin, from its left edge: after the room of a tick.
const TEXT_LEFT: f32 = 30.0;

/// The room after a row's words.
const TEXT_RIGHT: f32 = 8.0;

/// Where a row of Import Rules From takes its rule sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// A set DiaCraft ships, by the `from` that `process.import_rules` takes.
    Shipped(&'static str),
    /// Every rule set of a drawing that the person chooses (`window.importRules`).
    Drawing,
}

/// A rule set the menu lists.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SetRow {
    pub id: u32,
    pub name: String,
    pub enabled: bool,
    /// Whether the set holds a rule DiaCraft does not run.
    pub partial: bool,
}

/// The rows of Rules to Check as last read, with the drawing and the revision they were read of. A list held open draws every frame, and the answer reads every rule and issue.
#[derive(Default)]
pub(crate) struct KeptRows(Option<ReadRows>);

/// What was read, after the generation and the revision of the drawing it was read of.
type ReadRows = ((u64, u64), Arc<[SetRow]>);

/// The rows of the list: read once for each drawing and revision.
pub(crate) fn kept(app: &mut DiacraftApp) -> Arc<[SetRow]> {
    let key = (app.ui.generation, app.session.revision());
    if let Some((at, rows)) = &app.ui.rule_rows.0
        && *at == key
    {
        return Arc::clone(rows);
    }
    let rows: Arc<[SetRow]> = read(app).into();
    app.ui.rule_rows.0 = Some((key, Arc::clone(&rows)));
    rows
}

/// The rule sets of the drawing that its menu lists, in the file's order: those that are not hidden.
pub(crate) fn read(app: &mut DiacraftApp) -> Vec<SetRow> {
    crate::work::count(|w| w.rule_sets_read += 1);
    let Ok(answer) = app.session.execute("process.rule_sets", &json!({})) else { return Vec::new() };
    answer.get("rule_sets").and_then(Value::as_array).map(|list| rows_of(list)).unwrap_or_default()
}

/// The rows of the sets `process.rule_sets` answered.
pub(crate) fn rows_of(list: &[Value]) -> Vec<SetRow> {
    list.iter()
        .filter(|set| set.get("hidden").and_then(Value::as_bool) != Some(true))
        .filter_map(|set| {
            let id = id_of(set, "id")?;
            let name = set.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).or_else(|| set.get("name_u").and_then(Value::as_str))?;
            let partial = set
                .get("rules")
                .and_then(Value::as_array)
                .is_some_and(|rules| rules.iter().any(|r| r.get("runs").and_then(Value::as_bool) == Some(false)));
            Some(SetRow { id, name: name.to_owned(), enabled: set.get("enabled").and_then(Value::as_bool).unwrap_or(false), partial })
        })
        .take(MAX_ROWS)
        .collect()
}

/// One row of a list, with a tick before its label where `ticked` says so: whether it was clicked. `label` is what it draws and `spoken` what a screen reader is told of it.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, (label, spoken): (&str, &str), ticked: Option<bool>, name: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(row_width(ui), 24.0), Sense::click());
    widgets::name_button(&resp, true, spoken);
    paint_button_bg(ui, rect, &resp, true, false, &cx.t, 3);
    if ticked == Some(true) {
        widgets::paint_tick(ui.painter(), pos2(rect.left() + 14.0, rect.center().y), 1.0, Stroke::new(1.6, cx.t.text));
    }
    ui.painter().text(
        pos2(rect.left() + TEXT_LEFT, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::font(size::LABEL),
        label_colour(&cx.t, true),
    );
    app.note(name.to_owned(), rect, true);
    resp.clicked()
}

/// The width of a row: the list's, but never narrower than the sub-menu's.
fn row_width(ui: &Ui) -> f32 {
    ui.available_width().max(WIDTH - 12.0)
}

/// The rows of Rules to Check: each rule set, ticked while it is checked.
pub(crate) fn sets(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let rows = kept(app);
    let unread = app.session.document().is_some_and(Document::holds_unread_rules);
    if rows.is_empty() && !unread {
        note_line(ui, cx, tc!("ribbon", "The drawing holds no rule set."));
        return;
    }
    for set in rows.iter() {
        let label = if set.partial { tc!("ribbon", "{name} (some rules are not run)").replace("{name}", &set.name) } else { set.name.clone() };
        if row(app, ui, cx, (&label, &label), Some(set.enabled), &format!("menu.RulesToCheck.{}", set.id)) {
            if let Err(e) = app.execute("process.rule_set_enable", &json!({"rule_set": set.id, "enabled": !set.enabled})) {
                app.say_failure(&e);
            }
            controls::chosen(app, ui);
        }
    }
    if unread {
        note_line(ui, cx, tc!("ribbon", "This drawing has rules that DiaCraft cannot read. They stay in the file, and this check did not use them."));
    }
}

/// A line of a list that is no row: dim words that wrap.
fn note_line(ui: &mut Ui, cx: Cx, words: &str) {
    ui.add_space(2.0);
    ui.add(egui::Label::new(egui::RichText::new(words).font(theme::font(size::LABEL)).color(cx.t.text_dim)).wrap());
    ui.add_space(2.0);
}

/// What Import Rules From offers: the English caption of each row and where its sets come from. A line divides the shipped sets from the drawing.
fn offered() -> impl Iterator<Item = (&'static str, Source)> {
    let shipped = rule_sets::shipped().iter().map(|set| (set.shown, Source::Shipped(set.word)));
    shipped.chain([(n_!("From a Drawing..."), Source::Drawing)])
}

/// The rows of Import Rules From.
pub(crate) fn sources(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    for (label, source) in offered() {
        let (key, command, params) = match source {
            Source::Shipped(from) => (from, "process.import_rules", json!({"from": from})),
            Source::Drawing => {
                ui.separator();
                open_drawing_rows(app, ui, cx);
                ("drawing", "window.importRules", json!({}))
            }
        };
        let label = ribbon_label(label);
        if row(app, ui, cx, (label, label), None, &format!("menu.RulesImportFrom.{key}")) {
            if let Err(e) = app.execute(command, &params) {
                app.say_failure(&e);
            }
            controls::chosen(app, ui);
        }
    }
}

/// One row for each other open drawing that holds rule sets, with the name its tab shows: a press takes its sets as it stands now.
fn open_drawing_rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let offered = app.offered_drawings();
    if offered.is_empty() {
        return;
    }
    let font = theme::font(size::LABEL);
    for (id, name, folder) in app.drawing_labels() {
        if !offered.contains(&id) {
            continue;
        }
        let shown = cut_name(&name, &folder, row_width(ui) - TEXT_LEFT - TEXT_RIGHT, |words| text_width(ui, words, &font));
        let whole = format!("{name}{folder}");
        if row(app, ui, cx, (&shown, &whole), None, &format!("menu.RulesImportFrom.drawing.{}", id.0)) {
            match app.execute("process.import_rules", &json!({"from": format!("drawing:{}", id.0)})) {
                Ok(answer) => app.set_notice(&imported_words(&answer, &whole)),
                Err(e) => app.say_failure(&e),
            }
            controls::chosen(app, ui);
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/rule_rows/tests.rs"]
mod tests;
