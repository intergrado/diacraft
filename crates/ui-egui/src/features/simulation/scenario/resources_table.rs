//! The table of the drawing's resources in the Simulation pane: what a scenario gives each of them, and the box that a value is typed in.

use std::sync::Arc;

use diacraft_i18n::{filled, reason, tl};
use egui::{Align, EventFilter, Id, Key, Layout, Modifiers, Rect, Response, RichText, ScrollArea, Sense, TextEdit, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::features::comments::text_button;
use crate::features::simulation::checked::Checked;
use crate::help::ScreenTips as _;
use crate::panes::measure::read_number;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The most rows that a frame draws: a drawing can hold thousands of resources.
const MOST_ROWS: usize = 300;
/// The most quantity of a resource.
const MOST_QUANTITY: u64 = 1_000_000;
/// The height of a row and the widths of the three columns of values. They fit the pane as it opens, 280 points wide.
const ROW_H: f32 = 22.0;
const VALUE_W: [f32; 3] = [56.0, 76.0, 100.0];
/// The parameters of the columns by the keys of `simulation.set` and `simulation.values`, and by BPSim's names.
const KEYS: [(&str, &str); 3] = [("quantity", "Quantity"), ("cost", "FixedCost"), ("unit_cost", "UnitCost")];

/// What the table shows, for what it was read of.
pub(crate) struct ResourceTable {
    /// The drawing, its revision and the scenario that the table was read of.
    read: (u64, u64, Option<String>),
    rows: Vec<Row>,
    /// The code of the currency of the costs.
    currency: String,
    /// The unit of the times of the scenario, by the word of the commands.
    unit: String,
    /// Why nothing could be read.
    error: Option<String>,
}

struct Row {
    number: u64,
    name: String,
    kind: String,
    /// Quantity, fixed cost and cost per unit of time.
    values: [Held; 3],
}

/// A value of a resource: as shown, and where it comes from.
struct Held {
    shown: String,
    from: Source,
    /// What the file holds that no run reads.
    unread: Option<String>,
}

/// Where a value comes from, by the words of `simulation.values`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Own,
    Inherited,
    Default,
}

/// The cell that has a box to type in.
pub(crate) struct CellEdit {
    resource: u64,
    column: usize,
    text: String,
    /// What the box held when it opened: the same again writes nothing.
    initial: String,
    focus: bool,
    /// Where the box is drawn: a click outside of it ends the edit.
    area: Rect,
}

impl ResourceTable {
    /// The table that the answers of `bpmn.resources`, `simulation.scenario` and `simulation.values` make.
    fn of(read: (u64, u64, Option<String>), listed: &Value, settings: &Value, values: std::result::Result<Value, String>) -> ResourceTable {
        let (values, error) = match values {
            Ok(values) => (values, None),
            Err(why) => (Value::Null, Some(why)),
        };
        let row = |one: &Value| {
            let number = one["resource"].as_u64()?;
            let held = |column: usize| value_of(&values, number, KEYS[column]);
            Some(Row {
                number,
                name: one["name"].as_str().unwrap_or_default().to_owned(),
                kind: one["kind"].as_str().unwrap_or_default().to_owned(),
                values: [held(0), held(1), held(2)],
            })
        };
        ResourceTable {
            read,
            rows: listed["resources"].as_array().into_iter().flatten().filter_map(row).take(MOST_ROWS).collect(),
            currency: settings["currency"].as_str().unwrap_or("USD").to_owned(),
            unit: settings["time_unit"].as_str().unwrap_or("min").to_owned(),
            error,
        }
    }

    /// The headings of the three columns of values, which name the currency and the unit of the scenario.
    fn headings(&self) -> [String; 3] {
        let currency = &[("currency", self.currency.as_str())];
        let per_unit = match self.unit.as_str() {
            // i18n: A column of a table of resources: what one of them costs for each year of work. The place holds a currency such as USD.
            "year" => tl!("Cost ({currency}) per year"),
            // i18n: A column of a table of resources: what one of them costs for each day of work. The place holds a currency such as USD.
            "day" => tl!("Cost ({currency}) per day"),
            // i18n: A column of a table of resources: what one of them costs for each hour of work. The place holds a currency such as USD.
            "hour" => tl!("Cost ({currency}) per hour"),
            // i18n: A column of a table of resources: what one of them costs for each second of work. The place holds a currency such as USD.
            "s" => tl!("Cost ({currency}) per second"),
            // i18n: A column of a table of resources: what one of them costs for each millisecond of work. The place holds a currency such as USD.
            "ms" => tl!("Cost ({currency}) per millisecond"),
            // i18n: A column of a table of resources: what one of them costs for each minute of work. The place holds a currency such as USD.
            _ => tl!("Cost ({currency}) per minute"),
        };
        [
            // i18n: A column of a table of resources: how many of a resource there are.
            tl!("Quantity").to_string(),
            // i18n: A column of a table of resources: what one of them costs each time it is used. The place holds a currency such as USD.
            filled(tl!("Fixed cost ({currency})"), currency),
            filled(per_unit, currency),
        ]
    }
}

impl DiacraftApp {
    /// The resources under the findings while no shape is selected. Below level 3 they are under a fold that says which level uses them.
    pub(in crate::features::simulation) fn simulation_resources(&mut self, ui: &mut Ui, t: &Tokens, checked: &Checked) {
        if checked.unreadable.is_some() || !self.ui.edit.selection().is_empty() {
            return;
        }
        let scenario = checked.scenario.as_ref().map(|one| one.id.clone());
        let table = self.resource_table(scenario);
        if checked.level >= 3 {
            // i18n: The heading of the people and tools of a process.
            widgets::dim_heading(ui, t, tl!("Resources"));
            self.resource_rows(ui, t, &table);
            return;
        }
        // i18n: The heading of a part of the pane that is folded away: the people and tools of a process, which only the third level of a simulation uses.
        let fold = egui::CollapsingHeader::new(RichText::new(tl!("Resources, which level 3 uses")).font(theme::font(size::LABEL)))
            .id_salt("simulation_resources_fold")
            .show(ui, |ui| self.resource_rows(ui, t, &table));
        self.note("simulation.resources.fold", fold.header_response.rect, true);
    }

    /// The table of `scenario` as things stand, read again when the drawing, its revision or the scenario is another.
    fn resource_table(&mut self, scenario: Option<String>) -> Arc<ResourceTable> {
        let read = (self.ui.generation, self.session.revision(), scenario);
        if let Some(table) = self.ui.simulation.resources.as_ref().filter(|table| table.read == read) {
            return table.clone();
        }
        let listed = self.session.execute("bpmn.resources", &json!({})).unwrap_or(Value::Null);
        let id = read.2.as_ref().map(|id| json!({"scenario": id}));
        let settings = id.as_ref().and_then(|p| self.session.execute("simulation.scenario", p).ok()).unwrap_or(Value::Null);
        let values = self.session.execute("simulation.values", &id.unwrap_or_else(|| json!({}))).map_err(|e| refusal_words(&e));
        let table = Arc::new(ResourceTable::of(read, &listed, &settings, values));
        self.ui.simulation.resources = Some(table.clone());
        table
    }

    fn resource_rows(&mut self, ui: &mut Ui, t: &Tokens, table: &ResourceTable) {
        if let Some(why) = &table.error {
            ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
        if table.rows.is_empty() {
            self.no_resources(ui, t);
            return;
        }
        ScrollArea::horizontal().id_salt("simulation_resources_table").show(ui, |ui| {
            let headings = table.headings();
            self.resource_headings(ui, t, &headings);
            for (at, row) in table.rows.iter().enumerate() {
                self.resource_row(ui, t, table, (at, row), &headings);
            }
        });
    }

    fn no_resources(&mut self, ui: &mut Ui, t: &Tokens) {
        // i18n: A process has no people and tools yet.
        let words = tl!("This drawing has no resources yet.");
        ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).wrap());
        // i18n: A button: opens the list of the people and tools of the drawing, where one is added.
        let button = text_button(ui, t, tl!("Resources..."), true);
        self.note("simulation.resources.open", button.rect, true);
        if button.clicked() {
            self.execute_or_say("window.resources", &json!({}));
        }
    }

    fn resource_headings(&mut self, ui: &mut Ui, t: &Tokens, headings: &[String; 3]) {
        ui.horizontal(|ui| {
            for (column, (heading, width)) in headings.iter().zip(VALUE_W).enumerate() {
                let inner = ui.allocate_ui_with_layout(vec2(width, 30.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width);
                    ui.add(egui::Label::new(RichText::new(heading).font(theme::font(size::LABEL - 1.0)).color(t.text_dim)).wrap())
                });
                self.note(format!("simulation.resources.heading.{column}"), inner.inner.rect, true);
            }
        });
    }

    /// A resource: a line with its name and kind, and its three values under the headings.
    fn resource_row(&mut self, ui: &mut Ui, t: &Tokens, table: &ResourceTable, (at, row): (usize, &Row), headings: &[String; 3]) {
        let kind = match row.kind.as_str() {
            // i18n: The kind of a resource: a thing, such as a truck.
            "entity" => tl!("Entity"),
            // i18n: The kind of a resource: a role that people have, such as "Clerk".
            _ => tl!("Role"),
        };
        // i18n: The line over the values of a resource: its name, and in brackets whether it is a role or a thing.
        let line = filled(tl!("{name} ({kind})"), &[("name", row.name.as_str()), ("kind", kind)]);
        ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text)).truncate());
        ui.horizontal(|ui| {
            for (column, heading) in headings.iter().enumerate() {
                self.value_cell(ui, t, table, (at, row), (column, heading));
            }
        });
    }

    /// One value: a box while it is edited, else a cell that opens it.
    fn value_cell(&mut self, ui: &mut Ui, t: &Tokens, table: &ResourceTable, (at, row): (usize, &Row), (column, heading): (usize, &str)) {
        let id = cell_id(row.number, column);
        let (rect, _) = ui.allocate_exact_size(vec2(VALUE_W[column], ROW_H), Sense::hover());
        let is_edited = self.ui.simulation.editing.as_ref().is_some_and(|edit| (edit.resource, edit.column) == (row.number, column));
        if is_edited {
            self.resource_box(ui, table, (rect, id), &format!("{}, {heading}", row.name));
            return;
        }
        let value = &row.values[column];
        let response = ui.interact(rect, id, Sense::click());
        let name = cell_name(&row.name, heading, value);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        paint_cell(ui, t, &response, value);
        let key = KEYS[column].0;
        self.note(format!("simulation.resource.{}.{key}", row.number), rect, true);
        if response.has_focus() {
            // The arrow keys move among the cells of the table, and nowhere else.
            let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, keep));
            move_on(ui, table, (at, column));
        }
        let response = match &value.unread {
            Some(why) => response.screen_tip(reason(why)),
            None => response,
        };
        if response.clicked() {
            let shown = value.shown.clone();
            self.ui.simulation.editing =
                Some(CellEdit { resource: row.number, column, text: shown.clone(), initial: shown, focus: true, area: Rect::NOTHING });
            ui.ctx().request_repaint();
        }
    }

    /// The box over a cell: Enter and leaving it write what it holds, Escape takes it away.
    fn resource_box(&mut self, ui: &mut Ui, table: &ResourceTable, (rect, cell): (Rect, Id), label: &str) {
        let Some(mut edit) = self.ui.simulation.editing.take() else { return };
        let id = cell.with("box");
        let text = TextEdit::singleline(&mut edit.text).id(id).font(theme::font(size::LABEL)).char_limit(30).desired_width(rect.width());
        let response = ui.put(rect, text);
        widgets::name_text_box(&response, true, label);
        edit.area = rect;
        if std::mem::take(&mut edit.focus) {
            response.request_focus();
            ui.ctx().request_repaint();
        }
        let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, ..EventFilter::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, keep));
        if response.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            ui.memory_mut(|m| m.request_focus(cell));
            return;
        }
        if response.lost_focus() {
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                ui.memory_mut(|m| m.request_focus(cell));
            }
            self.write_cell(table, &edit);
            return;
        }
        self.ui.simulation.editing = Some(edit);
    }

    /// Ends the edit of the table when a click lands outside of its box, or an assistive program presses another node, before anything that is pressed acts.
    pub(crate) fn flush_table_cell(&mut self, ctx: &egui::Context) {
        let clicked = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
        let away = self.ui.simulation.editing.as_ref().is_some_and(|edit| {
            clicked.is_some_and(|at| !edit.area.contains(at))
                || crate::panes::fields::pressed_away_from(ctx, cell_id(edit.resource, edit.column).with("box"))
        });
        if away {
            self.finish_table_cell();
        }
    }

    /// Writes what the open box of the table holds, and takes the box away.
    pub(crate) fn finish_table_cell(&mut self) {
        let Some(edit) = self.ui.simulation.editing.take() else { return };
        if let Some(table) = self.ui.simulation.resources.clone() {
            self.write_cell(&table, &edit);
        }
    }

    /// Writes what the box holds, one undo step, into the scenario of the table. An empty box takes the value of the scenario out.
    fn write_cell(&mut self, table: &ResourceTable, edit: &CellEdit) {
        if edit.text == edit.initial {
            return;
        }
        let value = match typed(&edit.text, edit.column) {
            Ok(value) => value,
            Err(why) => {
                self.set_notice(why);
                return;
            }
        };
        let mut params = Map::new();
        params.insert("resource".to_owned(), json!(edit.resource));
        params.insert(KEYS[edit.column].0.to_owned(), value);
        params.extend(table.read.2.as_ref().map(|id| ("scenario".to_owned(), json!(id))));
        if let Err(why) = self.execute("simulation.set", &Value::Object(params)) {
            self.say_failure(&why);
        }
    }
}

/// What a box of the column holds as a value of `simulation.set`, null for an empty one, or why it is none.
fn typed(text: &str, column: usize) -> std::result::Result<Value, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(Value::Null);
    }
    if column == 0 {
        let count = text.parse::<u64>().ok().filter(|count| *count <= MOST_QUANTITY);
        return count.map(|count| json!(count)).ok_or_else(|| tl!("A quantity is a whole number from 0 to 1,000,000."));
    }
    read_number(text).map(|cost| json!(cost)).ok_or_else(|| tl!("A cost is from 0 to 1,000,000,000,000,000."))
}

/// What the answer of `simulation.values` says of one value of the resource of that number.
fn value_of(values: &Value, number: u64, (key, parameter): (&str, &str)) -> Held {
    let of = |one: &&Value| one["resource"].as_u64() == Some(number);
    let found = values["values"].as_array().into_iter().flatten().find(of).map(|one| &one[key]);
    let value = found.and_then(|value| value["value"].as_f64()).unwrap_or(0.0);
    let from = match found.and_then(|value| value["from"].as_str()) {
        Some("scenario") => Source::Own,
        Some("inherited") => Source::Inherited,
        _ => Source::Default,
    };
    let unread = values["unread"].as_array().into_iter().flatten().filter(of).find(|one| one["parameter"].as_str() == Some(parameter));
    Held { shown: crate::dialogs::page_setup::number_text(value), from, unread: unread.and_then(|one| one["what"].as_str().map(str::to_owned)) }
}

/// What a screen reader says of a cell: the resource, the column with its unit, and the value.
fn cell_name(resource: &str, heading: &str, value: &Held) -> String {
    let shown: &[(&str, &str)] = &[("value", &value.shown)];
    let said = match value.from {
        Source::Own => value.shown.clone(),
        // i18n: A value of a table that another scenario of the drawing gives.
        Source::Inherited => filled(tl!("{value}, inherited"), shown),
        // i18n: A value of a table that nobody has set, which is the value that is used then.
        Source::Default => filled(tl!("{value}, not set"), shown),
    };
    format!("{resource}, {heading}: {said}")
}

fn cell_id(number: u64, column: usize) -> Id {
    Id::unique(("simulation.resource", number, column))
}

/// Moves the keyboard to the cell that an arrow key asks for, if there is one.
fn move_on(ui: &Ui, table: &ResourceTable, (at, column): (usize, usize)) {
    let target = ui.input_mut(|i| {
        let mut pressed = |key: Key| i.consume_key(Modifiers::NONE, key);
        if pressed(Key::ArrowUp) {
            return at.checked_sub(1).map(|at| (at, column));
        }
        if pressed(Key::ArrowDown) {
            return Some((at.saturating_add(1), column));
        }
        if pressed(Key::ArrowLeft) {
            return column.checked_sub(1).map(|column| (at, column));
        }
        pressed(Key::ArrowRight).then(|| (at, column.saturating_add(1)))
    });
    let next = target.filter(|(_, column)| *column < KEYS.len()).and_then(|(at, column)| table.rows.get(at).map(|row| (row.number, column)));
    if let Some((number, column)) = next {
        ui.memory_mut(|m| m.request_focus(cell_id(number, column)));
    }
}

/// A value, dim when nobody has set it.
fn paint_cell(ui: &Ui, t: &Tokens, response: &Response, value: &Held) {
    let rect = response.rect;
    widgets::paint_button_bg(ui, rect, response, true, false, t, 3);
    let ink = if value.from == Source::Default || value.unread.is_some() { t.text_dim } else { t.text };
    let place = egui::pos2(rect.left() + 3.0, rect.center().y);
    ui.painter().with_clip_rect(rect).text(place, egui::Align2::LEFT_CENTER, &value.shown, theme::font(size::LABEL), ink);
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/scenario/resources_table/tests.rs"]
mod tests;
