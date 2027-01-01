//! The Select by Type dialog: Home, Editing, Select, Select by Type.
//!
//! It has three modes, one at a time: Shape type, Shape role and Layer. It opens on Shape type, and the lists of the other two are gray.
//! All and None tick and clear the list in use. The layer list has the entry `{No Layer}`, and a long one has a box that searches it.
//! The engine says what is on offer (`select.choices`). OK sends one `edit.selectByType` with the mode and what is ticked of its list,
//! which runs `select.by_type` and selects the answer: a list with nothing ticked selects nothing. Cancel and Escape select nothing, and
//! Enter is OK: the window's selection is the one thing the dialog changes.

mod layer_list;
mod lists;

use diacraft_engine::Result;
use diacraft_engine::draw::{SelectKind, SelectMode, SelectRole};
use diacraft_i18n::{context_text, nc_, tl, tn};
use egui::{Context, Id, Key, Modifiers, RichText, vec2};
use serde_json::{Map, Value, json};

use crate::answer::ids_of;
use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::window::theme::{self, Tokens, size};

/// The height of a row of a list, in points.
const ROW_H: f32 = 24.0;

/// A layer of the page on view, as the dialog lists it.
#[derive(Clone, Debug)]
struct LayerRow {
    ix: u32,
    name: String,
    /// The name in small letters, which the search reads.
    folded: String,
    locked: bool,
    on: bool,
}

/// The Select by Type dialog while it is open.
#[derive(Clone, Debug)]
pub struct SelectByTypeDialog {
    mode: SelectMode,
    /// The types and the roles, in the order of [`SelectKind::ALL`] and [`SelectRole::ALL`], ticked or not.
    kinds: [bool; 7],
    roles: [bool; 3],
    layers: Vec<LayerRow>,
    /// Whether `{No Layer}` is ticked.
    no_layer: bool,
    /// What is typed in the box that searches the layers.
    search: String,
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
}

impl SelectByTypeDialog {
    fn kind_words(&self) -> Vec<&'static str> {
        SelectKind::ALL.iter().zip(self.kinds).filter(|(_, on)| *on).map(|(k, _)| k.word()).collect()
    }

    fn role_words(&self) -> Vec<&'static str> {
        SelectRole::ALL.iter().zip(self.roles).filter(|(_, on)| *on).map(|(r, _)| r.word()).collect()
    }

    fn layer_numbers(&self) -> Vec<u32> {
        self.layers.iter().filter(|l| l.on).map(|l| l.ix).collect()
    }

    /// The params of the `edit.selectByType` that OK sends: the mode and its list alone.
    fn params(&self) -> Value {
        let mode = self.mode.word();
        match self.mode {
            SelectMode::Type => json!({"mode": mode, "types": self.kind_words()}),
            SelectMode::Role => json!({"mode": mode, "roles": self.role_words()}),
            SelectMode::Layer => json!({"mode": mode, "layers": self.layer_numbers(), "no_layer": self.no_layer}),
        }
    }

    /// All and None: ticks or clears every entry of the list in use, those the search hides too.
    fn tick_all(&mut self, on: bool) {
        match self.mode {
            SelectMode::Type => self.kinds = [on; 7],
            SelectMode::Role => self.roles = [on; 3],
            SelectMode::Layer => {
                self.no_layer = on;
                for layer in &mut self.layers {
                    layer.on = on;
                }
            }
        }
    }
}

impl DiacraftApp {
    /// The dialog's state for the window state and tests: `null` when it is closed, else the mode and what is ticked in each list.
    pub(crate) fn select_by_type_state(&self) -> Value {
        let Some(d) = &self.ui.select_by_type else { return Value::Null };
        json!({"mode": d.mode.word(), "types": d.kind_words(), "roles": d.role_words(), "layers": d.layer_numbers(), "no_layer": d.no_layer})
    }

    /// Opens the dialog for the page on view: its layers are asked of the engine (`select.choices`). An open dialog stays as it is.
    pub(crate) fn open_select_by_type(&mut self) -> Result<()> {
        const ID: &str = "window.selectByType";
        if self.ui.select_by_type.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let answer = self.execute("select.choices", &json!({"page": page}))?;
        let layers = answer
            .get("layers")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|l| {
                        let ix = l.get("ix").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())?;
                        let name = l.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
                        let locked = l.get("locked").and_then(Value::as_bool).unwrap_or(false);
                        Some(LayerRow { ix, folded: name.to_lowercase(), name, locked, on: false })
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.ui.select_by_type =
            Some(SelectByTypeDialog { mode: SelectMode::Type, kinds: [false; 7], roles: [false; 3], layers, no_layer: false, search: String::new() });
        Ok(())
    }

    pub(crate) fn close_select_by_type(&mut self) {
        self.ui.select_by_type = None;
    }

    /// `edit.selectByType`: selects the shapes of the page on view that `select.by_type` takes for `p` (the same params), as OK does, with no dialog.
    pub(crate) fn select_by_type_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        let page = self.current_page().ok_or_else(|| bad("edit.selectByType", "no document open"))?;
        let mut params = Value::Object(p.clone());
        if let Some(map) = params.as_object_mut() {
            map.insert("page".to_owned(), json!(page));
        }
        let answer = self.execute("select.by_type", &params)?;
        let ids = ids_of(&answer, "ids");
        if let Some(unread) = answer.get("unread").and_then(Value::as_u64) {
            self.set_notice(&tn!(
                unread,
                "This page has more shapes than a selection reads; {n} was left out. The commands still reach it.",
                "This page has more shapes than a selection reads; {n} were left out. The commands still reach them."
            ));
        }
        self.select(&ids);
        // Guides are no shapes of the selection: the ones found are selected beside the shapes (as the reference does: with Shapes and Guides ticked, both are).
        self.select_found_guides(&ids);
        Ok(())
    }

    /// OK: one `edit.selectByType` with the mode and what is ticked, and the dialog closes.
    fn apply_select_by_type(&mut self) {
        let Some(params) = self.ui.select_by_type.as_ref().map(SelectByTypeDialog::params) else { return };
        self.close_select_by_type();
        if let Err(e) = self.execute("edit.selectByType", &params) {
            self.say_failure(&e);
        }
    }

    pub(crate) fn select_by_type_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.select_by_type.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(280.0, 600.0);
        let content_h = (screen.height() - 224.0).clamp(140.0, 400.0);
        let mut pressed = Pressed::default();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("select_by_type_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Select by Type"));
            ui.add_space(8.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            crate::card_scroll(content_h).id_salt("select_by_type_content").auto_shrink([false, true]).show(ui, |ui| {
                let inner = ui.available_width();
                ui.set_width(inner);
                lists::lists(ui, &t, &mut dialog, content_h, &mut seen);
            });
            ui.add_space(8.0);
            all_and_none(ui, &mut dialog, &mut seen);
            ui.add_space(8.0);
            footer(ui, &mut pressed, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            pressed.cancel = true;
        }
        self.ui.select_by_type = Some(dialog);
        if pressed.cancel {
            self.close_select_by_type();
        } else if pressed.ok {
            self.apply_select_by_type();
        }
    }
}

/// The buttons for the list in use.
fn all_and_none(ui: &mut egui::Ui, dialog: &mut SelectByTypeDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        let choices = [
            (context_text("dialog.select", nc_!("dialog.select", "All")), "select_type.all", true),
            (context_text("dialog.select", nc_!("dialog.select", "None")), "select_type.none", false),
        ];
        for (label, key, on) in choices {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                dialog.tick_all(on);
            }
        }
    });
}

/// Help, OK and Cancel.
fn footer(ui: &mut egui::Ui, pressed: &mut Pressed, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "select_by_type", None);
        for (label, key, ok) in [(tl!("OK"), "select_type.ok", true), (tl!("Cancel"), "select_type.cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
}
