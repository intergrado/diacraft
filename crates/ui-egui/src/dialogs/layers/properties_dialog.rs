//! The Layer Properties dialog while it is open.

use diacraft_i18n::nc_;
use std::collections::HashSet;
use std::ops::Range;

use diacraft_engine::draw::layers::Layer;
use serde_json::{Value, json};

use super::{NewLayer, Row};

/// The colour a layer is given when its Color box is ticked and no swatch was chosen: the table's second colour is white, the third red.
const DEFAULT_SWATCH: i64 = 2;

/// The Layer Properties dialog while it is open.
pub(crate) struct PropertiesDialog {
    pub(super) page: u32,
    pub(super) rows: Vec<Row>,
    /// The layers of the page taken out in the dialog: their names, and whether their shapes go too.
    removed: Vec<(String, bool)>,
    pub(super) selected: Option<usize>,
    pub(super) renaming: Option<usize>,
    /// The box of the layer being renamed has had the keyboard.
    pub(super) rename_focused: bool,
    /// The row being renamed is brought into view when its box is drawn next.
    pub(super) reveal_rename: bool,
    /// The New Layer dialog over this one, while it is open.
    pub(super) new_layer: Option<NewLayer>,
    /// The row Remove asked about, while its question is on.
    pub(super) confirm: Option<usize>,
    pub(super) unreferenced: bool,
    /// The swatch last chosen, for the Color box of a row that has none.
    pub(super) swatch: Option<(u8, u8, u8)>,
    pub(super) error: Option<String>,
}

impl PropertiesDialog {
    pub(super) fn new(page: u32, layers: &[Layer]) -> PropertiesDialog {
        PropertiesDialog {
            page,
            rows: layers.iter().map(Row::of).collect(),
            removed: Vec::new(),
            selected: None,
            renaming: None,
            rename_focused: false,
            reveal_rename: false,
            new_layer: None,
            confirm: None,
            unreferenced: false,
            swatch: None,
            error: None,
        }
    }

    /// What OK and Apply send, the parameters of one `layer.apply`, or `None` when nothing changed: a removal for each layer removed, a change for
    /// each layer changed, a new layer for each made, and the unreferenced ones when that box is ticked. Layers are named by their names, which are
    /// unique on a page, so the removals do not move the numbers the rest are found by.
    pub(super) fn changes(&self) -> Option<Value> {
        let delete: Vec<Value> =
            self.removed.iter().map(|(name, shapes)| json!({"layer": name, "shapes": if *shapes { "delete" } else { "keep" }})).collect();
        let set: Vec<Value> = self.rows.iter().filter_map(Row::set_params).collect();
        let set = self.renamed(set);
        let add: Vec<Value> = self.rows.iter().filter(|r| r.was.is_none()).map(Row::add_params).collect();
        if delete.is_empty() && set.is_empty() && add.is_empty() && !self.unreferenced {
            return None;
        }
        Some(
            json!({"page": self.page, "delete": delete, "set": set, "add": add, "unreferenced": self.unreferenced, "label": nc_!("command", "Layer Properties")}),
        )
    }

    /// Sends a rename whose new name another renamed row still holds through a free name first.
    fn renamed(&self, set: Vec<Value>) -> Vec<Value> {
        let renamed: HashSet<String> = set
            .iter()
            .filter(|params| params.get("name").is_some())
            .filter_map(|params| params.get("layer").and_then(Value::as_str).map(str::to_owned))
            .collect();
        let mut taken: HashSet<String> = self.removed.iter().map(|(name, _)| name.clone()).collect();
        for row in &self.rows {
            taken.insert(row.name.clone());
            if let Some(was) = &row.was {
                taken.insert(was.name.clone());
            }
        }
        let mut plain = Vec::with_capacity(set.len());
        let mut first = Vec::new();
        let mut second = Vec::new();
        let mut n = 0_u64;
        for mut params in set {
            let Some(target) = params.get("name").and_then(Value::as_str).map(str::to_owned) else {
                plain.push(params);
                continue;
            };
            let old = params.get("layer").and_then(Value::as_str).unwrap_or_default();
            if old == target.trim() || !renamed.contains(target.trim()) {
                plain.push(params);
                continue;
            }
            let temp = loop {
                let candidate = format!("~layer rename {n}");
                n = n.saturating_add(1);
                if taken.insert(candidate.clone()) {
                    break candidate;
                }
            };
            if let Some(map) = params.as_object_mut() {
                map.insert("name".to_owned(), json!(temp));
            }
            first.push(params);
            second.push(json!({"layer": temp, "name": target}));
        }
        if first.is_empty() {
            return plain;
        }
        plain.extend(first);
        plain.extend(second);
        plain
    }

    /// Rename... and a double press: row `at` gets the box that renames it.
    pub(super) fn rename(&mut self, at: Option<usize>) {
        self.renaming = at;
        self.rename_focused = false;
        self.reveal_rename = at.is_some();
    }

    /// Brings the row being renamed into view when its box was just asked for, and lets a box scrolled out of view ask for the keyboard again when it is back.
    pub(super) fn follow_rename(&mut self, ui: &egui::Ui, rows: &Range<usize>) {
        // A name box scrolled out of view is not there to hold the keyboard: it asks for it again when it is back.
        if self.renaming.is_some_and(|at| !rows.contains(&at)) {
            self.rename_focused = false;
        }
        if std::mem::take(&mut self.reveal_rename)
            && let Some(at) = self.renaming
            && !rows.contains(&at)
        {
            // The list's header stands above its rows, so the rect reaches one pitch past the row's place to take the row itself in.
            let place = ui.cursor().top() + super::ROW_PITCH * at as f32;
            let rect = egui::Rect::from_min_size(egui::pos2(ui.max_rect().left(), place), egui::vec2(ui.max_rect().width(), super::ROW_PITCH * 2.0));
            ui.scroll_to_rect_animation(rect, None, egui::style::ScrollAnimation::none());
        }
    }

    /// Takes row `at` out, with its shapes or without them.
    pub(super) fn remove(&mut self, at: usize, with_shapes: bool) {
        if at >= self.rows.len() {
            return;
        }
        let row = self.rows.remove(at);
        if let Some(was) = row.was {
            self.removed.push((was.name, with_shapes));
        }
        self.selected = None;
        self.renaming = None;
        self.confirm = None;
    }

    /// OK of the New Layer dialog: the layer joins the list, selected, and is made by this dialog's OK or Apply.
    pub(super) fn add(&mut self, name: &str) {
        self.rows.push(Row::made(name));
        self.selected = Some(self.rows.len().saturating_sub(1));
    }

    /// The first colour of the table that the swatch row would choose, for a Color box that is ticked with none chosen.
    pub(super) fn colour_for_box(&self, table: &[(u8, u8, u8)]) -> Option<(u8, u8, u8)> {
        self.swatch.or_else(|| table.get(usize::try_from(DEFAULT_SWATCH).unwrap_or(0)).copied())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/layers/properties_dialog/tests.rs"]
mod tests;
