//! What a row of a master's menu and a key of the gallery do to the masters of a stencil that can be changed (and -5,
//! and -5): the engine says what can change, and these only ask and send.

use diacraft_engine::{EngineError, find_command};
use diacraft_i18n::{reason, tl};
use egui::os::OperatingSystem;
use egui::{Context, Event, Key, Modifiers, Rect, Response, Sense, Ui, WidgetInfo};
use serde_json::{Value, json};

use super::copy_entry;
use super::delete_question::{DeleteQuestion, Removal};
use super::keys::Part;
use super::menus::MasterChoice;
use crate::app::DiacraftApp;
use crate::commands::find_ui_command;
use crate::commands::refusal::refusal_words;
use crate::stencils::{Kind, MasterInfo};
use crate::window::theme::Tokens;

/// The id by which the commands name the drawing's own masters.
pub(super) use crate::stencils::DOCUMENT;

impl DiacraftApp {
    /// Why the masters of the stencil `stencil` cannot be changed, as the engine says it; `None` where they can.
    pub(super) fn why_not_changeable(&mut self, stencil: &str) -> Option<EngineError> {
        if stencil == DOCUMENT || self.stencil_list().iter().any(|s| s.id == stencil && s.kind == Kind::Normal && s.editable) {
            return None;
        }
        // The engine refuses the stencil before it looks for a master, so whatever master the call names gets the stencil's own words.
        self.session.execute("master.uses", &json!({"stencil": stencil, "masters": [0]})).err()
    }

    /// What a row that runs `command` on the masters of `stencil` says: live, or greyed with why, `None` for a command DiaCraft does not have yet. `gathered`: the row is
    /// of a list that gathers masters of several stencils, which is no stencil to change.
    pub(super) fn change_verdict(&mut self, stencil: &str, gathered: bool, command: &str) -> std::result::Result<(), Option<String>> {
        if let Some(why) = self.why_not_changeable(stencil) {
            return Err(Some(refusal_words(&why)));
        }
        if stencil == DOCUMENT
            && let Err(why) = self.masters_verdict()
        {
            return Err(Some(reason(&why).into_owned()));
        }
        if gathered {
            return Err(Some(tl!("Choose the stencil's title to change its masters.").to_owned()));
        }
        if find_command(command).is_none() && find_ui_command(command).is_none() {
            return Err(None);
        }
        self.command_enabled(command).map_err(|why| Some(reason(&why).into_owned()))
    }

    /// The stencil on view whose gallery changes it: one open for editing, or the Document Stencil.
    pub(super) fn changeable_view(&mut self) -> Option<String> {
        self.session.document()?;
        let stencils = self.stencil_list();
        let stencil = stencils.get(self.current_stencil_index())?;
        (stencil.kind == Kind::Normal && (stencil.editable || stencil.id == DOCUMENT)).then(|| stencil.id.clone())
    }

    /// Whether the gallery of a stencil that can change has the keyboard: a tile of it, or its empty part.
    pub(super) fn gallery_has_the_keyboard(&mut self, ctx: &Context) -> bool {
        if self.is_modal_open() || self.menu_open(ctx) || self.changeable_view().is_none() {
            return false;
        }
        let focused = ctx.memory(|m| m.focused());
        self.ui.stencils.pane.parts.iter().any(|d| focused == Some(d.id) && matches!(d.part, Part::Tile(_) | Part::Gallery))
    }

    /// The clipboard's keys of a desktop, which arrive as keys (`host/system_clipboard`): the gallery of a stencil that can change takes Ctrl+V first, which would paste on
    /// the page.
    pub(crate) fn run_clipboard_keys(&mut self, ctx: &Context) {
        if self.takes_the_paste_key(ctx)
            && let Some(stencil) = self.changeable_view()
        {
            self.paste_masters(&stencil);
        }
        self.run_raw_clipboard_keys(ctx);
    }

    /// Whether a press of the clipboard's paste key was the gallery's, and takes the key when it was.
    fn takes_the_paste_key(&mut self, ctx: &Context) -> bool {
        if !self.board.raw_keys || self.synthetic_frame || !self.gallery_has_the_keyboard(ctx) {
            return false;
        }
        let os = ctx.os();
        let mut pasted = false;
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key { key, pressed, repeat, modifiers, .. } = event else { return true };
                if !is_paste_key(*key, *modifiers, os) {
                    return true;
                }
                pasted |= *pressed && !*repeat;
                false
            });
        });
        pasted
    }

    /// The keys of the gallery of a stencil that can change: `cut` and `paste` were its clipboard events of the frame, and `focused` is the
    /// key of the tile with the keyboard.
    pub(super) fn gallery_edit_keys(&mut self, ctx: &Context, focused: Option<&str>, cut: bool, paste: bool) {
        let Some(stencil) = self.changeable_view() else { return };
        // The edits of a stencil are steps of the drawing, and Undo and Redo are not for its gallery.
        for pressed in [Key::Z, Key::Y] {
            ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, pressed));
        }
        if paste {
            self.paste_masters(&stencil);
        }
        let delete = [Key::Delete, Key::Backspace].into_iter().any(|key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key)));
        if cut || delete {
            let chosen = self.selected_masters();
            self.remove_masters(&stencil, &chosen, if cut { Removal::Cut } else { Removal::Key });
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2))
            && let Some(key) = focused
        {
            self.begin_rename(&stencil, key);
        }
    }

    /// The empty place of the gallery `area`, beside the tiles, which are drawn over it: a press ends the selection, and with it the master the Connector tool draws. On a
    /// stencil that can change, a press gives it the keyboard too, and it has the menu with Paste and New Master....
    pub(super) fn gallery_place(&mut self, ui: &Ui, t: &Tokens, area: Rect) {
        let changeable = self.changeable_view();
        let sense = if changeable.is_some() { Sense::click() } else { Sense::CLICK };
        let place = ui.interact(area.intersect(ui.clip_rect()), ui.scope_id().with("shapes_empty"), sense);
        if place.clicked() {
            self.ui.stencils.pane.selection.clear();
        }
        let Some(stencil) = changeable else { return };
        if place.clicked() || place.secondary_clicked() || std::mem::take(&mut self.ui.stencils.focus_gallery) {
            place.request_focus();
        }
        let name = self.stencil_list().iter().find(|s| s.id == stencil).map(|s| s.shown_name().to_owned()).unwrap_or_default();
        place.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, &name));
        self.pane_focusable(ui, &place, Part::Gallery);
        let mut chosen = None;
        self.shapes_context_menu(&place).show(|ui| chosen = self.gallery_menu(ui, t, &stencil));
        let Some(chosen) = chosen else { return };
        egui::Popup::close_all(&place.ctx);
        match chosen {
            MasterChoice::Paste => self.paste_masters(&stencil),
            MasterChoice::New => self.run_master_command("window.masterProperties", &json!({"stencil": stencil})),
            _ => {}
        }
    }

    /// A right click on a tile of a stencil that can change selects its master alone, when it is not selected.
    pub(super) fn select_for_menu(&mut self, tile: &Response, key: &str) {
        if tile.secondary_clicked() && !self.ui.stencils.pane.selection.contains(key) && self.changeable_view().is_some() {
            self.ui.stencils.pane.selection.only(key);
            self.ui.stencils.pane.roving = Some(key.to_owned());
        }
    }

    /// What the person chose in the menu of the tile of `master`, on the stencil `shown`.
    pub(super) fn do_master_choice(&mut self, choice: MasterChoice, master: &MasterInfo, shown: &str) {
        let stencil = master.home.as_ref().map_or(shown, |h| h.id.as_str()).to_owned();
        let named = json!({"stencil": stencil, "master": master.id});
        match choice {
            // Every selected master where the tile is one of them, else the tile's own master alone (provisional); the selection stays.
            MasterChoice::Copy => {
                let one = if self.ui.stencils.pane.selection.contains(&master.key()) { json!({}) } else { copy_entry(master) };
                self.run_master_command("shapes.copy", &one);
            }
            MasterChoice::Quick(add) => {
                let command = if add { "stencil.add_quick" } else { "stencil.remove_quick" };
                self.run_master_command(command, &named);
            }
            MasterChoice::Help => self.run_master_command("window.masterHelp", &copy_entry(master)),
            MasterChoice::AddTo(to) => {
                if let Err(e) = self.add_from_tile(master, &stencil, to) {
                    self.say_failure(&e);
                }
            }
            MasterChoice::Cut => self.remove_chosen(&stencil, master, Removal::Cut),
            MasterChoice::Delete => self.remove_chosen(&stencil, master, Removal::Menu),
            MasterChoice::Paste => self.paste_masters(&stencil),
            MasterChoice::New => self.run_master_command("window.masterProperties", &json!({"stencil": stencil})),
            MasterChoice::Rename => self.begin_rename(&stencil, &master.key()),
            MasterChoice::EditShape => self.run_master_command("master.edit", &named),
            MasterChoice::Properties => self.run_master_command("window.masterProperties", &named),
            MasterChoice::EditIcon => self.run_master_command("window.iconEditor", &named),
        }
    }

    /// Runs `command` as a person's choice: what it refuses is said.
    fn run_master_command(&mut self, command: &str, params: &Value) {
        if let Err(e) = self.execute(command, params) {
            self.say_failure(&e);
        }
    }

    /// Takes away the masters a row of the menu of `master`'s tile acts on.
    fn remove_chosen(&mut self, stencil: &str, master: &MasterInfo, how: Removal) {
        let chosen = self.masters_chosen(master);
        self.remove_masters(stencil, &chosen, how);
    }

    /// The masters a row acts on: the ones selected where the tile is one of them, else the tile's own.
    fn masters_chosen(&mut self, master: &MasterInfo) -> Vec<MasterInfo> {
        if self.ui.stencils.pane.selection.contains(&master.key()) { self.selected_masters() } else { vec![master.clone()] }
    }

    /// Pastes the clipboard into the stencil `stencil` as masters, at the end, and selects them.
    pub(super) fn paste_masters(&mut self, stencil: &str) {
        if self.command_enabled("master.paste").is_err() {
            return;
        }
        match self.execute("master.paste", &json!({"stencil": stencil})) {
            Ok(answer) => {
                let added = answer.get("added").and_then(Value::as_array).map(|all| all.iter().filter_map(id_of).collect::<Vec<_>>());
                self.select_masters(stencil, &added.unwrap_or_default());
            }
            Err(e) => self.say_failure(&e),
        }
    }

    /// Takes `masters` of `stencil` away by the way `how`, after a question where shapes use one.
    pub(super) fn remove_masters(&mut self, stencil: &str, masters: &[MasterInfo], how: Removal) {
        let Some(first) = masters.first() else { return };
        let ids: Vec<String> = masters.iter().map(|m| m.id.clone()).collect();
        self.remove_ids(stencil, ids, &first.name, how);
    }

    /// Deletes the drawing's master `id`, called `name`, as Delete Master does, with its question where shapes use it: the way of a menu outside the Shapes window, where
    /// the keyboard stays where it is.
    pub(crate) fn delete_document_master(&mut self, id: u32, name: &str) {
        self.remove_ids(DOCUMENT, vec![id.to_string()], name, Removal::Elsewhere);
    }

    fn remove_ids(&mut self, stencil: &str, ids: Vec<String>, name: &str, how: Removal) {
        let uses = self.session.execute("master.uses", &json!({"stencil": stencil, "masters": ids})).ok();
        let shapes = uses.as_ref().and_then(|u| u.get("shapes")).and_then(Value::as_u64).unwrap_or(0);
        let refused = uses.as_ref().and_then(|u| u.get("others")).is_some_and(Value::is_string);
        if shapes > 0 && !refused {
            self.ui.stencils.delete_question = Some(DeleteQuestion::new(stencil, ids, name, shapes, how));
        } else {
            // What the engine cannot take it refuses in its own words.
            self.remove_now(stencil, &ids, how);
        }
    }

    /// Takes the masters `ids` of `stencil` away, and keeps the keyboard in the gallery.
    pub(super) fn remove_now(&mut self, stencil: &str, ids: &[String], how: Removal) {
        let place = self.place_of_first(stencil, ids);
        let mut params = json!({"stencil": stencil, "masters": ids});
        if how == Removal::Key
            && let Some(map) = params.as_object_mut()
        {
            map.insert("by_key".to_owned(), Value::Bool(true));
        }
        let command = if how == Removal::Cut { "master.cut" } else { "master.delete" };
        if let Err(e) = self.execute(command, &params) {
            self.say_failure(&e);
            return;
        }
        if how == Removal::Cut {
            // A person's cut is the system clipboard's too, as a copy of masters is.
            self.queue_system_copy(String::new());
        }
        if how != Removal::Elsewhere {
            self.keep_the_keyboard_at(stencil, place);
        }
    }

    /// The place of the first master of `ids` among the masters of `stencil`.
    fn place_of_first(&mut self, stencil: &str, ids: &[String]) -> usize {
        let stencils = self.stencil_list();
        let masters = stencils.iter().find(|s| s.id == stencil).map(|s| s.masters.as_slice()).unwrap_or_default();
        masters.iter().position(|m| ids.contains(&m.id)).unwrap_or(0)
    }

    /// Gives the keyboard to the master that now stands at `place` among those the filter shows, or to the empty part of a gallery with none: a key pressed next stays in the stencil.
    fn keep_the_keyboard_at(&mut self, stencil: &str, place: usize) {
        let stencils = self.stencil_list();
        let info = stencils.iter().find(|s| s.id == stencil);
        let masters = info.map(|s| s.masters.as_slice()).unwrap_or_default();
        let query = if info.is_some_and(|s| s.kind == Kind::Search) { String::new() } else { self.ui.stencils.filter.to_lowercase() };
        let next = masters
            .iter()
            .skip(place)
            .find(|m| m.name.to_lowercase().contains(&query))
            .or_else(|| masters.iter().rev().find(|m| m.name.to_lowercase().contains(&query)))
            .map(MasterInfo::key);
        self.ui.stencils.pane.selection.clear();
        self.ui.stencils.focus_gallery = next.is_none();
        self.ui.stencils.pane.roving.clone_from(&next);
        self.ui.stencils.pane.focus_tile = next;
    }

    /// Selects the masters `ids` of `stencil`, gives the first the keyboard and brings the last into view. A filter that hides one of them is cleared.
    pub(super) fn select_masters(&mut self, stencil: &str, ids: &[String]) {
        let stencils = self.stencil_list();
        let info = stencils.iter().find(|s| s.id == stencil);
        let masters = info.map(|s| s.masters.as_slice()).unwrap_or_default();
        let keys: Vec<String> = masters.iter().filter(|m| ids.contains(&m.id)).map(MasterInfo::key).collect();
        let query = if info.is_some_and(|s| s.kind == Kind::Search) { String::new() } else { self.ui.stencils.filter.to_lowercase() };
        let hides = !query.is_empty() && masters.iter().any(|m| ids.contains(&m.id) && !m.name.to_lowercase().contains(&query));
        if hides {
            self.set_shape_filter("");
        }
        let pane = &mut self.ui.stencils.pane;
        pane.focus_tile = keys.first().cloned();
        pane.roving = keys.first().cloned();
        pane.reveal_tile = keys.last().cloned();
        pane.selection.all(keys);
    }
}

/// The `id` of one master of a command's answer, as text.
fn id_of(master: &Value) -> Option<String> {
    master.get("id").and_then(Value::as_u64).map(|id| id.to_string())
}

/// Whether `key` with `modifiers` is the clipboard's paste on `os`, as the desktop's host reads it.
fn is_paste_key(key: Key, modifiers: Modifiers, os: OperatingSystem) -> bool {
    let command = modifiers.command && !modifiers.shift && !modifiers.alt && !(os == OperatingSystem::Mac && modifiers.ctrl);
    let insert = os == OperatingSystem::Windows && modifiers.shift && !modifiers.ctrl && !modifiers.alt;
    key == Key::Paste || (key == Key::V && command) || (key == Key::Insert && insert)
}
