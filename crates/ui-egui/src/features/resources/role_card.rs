//! The card of who does what on one or more activities: four tick lists, a box for a new name, and OK.
//!
//! The card holds what the person ticked and unticked. OK writes those names and no other, so a tick that the activities do not share stays as
//! each activity had it unless the person changed it.

use std::collections::BTreeMap;

use diacraft_i18n::{tl, tn};
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, vec2};
use serde_json::{Map, Value, json};

use super::names::{Catalogue, same};
use super::tick_list::{Mark, ROW, TickList};
use super::write_ticks;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};

/// The four roles, as the engine's commands name them.
pub(crate) const ROLES: [&str; 4] = ["responsible", "accountable", "consulted", "informed"];
/// The narrowest a list stands beside the others; below it they stand under each other.
const BESIDE: f32 = 150.0;

/// The card while it is open.
pub(crate) struct RoleCard {
    pub(super) generation: u64,
    page: u32,
    ids: Vec<u32>,
    /// The revision `catalogue` and `held` were read at.
    revision: Option<u64>,
    catalogue: Catalogue,
    /// What each activity holds now: its name and the names of each role.
    held: Vec<(String, [Vec<String>; 4])>,
    /// What the person ticked (true) and unticked (false): the role and the name, lower case.
    changes: BTreeMap<(usize, String), bool>,
    name: String,
    add_error: Option<String>,
    unlisted_error: Option<String>,
    error: Option<String>,
    /// Whether the first list takes the keyboard in the next frame.
    focus: bool,
}

/// What a frame of the card asks for.
enum Act {
    Add,
    AddUnlisted(String),
    Ok,
    Cancel,
}

impl RoleCard {
    pub(super) fn new(generation: u64, page: u32, ids: Vec<u32>) -> RoleCard {
        RoleCard {
            generation,
            page,
            ids,
            revision: None,
            catalogue: Catalogue::default(),
            held: Vec::new(),
            changes: BTreeMap::new(),
            name: String::new(),
            add_error: None,
            unlisted_error: None,
            error: None,
            focus: true,
        }
    }

    /// What the card holds, for the window's state.
    pub(super) fn state(&self) -> Value {
        let ticks: Map<String, Value> = ROLES
            .iter()
            .enumerate()
            .map(|(role, word)| {
                let each = self.catalogue.resources.iter().map(|one| {
                    let mark = match self.mark(role, &one.name) {
                        Mark::Off => json!(false),
                        Mark::On => json!(true),
                        Mark::Mixed => json!("mixed"),
                    };
                    (one.name.clone(), mark)
                });
                ((*word).to_owned(), Value::Object(each.collect()))
            })
            .collect();
        json!({"card": "activities", "ids": self.ids, "title": self.title(), "ticks": ticks, "unlisted": self.unlisted_names(),
            "name": self.name, "addError": self.add_error, "unlistedError": self.unlisted_error, "error": self.error})
    }

    /// The activity's name, or how many there are: one with no name to show is counted.
    fn title(&self) -> String {
        match self.held.as_slice() {
            [(name, _)] if !name.trim().is_empty() => tl!("Resources of {name}").replace("{name}", &diacraft_engine::shown(name, 40)),
            held => tn!(u64::try_from(held.len()).unwrap_or(u64::MAX), "Resources of {n} activity", "Resources of {n} activities"),
        }
    }

    /// How the activities hold `name` in the role before the person changes it.
    fn held_mark(&self, role: usize, name: &str) -> Mark {
        let count = self.held.iter().filter(|(_, roles)| roles.get(role).is_some_and(|names| names.iter().any(|n| same(n, name)))).count();
        match count {
            0 => Mark::Off,
            n if n == self.held.len() => Mark::On,
            _ => Mark::Mixed,
        }
    }

    /// How the card shows `name` in the role.
    fn mark(&self, role: usize, name: &str) -> Mark {
        match self.changes.get(&(role, name.to_lowercase())) {
            Some(true) => Mark::On,
            Some(false) => Mark::Off,
            None => self.held_mark(role, name),
        }
    }

    /// Ticks or clears `name` in the role: a mixed tick goes to ticked, then cleared, then back to mixed.
    fn toggle(&mut self, role: usize, name: &str) {
        let held = self.held_mark(role, name);
        let key = (role, name.to_lowercase());
        let now = match self.mark(role, name) {
            Mark::Mixed => Some(true),
            Mark::On => Some(false),
            Mark::Off => (held != Mark::Mixed).then_some(true),
        };
        match now {
            Some(ticked) if held != if ticked { Mark::On } else { Mark::Off } => {
                self.changes.insert(key, ticked);
            }
            _ => {
                self.changes.remove(&key);
            }
        }
    }

    /// The names that the activities hold and the list lacks, each once.
    fn unlisted_names(&self) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        for name in self.held.iter().flat_map(|(_, roles)| roles.iter().flatten()) {
            if !self.catalogue.holds(name) && !seen.iter().any(|other| same(other, name)) {
                seen.push(name.clone());
            }
        }
        seen
    }

    /// Reads the list and the activities again after the drawing changed. → false when they are gone.
    fn refresh(&mut self, app: &mut DiacraftApp) -> bool {
        let revision = app.session().revision();
        if self.revision == Some(revision) {
            return true;
        }
        let list = app.execute("bpmn.resources", &json!({}));
        let roles = app.execute("bpmn.raci", &json!({"ids": self.ids, "page": self.page}));
        let (Ok(list), Ok(roles)) = (list, roles) else { return false };
        self.catalogue = Catalogue::of(&list);
        self.held = held_of(&roles);
        self.revision = Some(revision);
        true
    }

    /// Draws the card; → whether it stays open.
    pub(super) fn show(&mut self, app: &mut DiacraftApp, ctx: &Context, t: Tokens) -> bool {
        if !self.refresh(app) {
            return false;
        }
        let window = crate::dialog_room(ctx);
        let width = (window.width() - 60.0).clamp(200.0, 720.0);
        // What the title, the box and the buttons leave of the window's height.
        let room = (window.height() - 220.0).clamp(ROW * 3.0, 360.0);
        let mut act = None;
        let mut entered = false;
        let modal =
            crate::modal(ctx, Id::unique("activity_resources_dialog")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
                ui.set_width(width);
                ui.label(RichText::new(self.title()).font(theme::font(size::TAB + 1.0)).color(t.text));
                entered = self.lists(app, ui, &t, width, room);
                self.add_box(app, ui, &t, &mut act);
                self.unlisted(app, ui, &t, &mut act);
                if let Some(why) = &self.error {
                    ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                }
                self.buttons(app, ui, &mut act);
            });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        if crate::window::widgets::take_escape(ctx, app.ui.menu_was_open) {
            return false;
        }
        // Enter is OK in a list and with nothing focused; a box of its own takes it for its button.
        if entered || crate::window::widgets::take_default_enter(ctx, app.ui.menu_was_open) {
            act = Some(Act::Ok);
        }
        act.is_none_or(|act| self.apply(app, act))
    }

    /// The four lists, side by side or under each other. → whether Enter was pressed in one of them.
    fn lists(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, width: f32, room: f32) -> bool {
        let beside = width >= BESIDE * 4.0;
        if self.catalogue.resources.is_empty() {
            ui.label(RichText::new(tl!("The drawing has no resources yet.")).font(theme::font(size::LABEL)).color(t.text_dim));
            return false;
        }
        let first = std::mem::take(&mut self.focus);
        let mut entered = false;
        if beside {
            let each = (width - 3.0 * ui.spacing().item_spacing.x) / 4.0;
            ui.horizontal_top(|ui| {
                for role in 0..ROLES.len() {
                    ui.vertical(|ui| {
                        ui.set_width(each);
                        entered |= self.list(app, ui, t, role, room, first && role == 0);
                    });
                }
            });
        } else {
            crate::card_scroll(room).id_salt("raci_stacked").auto_shrink([false, true]).show(ui, |ui| {
                for role in 0..ROLES.len() {
                    entered |= self.list(app, ui, t, role, ROW * 5.0, first && role == 0);
                }
            });
        }
        entered
    }

    /// One list under its caption. → whether Enter was pressed in it.
    fn list(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, role: usize, height: f32, first: bool) -> bool {
        let Some(word) = ROLES.get(role) else { return false };
        ui.label(RichText::new(role_caption(role)).font(theme::font(size::LABEL)).color(t.text_dim));
        let rows: Vec<(u32, String, Mark)> =
            self.catalogue.resources.iter().map(|one| (one.number, one.name.clone(), self.mark(role, &one.name))).collect();
        let element = format!("raci.{word}");
        let list = TickList { id: Id::unique(("raci_list", role)), element: &element, rows: &rows, height };
        let ticked = list.show(app, ui, t, first);
        if let Some(name) = ticked.clicked.and_then(|at| rows.get(at)).map(|row| row.1.clone()) {
            self.toggle(role, &name);
            self.error = None;
        }
        ui.add_space(4.0);
        ticked.entered
    }

    /// The box that adds a new name to the drawing's list, ticked nowhere.
    fn add_box(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, act: &mut Option<Act>) {
        ui.add_space(4.0);
        let caption = ui.label(RichText::new(tl!("New name")).font(theme::font(size::LABEL)).color(t.text));
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 80.0).max(80.0);
            let edit = ui.add(TextEdit::singleline(&mut self.name).desired_width(width).char_limit(200).font(theme::font(size::LABEL)));
            let edit = edit.labelled_by(caption.id);
            app.note("raci.name", edit.rect, true);
            if edit.changed() {
                self.add_error = None;
            }
            let add = ui.button(RichText::new(tl!("Add")).font(theme::font(size::LABEL)));
            app.note("raci.add", add.rect, true);
            let entered = edit.lost_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            if add.clicked() || entered {
                *act = Some(Act::Add);
            }
        });
        if let Some(why) = &self.add_error {
            let said = ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            app.note("raci.addError", said.rect, true);
        }
    }

    /// The names that the activities hold and the list lacks, each with Add to list.
    fn unlisted(&mut self, app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, act: &mut Option<Act>) {
        let names = self.unlisted_names();
        if names.is_empty() {
            return;
        }
        ui.add_space(6.0);
        ui.label(RichText::new(tl!("Named by activities, not in the list")).font(theme::font(size::LABEL)).color(t.text_dim));
        crate::card_scroll(80.0).id_salt("raci_unlisted").auto_shrink([false, true]).show(ui, |ui| {
            for (at, name) in names.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(name).font(theme::font(size::LABEL)).color(t.text)).truncate());
                    let add = ui.button(RichText::new(tl!("Add to list")).font(theme::font(size::LABEL)));
                    app.note(format!("raci.unlisted.{at}.add"), add.rect, true);
                    if add.clicked() {
                        *act = Some(Act::AddUnlisted(name.clone()));
                    }
                });
            }
        });
        if let Some(why) = &self.unlisted_error {
            ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
    }

    fn buttons(&self, app: &mut DiacraftApp, ui: &mut Ui, act: &mut Option<Act>) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            crate::window::widgets::dialog_help(ui, "activity_resources", None);
            let button = |words| egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
            let ok = ui.add(button(tl!("OK")));
            let cancel = ui.add(button(tl!("Cancel")));
            app.note("raci.ok", ok.rect, true);
            app.note("raci.cancel", cancel.rect, true);
            if ok.clicked() {
                *act = Some(Act::Ok);
            }
            if cancel.clicked() {
                *act = Some(Act::Cancel);
            }
        });
    }

    /// Carries out what a frame asked for. → whether the card stays open.
    fn apply(&mut self, app: &mut DiacraftApp, act: Act) -> bool {
        match act {
            Act::Cancel => return false,
            Act::Ok => return !self.write(app),
            Act::Add => match app.execute("bpmn.resource_add", &json!({"name": self.name})) {
                Ok(_) => {
                    self.name.clear();
                    self.add_error = None;
                }
                Err(e) => self.add_error = Some(refusal_words(&e)),
            },
            Act::AddUnlisted(name) => {
                self.unlisted_error = app.execute("bpmn.resource_add", &json!({"name": name})).err().map(|e| refusal_words(&e));
            }
        }
        true
    }

    /// Writes the ticks that were changed, as one step Shape Data. → whether the card may close.
    fn write(&mut self, app: &mut DiacraftApp) -> bool {
        let (add, remove) = self.sides();
        match write_ticks(app, self.page, &self.ids, add, remove) {
            Ok(()) => true,
            Err(e) => {
                self.error = Some(refusal_words(&e));
                false
            }
        }
    }

    /// The names that were ticked and unticked, by role, as the list or the activities spell them.
    fn sides(&self) -> (Map<String, Value>, Map<String, Value>) {
        let mut add = Map::new();
        let mut remove = Map::new();
        for (role, word) in ROLES.iter().enumerate() {
            for (ticked, side) in [(true, &mut add), (false, &mut remove)] {
                let names: Vec<&str> = self
                    .catalogue
                    .resources
                    .iter()
                    .filter(|one| self.changes.get(&(role, one.name.to_lowercase())) == Some(&ticked))
                    .map(|one| one.name.as_str())
                    .collect();
                if !names.is_empty() {
                    side.insert((*word).to_owned(), json!(names));
                }
            }
        }
        (add, remove)
    }
}

/// The caption of a role in the current language.
fn role_caption(role: usize) -> &'static str {
    match role {
        0 => tl!("Responsible"),
        1 => tl!("Accountable"),
        2 => tl!("Consulted"),
        _ => tl!("Informed"),
    }
}

/// The name and the four roles of each activity, as `bpmn.raci` gives them.
fn held_of(answer: &Value) -> Vec<(String, [Vec<String>; 4])> {
    let names =
        |v: &Value| -> Vec<String> { v.as_array().map(|all| all.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default() };
    let activities = answer["activities"]
        .as_array()
        .map(|all| all.iter().map(|one| (one["name"].as_str().unwrap_or_default().to_owned(), ROLES.map(|role| names(&one[role])))).collect());
    activities.unwrap_or_default()
}
