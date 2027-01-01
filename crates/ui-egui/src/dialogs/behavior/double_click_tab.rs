//! The Behavior dialog's Double-Click tab: what a double click on the shapes does,
//! and what OK writes of it.

use std::collections::BTreeMap;

use diacraft_engine::draw::double_click::MOST_HELP;
use diacraft_i18n::{context_text, n_, nc_, tl};
use egui::{RichText, Ui};
use serde_json::{Map, Value, json};

use super::rows::{heading, mixed_note, radio, tick_box};
use super::{BehaviorDialog, CLICK_KEYS, Seen, value_of};
use crate::answer::id_of;
use crate::window::theme::{self, Tokens, size};

/// The choices of the tab, in its order: the word the engine takes, and its caption.
const CHOICES: [(&str, &str); 10] = [
    ("default", n_!("Perform default action")),
    ("nothing", n_!("Perform no action")),
    ("text", n_!("Edit shape's text")),
    ("group_window", n_!("Open group in new window")),
    ("sheet", n_!("Open shape's ShapeSheet")),
    ("custom", nc_!("dialog.behavior", "Custom")),
    ("help", n_!("Display help")),
    ("ole_verb", n_!("OLE verb")),
    ("macro", n_!("Run macro")),
    ("page", n_!("Go to page")),
];

/// The width of the help box and the page list, in points.
const BOX_W: f32 = 240.0;

/// How far the box, the list and the box under a choice stand in, in points.
const INDENT: f32 = 26.0;

impl BehaviorDialog {
    /// The page the list shows: the one the shapes agree on, or the drawing's first page when none of them has one.
    pub(super) fn page_shown(&self) -> Option<String> {
        if let Some(name) = self.chosen("goto_page") {
            return Some(name);
        }
        let none_holds = self.fitting("goto_page").all(|shape| value_of(shape, "goto_page").is_none());
        none_holds.then(|| self.pages.first().cloned()).flatten()
    }

    /// What OK writes of the tab: the shapes by the words each is given. A shape that holds what a person chose is left alone.
    pub(super) fn click_changes(&self) -> Vec<(Vec<u32>, Map<String, Value>)> {
        if !CLICK_KEYS.iter().any(|key| self.draft.contains_key(key)) {
            return Vec::new();
        }
        let mut by_words: BTreeMap<String, (Vec<u32>, Map<String, Value>)> = BTreeMap::new();
        for shape in self.fitting("double_click") {
            let Some(words) = self.click_words(shape) else { continue };
            if words.iter().all(|(key, want)| shape.get(key) == Some(want)) {
                continue;
            }
            let Some(id) = id_of(shape, "id") else { continue };
            by_words.entry(Value::Object(words.clone()).to_string()).or_insert_with(|| (Vec::new(), words)).0.push(id);
        }
        by_words.into_values().collect()
    }

    /// The words `shape` is to hold: the person's choices, and what the shape holds for those not touched. `None` when its choice is one the tab does not write.
    fn click_words(&self, shape: &Value) -> Option<Map<String, Value>> {
        let held = |key: &str| self.draft.get(key).or_else(|| value_of(shape, key));
        let word = held("double_click")?.as_str()?;
        let mut words = Map::new();
        words.insert("double_click".to_owned(), json!(word));
        match word {
            "help" => {
                words.insert("help_text".to_owned(), held("help_text").cloned().unwrap_or_else(|| json!("")));
            }
            "page" => {
                let page = held("goto_page")
                    .cloned()
                    .or_else(|| self.page_shown().map(|name| json!(name)))
                    .or_else(|| self.pages.first().map(|name| json!(name)))?;
                words.insert("goto_page".to_owned(), page);
                words.insert("new_window".to_owned(), held("new_window").cloned().unwrap_or(Value::Bool(false)));
            }
            "default" | "nothing" | "text" | "sheet" => {}
            // Only a group opens in a window of its own: the other shapes selected keep what they hold.
            "group_window" if is_group(shape) => {}
            _ => return None,
        }
        Some(words)
    }
}

/// Whether `shape` is a group.
fn is_group(shape: &Value) -> bool {
    shape.get("is_group").and_then(Value::as_bool).unwrap_or(false)
}

/// Why DiaCraft does not set a choice, for the choices it does not; `groups` says whether a group is among the shapes.
fn cannot(word: &str, groups: bool) -> Option<&'static str> {
    match word {
        "group_window" if !groups => Some(tl!("Only a group opens in a window of its own.")),
        "custom" => Some(tl!("DiaCraft does not write custom formulas here. A formula that the shape has stays until you choose another.")),
        "ole_verb" => Some(tl!("DiaCraft starts no other program, so it runs no OLE verb.")),
        "macro" => Some(tl!("DiaCraft runs no macros.")),
        _ => None,
    }
}

/// Draws the tab.
pub(super) fn draw(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    ui.spacing_mut().item_spacing.y = 2.0;
    heading(ui, t, tl!("When shape is double-clicked"));
    let none_fits = (!dialog.live("double_click")).then(|| tl!("This list is for a shape that is no guide, and none of the shapes selected is one."));
    let groups = dialog.fitting("double_click").any(is_group);
    for (word, label) in CHOICES {
        let why = none_fits.or_else(|| cannot(word, groups));
        radio(ui, t, dialog, ("double_click", word, context_text("dialog.behavior", label)), why, seen);
        match word {
            "help" => help_box(ui, dialog, seen),
            "page" => page_rows(ui, t, dialog, seen),
            _ => {}
        }
    }
    mixed_note(ui, t, dialog, "double_click");
}

/// The box of the words of *Display help*, live while that choice is shown.
fn help_box(ui: &mut Ui, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    let on = dialog.chosen("double_click").as_deref() == Some("help");
    let mut words = dialog.chosen("help_text").unwrap_or_default();
    ui.horizontal(|ui| {
        ui.add_space(INDENT);
        let response =
            ui.add_enabled(on, egui::TextEdit::singleline(&mut words).desired_width(BOX_W).char_limit(MOST_HELP).font(theme::font(size::LABEL)));
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::TextInput, on, tl!("Help topic"));
            info.current_text_value = Some(words.clone());
            info
        });
        seen.push(("behavior.text.help_text".to_owned(), response.rect, on));
        if response.changed()
            && on
            && let Some(slot) = dialog.draft_slot("help_text")
        {
            *slot = json!(words);
        }
    });
}

/// The list of pages of *Go to page* and its box **Open in new window**, live while that choice is shown.
fn page_rows(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    let on = dialog.chosen("double_click").as_deref() == Some("page");
    let shown = dialog.page_shown().unwrap_or_default();
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.add_space(INDENT);
        let combo = ui.add_enabled_ui(on, |ui| {
            egui::ComboBox::from_id_salt("behavior.list.goto_page")
                .width(BOX_W)
                .selected_text(RichText::new(&shown).font(theme::font(size::LABEL)))
                .show_ui(ui, |ui| {
                    for name in &dialog.pages {
                        let item = ui.selectable_label(*name == shown, RichText::new(name).font(theme::font(size::LABEL)));
                        seen.push((format!("behavior.list.goto_page.{name}"), item.rect, true));
                        if item.clicked() {
                            picked = Some(name.clone());
                        }
                    }
                })
        });
        let response = combo.inner.response;
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, on, tl!("Page"));
            info.current_text_value = Some(shown.clone());
            info
        });
        seen.push(("behavior.list.goto_page".to_owned(), response.rect, on));
    });
    if let Some(name) = picked
        && let Some(slot) = dialog.draft_slot("goto_page")
    {
        *slot = json!(name);
    }
    ui.horizontal(|ui| {
        ui.add_space(INDENT);
        let why = (!on).then(|| tl!("Choose Go to page first."));
        tick_box(ui, t, dialog, ("new_window", tl!("Open in new window")), why, seen);
    });
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/behavior/double_click_tab/tests.rs"]
mod tests;
