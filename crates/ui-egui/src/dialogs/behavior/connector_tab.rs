//! The Behavior dialog's Connector tab: the line routing and the line jumps of the connectors selected, and what OK writes of them.

use std::collections::BTreeMap;

use diacraft_i18n::{context_text, n_, nc_, tc, text, tl};
use egui::{Align, Layout, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use super::rows::{heading, mixed_note};
use super::{BehaviorDialog, STYLE_KEYS, Seen, value_of};
use crate::answer::id_of;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The width of the captions, the widest the lists are and the narrowest, and the height of a row, in points.
const LABEL_W: f32 = 112.0;
const LIST_W: f32 = 180.0;
const LIST_MIN_W: f32 = 96.0;
const ROW_H: f32 = 24.0;
/// The tallest an open list is: tall enough for the ten rows of the styles, so that none is rolled out of reach.
const LIST_H: f32 = 300.0;

/// What the tip of the greyed Direction list says.
const DIRECTION_TIP: &str = n_!("A direction is for the Organization Chart, Flowchart, Tree and Simple styles.");

const STYLES: Entries = &[
    ("page_default", n_!("Page Default")),
    ("right_angle", n_!("Right Angle")),
    ("straight", nc_!("dialog.routing", "Straight")),
    ("centre_to_centre", n_!("Center to Center")),
    ("flowchart", n_!("Flowchart")),
    ("tree", n_!("Tree")),
    ("org_chart", n_!("Organization Chart")),
    ("simple", n_!("Simple")),
    ("simple_horizontal_vertical", n_!("Simple Horizontal-Vertical")),
    ("simple_vertical_horizontal", n_!("Simple Vertical-Horizontal")),
];

const FLOWS: Entries = &[
    ("top_to_bottom", n_!("Top to Bottom")),
    ("bottom_to_top", n_!("Bottom to Top")),
    ("left_to_right", n_!("Left to Right")),
    ("right_to_left", n_!("Right to Left")),
];

const APPEARANCES: Entries = &[("page_default", n_!("Page Default")), ("straight", nc_!("dialog.routing", "Straight")), ("curved", n_!("Curved"))];

const REROUTES: Entries =
    &[("freely", n_!("Freely")), ("as_needed", n_!("As Needed")), ("never", nc_!("dialog.routing", "Never")), ("on_crossover", n_!("On Crossover"))];

const JUMP_ADDS: Entries = &[
    ("as_page", n_!("As page specifies")),
    ("always", n_!("Always")),
    ("other", n_!("Always to other")),
    ("neither", n_!("To neither")),
    ("never", nc_!("dialog.routing", "Never")),
];

const JUMP_STYLES: Entries = &[
    ("page_default", n_!("Page Default")),
    ("arc", n_!("Arc")),
    ("gap", n_!("Gap")),
    ("square", nc_!("dialog.routing", "Square")),
    ("sides2", n_!("2 Sides")),
    ("sides3", n_!("3 Sides")),
    ("sides4", n_!("4 Sides")),
    ("sides5", n_!("5 Sides")),
    ("sides6", n_!("6 Sides")),
    ("sides7", n_!("7 Sides")),
];

/// The entries of a list: the word the engine takes, and its caption.
type Entries = &'static [(&'static str, &'static str)];

impl BehaviorDialog {
    /// What the Direction list shows: the choice, the direction the shapes share, or the top to the bottom for a style just chosen. `None` when the style takes none or the shapes differ.
    pub(super) fn direction_shown(&self) -> Option<String> {
        let style = self.chosen("route_style")?;
        if !takes_direction(&style) {
            return None;
        }
        if let Some(word) = self.draft.get("direction").and_then(Value::as_str) {
            return Some(word.to_owned());
        }
        if !self.draft.contains_key("route_style") {
            return self.chosen("direction");
        }
        let mut kept = self.fitting("route_style").map(|shape| direction_of(shape, &style));
        let first = kept.next()?;
        kept.all(|other| other == first).then_some(first)
    }

    /// What OK writes of the style and its direction, which go together: the shapes by what each is given.
    pub(super) fn style_changes(&self) -> Vec<(Vec<u32>, Map<String, Value>)> {
        if !STYLE_KEYS.iter().any(|key| self.draft.contains_key(key)) {
            return Vec::new();
        }
        let mut by_words: BTreeMap<String, (Vec<u32>, Map<String, Value>)> = BTreeMap::new();
        for shape in self.fitting("route_style") {
            let drafted = |key: &str| self.draft.get(key).and_then(Value::as_str);
            let held = |key: &str| value_of(shape, key).and_then(Value::as_str);
            let Some(style) = drafted("route_style").or_else(|| held("route_style")) else { continue };
            let direction = takes_direction(style).then(|| drafted("direction").map_or_else(|| direction_of(shape, style), str::to_owned));
            if held("route_style") == Some(style) && held("direction") == direction.as_deref() {
                continue;
            }
            let mut words = Map::new();
            words.insert("route_style".to_owned(), json!(style));
            if let Some(direction) = direction {
                words.insert("direction".to_owned(), json!(direction));
            }
            let Some(id) = id_of(shape, "id") else { continue };
            by_words.entry(Value::Object(words.clone()).to_string()).or_insert_with(|| (Vec::new(), words)).0.push(id);
        }
        by_words.into_values().collect()
    }
}

/// Whether a style of the list takes a direction.
fn takes_direction(style: &str) -> bool {
    matches!(style, "org_chart" | "flowchart" | "tree" | "simple")
}

/// The direction `shape` has for the style `style`: its own when its style is that one, else the top to the bottom.
fn direction_of(shape: &Value, style: &str) -> String {
    let held = |key: &str| value_of(shape, key).and_then(Value::as_str);
    let own = held("direction").filter(|_| held("route_style") == Some(style));
    own.unwrap_or("top_to_bottom").to_owned()
}

/// Draws the tab.
pub(super) fn draw(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    ui.spacing_mut().item_spacing.y = 4.0;
    heading(ui, t, tl!("Line routing"));
    list(ui, t, dialog, ("route_style", tl!("Style")), STYLES, dialog.chosen("route_style"), seen);
    mixed_note(ui, t, dialog, "route_style");
    let shown = dialog.direction_shown();
    let takes = dialog.chosen("route_style").is_some_and(|style| takes_direction(&style));
    direction_list(ui, t, dialog, (takes, shown), seen);
    list(ui, t, dialog, ("appearance", tl!("Appearance")), APPEARANCES, dialog.chosen("appearance"), seen);
    list(ui, t, dialog, ("reroute", tl!("Reroute")), REROUTES, dialog.chosen("reroute"), seen);
    heading(ui, t, tl!("Line jumps"));
    list(ui, t, dialog, ("jump_add", tl!("Add line jumps to")), JUMP_ADDS, dialog.chosen("jump_add"), seen);
    list(ui, t, dialog, ("jump_style", tl!("Style")), JUMP_STYLES, dialog.chosen("jump_style"), seen);
}

/// The Direction list, greyed with its tip while the style takes none.
fn direction_list(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, (takes, shown): (bool, Option<String>), seen: &mut Seen) {
    let words = tc!("dialog.routing", "Direction");
    if takes {
        list(ui, t, dialog, ("direction", words), FLOWS, shown, seen);
        return;
    }
    let response = greyed_row(ui, t, words, |ui| {
        egui::ComboBox::from_id_salt("behavior.list.direction").width(list_width(ui)).selected_text("").show_ui(ui, |_| {})
    });
    response.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, false, words));
    seen.push(("behavior.list.direction".to_owned(), response.response.rect, false));
    response.response.disabled_screen_tip(text(DIRECTION_TIP));
}

/// The width of a list: the room left in its row, between the two bounds.
fn list_width(ui: &Ui) -> f32 {
    ui.available_width().clamp(LIST_MIN_W, LIST_W)
}

/// A row whose caption is `words` and whose list is greyed.
fn greyed_row<R>(ui: &mut Ui, t: &Tokens, words: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    row_of(ui, t, words, |ui| ui.add_enabled_ui(false, content).inner)
}

/// A row: its caption in a column of its own and then what `content` puts.
fn row_of<R>(ui: &mut Ui, t: &Tokens, words: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(LABEL_W, ROW_H), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(vec2(LABEL_W, ROW_H));
            ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
        });
        content(ui)
    })
    .inner
}

/// The list of `key`, showing `shown` and named `behavior.list.<key>`, its entries `behavior.list.<key>.<word>` while it is open.
fn list(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, (key, words): (&str, &str), entries: Entries, shown: Option<String>, seen: &mut Seen) {
    let caption = entries.iter().find(|(word, _)| shown.as_deref() == Some(*word)).map_or("", |(_, label)| context_text("dialog.routing", label));
    let name = format!("behavior.list.{key}");
    let mut picked = None;
    let response = row_of(ui, t, words, |ui| {
        egui::ComboBox::from_id_salt(&name)
            .width(list_width(ui))
            .height(LIST_H)
            .selected_text(RichText::new(caption).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for (word, label) in entries {
                    let text = RichText::new(context_text("dialog.routing", label)).font(theme::font(size::LABEL));
                    let item = ui.selectable_label(shown.as_deref() == Some(*word), text);
                    seen.push((format!("{name}.{word}"), item.rect, true));
                    if item.clicked() {
                        picked = Some(*word);
                    }
                }
            })
    })
    .response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, words);
        info.current_text_value = Some(caption.to_owned());
        info
    });
    seen.push((name.clone(), response.rect, true));
    if let Some(word) = picked
        && let Some(slot) = dialog.draft_slot(key)
    {
        *slot = json!(word);
    }
}
