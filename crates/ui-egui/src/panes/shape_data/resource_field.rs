//! The drop-down of a role row of an activity in the Shape Data window: the tick list of the drawing's resources in place of the list's editor.
//!
//! The ticks are held while the list is open and written when it closes, as one step; Escape drops them. The last row, **Edit list...**, opens the
//! card of the drawing's list.

use std::collections::BTreeMap;

use diacraft_i18n::tl;
use egui::{Id, Key, Modifiers, PopupCloseBehavior, RichText, Ui};
use serde_json::{Map, Value, json};

use super::{FieldView, MARK_ROOM};
use crate::app::DiacraftApp;
use crate::features::resources::names::{Catalogue, names_of_value, parted, same};
use crate::features::resources::tick_list::{Mark, ROW, TickList};
use crate::features::resources::{ROLES, write_ticks};
use crate::help::ScreenTips as _;
use crate::panes::fields::label_column_lines;
use crate::window::theme::{self, Tokens, size};

/// The rows of the four roles, in the order of [`ROLES`].
const ROLE_ROWS: [&str; 4] = ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"];

/// The ticks while the drop-down of one row is open.
pub(crate) struct Ticking {
    page: u32,
    /// The shape whose names the list shows.
    id: u32,
    /// The shapes the ticks are written to: that one, or all that are selected.
    ids: Vec<u32>,
    role: usize,
    /// The names the row held as the list opened.
    held: Vec<String>,
    catalogue: Catalogue,
    /// What the person ticked (true) and unticked (false), by the name in lower case.
    changes: BTreeMap<String, bool>,
}

/// A role row as the pane draws it.
pub(super) struct RoleRow<'a> {
    pub(super) shape: (u32, u32),
    /// The shapes the ticks are written to.
    pub(super) ids: &'a [u32],
    pub(super) role: usize,
    pub(super) field: &'a FieldView,
    pub(super) label: &'a str,
    pub(super) name: &'a str,
    pub(super) tip: &'a str,
    pub(super) can_set: bool,
}

impl Ticking {
    /// Whether this is the drop-down of the role `role` of shape `id`.
    pub(super) fn is_of(&self, page: u32, id: u32, role: usize) -> bool {
        (self.page, self.id, self.role) == (page, id, role)
    }

    /// Whether the shapes on view are still those the ticks are for.
    pub(super) fn is_of_shapes(&self, page: u32, ids: &[u32]) -> bool {
        self.page == page && self.ids == ids
    }

    /// The row's value as the ticks leave the names it held, for the several shapes it is written to.
    fn value(&self) -> String {
        let kept = self.held.iter().filter(|name| self.changes.get(&name.to_lowercase()) != Some(&false)).cloned();
        let listed = self.catalogue.resources.iter().filter(|one| self.changes.get(&one.name.to_lowercase()) == Some(&true));
        parted(&kept.chain(listed.map(|one| one.name.clone())).collect::<Vec<_>>())
    }

    fn holds(&self, name: &str) -> bool {
        self.held.iter().any(|held| same(held, name))
    }

    fn mark(&self, name: &str) -> Mark {
        match self.changes.get(&name.to_lowercase()) {
            Some(true) => Mark::On,
            Some(false) => Mark::Off,
            None if self.holds(name) => Mark::On,
            None => Mark::Off,
        }
    }

    fn toggle(&mut self, name: &str) {
        let ticked = self.mark(name) != Mark::On;
        if ticked == self.holds(name) {
            self.changes.remove(&name.to_lowercase());
        } else {
            self.changes.insert(name.to_lowercase(), ticked);
        }
    }

    /// The names that were ticked and unticked, as `bpmn.raci_set` takes them in `add` and `remove`.
    fn sides(&self) -> (Map<String, Value>, Map<String, Value>) {
        let side = |ticked: bool| {
            let names: Vec<&str> = self
                .catalogue
                .resources
                .iter()
                .filter(|one| self.changes.get(&one.name.to_lowercase()) == Some(&ticked))
                .map(|one| one.name.as_str())
                .collect();
            let word = ROLES.get(self.role).copied().unwrap_or(ROLES[0]);
            if names.is_empty() { Map::new() } else { Map::from_iter([(word.to_owned(), json!(names))]) }
        };
        (side(true), side(false))
    }
}

impl DiacraftApp {
    /// A role row of an activity: a drop-down of ticks. → the drop-down's button.
    pub(super) fn role_combo(&mut self, ui: &mut Ui, t: &Tokens, row: RoleRow<'_>) -> Id {
        let RoleRow { shape, ids, role, field, label, name, tip, can_set } = row;
        let (page, id) = shape;
        let mut editor = Id::NULL;
        let mut open = false;
        let mut edit_list = false;
        ui.horizontal(|ui| {
            label_column_lines(ui, t, label, can_set);
            let room = if field.differs { MARK_ROOM } else { 0.0 };
            let width = (ui.available_width() - 6.0 - room).clamp(60.0, 170.0);
            let shown = parted(&names_of_value(&field.shown));
            let shown = if shown.is_empty() { " ".to_owned() } else { shown };
            let combo = egui::ComboBox::from_id_salt(("shape_data_roles", page, id, role))
                .selected_text(RichText::new(shown).font(theme::font(size::LABEL)).color(t.text))
                .width(width)
                .height(ROW * 10.0)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
            let out = ui.add_enabled_ui(can_set, |ui| {
                combo.show_ui(ui, |ui| {
                    ui.set_min_width(width.max(160.0));
                    edit_list = self.role_popup(ui, t, (page, id, role), ids, name, field);
                })
            });
            open = out.inner.inner.is_some();
            editor = out.inner.response.id;
            let response = out.inner.response.screen_tip(tip);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, can_set, label.to_owned()));
            self.note(name.to_owned(), response.rect, can_set);
            if field.differs {
                self.differs_mark(ui, t, name, editor, field.prompted(tip));
            }
        });
        // A list that closed by a click elsewhere writes its ticks; Escape has dropped them already.
        if !open && self.ui.panes.data.ticking.as_ref().is_some_and(|ticking| ticking.is_of(page, id, role)) {
            self.write_ticking();
        }
        if edit_list {
            self.write_ticking();
            self.execute_or_say("window.resources", &json!({}));
        }
        if let Some(refusal) = self.pane_field_refusal(name).map(str::to_owned) {
            ui.add(egui::Label::new(RichText::new(refusal).font(theme::font(size::LABEL - 1.0)).color(t.notice_text)).wrap());
        }
        editor
    }

    /// The rows of the open list, whose ticks are written to the shapes `ids`. → whether Edit list... was chosen.
    fn role_popup(&mut self, ui: &mut Ui, t: &Tokens, of: (u32, u32, usize), ids: &[u32], name: &str, field: &FieldView) -> bool {
        let (page, id, role) = of;
        let fresh = !self.ui.panes.data.ticking.as_ref().is_some_and(|ticking| ticking.is_of(page, id, role));
        if fresh {
            self.write_ticking();
            let catalogue = self.execute("bpmn.resources", &json!({})).map(|answer| Catalogue::of(&answer)).unwrap_or_default();
            let held = names_of_value(&field.shown);
            self.ui.panes.data.ticking = Some(Ticking { page, id, ids: ids.to_vec(), role, held, catalogue, changes: BTreeMap::new() });
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.ui.panes.data.ticking = None;
            ui.close();
            return false;
        }
        let Some(mut ticking) = self.ui.panes.data.ticking.take() else { return false };
        let element = format!("{name}.item");
        let rows: Vec<(u32, String, Mark)> =
            ticking.catalogue.resources.iter().map(|one| (one.number, one.name.clone(), ticking.mark(&one.name))).collect();
        let list = TickList { id: Id::unique(("shape_data_ticks", page, id, role)), element: &element, rows: &rows, height: ROW * 8.0 };
        let ticked = list.show(self, ui, t, fresh);
        if let Some(row) = ticked.clicked.and_then(|at| rows.get(at)) {
            ticking.toggle(&row.1);
        }
        self.ui.panes.data.ticking = Some(ticking);
        ui.separator();
        let edit = ui.selectable_label(false, RichText::new(tl!("Edit list...")).font(theme::font(size::LABEL)));
        self.note(format!("{name}.editList"), edit.rect, true);
        // Enter closes the list and writes, unless it is on the Edit list... row, which it presses.
        let enter = !edit.has_focus() && (ticked.entered || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)));
        if enter {
            self.write_ticking();
            ui.close();
        }
        if edit.clicked() {
            ui.close();
        }
        edit.clicked()
    }

    /// Writes the ticks of the open list when a click lands beside it, before anything that is clicked acts.
    pub(crate) fn flush_ticking(&mut self, ctx: &egui::Context) {
        if self.ui.panes.data.ticking.is_none() {
            return;
        }
        let clicked = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
        if clicked.is_some_and(|at| ctx.layer_id_at(at).is_none_or(|layer| layer.order != egui::Order::Foreground)) {
            self.write_ticking();
        }
    }

    /// Writes the ticks of the open list, when one is open, and forgets it.
    pub(crate) fn write_ticking(&mut self) {
        let Some(ticking) = self.ui.panes.data.ticking.take() else { return };
        // Several shapes take the row as the ticks leave it. One takes the names ticked and unticked and keeps the others, those the list lacks too.
        let written = match ticking.ids.as_slice() {
            [_, _, ..] if ticking.changes.is_empty() => Ok(()),
            several @ [_, _, ..] => match ROLE_ROWS.get(ticking.role) {
                Some(row) => self.set_data_row(ticking.page, several, row, &ticking.value()).map(drop),
                None => Ok(()),
            },
            _ => {
                let (add, remove) = ticking.sides();
                write_ticks(self, ticking.page, &[ticking.id], add, remove)
            }
        };
        if let Err(e) = written {
            self.say_failure(&e);
        }
    }
}

/// Which of the four roles the row `row` is, if it is one.
pub(super) fn role_of(row: &str) -> Option<usize> {
    ROLE_ROWS.iter().position(|role| role.eq_ignore_ascii_case(row))
}
