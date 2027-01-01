//! The Shape Data window: the fields of the shape selected, of several shapes, or with
//! nothing selected those of the page on view (`page_rows.rs`), a label at the left and an editor for the field's type at the right.
//!
//! The rows are the engine's `shapedata.list` (hidden fields left out), and a field's Prompt is its editor's tip. A string, number, date,
//! duration, currency or unknown-type field is a text box that shows the value through its format and sends on Enter or on leaving (`fields.rs`);
//! a date never set shows nothing, and a date's focused box has a `...` button that opens a calendar (`date_picker.rs`). A boolean or a fixed
//! list is a drop-down, and a variable list adds New value..., which turns the row into a text box. A value is one `shapedata.set` (one undo
//! step), and a refusal is said under the field and in the status bar. A selected guide point gets no fields. Ours: with several shapes selected
//! the pane lists the rows of the first one selected that has any, in their order and with its values. A row that another selected shape holds
//! with another value has a mark that says so, and a value typed or chosen goes to every selected shape that has a row of its name
//! (`several.rs`). Guides selected beside shapes are passed over, and the pane says how many of each are selected. A long label follows.

mod away;
mod documentation_field;
mod page_rows;
pub(crate) mod resource_field;
mod several;

use std::sync::Arc;

use diacraft_engine::draw::shapedata::MAX_VALUE_CHARS;
use diacraft_i18n::{tc, tl, tn};
use egui::{Id, RichText, Sense, Ui, vec2};
use serde_json::{Value, json};

use super::fields::{BoxLook, BoxRow, Field, Target, field_id, label_column_lines};
use super::plural_count;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::dialogs::date_picker::DateValue;
use crate::edit::keyboard::keyboard_menu::opened_again;
use crate::help::ScreenTips as _;
use crate::window::i18n::numbers::{data_shown, data_typed, refused_amount, refused_value};
use crate::window::theme::{self, Tokens, size};
use crate::work;
use documentation_field::DocumentationRow;
use resource_field::{RoleRow, Ticking, role_of};
use several::MARK_ROOM;

/// The most characters of a label laid out: more than its three lines hold. A file's label may be far longer.
const LABEL_CHARS: usize = 256;

/// The most characters a value's box takes: one past what a value holds, so the engine says the value was cut.
const VALUE_CHARS: usize = MAX_VALUE_CHARS.saturating_add(1);

/// A field as the pane shows it: what `shapedata.list` says of it that the editors need.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FieldView {
    pub row: String,
    pub label: String,
    /// The type's word: `string`, `fixed_list`, `number`, `boolean`, `variable_list`, `date`, `duration` or `currency`, or `unknown` for a `Type` cell that holds no number of the eight, whose
    /// value is a string's (a text box).
    pub kind: String,
    pub shown: String,
    /// The `Value` cell's text and unit: what the date picker reads its month, its day and its time of day from.
    pub value: String,
    pub unit: Option<String>,
    pub prompt: String,
    pub items: Vec<String>,
    /// Another selected shape holds the row with another value.
    pub differs: bool,
}

/// What `shapedata.list` answered for a shape, for several shapes or for a page.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Listing {
    /// The shape whose rows these are: the one asked for, or of several the first that has any. None for the page, and when none of several has any.
    pub id: Option<u32>,
    pub name: String,
    pub fields: Vec<FieldView>,
    /// The engine's words when it refused to list the shape.
    pub error: Option<String>,
}

/// What the pane keeps: the last answer and for which drawing, revision, page and shapes, the variable list row that is being typed in, and the date
/// picker.
#[derive(Default)]
pub(crate) struct DataCache {
    key: Option<(u64, u64, u32)>,
    /// The shapes of `read`: the one or several selected, and none for the page itself.
    asked: Vec<u32>,
    read: Option<Arc<Listing>>,
    /// A variable list row turned into a text box for a new value: its page, shape and row.
    typing: Option<(u32, Option<u32>, String)>,
    pub(crate) picker: crate::dialogs::date_picker::PickerState,
    /// What the fields of `read` took when they were last laid out: those out of view are left as room.
    rows: away::Rows,
    /// Whether the shape of `read` is an activity, whose role rows take the tick list.
    activity: bool,
    /// The row of the shape or page of `read` that holds its documentation (`documentation_field.rs`).
    documentation: Option<&'static str>,
    /// The ticks of the role row whose list is open (`resource_field.rs`).
    ticking: Option<Ticking>,
}

/// A drop-down of a shape data field: its shape, field, label, name, tip and whether it works.
struct Combo<'a> {
    whose: Whose<'a>,
    field: &'a FieldView,
    label: &'a str,
    name: &'a str,
    tip: &'a str,
    can_set: bool,
}

/// Whose rows the pane shows and writes.
#[derive(Clone, Copy)]
struct Whose<'a> {
    page: u32,
    /// The shape whose rows are shown, or none for the page's own.
    id: Option<u32>,
    /// The shapes a value is written to: none for the page.
    ids: &'a [u32],
}

/// What the selection comes to for the pane.
enum Pick {
    Nothing,
    /// Several shapes selected: their page and their `ID`s, the first selected first.
    Several(u32, Vec<u32>),
    One(u32, u32),
    /// A guide point: its page and its `ID`.
    Point(u32, u32),
    /// Several guides selected: how many.
    Guides(usize),
}

impl FieldView {
    /// `tip`, the tip of the field's editor, when it says more than the label: the field has a prompt.
    fn prompted<'a>(&self, tip: &'a str) -> Option<&'a str> {
        (!self.prompt.is_empty()).then_some(tip)
    }
}

impl DiacraftApp {
    fn data_pick(&mut self) -> Pick {
        match self.selection_here() {
            None => match self.selected_guides_here() {
                Some(count) => Pick::Guides(count),
                None => self.selected_point_here().map_or(Pick::Nothing, |(page, id)| Pick::Point(page, id)),
            },
            Some((page, ids)) => match ids.as_slice() {
                [only] => Pick::One(page, *only),
                _ => Pick::Several(page, ids),
            },
        }
    }

    /// `shapedata.list` for the shapes `ids`, or with none for the page, asked again only when the drawing, the page or the shapes are not the last answer's.
    fn data_listing(&mut self, page: u32, ids: &[u32]) -> Arc<Listing> {
        let key = (self.ui.generation, self.session.revision(), page);
        if self.ui.panes.data.key != Some(key) || self.ui.panes.data.asked != ids || self.ui.panes.data.read.is_none() {
            work::count(|w| w.data_queries += 1);
            let read = match self.session.execute("shapedata.list", &Value::Object(page_rows::sheet_params(page, ids))) {
                Ok(answer) => listing_of(&answer, ids),
                Err(e) => Listing { error: Some(refusal_words(&e)), ..Listing::default() },
            };
            let roles = read.id.filter(|_| read.fields.iter().any(|field| role_of(&field.row).is_some()));
            self.ui.panes.data.activity = roles.is_some_and(|id| self.session.execute("bpmn.raci", &json!({"ids": [id], "page": page})).is_ok());
            // The page has a documentation of its own, which is not that of several shapes of which none has rows.
            let documented = read.id.is_some() || ids.is_empty();
            self.ui.panes.data.documentation = documented.then(|| self.documentation_row_of(page, read.id)).flatten();
            self.ui.panes.data.read = Some(Arc::new(read));
            self.ui.panes.data.key = Some(key);
            self.ui.panes.data.asked = ids.to_vec();
            self.ui.panes.data.rows = away::Rows::default();
        }
        self.ui.panes.data.read.clone().unwrap_or_default()
    }

    /// The title: "Shape Data - <the shape's name>", "Shape Data - ThePage" with no shape selected, "Shape Data - <n> shapes selected" for several,
    /// and "Shape Data" for several guides.
    pub(super) fn shape_data_title(&mut self) -> String {
        let plain = || tc!("ribbon", "Shape Data").to_owned();
        let named = |name: &str| tl!("Shape Data - {name}").replace("{name}", name);
        match self.data_pick() {
            Pick::One(page, id) | Pick::Point(page, id) => {
                let listing = self.data_listing(page, &[id]);
                match listing.name.as_str() {
                    "" => plain(),
                    name => named(&diacraft_engine::shown(name, 40)),
                }
            }
            Pick::Nothing => named("ThePage"),
            Pick::Several(_, ids) => named(&tn!(plural_count(ids.len()), "{n} shape selected", "{n} shapes selected")),
            Pick::Guides(_) => plain(),
        }
    }

    pub(super) fn shape_data_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let pick = self.data_pick();
        // A selection that moved on from the shapes of an open tick list leaves it: what was ticked is written.
        let on: Option<(u32, &[u32])> = match &pick {
            Pick::One(page, id) => Some((*page, std::slice::from_ref(id))),
            Pick::Several(page, ids) => Some((*page, ids)),
            _ => None,
        };
        if self.ui.panes.data.ticking.as_ref().is_some_and(|ticking| on.is_none_or(|(page, ids)| !ticking.is_of_shapes(page, ids))) {
            self.write_ticking();
        }
        self.mixed_line(ui, t);
        match pick {
            Pick::Nothing => self.page_rows_body(ui, t),
            Pick::Guides(count) => {
                let form = tn!(
                    plural_count(count),
                    "{n} guide is selected: select one guide to see its shape data.",
                    "{n} guides are selected: select one guide to see its shape data."
                );
                ui.add(egui::Label::new(RichText::new(form).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                ui.add_space(6.0);
                self.data_menu_area(ui, false);
            }
            Pick::One(page, id) => self.data_fields(ui, t, page, &[id], true),
            Pick::Several(page, ids) => self.data_fields(ui, t, page, &ids, true),
            Pick::Point(page, id) => self.data_fields(ui, t, page, &[id], false),
        }
    }

    /// The fields of the shapes `ids`, or with none of the page; `shape` is false for a guide point, which is given none, and for the page.
    fn data_fields(&mut self, ui: &mut Ui, t: &Tokens, page: u32, ids: &[u32], shape: bool) {
        let words = |ui: &mut Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            ui.add_space(6.0);
        };
        let listing = self.data_listing(page, ids);
        if let Some(error) = &listing.error {
            words(ui, error);
            return;
        }
        if listing.fields.is_empty() {
            words(ui, &no_fields_words(shape, ids.len()));
        }
        let id = listing.id;
        let whose = Whose { page, id, ids };
        let can_set = (shape || ids.is_empty()) && self.command_enabled("shapedata.set").is_ok();
        for (at, field) in listing.fields.iter().enumerate() {
            let ticking = id
                .zip(role_of(&field.row))
                .is_some_and(|(id, role)| self.ui.panes.data.ticking.as_ref().is_some_and(|ticking| ticking.is_of(page, id, role)));
            let held = matches!(&self.ui.panes.data.typing, Some((p, i, r)) if (*p, *i) == (page, id) && *r == field.row)
                || self.date_value_armed(page, id, &field.row)
                || ticking;
            if !held && let Some(height) = self.ui.panes.data.rows.away(ui, at) {
                ui.add_space(height);
                continue;
            }
            work::count(|w| w.data_rows_laid += 1);
            let start = ui.cursor().top();
            let editor = self.data_row(ui, t, whose, field, can_set);
            self.ui.panes.data.rows.laid(at, ui.cursor().top() - start, editor);
        }
        self.data_menu_area(ui, shape);
    }

    /// The button that opens the Define Shape Data dialog, and the rest of the pane as the place the right-click menu opens on (**Define Shape Data...**, **Shape Data Sets...**).
    fn data_menu_area(&mut self, ui: &mut Ui, shape: bool) {
        ui.add_space(6.0);
        let enabled = shape && self.command_enabled("window.defineShapeData").is_ok();
        let define = tc!("ribbon", "Define Shape Data...");
        let button = ui.add_enabled(enabled, egui::Button::new(RichText::new(define).font(theme::font(size::LABEL))));
        crate::window::widgets::name_button(&button, enabled, define);
        self.note("pane.shape_data.define", button.rect, enabled);
        if button.clicked() {
            self.execute_or_say("window.defineShapeData", &json!({}));
        }
        // A floating pane that is as high as its rows has no rest.
        let most = if self.fits_its_rows(super::Pane::ShapeData) { 24.0 } else { 400.0 };
        let rest = ui.available_height().clamp(24.0, most);
        let area = ui.allocate_response(vec2(ui.available_width(), rest), Sense::click());
        let popup = egui::Popup::context_menu(&area).close_behavior(egui::PopupCloseBehavior::CloseOnClick);
        let popup = opened_again(popup, &area, &mut self.ui.shape_data.pane_menu);
        popup.show(|ui| {
            ui.set_width(190.0);
            let t = Tokens::get(ui.ctx());
            if self.pane_menu_row(ui, &t, "pane.shape_data.menu.define", define, enabled) {
                self.execute_or_say("window.defineShapeData", &json!({}));
            }
            let sets = self.command_enabled("window.pane").is_ok();
            if self.pane_menu_row(ui, &t, "pane.shape_data.menu.sets", tl!("Shape Data Sets..."), sets) {
                self.execute_or_say("window.pane", &json!({"pane": "shape_data_sets", "shown": true}));
            }
        });
    }

    /// One field: its label and the editor for its type. → what takes the keyboard in it.
    fn data_row(&mut self, ui: &mut Ui, t: &Tokens, whose: Whose<'_>, field: &FieldView, can_set: bool) -> Id {
        let Whose { page, id, ids } = whose;
        let whole = shown_label(field);
        let label = cut(whole, LABEL_CHARS);
        let name = format!("pane.data.{}", field.row);
        let tip = if field.prompt.is_empty() { whole.to_owned() } else { format!("{}: {}", whole, field.prompt) };
        if self.ui.panes.data.activity
            && let (Some(id), Some(role)) = (id, role_of(&field.row))
        {
            return self.role_combo(ui, t, RoleRow { shape: (page, id), ids, role, field, label: &label, name: &name, tip: &tip, can_set });
        }
        if self.ui.panes.data.documentation.is_some_and(|row| row.eq_ignore_ascii_case(&field.row)) {
            return self.documentation_box(ui, t, DocumentationRow { page, id, ids, field, label: &label, name: &name, tip: &tip, can_set });
        }
        let typing_here = matches!(&self.ui.panes.data.typing, Some((p, i, r)) if (*p, *i) == (page, id) && *r == field.row);
        let combo_kind = matches!(field.kind.as_str(), "boolean" | "fixed_list" | "variable_list");
        if combo_kind && !typing_here {
            return self.data_combo(ui, t, Combo { whose, field, label: &label, name: &name, tip: &tip, can_set });
        }
        let target = Some(Target { page, ids });
        let text_box = Field {
            label: &label,
            name: &name,
            enabled: can_set,
            shown: Some(data_shown(&field.kind, &field.shown)),
            why_not: Some(tl!("Shape data cannot be entered now")),
            target,
        };
        let look = BoxLook { label_lines: true, limit: VALUE_CHARS, send_same: field.differs, ..BoxLook::LINE };
        // A date's box has the button of the date picker at its right while its value has the keyboard (`date_picker.rs`).
        let date = field.kind == "date";
        let room = if date { crate::dialogs::date_picker::BUTTON_ROOM } else { 0.0 } + if field.differs { MARK_ROOM } else { 0.0 };
        let editor = field_id(&name);
        self.pane_box_then(ui, t, BoxRow { field: text_box, tip: Some(&tip), look, room }, |app, ui, value_box| {
            if date {
                let value = DateValue { page, id, ids, row: &field.row, name: &name, value: &field.value, unit: field.unit.as_deref() };
                app.date_picker_button(ui, t, value, value_box, can_set);
            }
            if field.differs {
                app.differs_mark(ui, t, &name, editor, field.prompted(&tip));
            }
        });
        editor
    }

    /// A boolean, a fixed list or a variable list: a drop-down of the choices. → the drop-down's button.
    fn data_combo(&mut self, ui: &mut Ui, t: &Tokens, combo: Combo<'_>) -> Id {
        let Combo { whose: Whose { page, id, ids }, field, label, name, tip, can_set } = combo;
        let mut chosen: Option<String> = None;
        let mut new_value = false;
        let mut editor = Id::NULL;
        ui.horizontal(|ui| {
            label_column_lines(ui, t, label, can_set);
            let room = if field.differs { MARK_ROOM } else { 0.0 };
            let width = (ui.available_width() - 6.0 - room).clamp(60.0, 170.0);
            let shown = if field.shown.is_empty() { " ".to_owned() } else { field.shown.clone() };
            let combo = egui::ComboBox::from_id_salt(("shape_data_combo", page, id, &field.row))
                .selected_text(RichText::new(shown).font(theme::font(size::LABEL)).color(t.text))
                .width(width);
            let out = ui.add_enabled_ui(can_set, |ui| {
                combo.show_ui(ui, |ui| {
                    work::count(|w| w.choice_lists_made += 1);
                    for (at, (text, value)) in choices_of(field).enumerate() {
                        let on = value == field.shown || text == field.shown;
                        let resp = ui.selectable_label(on, text);
                        self.note(format!("{name}.item.{at}"), resp.rect, true);
                        if resp.clicked() {
                            chosen = Some(value.to_owned());
                        }
                    }
                    if field.kind == "variable_list" {
                        let resp = ui.selectable_label(false, tl!("New value..."));
                        self.note(format!("{name}.new"), resp.rect, true);
                        if resp.clicked() {
                            new_value = true;
                        }
                    }
                })
            });
            editor = out.inner.response.id;
            let response = out.inner.response.screen_tip(tip);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, can_set, shown_label(field)));
            self.note(name.to_owned(), response.rect, can_set);
            if field.differs {
                self.differs_mark(ui, t, name, editor, field.prompted(tip));
            }
        });
        if let Some(value) = chosen {
            match self.set_data_row(page, ids, &field.row, &value) {
                Ok(_) => self.field_accepted(),
                Err(e) => self.field_refused(name, refusal_words(&e), page, ids),
            }
        }
        if new_value {
            self.ui.panes.data.typing = Some((page, id, field.row.clone()));
            self.ui.panes.fields.focus_next = Some(name.to_owned());
        }
        if let Some(refusal) = self.pane_field_refusal(name).map(str::to_owned) {
            ui.add(egui::Label::new(RichText::new(refusal).font(theme::font(size::LABEL - 1.0)).color(t.notice_text)).wrap());
        }
        editor
    }

    /// A value typed in a field of this pane, sent at the top of a frame (`fields.rs`): one `shapedata.set` for the shapes or the page the field showed.
    pub(super) fn send_data_typed(&mut self, typed: super::fields::Typed) {
        let Some(row) = typed.name.strip_prefix("pane.data.").map(str::to_owned) else { return };
        let listing = self.data_listing(typed.page, &typed.ids);
        let kind = listing.fields.iter().find(|field| field.row == row).map_or("", |field| field.kind.as_str());
        let sent = match data_typed(kind, &typed.text) {
            Some(value) => self.set_data_row(typed.page, &typed.ids, &row, &value).map_err(|e| refused_value(&e, kind, &typed.text)),
            None => Err(refused_amount(&row, &typed.text)),
        };
        match sent {
            Ok(_) => self.field_accepted(),
            Err(words) => self.field_refused(&typed.name, words, typed.page, &typed.ids),
        }
        // A value that was typed ends the text box of a variable list, whether it was taken or not.
        let of_these = |id: Option<u32>| id.map_or(typed.ids.is_empty(), |id| typed.ids.contains(&id));
        if matches!(&self.ui.panes.data.typing, Some((p, i, r)) if *p == typed.page && of_these(*i) && *r == row) {
            self.ui.panes.data.typing = None;
        }
    }

    /// A drawing replaced the open one: the answer and the text box are forgotten.
    pub(super) fn forget_shape_data_pane(&mut self) {
        self.ui.panes.data = DataCache::default();
    }
}

/// The choices of a drop-down, borrowed from the field: the text shown and the value sent. A boolean has two, and a list its items and (blank).
fn choices_of(field: &FieldView) -> impl Iterator<Item = (&str, &str)> + '_ {
    let boolean = field.kind == "boolean";
    let both = boolean.then_some([("TRUE", "true"), ("FALSE", "false")]).into_iter().flatten();
    // i18n: The choice of a list that leaves the field empty.
    let listed = (!boolean).then(|| field.items.iter().map(|item| (item.as_str(), item.as_str())).chain([(tl!("(blank)"), "")]));
    both.chain(listed.into_iter().flatten())
}

fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(most.saturating_sub(1)).collect();
    out.push('\u{2026}');
    out
}

/// What the pane says when there is no field to list, of `count` shapes selected or with none of the page.
fn no_fields_words(shape: bool, count: usize) -> String {
    match (shape, count) {
        (true, 1) => tl!("This shape has no shape data. Define Shape Data adds fields to type values in.").to_owned(),
        (true, _) => tn!(
            plural_count(count),
            "{n} selected shape has no shape data. Define Shape Data adds fields to the first one.",
            "{n} selected shapes have no shape data. Define Shape Data adds fields to the first one."
        ),
        (false, 0) => tl!("The page has no shape data.").to_owned(),
        (false, _) => tl!("A guide point has no shape data.").to_owned(),
    }
}

/// The name a field is shown by: its label, or the row's name when the label is empty.
fn shown_label(field: &FieldView) -> &str {
    if field.label.is_empty() { field.row.as_str() } else { field.label.as_str() }
}

/// The answer of `shapedata.list` for the shapes `ids`.
fn listing_of(answer: &Value, ids: &[u32]) -> Listing {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    let fields = answer
        .get("fields")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|f| FieldView {
                    row: text(f, "row"),
                    label: text(f, "label"),
                    kind: text(f, "type"),
                    shown: text(f, "shown"),
                    value: text(f, "value"),
                    unit: f.get("unit").and_then(Value::as_str).map(str::to_owned),
                    prompt: text(f, "prompt"),
                    items: f
                        .get("items")
                        .and_then(Value::as_array)
                        .map(|i| i.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
                        .unwrap_or_default(),
                    differs: f.get("differs").and_then(Value::as_bool).unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default();
    // Of several shapes the engine names the one whose rows these are.
    let id = match ids {
        [] => None,
        [only] => Some(*only),
        _ => answer.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok()),
    };
    Listing { id, name: text(answer, "name"), fields, error: None }
}
