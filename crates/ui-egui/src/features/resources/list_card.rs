//! The card of the drawing's list of roles and entities: a table of name, kind and use, and the four edits of the list.
//!
//! Each edit is one command at once, so one undo step. Delete of a resource that activities name asks first, in the engine's words. A refusal
//! stands under the box it is about, and the box keeps its text.

use diacraft_i18n::{tl, tn};
use egui::accesskit::Role;
use egui::{Align, Context, Id, Key, Modifiers, Rect, RichText, Sense, TextEdit, Ui, WidgetInfo, pos2, vec2};
use serde_json::{Value, json};

use super::names::{Catalogue, Entry};
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};

/// The height of one row of the table.
const ROW: f32 = 22.0;
/// The widths of the Kind and the Used by columns.
const KIND_WIDTH: f32 = 80.0;
const USED_WIDTH: f32 = 60.0;
/// The kinds, as the engine's commands give them.
const KINDS: [&str; 2] = ["role", "entity"];

/// The card while it is open.
pub(crate) struct ListCard {
    pub(super) generation: u64,
    /// The revision `catalogue` was read at.
    revision: Option<u64>,
    catalogue: Catalogue,
    /// The number of the row chosen.
    chosen: Option<u32>,
    /// The text of the box for a new name, and the kind of the resource it adds.
    name: String,
    new_kind: usize,
    /// The text of the box the chosen row is renamed in.
    renaming: Option<String>,
    /// The rename that this frame asks for, kept apart from the acts of the buttons so that neither writes over the other.
    pending_rename: Option<(u32, String)>,
    /// Whether the question about deleting the chosen row is shown.
    asking: bool,
    add_error: Option<String>,
    rename_error: Option<String>,
    delete_error: Option<String>,
    /// Which name the list lacks was refused, and why.
    unlisted_error: Option<(usize, String)>,
    /// Which box takes the keyboard in the next frame: the box for a new name, or the box of the rename.
    focus_name: bool,
    focus_rename: bool,
}

/// What a frame of the card asks for.
enum Act {
    Add,
    Kind(u32, usize),
    Delete(u32),
    Remove(u32),
    AddUnlisted(usize, String),
    Close,
}

impl ListCard {
    pub(super) fn new(generation: u64) -> ListCard {
        ListCard {
            generation,
            revision: None,
            catalogue: Catalogue::default(),
            chosen: None,
            name: String::new(),
            new_kind: 0,
            renaming: None,
            pending_rename: None,
            asking: false,
            add_error: None,
            rename_error: None,
            delete_error: None,
            unlisted_error: None,
            focus_name: true,
            focus_rename: false,
        }
    }

    /// What the card holds, for the window's state.
    pub(super) fn state(&self) -> Value {
        let rows: Vec<Value> = self
            .catalogue
            .resources
            .iter()
            .map(|one| json!({"resource": one.number, "name": one.name, "kind": one.kind, "used": one.used}))
            .collect();
        json!({"card": "list", "rows": rows, "unlisted": self.catalogue.unlisted, "chosen": self.chosen, "name": self.name,
            "addError": self.add_error, "renameError": self.rename_error, "unlistedError": self.unlisted_error.as_ref().map(|e| &e.1),
            "question": self.question()})
    }

    /// The question of a delete of the chosen row, which activities name.
    fn question(&self) -> Option<String> {
        let entry = self.chosen_entry().filter(|_| self.asking)?;
        let said = tn!(
            entry.used,
            "{name} is named by {n} activity. Remove it from that activity too?",
            "{name} is named by {n} activities. Remove it from them too?"
        );
        Some(said.replace("{name}", &entry.name))
    }

    fn chosen_entry(&self) -> Option<&Entry> {
        self.chosen.and_then(|number| self.catalogue.find(number))
    }

    /// Reads the list again after the drawing changed.
    fn refresh(&mut self, app: &mut DiacraftApp) {
        let revision = app.session().revision();
        if self.revision == Some(revision) {
            return;
        }
        match app.execute("bpmn.resources", &json!({})) {
            Ok(answer) => self.catalogue = Catalogue::of(&answer),
            Err(e) => self.add_error = Some(refusal_words(&e)),
        }
        self.revision = Some(revision);
        if self.chosen_entry().is_none() {
            self.chosen = None;
            self.renaming = None;
            self.asking = false;
        }
    }

    /// Draws the card; → whether it stays open.
    pub(super) fn show(&mut self, app: &mut DiacraftApp, ctx: &Context, t: Tokens) -> bool {
        self.refresh(app);
        let window = crate::dialog_room(ctx);
        let width = (window.width() - 60.0).clamp(200.0, 460.0);
        // What the other rows and the buttons leave of the window's height.
        let room = (window.height() - 250.0).clamp(ROW * 3.0, 320.0);
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        self.pending_rename = None;
        let mut act = None;
        let modal = crate::modal(ctx, Id::unique("resources_dialog")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Resources"));
            header(ui, &t, width);
            self.table(app, ui, &t, room, escape);
            self.chosen_row_buttons(app, ui, &t, &mut act);
            self.add_box(app, ui, &t, &mut act);
            self.unlisted(app, ui, &t, &mut act);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "resources", None);
                let button = ui.add(egui::Button::new(RichText::new(tl!("Close")).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                app.note("resources.close", button.rect, true);
                if button.clicked() {
                    act = Some(Act::Close);
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        if crate::window::widgets::take_escape(ctx, app.ui.menu_was_open) || (escape && self.renaming.is_some()) {
            return self.escape();
        }
        if crate::window::widgets::take_default_enter(ctx, app.ui.menu_was_open) {
            act = Some(Act::Close);
        }
        if let Some((number, name)) = self.pending_rename.take() {
            let renamed = self.rename(app, number, &name);
            if !renamed {
                if self.chosen != Some(number) {
                    self.chosen = Some(number);
                    self.renaming = Some(name);
                    self.delete_error = None;
                    self.asking = false;
                }
                if matches!(act, Some(Act::Close)) {
                    return true;
                }
            }
        }
        act.is_none_or(|act| self.apply(app, act))
    }

    /// Escape takes back the rename or the question first, else closes the card. → whether the card stays open.
    fn escape(&mut self) -> bool {
        if self.renaming.take().is_some() {
            self.rename_error = None;
            true
        } else {
            std::mem::take(&mut self.asking)
        }
    }

    /// The rows of the list, which scroll, with the rename box in the chosen one.
    fn table(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, room: f32, escape: bool) {
        let moved = self.arrows(ui);
        let area = crate::card_scroll(room).id_salt("resources_rows").auto_shrink([false, true]).show(ui, |ui| {
            let entries = self.catalogue.resources.clone();
            for (at, entry) in entries.iter().enumerate() {
                self.row(app, ui, t, (at, entry), moved, escape);
            }
        });
        app.note("resources.list", area.inner_rect, true);
        if let Some(why) = &self.rename_error {
            let said = ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            app.note("resources.renameError", said.rect, true);
        }
    }

    /// The arrows move the chosen row while a row has the keyboard, or while its new name is typed. → whether it moved.
    fn arrows(&mut self, ui: &Ui) -> bool {
        let Some(place) = self.chosen.and_then(|number| self.catalogue.place_of(number)) else { return false };
        let focused = ui.memory(egui::Memory::focused);
        let typing = focused == Some(rename_box_id()) && self.renaming.is_some();
        if focused != Some(row_id(place)) && !typing {
            return false;
        }
        let last = self.catalogue.resources.len().saturating_sub(1);
        let to = ui.input_mut(|i| {
            let down = i.consume_key(Modifiers::NONE, Key::ArrowDown);
            let up = i.consume_key(Modifiers::NONE, Key::ArrowUp);
            let home = !typing && i.consume_key(Modifiers::NONE, Key::Home);
            let end = !typing && i.consume_key(Modifiers::NONE, Key::End);
            match (down, up, home, end) {
                (true, ..) => Some(place.saturating_add(1).min(last)),
                (_, true, ..) => Some(place.saturating_sub(1)),
                (_, _, true, _) => Some(0),
                (_, _, _, true) => Some(last),
                _ => None,
            }
        });
        let Some(to) = to.filter(|to| *to != place) else { return false };
        if let Some(number) = self.chosen
            && let Some(text) = self.renaming.take()
        {
            self.pending_rename = Some((number, text));
        }
        self.choose(self.catalogue.resources.get(to).map(|one| one.number));
        ui.memory_mut(|m| m.request_focus(row_id(to)));
        true
    }

    fn choose(&mut self, number: Option<u32>) {
        if self.chosen != number {
            self.chosen = number;
            self.renaming = None;
            self.rename_error = None;
            self.delete_error = None;
            self.asking = false;
        }
    }

    fn row(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, of: (usize, &Entry), moved: bool, escape: bool) {
        let (at, entry) = of;
        let chosen = self.chosen == Some(entry.number);
        let cursor = chosen || (self.chosen.is_none() && at == 0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let sense = if cursor { Sense::click() } else { Sense::CLICK };
        let response = ui.interact(rect, row_id(at), sense);
        if cursor {
            let filter = egui::EventFilter { vertical_arrows: true, ..egui::EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
        }
        if chosen && moved {
            response.scroll_to_me(None::<Align>);
        }
        let used = entry.used.to_string();
        response.widget_info(|| WidgetInfo::selected(Role::Row, true, chosen, format!("{}, {}, {used}", entry.name, kind_word(&entry.kind))));
        if response.clicked() {
            if let Some(number) = self.chosen.filter(|number| *number != entry.number)
                && let Some(text) = self.renaming.take()
            {
                self.pending_rename = Some((number, text));
            }
            self.choose(Some(entry.number));
            response.request_focus();
        }
        if chosen {
            ui.painter().rect_filled(rect, 3.0, t.pressed);
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 3.0, t.hover);
        }
        app.note(format!("resources.row.{}", entry.number), rect, true);
        let cell = |x: f32, width: f32| Rect::from_min_size(pos2(x, rect.top()), vec2(width, ROW));
        let name_width = (rect.width() - KIND_WIDTH - USED_WIDTH).max(60.0);
        paint_cell(ui, t, cell(rect.left() + name_width, KIND_WIDTH), kind_word(&entry.kind));
        paint_cell(ui, t, cell(rect.left() + name_width + KIND_WIDTH, USED_WIDTH), &used);
        if chosen && self.renaming.is_some() {
            self.rename_box(app, ui, cell(rect.left(), name_width), escape);
        } else {
            paint_cell(ui, t, cell(rect.left(), name_width), &entry.name);
        }
    }

    fn rename_box(&mut self, app: &mut DiacraftApp, ui: &mut Ui, rect: Rect, escape: bool) {
        let Some(number) = self.chosen else { return };
        let Some(text) = &mut self.renaming else { return };
        let edit = ui.put(rect, TextEdit::singleline(text).id(rename_box_id()).font(theme::font(size::LABEL)).char_limit(200));
        edit.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, tl!("Name")));
        app.note("resources.renameBox", edit.rect, true);
        if std::mem::take(&mut self.focus_rename) {
            edit.request_focus();
        }
        if edit.changed() {
            self.rename_error = None;
        }
        if edit.lost_focus() && !escape {
            // The Enter that ends the name is the box's, and not the card's, which would close.
            ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            self.pending_rename = Some((number, text.clone()));
        }
    }

    /// Rename, Kind and Delete of the chosen row, or in their place the question of a delete.
    fn chosen_row_buttons(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, act: &mut Option<Act>) {
        ui.add_space(4.0);
        if let Some(question) = self.question() {
            self.question_buttons(app, ui, t, &question, act);
            return;
        }
        let Some(entry) = self.chosen_entry().cloned() else {
            ui.add_enabled_ui(false, |ui| {
                ui.horizontal(|ui| {
                    let rename = ui.button(RichText::new(tl!("Rename")).font(theme::font(size::LABEL)));
                    app.note("resources.rename", rename.rect, false);
                    let delete = ui.button(RichText::new(tl!("Delete")).font(theme::font(size::LABEL)));
                    app.note("resources.delete", delete.rect, false);
                });
            });
            return;
        };
        ui.horizontal(|ui| {
            let rename = ui.button(RichText::new(tl!("Rename")).font(theme::font(size::LABEL)));
            app.note("resources.rename", rename.rect, true);
            if rename.clicked() {
                self.renaming = Some(entry.name.clone());
                self.focus_rename = true;
            }
            ui.label(RichText::new(tl!("Kind")).font(theme::font(size::LABEL)).color(t.text));
            let held = usize::from(entry.kind == KINDS[1]);
            if let Some(kind) = kind_combo(app, ui, "resources.setKind", held, tl!("Kind")) {
                *act = Some(Act::Kind(entry.number, kind));
            }
            let delete = ui.button(RichText::new(tl!("Delete")).font(theme::font(size::LABEL)));
            app.note("resources.delete", delete.rect, true);
            if delete.clicked() {
                *act = Some(Act::Delete(entry.number));
            }
        });
        if let Some(why) = &self.delete_error {
            ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
    }

    fn question_buttons(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, question: &str, act: &mut Option<Act>) {
        let said = ui.add(egui::Label::new(RichText::new(question).font(theme::font(size::LABEL)).color(t.text)).wrap());
        app.note("resources.question", said.rect, true);
        ui.horizontal(|ui| {
            let remove = ui.button(RichText::new(tl!("Remove")).font(theme::font(size::LABEL)));
            app.note("resources.remove", remove.rect, true);
            let cancel = ui.button(RichText::new(tl!("Cancel")).font(theme::font(size::LABEL)));
            app.note("resources.cancel", cancel.rect, true);
            if remove.clicked()
                && let Some(number) = self.chosen
            {
                *act = Some(Act::Remove(number));
            }
            if cancel.clicked() {
                self.asking = false;
            }
        });
    }

    /// The box for a new name, its kind and Add, with the refusal under the box.
    fn add_box(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, act: &mut Option<Act>) {
        ui.add_space(6.0);
        let caption = ui.label(RichText::new(tl!("New name")).font(theme::font(size::LABEL)).color(t.text));
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 190.0).max(80.0);
            let edit = ui.add(TextEdit::singleline(&mut self.name).desired_width(width).char_limit(200).font(theme::font(size::LABEL)));
            let edit = edit.labelled_by(caption.id);
            app.note("resources.name", edit.rect, true);
            if std::mem::take(&mut self.focus_name) {
                edit.request_focus();
            }
            if edit.changed() {
                self.add_error = None;
            }
            if let Some(kind) = kind_combo(app, ui, "resources.newKind", self.new_kind, tl!("Kind of the new resource")) {
                self.new_kind = kind;
            }
            let add = ui.button(RichText::new(tl!("Add")).font(theme::font(size::LABEL)));
            app.note("resources.add", add.rect, true);
            let entered = edit.lost_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            if add.clicked() || entered {
                *act = Some(Act::Add);
            }
        });
        if let Some(why) = &self.add_error {
            let said = ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            app.note("resources.addError", said.rect, true);
        }
    }

    /// The names that activities show and the list lacks, each with Add to list.
    fn unlisted(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, act: &mut Option<Act>) {
        if self.catalogue.unlisted.is_empty() {
            return;
        }
        ui.add_space(6.0);
        ui.label(RichText::new(tl!("Named by activities, not in the list")).font(theme::font(size::LABEL)).color(t.text_dim));
        crate::card_scroll(80.0).id_salt("resources_unlisted").auto_shrink([false, true]).show(ui, |ui| {
            for (at, name) in self.catalogue.unlisted.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(name).font(theme::font(size::LABEL)).color(t.text)).truncate());
                    let add = ui.button(RichText::new(tl!("Add to list")).font(theme::font(size::LABEL)));
                    app.note(format!("resources.unlisted.{at}.add"), add.rect, true);
                    if add.clicked() {
                        *act = Some(Act::AddUnlisted(at, name.clone()));
                    }
                });
                if let Some((refused, why)) = &self.unlisted_error
                    && *refused == at
                {
                    ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                }
            }
        });
    }

    /// Carries out what a frame asked for. → whether the card stays open.
    fn apply(&mut self, app: &mut DiacraftApp, act: Act) -> bool {
        match act {
            Act::Close => return false,
            Act::Add => self.add(app),
            Act::Kind(number, kind) => {
                let params = json!({"resource": number, "kind": KINDS.get(kind).copied().unwrap_or(KINDS[0])});
                self.delete_error = app.execute("bpmn.resource_set", &params).err().map(|e| refusal_words(&e));
            }
            Act::Delete(number) => {
                if self.catalogue.find(number).is_some_and(|one| one.used > 0) {
                    self.asking = true;
                } else {
                    self.delete(app, number, false);
                }
            }
            Act::Remove(number) => self.delete(app, number, true),
            Act::AddUnlisted(at, name) => {
                self.unlisted_error = app.execute("bpmn.resource_add", &json!({"name": name})).err().map(|e| (at, refusal_words(&e)));
            }
        }
        true
    }

    fn add(&mut self, app: &mut DiacraftApp) {
        let kind = KINDS.get(self.new_kind).copied().unwrap_or(KINDS[0]);
        match app.execute("bpmn.resource_add", &json!({"name": self.name, "kind": kind})) {
            Ok(_) => {
                self.name.clear();
                self.add_error = None;
                self.focus_name = true;
            }
            Err(e) => self.add_error = Some(refusal_words(&e)),
        }
    }

    fn rename(&mut self, app: &mut DiacraftApp, number: u32, name: &str) -> bool {
        match app.execute("bpmn.resource_set", &json!({"resource": number, "name": name})) {
            Ok(_) => {
                self.renaming = None;
                self.rename_error = None;
                true
            }
            Err(e) => {
                self.rename_error = Some(refusal_words(&e));
                self.focus_rename = true;
                false
            }
        }
    }

    fn delete(&mut self, app: &mut DiacraftApp, number: u32, clears: bool) {
        self.asking = false;
        let answer = app.execute("bpmn.resource_delete", &json!({"resource": number, "clear": clears}));
        self.delete_error = answer.err().map(|e| refusal_words(&e));
    }
}

/// The widget of the row `at`.
fn row_id(at: usize) -> Id {
    Id::unique(("resources_row", at))
}

/// The box that holds the new name of the chosen row.
fn rename_box_id() -> Id {
    Id::unique("resources_rename_box")
}

/// The captions of the three columns.
fn header(ui: &mut Ui, t: &Tokens, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
    let name_width = (rect.width() - KIND_WIDTH - USED_WIDTH).max(60.0);
    let cell = |x: f32, width: f32| Rect::from_min_size(pos2(x, rect.top()), vec2(width, ROW));
    paint_cell(ui, t, cell(rect.left(), name_width), tl!("Name"));
    paint_cell(ui, t, cell(rect.left() + name_width, KIND_WIDTH), tl!("Kind"));
    paint_cell(ui, t, cell(rect.left() + name_width + KIND_WIDTH, USED_WIDTH), tl!("Used by"));
}

fn paint_cell(ui: &Ui, t: &Tokens, rect: Rect, text: &str) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.text(pos2(rect.left() + 4.0, rect.center().y), egui::Align2::LEFT_CENTER, text, theme::font(size::LABEL), t.text);
}

/// The label of a kind, whose stored word is not translated.
fn kind_word(kind: &str) -> &'static str {
    if kind == KINDS[1] { tl!("Entity") } else { tl!("Role") }
}

/// The drop-down of the two kinds. → the kind picked.
fn kind_combo(app: &mut DiacraftApp, ui: &mut Ui, name: &str, held: usize, caption: &str) -> Option<usize> {
    let mut picked = None;
    let shown = kind_word(KINDS.get(held).copied().unwrap_or(KINDS[0]));
    let combo = egui::ComboBox::from_id_salt(name).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).width(80.0);
    let out = combo.show_ui(ui, |ui| {
        for (at, kind) in KINDS.iter().enumerate() {
            let choice = ui.selectable_label(at == held, kind_word(kind));
            app.note(format!("{name}.{kind}"), choice.rect, true);
            if choice.clicked() {
                picked = Some(at);
            }
        }
    });
    out.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, caption));
    app.note(name.to_owned(), out.response.rect, true);
    picked
}
