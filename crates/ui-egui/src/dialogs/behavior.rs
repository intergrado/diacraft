//! The Behavior dialog: Developer › Shape Design › Behavior.
//!
//! The Behavior tab has the boxes (`behavior_tab.rs`), the Double-Click tab says what a double click does (`double_click_tab.rs`), the Connector tab, for
//! connectors only, sets their routing and jumps (`connector_tab.rs`) and the Placement tab how a shape is laid out (`placement_tab.rs`). Every box is a cell of the
//! shape's own, read by `shape.behavior` (what each shape holds, and the boxes that fit it) and written by `shape.set_behavior`. It opens on the selection: a box is
//! ticked when every shape it fits has the value, clear when none has and mixed when they differ, and a choice shows no mark when the shapes differ; a box that fits
//! none of the shapes is greyed, with a tip that says what it is for. OK writes each box the person changed to the shapes it fits that do not hold the value already:
//! one `shape.set_behavior`, or one `command.batch` of them when the boxes fit different shapes, in one undo step, "Behavior Properties", and none when nothing changed.
//! Cancel and Escape write nothing.

mod behavior_tab;
mod connector_tab;
mod double_click_tab;
mod placement_tab;
pub(crate) mod rows;

use std::collections::BTreeMap;

use diacraft_engine::{EngineError, Result};
use diacraft_i18n::{nc_, tl};
use egui::{Context, Id, RichText, Sense, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::commands::refusal::refusal_words;
use crate::features::format::Pressed;
use crate::window::theme::{self, Tokens, size};

/// The keys of the Double-Click tab, which OK writes together.
const CLICK_KEYS: [&str; 4] = ["double_click", "help_text", "goto_page", "new_window"];

/// The keys of the Connector tab, which `shape.behavior` answers under `connector`.
const CONNECTOR_KEYS: [&str; 6] = ["route_style", "direction", "appearance", "reroute", "jump_add", "jump_style"];

/// The keys of the style list and its direction, which OK writes together.
const STYLE_KEYS: [&str; 2] = ["route_style", "direction"];

/// The keys of the Placement tab.
const PLACEMENT_KEYS: [&str; 7] = ["placement", "do_not_move", "allow_on_top", "plow", "no_move_on_drop", "route_through_x", "route_through_y"];

/// Every key the dialog writes, in the order the tabs list them.
const KEYS: [&str; 31] = [
    "interaction",
    "show_handles",
    "show_control_handles",
    "show_box",
    "in_group",
    "can_be_split",
    "splits",
    "non_printing",
    "joins_groups",
    "select",
    "own_content",
    "edit_group_text",
    "snap_to_members",
    "takes_drops",
    "double_click",
    "help_text",
    "goto_page",
    "new_window",
    "route_style",
    "direction",
    "appearance",
    "reroute",
    "jump_add",
    "jump_style",
    "placement",
    "do_not_move",
    "allow_on_top",
    "plow",
    "no_move_on_drop",
    "route_through_x",
    "route_through_y",
];

/// The Behavior dialog while it is open.
#[derive(Clone, Debug, Default)]
pub(crate) struct BehaviorDialog {
    /// The shapes it was opened on, and their page.
    ids: Vec<u32>,
    page: u32,
    /// What `shape.behavior` said of each: its `id`, each box's value and the `fits` list.
    shapes: Vec<Value>,
    /// What the person made of each box: a key is absent when it is left as it showed.
    draft: BTreeMap<&'static str, Value>,
    /// What the engine said when OK failed.
    error: Option<String>,
    /// The tab shown.
    tab: Tab,
    /// The names of the drawing's pages, in the order they are numbered.
    pages: Vec<String>,
}

/// A tab of the dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Behavior,
    DoubleClick,
    Connector,
    Placement,
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Press {
    ok: bool,
    cancel: bool,
}

/// What the dialog drew, for the tests: each control's name, place and whether it is live.
type Seen = Vec<(String, egui::Rect, bool)>;

impl BehaviorDialog {
    /// The shapes the control of `key` is for.
    fn fitting<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Value> + 'a {
        self.shapes.iter().filter(move |shape| fits_key(shape, key))
    }

    /// Whether the control fits some shape selected.
    fn live(&self, key: &str) -> bool {
        self.fitting(key).next().is_some()
    }

    /// What a tick box shows: the person's choice, else what the shapes it fits agree on, else mixed.
    fn tick(&self, key: &str) -> Pressed {
        if let Some(on) = self.draft.get(key).and_then(Value::as_bool) {
            return if on { Pressed::On } else { Pressed::Off };
        }
        let (mut on, mut off) = (0usize, 0usize);
        for shape in self.fitting(key) {
            if shape.get(key).and_then(Value::as_bool).unwrap_or(false) {
                on += 1;
            } else {
                off += 1;
            }
        }
        match (on, off) {
            (0, _) => Pressed::Off,
            (_, 0) => Pressed::On,
            _ => Pressed::Part,
        }
    }

    /// What a list shows: the person's choice, else the word the shapes it fits agree on, else none.
    fn chosen(&self, key: &str) -> Option<String> {
        if let Some(word) = self.draft.get(key).and_then(Value::as_str) {
            return Some(word.to_owned());
        }
        let mut words = self.fitting(key).filter_map(|shape| value_of(shape, key).and_then(Value::as_str));
        let first = words.next()?;
        words.all(|word| word == first).then(|| first.to_owned())
    }

    /// The calls OK makes, each the boxes that changed for the shapes they fit that do not hold the value: grouped by those shapes, the boxes in the tabs' order.
    fn changes(&self) -> Vec<(Vec<u32>, Map<String, Value>)> {
        let mut by_shapes: BTreeMap<Vec<u32>, Map<String, Value>> = BTreeMap::new();
        for key in KEYS.into_iter().filter(|key| !CLICK_KEYS.contains(key) && !STYLE_KEYS.contains(key)) {
            let Some(want) = self.draft.get(key) else { continue };
            // The Interaction style fits a shape by the way that is asked for, not by the control alone.
            let takes = |shape: &&Value| key != "interaction" || want.as_str().is_some_and(|word| may_be(shape, word));
            let fitting = self.fitting(key).filter(takes).filter(|shape| value_of(shape, key) != Some(want));
            let ids: Vec<u32> = fitting.filter_map(|shape| id_of(shape, "id")).collect();
            if !ids.is_empty() {
                by_shapes.entry(ids).or_default().insert(key.to_owned(), want.clone());
            }
        }
        for (ids, words) in self.click_changes().into_iter().chain(self.style_changes()) {
            by_shapes.entry(ids).or_default().extend(words);
        }
        by_shapes.into_iter().collect()
    }

    /// What the Interaction style shows: `Some(true)` when every shape selected is a line (a connector, which is the one the box `can_be_split` fits), `Some(false)` when none is, and `None` when they differ.
    fn is_line(&self) -> Option<bool> {
        let lines = self.fitting("can_be_split").count();
        match lines {
            0 => Some(false),
            n if n == self.shapes.len() => Some(true),
            _ => None,
        }
    }

    /// The place the person's choice of a box is kept: a key only the tabs' own keys name.
    fn draft_slot(&mut self, key: &str) -> Option<&mut Value> {
        let key: &'static str = KEYS.iter().copied().find(|k| *k == key)?;
        Some(self.draft.entry(key).or_insert(Value::Null))
    }
}

impl DiacraftApp {
    /// The dialog for the window state and tests: `null` when it is closed, else the shapes, the tab, what each box shows (`true`, `false` or `"mixed"`), what each list
    /// shows (its word, or `null` when the shapes differ), what each text box shows and which controls are live.
    pub(crate) fn behavior_state(&self) -> Value {
        let Some(d) = &self.ui.behavior else { return Value::Null };
        let (mut boxes, mut choices, mut texts, mut live) = (Map::new(), Map::new(), Map::new(), Map::new());
        for key in KEYS {
            live.insert(key.to_owned(), json!(d.live(key)));
            let word = |shown: Option<String>| shown.map_or(Value::Null, Value::String);
            match key {
                "in_group" | "select" | "own_content" | "double_click" | "placement" | "plow" | "route_style" | "appearance" | "reroute"
                | "jump_add" | "jump_style" => {
                    choices.insert(key.to_owned(), word(d.chosen(key)));
                }
                "interaction" => {
                    choices.insert(key.to_owned(), word(d.interaction_shown()));
                }
                "direction" => {
                    choices.insert(key.to_owned(), word(d.direction_shown()));
                }
                "help_text" => {
                    texts.insert(key.to_owned(), word(d.chosen(key)));
                }
                "goto_page" => {
                    texts.insert(key.to_owned(), word(d.page_shown()));
                }
                _ => {
                    let shown = match d.tick(key) {
                        Pressed::On => json!(true),
                        Pressed::Off => json!(false),
                        Pressed::Part => json!("mixed"),
                    };
                    boxes.insert(key.to_owned(), shown);
                }
            }
        }
        let tab = tab_word(d.tab);
        json!({"ids": d.ids, "page": d.page, "tab": tab, "boxes": boxes, "choices": choices, "text": texts, "live": live, "error": d.error})
    }

    /// Opens the dialog on the shapes selected, each box showing what their cells say (`shape.behavior`). An open dialog stays as it is.
    pub(crate) fn open_behavior(&mut self) -> Result<()> {
        const ID: &str = "window.behavior";
        if self.ui.behavior.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let ids: Vec<u32> = self.ui.edit.selection().to_vec();
        if ids.is_empty() {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: "nothing is selected".to_owned() });
        }
        let answer = self.execute("shape.behavior", &json!({"ids": ids, "page": page}))?;
        let shapes = answer.get("shapes").and_then(Value::as_array).cloned().unwrap_or_default();
        let pages = self.session().document().map(|doc| doc.numbered_pages().map(|p| p.name.to_string()).collect()).unwrap_or_default();
        self.ui.behavior = Some(BehaviorDialog { ids, page, shapes, pages, ..BehaviorDialog::default() });
        Ok(())
    }

    pub(crate) fn close_behavior(&mut self) {
        self.ui.behavior = None;
    }

    /// OK: the boxes that changed, in one `shape.set_behavior` or one batch of them, and the dialog closes; nothing changed, nothing is sent. A failure stays in the dialog.
    fn apply_behavior(&mut self) {
        let Some(dialog) = &self.ui.behavior else { return };
        let calls = dialog.changes();
        let page = dialog.page;
        let params: Vec<Value> = calls
            .into_iter()
            .map(|(ids, mut keys)| {
                keys.insert("ids".to_owned(), json!(ids));
                keys.insert("page".to_owned(), json!(page));
                Value::Object(keys)
            })
            .collect();
        let result = match params.as_slice() {
            [] => {
                self.close_behavior();
                return;
            }
            [one] => self.execute("shape.set_behavior", one),
            many => {
                let commands: Vec<Value> = many.iter().map(|p| json!({"command": "shape.set_behavior", "params": p})).collect();
                self.execute("command.batch", &json!({"commands": commands, "label": nc_!("command", "Behavior Properties")}))
            }
        };
        match result {
            Ok(_) => self.close_behavior(),
            Err(e) => {
                if let Some(d) = self.ui.behavior.as_mut() {
                    d.error = Some(refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn behavior_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.behavior.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(280.0, 460.0);
        let content_h = (screen.height() - 160.0).clamp(140.0, 760.0);
        let mut pressed = Press::default();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            pressed.ok = true;
        }
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("behavior_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Behavior"));
            ui.add_space(6.0);
            tabs(ui, &t, &mut dialog, &mut seen);
            ui.add_space(6.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            // The list is longer than the card holds, so the card is as high as it may be from the first frame, and does not grow by the frame as it is measured.
            egui::ScrollArea::vertical()
                .id_salt(("behavior_content", tab_word(dialog.tab)))
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let inner = ui.available_width();
                    ui.set_width(inner);
                    match dialog.tab {
                        Tab::Behavior => behavior_tab::draw(ui, &t, &mut dialog, &mut seen),
                        Tab::DoubleClick => double_click_tab::draw(ui, &t, &mut dialog, &mut seen),
                        Tab::Connector => connector_tab::draw(ui, &t, &mut dialog, &mut seen),
                        Tab::Placement => placement_tab::draw(ui, &t, &mut dialog, &mut seen),
                    }
                });
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "behavior", None);
                for (label, key, ok) in [(tl!("OK"), "behavior.ok", true), (tl!("Cancel"), "behavior.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            pressed.cancel = true;
        }
        self.ui.behavior = Some(dialog);
        if pressed.cancel {
            self.close_behavior();
        } else if pressed.ok {
            self.apply_behavior();
        }
    }
}

/// What shape `shape` holds of `key`, `None` where it holds nothing. The Connector tab's lists are answered under `connector`.
fn value_of<'a>(shape: &'a Value, key: &str) -> Option<&'a Value> {
    let held = if CONNECTOR_KEYS.contains(&key) { shape.get("connector")?.get(key) } else { shape.get(key) };
    held.filter(|value| !value.is_null())
}

/// Whether the control of `key` is for `shape`: the Double-Click tab's by its choice, which a guide has none of, the Placement tab's by `placement_fits`, and a box of
/// the Behavior tab by `fits`.
fn fits_key(shape: &Value, key: &str) -> bool {
    if CLICK_KEYS.contains(&key) {
        return value_of(shape, "double_click").is_some();
    }
    if key == "interaction" {
        return may_be(shape, "line") || may_be(shape, "box");
    }
    if CONNECTOR_KEYS.contains(&key) {
        return is_connector(shape);
    }
    if PLACEMENT_KEYS.contains(&key) {
        return shape.get("placement_fits").and_then(Value::as_bool).unwrap_or(false);
    }
    shape.get("fits").and_then(Value::as_array).is_some_and(|fits| fits.iter().any(|f| f.as_str() == Some(key)))
}

/// Whether `shape` can be handled as `word`, `line` or `box`. A shape the engine gives a reason for keeps its way: a connector, which is a line, and a box that
/// a `GUARD` holds, which is still a box.
fn may_be(shape: &Value, word: &str) -> bool {
    let Some(kind) = value_of(shape, "interaction").and_then(Value::as_str) else { return false };
    value_of(shape, "interaction_why").is_none() || (kind == "box" && word == "box")
}

/// Whether `shape` is a connector, which the Connector tab's lists are for.
fn is_connector(shape: &Value) -> bool {
    shape.get("connector").is_some_and(Value::is_object)
}

/// The word of a tab, as the tests and the window state name it.
fn tab_word(tab: Tab) -> &'static str {
    match tab {
        Tab::Behavior => "behavior",
        Tab::DoubleClick => "double_click",
        Tab::Connector => "connector",
        Tab::Placement => "placement",
    }
}

/// The tabs the selection has, in the reference's order, with their captions: the Connector tab is for connectors only.
fn shown_tabs(dialog: &BehaviorDialog) -> Vec<(Tab, &'static str)> {
    let mut shown = vec![(Tab::Behavior, tl!("Behavior")), (Tab::DoubleClick, tl!("Double-Click"))];
    if !dialog.shapes.is_empty() && dialog.shapes.iter().all(is_connector) {
        shown.push((Tab::Connector, tl!("Connector")));
    }
    shown.push((Tab::Placement, tl!("Placement")));
    shown
}

/// The tab strip.
fn tabs(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    ui.horizontal(|ui| {
        for (tab, label) in shown_tabs(dialog) {
            let on = dialog.tab == tab;
            let mut words = RichText::new(label).font(theme::font(size::LABEL)).color(if on { t.accent } else { t.text });
            if on {
                words = words.underline();
            }
            let response = ui.add(egui::Label::new(words).sense(Sense::click()));
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, label));
            seen.push((format!("behavior.tab.{}", tab_word(tab)), response.rect, true));
            if response.clicked() {
                dialog.tab = tab;
            }
            ui.add_space(12.0);
        }
    });
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/behavior/tests.rs"]
mod tests;
