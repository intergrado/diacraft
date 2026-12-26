//! The Define Shape Data dialog and the Shape Data card a drop asks for.
//!
//! The dialog lists every field of the one shape selected, hidden ones too, and works on a draft: OK sends one `shapedata.define`, one undo step,
//! with the whole list, and a refusal is said in the dialog, which stays open. A box that is not changed or is greyed sends nothing, save the
//! language of a new field, so a `Type` the dialog does not know and a language a file holds as a number survive an OK. Developer
//! mode adds the Name and Sort key boxes and Move Up and Move Down; what is live for a type is `shapedata.types`.
//! Language lists every language by its English name, and Calendar Gregorian and the calendar the field holds.
//! The Define... button of the Shape Data Sets window opens the same dialog on a set's fields, and its OK sends `shapedata.set_define`.
//! After a drop by the Shapes window, the fields with Ask on drop open the card, whose OK sends one `shapedata.set`.
//! `docs/commands/data.md`, "Shape Data", gives the rules of the boxes, the types and the sort keys.

mod dialog_phases;
mod draft;
mod field_boxes;
mod offered;

use dialog_phases::{
    ask_error_and_buttons, ask_keys, ask_rows, define_apply_pressed, define_boxes, define_buttons, define_error, define_fields_buttons,
    define_fields_list, define_keys_after, define_keys_before, define_title,
};
pub(crate) use draft::Draft;
use field_boxes::field_boxes;
use offered::Offered;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_engine::Result;
use diacraft_engine::doc::lang;
use diacraft_engine::draw::shapedata::{calendar_name, new_field_name};
use diacraft_engine::draw::shapedata_sets::set_is_protected;
use diacraft_i18n::{filled, n_, text, tl};
use egui::{Align2, Context, CornerRadius, Id, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::edit::keyboard::keyboard_menu::MenuAgain;
use crate::insert::links::{ROW_H, heading, list_row};
use crate::window::language_list::languages;
use crate::window::theme::{self, Tokens, size};

/// The parts of the list's width its columns take in developer mode, with their headings.
static COLUMNS: [(&str, &str, f32); 3] =
    [("data.column.label", n_!("Label"), 0.42), ("data.column.name", n_!("Name"), 0.34), ("data.column.sort_key", n_!("Sort Key"), 0.24)];

/// What the dialogs of Shape Data keep.
#[derive(Default)]
pub(crate) struct DataState {
    pub define: Option<DefineDialog>,
    pub ask: Option<AskDialog>,
    /// The Add Shape Data Set dialog (`dialogs/data_set.rs`).
    pub add_set: Option<crate::dialogs::data_set::AddSetDialog>,
    /// The set the Delete question asks about.
    pub delete_set: Option<String>,
    /// The message that a shape's Shape Data definitions are protected is up (`dialogs/data_set.rs`): Delete or Apply was refused by `LockCustProp`.
    pub set_protected: bool,
    /// The Shape Data pane's menu a second right click asked for again.
    pub(crate) pane_menu: Option<MenuAgain>,
}

/// A type of the Define dialog's list, as the engine gives it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeInfo {
    id: String,
    label: String,
    list: bool,
    /// The menu of the List formats button: the picture a pick writes and its words.
    formats: Vec<(String, String)>,
    live: Live,
}

/// Which of the Language, Calendar and List formats controls apply to a type (`shapedata.types`, `live`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Live {
    language: bool,
    calendar: bool,
    list_formats: bool,
}

/// What a Define dialog works on: the fields of one shape, or those of a shape data set.
#[derive(Clone, Debug, PartialEq)]
enum Defines {
    Shape(u32),
    Set(String),
}

/// The Define Shape Data dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct DefineDialog {
    /// The page of the shape, or for a set the page on view: a number's examples in the List formats menu are in its unit.
    page: u32,
    of: Defines,
    /// The shape's or the set's name, for the title.
    name: String,
    drafts: Vec<Draft>,
    /// The field the boxes show.
    selected: usize,
    offered: Arc<Offered>,
    /// Every language the Language box lists.
    languages: Arc<Vec<(String, String)>>,
    /// What is typed in the find box of the Language list.
    language_filter: String,
    /// The drawing's language, which a field made here shows.
    drawing_language: String,
    /// What the engine refused the last OK with, said in the dialog.
    error: Option<String>,
}

/// A field the drop's question asks for.
#[derive(Clone, Debug, PartialEq)]
struct AskRow {
    row: String,
    label: String,
    kind: String,
    items: Vec<String>,
    prompt: String,
    value: String,
    start: String,
}

/// The question a drop asks, while it is open. A paste or a duplicate asks nothing, though names them for Ask on drop: the window
/// has no hook at the end of those commands to ask from.
#[derive(Clone, Debug)]
pub(crate) struct AskDialog {
    page: u32,
    id: u32,
    /// Remaining shapes in this insertion, discarded with the card if the drawing changes.
    remaining: std::vec::IntoIter<u32>,
    shape: String,
    rows: Vec<AskRow>,
    error: Option<String>,
}

/// What a press in the Define dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
    new: bool,
    delete: bool,
    up: bool,
    down: bool,
}

/// What the boxes of a field are drawn from.
struct Boxes {
    offered: Arc<Offered>,
    languages: Arc<Vec<(String, String)>>,
    /// Whether the Name and Sort key boxes are shown.
    developer: bool,
}

/// A Calendar box: what it offers and says, and the names its parts are noted under. Types and Units of the External Data window draws it too.
pub(crate) struct CalendarBox<'a> {
    /// The names of the parts: `<name>` the box and `<name>.<code>` an entry.
    pub name: &'static str,
    /// The calendars offered, `(code, name)`.
    pub calendars: &'a [(u32, String)],
    /// The calendar whose entry shows as chosen.
    pub chosen: Option<u32>,
    /// What the box says.
    pub shown: String,
    /// A box that does not apply is shown greyed.
    pub enabled: bool,
    pub width: f32,
}

impl DiacraftApp {
    /// The dialogs' state for the window state and the tests: `null` when closed, else the shape, the fields and the one chosen.
    pub(crate) fn shape_data_state(&self) -> Value {
        let define = self.ui.shape_data.define.as_ref().map(|d| {
            let (id, set) = match &d.of {
                Defines::Shape(id) => (Some(*id), None),
                Defines::Set(name) => (None, Some(name.as_str())),
            };
            json!({
                "id": id,
                "set": set,
                "page": d.page,
                "selected": d.selected,
                "error": d.error,
                "fields": d.drafts.iter().map(|f| json!({
                    "row": f.row, "name": f.name, "label": f.label, "type": f.kind, "format": f.format, "value": f.value, "prompt": f.prompt,
                    "sort_key": f.sort_key, "invisible": f.invisible, "ask": f.ask, "lang_id": f.lang_id, "calendar": f.calendar,
                })).collect::<Vec<_>>(),
            })
        });
        let ask = self.ui.shape_data.ask.as_ref().map(|d| {
            json!({
                "id": d.id,
                "page": d.page,
                "error": d.error,
                "fields": d.rows.iter().map(|r| json!({"row": r.row, "label": r.label, "type": r.kind, "value": r.value})).collect::<Vec<_>>(),
            })
        });
        json!({
            "define": define,
            "ask": ask,
            "addSet": self.add_data_set_state(),
            "deleteSet": self.ui.shape_data.delete_set,
            "setProtected": self.ui.shape_data.set_protected,
        })
    }

    /// Whether Define Shape Data can run now, and if not why.
    pub(crate) fn define_data_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("shapedata.define")?;
        if self.shapes_selected().is_none() {
            return Err("select a shape to define its shape data".to_owned());
        }
        Ok(())
    }

    /// What `shapedata.types` offers a dialog on the shape's page `page` with the fields `drafts`: asked each time the dialog opens, because a number's examples are in the unit of the page and
    /// a date field's Calendar list holds the calendar the field has. One question for the page, and one more for each other calendar the fields hold (the table has fourteen).
    fn data_types(&mut self, page: u32, drafts: &[Draft]) -> Offered {
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let calendars_of = |answer: &Value| -> Vec<(u32, String)> {
            let named = |c: &Value| -> Option<(u32, String)> { Some((u32::try_from(c.get("code").and_then(Value::as_u64)?).ok()?, text(c, "name"))) };
            answer.get("date_calendars").and_then(Value::as_array).map(|list| list.iter().filter_map(named).collect()).unwrap_or_default()
        };
        let mut offered = Offered::default();
        if let Ok(answer) = self.session.execute("shapedata.types", &json!({"page": page})) {
            offered.types = answer.get("types").and_then(Value::as_array).map_or_else(Vec::new, |list| {
                list.iter()
                    .map(|t| {
                        let live = |key: &str| t.get("live").and_then(|l| l.get(key)).and_then(Value::as_bool).unwrap_or(false);
                        TypeInfo {
                            id: text(t, "id"),
                            label: text(t, "label"),
                            list: t.get("list").and_then(Value::as_bool).unwrap_or(false),
                            formats: t
                                .get("formats")
                                .and_then(Value::as_array)
                                .map(|f| f.iter().map(|p| (text(p, "picture"), text(p, "label"))).collect())
                                .unwrap_or_default(),
                            live: Live { language: live("language"), calendar: live("calendar"), list_formats: live("list_formats") },
                        }
                    })
                    .collect()
            });
            offered.calendars.insert(0, calendars_of(&answer));
        }
        let held: BTreeSet<u32> = drafts.iter().map(|d| calendar_key(d.was_calendar)).filter(|n| *n != 0).collect();
        for calendar in held {
            if let Ok(answer) = self.session.execute("shapedata.types", &json!({"page": page, "calendar": calendar})) {
                offered.calendars.insert(calendar, calendars_of(&answer));
            }
        }
        offered
    }

    /// Opens the dialog for the shape selected, or one of several (`define_data_target`): its fields are asked of the engine, hidden ones too. An open dialog stays.
    pub(crate) fn open_define_shape_data(&mut self) -> Result<()> {
        const ID: &str = "window.defineShapeData";
        if self.ui.shape_data.define.is_some() {
            return Ok(());
        }
        let (page, id) = self.define_data_target().ok_or_else(|| bad(ID, "select a shape to define its shape data"))?;
        self.commit_pending_text();
        let answer = self.execute("shapedata.list", &json!({"id": id, "page": page, "hidden": true}))?;
        let drafts = drafts_of(&answer);
        let name = answer.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
        self.show_define_dialog(page, Defines::Shape(id), name, drafts);
        Ok(())
    }

    /// Opens the dialog on the fields of the shape data set `name`. An open dialog stays as it is.
    pub(crate) fn open_define_data_set(&mut self, name: &str) -> Result<()> {
        const ID: &str = "window.defineShapeData";
        if self.ui.shape_data.define.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        self.commit_pending_text();
        let answer = self.execute("shapedata.sets", &json!({}))?;
        let set = answer
            .get("sets")
            .and_then(Value::as_array)
            .and_then(|sets| sets.iter().find(|s| s.get("name").and_then(Value::as_str) == Some(name)))
            .ok_or_else(|| bad(ID, format!("the drawing has no shape data set named \"{}\"", diacraft_engine::shown(name, 60))))?;
        let drafts = drafts_of(set);
        self.show_define_dialog(page, Defines::Set(name.to_owned()), name.to_owned(), drafts);
        Ok(())
    }

    fn show_define_dialog(&mut self, page: u32, of: Defines, name: String, drafts: Vec<Draft>) {
        let offered = Arc::new(self.data_types(page, &drafts));
        let drawing_language = self.session.document().map(|doc| lang::document_language(doc, None).to_string()).unwrap_or_default();
        self.ui.shape_data.define = Some(DefineDialog {
            page,
            of,
            name,
            drafts,
            selected: 0,
            offered,
            languages: Arc::new(languages()),
            language_filter: String::new(),
            drawing_language,
            error: None,
        });
    }

    pub(crate) fn close_define_shape_data(&mut self) {
        self.ui.shape_data.define = None;
    }

    /// OK: one `shapedata.define` (or `shapedata.set_define` for a set) with the draft, and the dialog closes; a refusal is said in the dialog, which stays.
    fn apply_define_shape_data(&mut self) {
        let Some(dialog) = self.ui.shape_data.define.clone() else { return };
        let fields: Vec<Value> = dialog.drafts.iter().map(|f| f.json(dialog.offered.live(&f.kind))).collect();
        let sent = match &dialog.of {
            Defines::Shape(id) => self.execute("shapedata.define", &json!({"id": id, "page": dialog.page, "fields": fields})),
            Defines::Set(name) => self.execute("shapedata.set_define", &json!({"name": name, "fields": fields})),
        };
        match sent {
            Ok(_) => self.close_define_shape_data(),
            Err(e) => {
                // A shape the set was applied to whose `LockCustProp` is on refused the whole change: the message of that, as Delete shows it, in place of a line in the dialog.
                // The engine refuses a field with `BadParams` before it looks at the lock, so only a `Failed` refusal can be the lock's.
                let protected = crate::features::data::file::is_failed(&e)
                    && match &dialog.of {
                        Defines::Set(name) => self.session.document().is_some_and(|doc| set_is_protected(doc, name).unwrap_or(false)),
                        Defines::Shape(_) => false,
                    };
                if protected {
                    self.close_define_shape_data();
                    self.ui.shape_data.set_protected = true;
                } else if let Some(open) = self.ui.shape_data.define.as_mut() {
                    open.error = Some(crate::commands::refusal::refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn define_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let developer = self.developer_mode();
        let Some(mut d) = self.ui.shape_data.define.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(340.0, 700.0);
        // Developer mode's list has three columns, so it is wider.
        let list_w = if developer { (width * 0.42).clamp(150.0, 300.0) } else { (width * 0.34).clamp(130.0, 210.0) };
        // The boxes of a field are tall: the dialog takes the room the window has, and scrolls where it has less.
        let boxes_h = (screen.height() - 230.0).clamp(220.0, 580.0);
        let mut pressed = Pressed::default();
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it: whether one is open is asked before the dialog is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        define_keys_before(ctx, list_open, &mut pressed);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("define_shape_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            define_title(ui, &t, &d);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(list_w);
                    define_fields_list(ui, &t, &mut d, developer, list_w, boxes_h, &mut seen);
                    ui.add_space(6.0);
                    define_fields_buttons(ui, &d, developer, list_w, &mut pressed, &mut seen);
                });
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.set_width(width - list_w - 24.0);
                    define_boxes(ui, &t, &mut d, developer, boxes_h, &mut seen);
                });
            });
            define_error(ui, &t, &d, &mut seen);
            define_buttons(ui, &mut pressed, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_define_seen(seen);
        define_keys_after(ctx, list_open, &mut pressed);
        define_apply_pressed(&mut d, &pressed);
        self.finish_define_dialog(d, pressed);
    }

    /// Asks for the values of the fields of shape `id` that have Ask on drop, when it has any (`shapedata.list`): the card opens over the window.
    pub(crate) fn ask_for_data(&mut self, page: u32, id: u32) {
        self.ask_for_rows(page, id, &[]);
    }

    /// The card for the fields of shape `id` named in `wanted` (in any letter case), or with none named, those that have Ask on drop. Nothing where the shape has none of them, and nothing while the
    /// card is open.
    pub(crate) fn ask_for_rows(&mut self, page: u32, id: u32, wanted: &[&str]) {
        if self.ui.shape_data.ask.is_some() {
            return;
        }
        let Ok(answer) = self.session.execute("shapedata.list", &json!({"id": id, "page": page})) else { return };
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let rows: Vec<AskRow> = answer
            .get("fields")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter(|f| {
                        if wanted.is_empty() {
                            f.get("ask").and_then(Value::as_bool).unwrap_or(false)
                        } else {
                            let row = text(f, "row");
                            wanted.iter().any(|name| name.eq_ignore_ascii_case(&row))
                        }
                    })
                    .map(|f| AskRow {
                        row: text(f, "row"),
                        label: text(f, "label"),
                        kind: text(f, "type"),
                        items: f
                            .get("items")
                            .and_then(Value::as_array)
                            .map(|i| i.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect())
                            .unwrap_or_default(),
                        prompt: text(f, "prompt"),
                        value: text(f, "shown"),
                        start: text(f, "shown"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        if rows.is_empty() {
            return;
        }
        self.ui.shape_data.ask = Some(AskDialog { page, id, remaining: Default::default(), shape: text(&answer, "name"), rows, error: None });
    }

    /// Show the first question in the batch, keeping only the IDs still to check.
    pub(crate) fn ask_for_inserted_data(&mut self, page: u32, mut ids: std::vec::IntoIter<u32>) {
        for id in ids.by_ref() {
            self.ask_for_data(page, id);
            if let Some(card) = &mut self.ui.shape_data.ask {
                card.remaining = ids;
                break;
            }
        }
    }

    pub(crate) fn close_ask_data(&mut self) {
        if let Some(card) = self.ui.shape_data.ask.take() {
            self.ask_for_inserted_data(card.page, card.remaining);
        }
    }

    /// OK: one `shapedata.set` of the values changed; a refusal is said in the card, which stays.
    fn apply_ask_data(&mut self) {
        let Some(dialog) = self.ui.shape_data.ask.clone() else { return };
        let values: Vec<Value> = dialog.rows.iter().filter(|r| r.value != r.start).map(|r| json!({"row": r.row, "value": r.value})).collect();
        if values.is_empty() {
            self.close_ask_data();
            return;
        }
        match self.execute("shapedata.set", &json!({"id": dialog.id, "page": dialog.page, "values": values})) {
            Ok(_) => self.close_ask_data(),
            Err(e) => {
                if let Some(open) = self.ui.shape_data.ask.as_mut() {
                    open.error = Some(crate::commands::refusal::refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn ask_data_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.shape_data.ask.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(280.0, 420.0);
        let mut pressed = Pressed::default();
        let typing = ctx.text_edit_focused();
        // A list that is open closes on Escape in the frame it is pressed, before the card could see it: whether one is open is asked before the card is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("ask_shape_data_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = if d.shape.is_empty() {
                tl!("Shape Data").to_owned()
            } else {
                filled(tl!("Shape Data - {name}"), &[("name", &diacraft_engine::shown(&d.shape, 40))])
            };
            ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            ask_rows(ui, &t, &mut d, &mut seen);
            ask_error_and_buttons(ui, &t, &d, &mut pressed, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_ask_seen(seen);
        ask_keys(ctx, typing, list_open, &mut pressed);
        self.finish_ask_dialog(d, pressed);
    }

    /// The dialogs of Shape Data over the window.
    pub(crate) fn shape_data_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.shape_data.define.is_some() {
            self.define_data_dialog(ctx, t);
        }
        if self.ui.shape_data.ask.is_some() {
            self.ask_data_dialog(ctx, t);
        }
        self.data_set_dialogs(ctx, t);
        self.data_graphic_delete_card(ctx, t);
        self.rename_data_graphic_dialog(ctx, t);
    }
}

/// The calendar a field holds, as its Calendar list is asked for: its number when the engine names it, and 0 for none or for a number past the table, whose list is the same.
fn calendar_key(held: Option<u32>) -> u32 {
    held.filter(|n| calendar_name(*n).is_some()).unwrap_or(0)
}

/// The name `shapedata.define` gives the field `draft`, which is added to the names `taken` (lower case).
fn given_name(draft: &Draft, taken: &mut HashSet<String>) -> String {
    let name = if draft.name.trim().is_empty() { new_field_name(&draft.label, taken) } else { draft.name.trim().to_owned() };
    taken.insert(name.to_lowercase());
    name
}

/// The fields of a draft, from the `fields` of what `shapedata.list` says of a shape or `shapedata.sets` of a set.
fn drafts_of(answer: &Value) -> Vec<Draft> {
    answer.get("fields").and_then(Value::as_array).map(|list| list.iter().map(Draft::of).collect()).unwrap_or_default()
}

fn at_least_one(d: &DefineDialog) -> bool {
    d.selected < d.drafts.len()
}

/// The rectangles of the three columns of a row `rect`.
fn columns(rect: egui::Rect) -> impl Iterator<Item = (usize, egui::Rect)> {
    let mut left = rect.left();
    COLUMNS.iter().enumerate().map(move |(at, (_, _, part))| {
        let cell = egui::Rect::from_min_size(egui::pos2(left, rect.top()), vec2(rect.width() * part, rect.height()));
        left = cell.right();
        (at, cell)
    })
}

/// The headings over the list's columns.
fn column_header(ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    for (at, cell) in columns(rect) {
        let Some((key, words, _)) = COLUMNS.get(at) else { continue };
        let words = text(words);
        ui.painter_at(cell).text(egui::pos2(cell.left() + 8.0, cell.center().y), Align2::LEFT_CENTER, words, theme::font(size::LABEL), t.text_dim);
        ui.interact(cell, ui.scope_id().with(key), Sense::hover()).widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
        seen.push(((*key).to_owned(), cell, true));
    }
}

/// A selectable row of the list in developer mode: the field's label, name and sort key, each cut at the edge of its column. → whether it was pressed.
fn column_row(ui: &mut Ui, t: &Tokens, cells: [&str; 3], on: bool, key: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    // An overlay's rows sense the drag as well as the click, so that a press on one never reaches the drawing under the dialog.
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, cells.join(", ")));
    let painter = ui.painter_at(rect);
    if on {
        painter.rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    for ((_, cell), text) in columns(rect).zip(cells) {
        ui.painter_at(cell.shrink2(vec2(2.0, 0.0))).text(
            egui::pos2(cell.left() + 8.0, cell.center().y),
            Align2::LEFT_CENTER,
            text,
            theme::font(size::LABEL),
            t.text,
        );
    }
    seen.push((key, rect, true));
    resp.clicked()
}

/// What a Calendar box says of calendar `code`: its name among those offered or the engine's, and Unknown for a number neither names.
pub(crate) fn calendar_shown(calendars: &[(u32, String)], code: u32) -> String {
    calendars
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| calendar_name(code).map_or_else(|| filled(tl!("Unknown ({number})"), &[("number", &code.to_string())]), str::to_owned))
}

/// Draws the Calendar box. → the calendar picked in this frame.
pub(crate) fn calendar_combo(ui: &mut Ui, this: &CalendarBox<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<u32> {
    let mut picked = None;
    let out = ui
        .add_enabled_ui(this.enabled, |ui| {
            let combo = egui::ComboBox::from_id_salt((this.name, "calendar"))
                .selected_text(RichText::new(this.shown.as_str()).font(theme::font(size::LABEL)))
                .width(this.width);
            combo.show_ui(ui, |ui| {
                for (code, name) in this.calendars {
                    let resp = ui.selectable_label(this.chosen == Some(*code), name);
                    seen.push((format!("{}.{code}", this.name), resp.rect, true));
                    if resp.clicked() {
                        picked = Some(*code);
                    }
                }
            })
        })
        .inner;
    out.response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, this.enabled, tl!("Calendar"));
        info.current_text_value = Some(this.shown.clone());
        info
    });
    seen.push((this.name.to_owned(), out.response.rect, this.enabled));
    picked
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/dialogs/shape_data/kani_proofs.rs"]
mod kani_proofs;
