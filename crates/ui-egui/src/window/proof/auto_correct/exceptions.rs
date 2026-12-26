//! The exceptions of the capital rules and the window over AutoCorrect that edits them: First Letter holds the abbreviations after which no
//! capital is forced, INitial CAps the words that keep two capitals.

use diacraft_engine::prefs::{MAX_EXCEPTION_CHARS, MAX_EXCEPTIONS};
use diacraft_i18n::{n_, tl};
use egui::{Context, Id, Key, Modifiers, Ui, vec2};
use serde_json::{Value, json};

use super::window::{ROW_H, Seen, button, list_frame, title, words};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The tabs of the window: what the window state calls each, its name, the caption over its box and the list of `autocorrect.exceptions` it edits.
pub(super) static EXCEPTION_TABS: [(&str, &str, &str, &str); 2] = [
    ("first-letter", n_!("First Letter"), n_!("Don't capitalize after"), "first_letter"),
    ("initial-caps", n_!("INitial CAps"), n_!("Don't correct"), "initial_caps"),
];

/// One exception list as the window holds it: the entries that cannot be taken out, and the person's own as they were read and as they are now.
#[derive(Clone)]
pub(super) struct ExceptionList {
    carried: Vec<String>,
    start: Vec<String>,
    now: Vec<String>,
    /// First Letter compares its abbreviations in small letters, INitial CAps its words letter for letter.
    any_case: bool,
}

/// The Exceptions window while it is open: a copy of both lists, which its OK gives back to the window under it.
pub(super) struct ExceptionsDraft {
    /// The place of the tab in front in [`EXCEPTION_TABS`].
    pub tab: usize,
    /// What the box holds.
    pub word: String,
    pub lists: [ExceptionList; 2],
}

/// What a press chose.
pub(super) enum Choice {
    Keep,
    Drop,
}

impl ExceptionList {
    /// The list whose entries are `effective`, of which `own` are the person's.
    pub(super) fn new(effective: &[String], own: Vec<String>, any_case: bool) -> ExceptionList {
        let carried = effective.iter().filter(|word| !own.iter().any(|mine| same(any_case, mine, word))).cloned().collect();
        ExceptionList { carried, start: own.clone(), now: own, any_case }
    }

    /// The entries, sorted.
    pub(super) fn shown(&self) -> Vec<&str> {
        let mut all: Vec<&str> = self.carried.iter().chain(&self.now).map(String::as_str).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Whether `word` is one of the person's own entries, which can be taken out.
    pub(super) fn is_own(&self, word: &str) -> bool {
        self.now.iter().any(|entry| same(self.any_case, entry, word))
    }

    /// Whether `word` can be added: one word of at most 64 characters that the list has not, with room left.
    pub(super) fn can_add(&self, word: &str) -> bool {
        let fits = !word.is_empty() && word.chars().nth(MAX_EXCEPTION_CHARS).is_none() && !word.chars().any(|c| c.is_control() || c.is_whitespace());
        fits && !self.is_own(word) && !self.carried.iter().any(|entry| same(self.any_case, entry, word)) && self.now.len() < MAX_EXCEPTIONS
    }

    /// → whether it was added.
    pub(super) fn add(&mut self, word: &str) -> bool {
        let added = self.can_add(word);
        if added {
            self.now.push(word.to_owned());
        }
        added
    }

    /// Takes a word of the person's own out. → whether there was one.
    pub(super) fn delete(&mut self, word: &str) -> bool {
        let before = self.now.len();
        let any_case = self.any_case;
        self.now.retain(|entry| !same(any_case, entry, word));
        self.now.len() != before
    }

    /// The commands that make the engine's list `name` what the window's is: the words taken out first.
    pub(super) fn changes(&self, name: &str) -> Vec<(&'static str, Value)> {
        let send = |key: &str, word: &String| ("autocorrect.exceptions", json!({"list": name, key: word}));
        let removed = self.start.iter().filter(|word| !self.now.contains(word)).map(|word| send("remove", word));
        let added = self.now.iter().filter(|word| !self.start.contains(word)).map(|word| send("add", word));
        removed.chain(added).collect()
    }
}

/// First Letter and INitial CAps, from an answer of `autocorrect.exceptions`.
pub(super) fn lists_of(answer: &Value) -> [ExceptionList; 2] {
    let texts = |value: &Value| value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
    EXCEPTION_TABS.map(|(.., name)| ExceptionList::new(&texts(&answer[name]), texts(&answer["own"][name]), name == "first_letter"))
}

/// One frame of the window.
pub(super) fn show(app: &mut DiacraftApp, ctx: &Context, t: Tokens, draft: &mut ExceptionsDraft) -> Option<Choice> {
    let screen = crate::dialog_room(ctx);
    let width = (screen.width() - 100.0).clamp(280.0, 400.0);
    let height = (screen.height() - 340.0).clamp(ROW_H * 3.0, ROW_H * 8.0);
    // Read before the box draws, so that Enter in it is Add and not OK.
    let entered = crate::window::widgets::take_default_enter(ctx, app.ui.menu_was_open);
    let mut choice = None;
    let mut seen = Seen::new();
    let modal = crate::modal(ctx, Id::unique("auto_correct_exceptions")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
        ui.set_width(width);
        title(ui, &t, tl!("AutoCorrect Exceptions"));
        tab_row(ui, &t, draft, &mut seen);
        word_row(ui, &t, draft, &mut seen);
        word_rows(ui, &t, draft, height, &mut seen);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            crate::window::widgets::dialog_help(ui, "auto_correct_exceptions", EXCEPTION_TABS.get(draft.tab).map(|(_, name, ..)| *name));
            if button(ui, "autocorrect.exceptions.ok", tl!("OK"), true, &mut seen).clicked() {
                choice = Some(Choice::Keep);
            }
            if button(ui, "autocorrect.exceptions.cancel", tl!("Cancel"), true, &mut seen).clicked() {
                choice = Some(Choice::Drop);
            }
        });
    });
    crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
    for (name, rect, enabled) in seen {
        app.note(name, rect, enabled);
    }
    if entered {
        choice = Some(Choice::Keep);
    } else if crate::window::widgets::take_escape(ctx, app.ui.menu_was_open) {
        choice = Some(Choice::Drop);
    }
    choice
}

fn tab_row(ui: &mut Ui, t: &Tokens, draft: &mut ExceptionsDraft, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        for (n, (slug, name, ..)) in EXCEPTION_TABS.iter().enumerate() {
            let tab = ui.add(egui::Button::selectable(draft.tab == n, words(diacraft_i18n::text(name), t)));
            seen.push((format!("autocorrect.exceptions.tab.{slug}"), tab.rect, true));
            if tab.clicked() && draft.tab != n {
                draft.tab = n;
                draft.word.clear();
            }
        }
    });
    ui.add_space(6.0);
}

/// The caption, the box for a word, Add and Delete.
fn word_row(ui: &mut Ui, t: &Tokens, draft: &mut ExceptionsDraft, seen: &mut Seen) {
    let Some(&(_, _, caption, _)) = EXCEPTION_TABS.get(draft.tab) else { return };
    let Some(list) = draft.lists.get_mut(draft.tab) else { return };
    let caption = diacraft_i18n::text(caption);
    ui.label(words(caption, t));
    ui.horizontal(|ui| {
        let edit = ui.add(egui::TextEdit::singleline(&mut draft.word).desired_width(ui.available_width() - 170.0).font(theme::font(size::LABEL)));
        let typed = draft.word.clone();
        edit.widget_info(|| egui::WidgetInfo {
            current_text_value: Some(typed.clone()),
            ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption)
        });
        seen.push(("autocorrect.exceptions.word".to_owned(), edit.rect, true));
        let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let can_add = list.can_add(&draft.word);
        if button(ui, "autocorrect.exceptions.add", tl!("Add"), can_add, seen).clicked() || entered {
            list.add(&draft.word);
        }
        if button(ui, "autocorrect.exceptions.delete", tl!("Delete"), list.is_own(&draft.word), seen).clicked() {
            list.delete(&draft.word);
            ui.ctx().request_repaint();
        }
    });
}

/// The words of the tab in front: a click puts one in the box, and Delete on it takes it out.
fn word_rows(ui: &mut Ui, t: &Tokens, draft: &mut ExceptionsDraft, height: f32, seen: &mut Seen) {
    let tab = draft.tab;
    let Some(list) = draft.lists.get_mut(tab) else { return };
    let shown = list.shown();
    let (mut picked, mut gone) = (None, None);
    list_frame(t).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        let area = egui::ScrollArea::vertical().id_salt(("autocorrect_words", tab)).max_height(height).min_scrolled_height(height);
        area.auto_shrink([false, false]).show_rows(ui, ROW_H, shown.len(), |ui, range| {
            for n in range {
                let Some(word) = shown.get(n) else { continue };
                let colour = if list.is_own(word) { t.text } else { t.text_dim };
                let text = words(word, t).color(colour);
                let row = ui.add(egui::Button::selectable(draft.word == *word, text).min_size(vec2(ui.available_width(), ROW_H)));
                seen.push((format!("autocorrect.exceptions.row.{n}"), row.rect, true));
                if row.clicked() {
                    picked = Some((*word).to_owned());
                    row.request_focus();
                }
                if row.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete)) {
                    gone = Some((*word).to_owned());
                }
            }
        });
    });
    if let Some(picked) = picked {
        draft.word = picked;
    }
    if let Some(gone) = gone {
        list.delete(&gone);
    }
}

/// Whether two entries are one.
fn same(any_case: bool, a: &str, b: &str) -> bool {
    if any_case { a.to_lowercase() == b.to_lowercase() } else { a == b }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/proof/auto_correct/exceptions/tests.rs"]
mod tests;
