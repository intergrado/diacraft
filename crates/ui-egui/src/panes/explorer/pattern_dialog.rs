//! The dialogs New Pattern and Pattern Properties, one dialog with two titles: the name of a fill pattern, a line pattern or a line end of the drawing, what it is for and how it covers.
//!
//! New Pattern... in the menu of a folder of Drawing Explorer opens it with the type of the folder, and Pattern Properties... in the menu of a pattern with what the pattern has. OK sends one
//! `pattern.new`, or one `pattern.properties` with what changed, and nothing where nothing changed. A refusal stays in the dialog in the engine's words. Cancel and Escape write nothing.

mod mode_tiles;

use diacraft_engine::Result;
use diacraft_i18n::{n_, tc, tl};
use egui::{Context, Id, Rect, RichText, TextEdit, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::commands::refusal::refusal_words;
use crate::dialogs::behavior::rows::{heading, radio_row, tick_row};
use crate::features::format::Pressed;
use crate::stencils::PatternUse;
use crate::window::theme::{self, Tokens, size};

/// The most characters the box of the name takes: the most a master's name holds.
const NAME_CHARS: usize = 255;

/// The types in the order of the dialog, each with its words and the ways it covers, the first of them chosen at first.
const TYPES: [(PatternUse, &str, Modes); 3] = [
    (
        PatternUse::Fill,
        n_!("Fill pattern"),
        &[
            ("repeated", n_!("Repeat the pattern over the shape")),
            ("centered", n_!("One copy in the center of the shape")),
            ("stretched", n_!("One copy stretched to the size of the shape")),
        ],
    ),
    (
        PatternUse::Line,
        n_!("Line pattern"),
        &[
            ("bent", n_!("Copies that bend with the line")),
            ("straight", n_!("Copies that turn with the line and do not bend")),
            ("once", n_!("One copy over the whole line")),
            ("on_top", n_!("Copies on top of the line")),
        ],
    ),
    (PatternUse::End, n_!("Line end"), &[("turned", n_!("Turn with the line")), ("upright", n_!("Stay upright"))]),
];

/// What a pattern is: its name, its type, the way it covers and whether it scales.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    name: String,
    kind: PatternUse,
    mode: &'static str,
    scaled: bool,
}

/// The dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct PatternDialog {
    /// The pattern it changes and what that was when the dialog opened; `None` for a new one.
    pattern: Option<(u32, Draft)>,
    draft: Draft,
    /// Whether the box of the name takes the keyboard in the next frame.
    focus: bool,
    /// What the engine said when OK failed.
    error: Option<String>,
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Choice {
    ok: bool,
    cancel: bool,
}

/// The ways a type covers: for each the word that the commands take and the words of the choice.
type Modes = &'static [(&'static str, &'static str)];

impl PatternDialog {
    /// The command that OK sends and its parameters; `None` where nothing changed.
    fn request(&self) -> Option<(&'static str, Value)> {
        let Draft { name, kind, mode, scaled } = &self.draft;
        let name = name.trim();
        let Some((id, was)) = &self.pattern else {
            let mut params = json!({"kind": kind.word(), "mode": mode, "scaled": scaled});
            // A name left empty is one that the engine finds.
            if let Some(map) = params.as_object_mut().filter(|_| !name.is_empty()) {
                map.insert("name".to_owned(), json!(name));
            }
            return Some(("pattern.new", params));
        };
        let mut changed = Map::new();
        if name != was.name {
            changed.insert("name".to_owned(), json!(name));
        }
        if *kind != was.kind {
            changed.insert("kind".to_owned(), json!(kind.word()));
        }
        if *kind != was.kind || *mode != was.mode {
            changed.insert("mode".to_owned(), json!(mode));
        }
        if *scaled != was.scaled {
            changed.insert("scaled".to_owned(), json!(scaled));
        }
        if changed.is_empty() {
            return None;
        }
        changed.insert("pattern".to_owned(), json!(id));
        Some(("pattern.properties", Value::Object(changed)))
    }

    /// Chooses the type `kind`: the way it covers is the type's first, or the pattern's own for the type it has.
    fn choose_kind(&mut self, kind: PatternUse) {
        if self.draft.kind == kind {
            return;
        }
        let own = self.pattern.as_ref().filter(|(_, was)| was.kind == kind).map(|(_, was)| was.mode);
        self.draft.kind = kind;
        self.draft.mode = own.unwrap_or_else(|| first_mode(kind));
    }
}

impl DiacraftApp {
    /// The dialog for the window state and tests: `null` when it is closed.
    pub(crate) fn pattern_dialog_state(&self) -> Value {
        let Some(dialog) = &self.ui.pattern_dialog else { return Value::Null };
        let Draft { name, kind, mode, scaled } = &dialog.draft;
        let pattern = dialog.pattern.as_ref().map(|(id, _)| id);
        json!({"pattern": pattern, "name": name, "kind": kind.word(), "mode": mode, "scaled": scaled, "error": dialog.error})
    }

    /// `window.patternProperties`: opens the dialog for the pattern `pattern` of the drawing, or for a new one of the type `kind`. An open dialog stays as it is.
    pub(crate) fn open_pattern_dialog(&mut self, kind: Option<&str>, pattern: Option<u32>) -> Result<()> {
        const ID: &str = "window.patternProperties";
        if self.ui.pattern_dialog.is_some() {
            return Ok(());
        }
        let kind = match kind {
            Some(word) => PatternUse::from_word(word).ok_or_else(|| bad(ID, "`kind` must be fill, line or line_end"))?,
            None => PatternUse::Fill,
        };
        let fresh = Draft { name: String::new(), kind, mode: first_mode(kind), scaled: false };
        let held = pattern.map(|id| self.held_pattern(id).map(|draft| (id, draft)).ok_or_else(|| bad(ID, format!("there is no pattern {id}"))));
        let pattern = held.transpose()?;
        let draft = pattern.as_ref().map_or(fresh, |(_, draft)| draft.clone());
        self.ui.pattern_dialog = Some(PatternDialog { pattern, draft, focus: true, error: None });
        Ok(())
    }

    pub(crate) fn close_pattern_dialog(&mut self) {
        self.ui.pattern_dialog = None;
    }

    /// What the pattern `id` of the drawing is.
    fn held_pattern(&mut self, id: u32) -> Option<Draft> {
        // The list has no hidden pattern and is held to a limit, so the pattern itself is asked about.
        let uses = self.execute("pattern.uses", &json!({ "pattern": id })).ok()?;
        let text = |key: &str| uses.get(key).and_then(Value::as_str);
        let kind = PatternUse::from_word(text("kind")?)?;
        let mode = modes_of(kind).iter().map(|(word, _)| *word).find(|word| Some(*word) == text("mode"))?;
        Some(Draft { name: text("name")?.to_owned(), kind, mode, scaled: uses.get("scaled").and_then(Value::as_bool)? })
    }

    /// OK: the dialog closes when its command is done, and stays with the engine's words when it is refused. The folder of a new pattern opens.
    fn apply_pattern_dialog(&mut self) {
        let Some(dialog) = &self.ui.pattern_dialog else { return };
        let (is_new, kind) = (dialog.pattern.is_none(), dialog.draft.kind);
        let Some((command, params)) = dialog.request() else {
            self.close_pattern_dialog();
            return;
        };
        match self.execute(command, &params) {
            Ok(_) => {
                self.close_pattern_dialog();
                if is_new {
                    self.show_pattern_folder(kind);
                }
            }
            Err(e) => {
                if let Some(dialog) = self.ui.pattern_dialog.as_mut() {
                    dialog.error = Some(refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn pattern_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.pattern_dialog.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(240.0, 380.0);
        let content_h = (screen.height() - 160.0).clamp(140.0, 520.0);
        let mut pressed = Choice::default();
        // Enter is OK while no control but the box of the name has the keyboard.
        if crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("pattern_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = if dialog.pattern.is_some() { tl!("Pattern Properties") } else { tl!("New Pattern") };
            crate::window::widgets::dialog_title(ui, &t, title);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            crate::card_scroll(content_h).id_salt("pattern_content").auto_shrink([false, true]).show(ui, |ui| {
                let inner = ui.available_width();
                ui.set_width(inner);
                pressed.ok |= contents(ui, &t, &mut dialog, &mut seen);
            });
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "pattern", None);
                for (label, key, ok) in [(tl!("OK"), "pattern.ok", true), (tl!("Cancel"), "pattern.cancel", false)] {
                    let button = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), button.rect, true));
                    if button.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            pressed.cancel = true;
        }
        self.ui.pattern_dialog = Some(dialog);
        if pressed.cancel {
            self.close_pattern_dialog();
        } else if pressed.ok {
            self.apply_pattern_dialog();
        }
    }
}

/// The ways a pattern of the type `kind` covers.
fn modes_of(kind: PatternUse) -> Modes {
    TYPES.iter().find(|(of, _, _)| *of == kind).map_or(&[], |(_, _, modes)| modes)
}

fn first_mode(kind: PatternUse) -> &'static str {
    modes_of(kind).first().map_or("", |(word, _)| word)
}

/// The box of the name, the types, the ways the chosen type covers and the box Scale. → whether Enter in the name asked for OK.
fn contents(ui: &mut Ui, t: &Tokens, dialog: &mut PatternDialog, seen: &mut Vec<(String, Rect, bool)>) -> bool {
    heading(ui, t, tl!("Name"));
    let edit =
        TextEdit::singleline(&mut dialog.draft.name).font(theme::font(size::LABEL)).char_limit(NAME_CHARS).desired_width(ui.available_width() - 8.0);
    let name = ui.add(edit);
    name.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
    seen.push(("pattern.name".to_owned(), name.rect, true));
    if std::mem::take(&mut dialog.focus) {
        name.request_focus();
    }
    let entered = name.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    // i18n: What a pattern is for: a fill, a line or the end of a line.
    heading(ui, t, tc!("dialog.pattern", "Type"));
    for (kind, words, _) in TYPES {
        if radio_row(ui, t, diacraft_i18n::text(words), dialog.draft.kind == kind, None, format!("pattern.kind.{}", kind.word()), seen) {
            dialog.choose_kind(kind);
        }
    }
    // i18n: How a pattern covers a shape or a line.
    heading(ui, t, tc!("dialog.pattern", "Behavior"));
    let Draft { kind, mode, .. } = dialog.draft;
    if let Some(mode) = mode_tiles::mode_tiles(ui, t, kind, modes_of(kind), mode, seen) {
        dialog.draft.mode = mode;
    }
    ui.add_space(6.0);
    let state = if dialog.draft.scaled { Pressed::On } else { Pressed::Off };
    if tick_row(ui, t, tl!("Scale with the drawing scale of the page"), state, None, "pattern.scaled".to_owned(), seen) {
        dialog.draft.scaled = !dialog.draft.scaled;
    }
    entered
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/explorer/pattern_dialog/tests.rs"]
mod tests;
