//! The resources that the activities selected need: all of these or any one of these, with a quantity each, from the drawing's list.

use diacraft_i18n::{reason, tl};
use egui::{Label, RichText, Ui};
use serde_json::{Value, json};

use super::numbers::{read, show};
use super::row::{NumberBox, WordList, label_of_row, said, source_words};
use super::{Common, Key, NO_SUCH_NAME, Shown};
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::window::theme::{self, Tokens, size};

/// The most resources a list names in the drop-down of those to add.
const MOST_CHOICES: usize = 300;

/// The name of the editor's fields and buttons in `ui.elements`.
const NAME: &str = "simulation.value.needs";

/// What an activity needs, as the pane edits it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Needed {
    /// Any one of the resources, not all of them.
    pub any: bool,
    /// The number of each resource in the drawing's list, with how many of it.
    pub of: Vec<(u32, u64)>,
}

/// What the editor of the needs is drawn from.
struct Editing<'a> {
    shown: &'a Shown,
    common: Common,
    needed: Needed,
    source: String,
}

impl Needed {
    /// What `simulation.values` answers: `{"all": [...]}` or `{"any": [...]}`.
    pub(super) fn of(value: Option<&Value>) -> Needed {
        let any = value.is_some_and(|value| value.get("any").is_some());
        let listed = value.and_then(|value| value.get(if any { "any" } else { "all" })).and_then(Value::as_array);
        let need = |need: &Value| Some((u32::try_from(need["resource"].as_u64()?).ok()?, need["quantity"].as_u64().unwrap_or(1)));
        Needed { any, of: listed.into_iter().flatten().filter_map(need).collect() }
    }

    /// What `simulation.set` takes. A list with nothing in it says that the activity needs nobody.
    pub(super) fn value(&self) -> Value {
        let listed: Vec<Value> = self.of.iter().map(|(resource, quantity)| json!({"resource": resource, "quantity": quantity})).collect();
        let word = if self.any { "any" } else { "all" };
        json!({ word: listed })
    }
}

impl DiacraftApp {
    /// The editor of what the activities selected need.
    pub(in crate::features::simulation) fn needs_editor(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown) {
        let common = shown.common(Key::Needs);
        let needed = Needed::of(common.value.as_ref());
        let editing = Editing { shown, source: source_words(shown, Key::Needs, &common), common, needed };
        label_of_row(ui, t, Key::Needs.label(false));
        self.needs_notes(ui, t, &editing);
        self.needs_how(ui, t, &editing);
        for at in 0..editing.needed.of.len().min(MOST_CHOICES) {
            self.need_row(ui, t, &editing, at);
        }
        self.needs_add(ui, t, &editing);
        let (page, ids) = (shown.asked.page, shown.asked.ids.as_slice());
        if self.source_line(ui, t, NAME, &editing.source, shown.can_clear(Key::Needs)) {
            self.clear_value(Key::Needs, page, ids);
        }
    }

    /// What is held and not read: a name the drawing's list lacks as it is told, any other in words.
    fn needs_notes(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        let mut said = Vec::new();
        for what in editing.shown.notes(Key::Needs) {
            // The engine names what no list of the drawing holds.
            let words = match what.starts_with(NO_SUCH_NAME) {
                true => reason(&what).into_owned(),
                // i18n: The resources that a task needs are written in a way that DiaCraft does not read.
                false => tl!("Set by another program").to_owned(),
            };
            if !said.contains(&words) {
                said.push(words);
            }
        }
        for words in said {
            ui.add(Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
        if editing.common.differs {
            // i18n: The shapes selected do not have the same value.
            ui.add(Label::new(RichText::new(tl!("Different values")).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        }
    }

    fn needs_how(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        // i18n: A task needs every one of the resources listed.
        let all = tl!("All of these");
        // i18n: A task needs one of the resources listed, any of them.
        let any = tl!("Any one of these");
        let words = if editing.needed.any { any } else { all };
        // i18n: What a screen reader says of the list that says how many of the resources a task needs. {value} is the way chosen.
        let spoken = tl!("Resources needed, {value}").replace("{value}", words);
        let choices = vec![("all".to_owned(), all.to_owned()), ("any".to_owned(), any.to_owned())];
        let name = format!("{NAME}.how");
        let marked = Some(usize::from(editing.needed.any));
        if let Some(at) = self.word_list(ui, t, WordList { name: &name, said: &spoken, shown: words, choices, marked }) {
            let needed = Needed { any: at == 1, of: editing.needed.of.clone() };
            if needed.any != editing.needed.any && !needed.of.is_empty() {
                self.write_needs(editing.shown, &needed, &name);
            }
        }
    }

    /// The name of one resource, the box of how many of it and the button that takes it out.
    fn need_row(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>, at: usize) {
        let Some(&(resource, quantity)) = editing.needed.of.get(at) else { return };
        // i18n: A resource that the drawing's list does not hold, by its number.
        let missing = || tl!("Resource {n}").replace("{n}", &resource.to_string());
        let called = editing.shown.resources.find(resource).map_or_else(missing, |entry| entry.name.clone());
        ui.horizontal(|ui| {
            ui.add(Label::new(RichText::new(&called).font(theme::font(size::LABEL)).color(t.text)).wrap());
            let button = ui.add(egui::Button::new(RichText::new("\u{00d7}").font(theme::font(size::LABEL))));
            // i18n: A button: takes a resource out of what a task needs. {name} is the resource.
            let words = tl!("Remove {name}").replace("{name}", &called);
            crate::window::widgets::name_button(&button, true, &words);
            self.note(format!("{NAME}.{at}.remove"), button.rect, true);
            if button.clicked() {
                let mut needed = editing.needed.clone();
                needed.of.remove(at);
                self.write_needs(editing.shown, &needed, NAME);
            }
        });
        let text = show(&self.simulation_numbers(), count_of(quantity));
        let name = format!("{NAME}.{at}");
        // i18n: How many of a resource a task needs. {name} is the resource.
        let label = tl!("Quantity of {name}").replace("{name}", &called);
        let spoken = said(&label, &text, "", &editing.source);
        let (page, ids) = (editing.shown.asked.page, editing.shown.asked.ids.as_slice());
        self.number_box(ui, t, NumberBox { name: &name, said: spoken, text, unit: "", hint: None, page, ids });
    }

    /// The list of the resources that can be added, and the button that opens the drawing's list.
    fn needs_add(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        let held: Vec<u32> = editing.needed.of.iter().map(|(resource, _)| *resource).collect();
        let others: Vec<(u32, String)> = editing
            .shown
            .resources
            .resources
            .iter()
            .filter(|entry| !held.contains(&entry.number))
            .take(MOST_CHOICES)
            .map(|entry| (entry.number, entry.name.clone()))
            .collect();
        if !others.is_empty() {
            // i18n: A drop-down list: adds a resource to what a task needs.
            let add = tl!("Add...");
            let choices = others.iter().map(|(number, name)| (number.to_string(), name.clone())).collect();
            let name = format!("{NAME}.add");
            // i18n: What a screen reader says of the list that adds a resource to what a task needs.
            let spoken = tl!("Add a resource");
            if let Some((number, _)) =
                self.word_list(ui, t, WordList { name: &name, said: spoken, shown: add, choices, marked: None }).and_then(|at| others.get(at))
            {
                let mut needed = editing.needed.clone();
                needed.of.push((*number, 1));
                self.write_needs(editing.shown, &needed, &name);
            }
        }
        // i18n: A button: opens the drawing's list of resources, the people and tools.
        let button = text_button(ui, t, tl!("Edit List..."), true);
        self.note(format!("{NAME}.editList"), button.rect, true);
        if button.clicked() {
            self.execute_or_say("window.resources", &json!({}));
        }
    }

    fn write_needs(&mut self, shown: &Shown, needed: &Needed, field: &str) {
        let (page, ids) = (shown.asked.page, shown.asked.ids.as_slice());
        match self.write_value(Key::Needs, needed.value(), page, ids) {
            Ok(()) => {
                self.ui.simulation.drafts.refused = None;
                self.field_accepted();
            }
            Err(why) => self.field_refused(field, why, page, ids),
        }
    }

    /// The quantity of the need at `at` typed in its box.
    pub(super) fn send_quantity_typed(&mut self, at: usize, of: (u32, &[u32]), text: &str, field: &str) {
        let format = self.simulation_numbers();
        let Some(shown) = self.values_of(of.0, of.1) else { return };
        let mut needed = Needed::of(shown.common(Key::Needs).value.as_ref());
        let quantity = read(&format, text).filter(|number| number.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(number));
        let Some(one) = needed.of.get_mut(at) else { return };
        let Some(quantity) = quantity else {
            // i18n: How many of a resource a task needs is a whole number from 1 on.
            let why = tl!("A quantity is a whole number from 1 on.").to_owned();
            self.field_refused(field, why, shown.asked.page, &shown.asked.ids);
            self.ui.simulation.drafts.refused = Some((field.to_owned(), text.to_owned()));
            return;
        };
        one.1 = super::numbers::whole(quantity);
        self.write_needs(&shown, &needed, field);
    }
}

/// A quantity as a number.
fn count_of(quantity: u64) -> f64 {
    u32::try_from(quantity).map_or(f64::from(u32::MAX), f64::from)
}
