//! The card of **Add to New Stencil...**: a name for the new stencil of My Shapes, with the first free of Stencil1, Stencil2 and so on
//! offered. A name the engine refuses is said under the box, and the card stays.

use diacraft_i18n::tl;
use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, vec2};
use serde_json::json;

use super::add::Source;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::insert::links::heading;
use crate::window::theme::{self, Tokens, size};

/// The frames the box asks for the keyboard after the card opens or a refusal is shown: a menu that closes as the card opens takes the focus back in its own frame.
const FOCUS_FRAMES: u8 = 4;

/// The most characters the box takes: a name of My Shapes is at most 128 bytes, and the engine says so of a longer one.
const MOST_CHARS: usize = 200;

/// The card while it is open.
#[derive(Clone, Debug)]
pub(crate) struct NewStencilCard {
    /// The name in the box.
    name: String,
    /// What the engine refused the last OK with, said in the card.
    error: Option<String>,
    focus_frames: u8,
    /// The box's text has been selected.
    selected: bool,
    /// The masters to copy into the new stencil.
    sources: Vec<Source>,
}

impl NewStencilCard {
    /// Selects the name offered, so that typing replaces it, and gives the box the keyboard.
    fn prepare_box(&mut self, ctx: &Context) {
        if !self.selected {
            let mut state = egui::text_edit::TextEditState::load(ctx, name_id()).unwrap_or_default();
            let end = egui::text::CCursor::new(self.name.chars().count());
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), end)));
            state.store(ctx, name_id());
            self.selected = true;
        }
        if self.focus_frames > 0 {
            ctx.memory_mut(|m| m.request_focus(name_id()));
            self.focus_frames -= 1;
            ctx.request_repaint();
        }
    }

    /// The Name box and the words of a refusal under it. → whether Enter was pressed in the box.
    fn name_box(&mut self, ui: &mut egui::Ui, t: &Tokens, seen: &mut Vec<(&'static str, egui::Rect)>) -> bool {
        heading(ui, t, tl!("Name"));
        let name = ui.add(
            TextEdit::singleline(&mut self.name)
                .id(name_id())
                .font(theme::font(size::LABEL))
                .text_color(t.text)
                .desired_width(ui.available_width())
                .char_limit(MOST_CHARS),
        );
        name.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
        seen.push(("myshapes.name", name.rect));
        let entered = name.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if let Some(error) = &self.error {
            ui.add_space(4.0);
            let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            seen.push(("myshapes.error", said.rect));
        }
        entered
    }
}

impl DiacraftApp {
    /// Opens the card for the masters `sources`.
    pub(super) fn open_new_stencil_card(&mut self, sources: Vec<Source>) {
        let list = self.read_my_shapes();
        let taken = |name: &str| list.files.iter().any(|file| file.title.eq_ignore_ascii_case(name));
        let name = (1_u32..).map(|n| format!("Stencil{n}")).find(|name| !taken(name)).unwrap_or_default();
        self.commit_pending_text();
        self.ui.stencils.my_shapes.card = Some(NewStencilCard { name, error: None, focus_frames: FOCUS_FRAMES, selected: false, sources });
    }

    /// OK: the masters go into a new stencil of the name in the box, and a refusal is said in the card, which stays.
    fn apply_new_stencil_card(&mut self) {
        let Some(card) = self.ui.stencils.my_shapes.card.clone() else { return };
        match self.add_to_my_shapes(&card.sources, &json!({"new": card.name})) {
            Ok(()) => self.ui.stencils.my_shapes.card = None,
            Err(e) => {
                if let Some(card) = self.ui.stencils.my_shapes.card.as_mut() {
                    card.error = Some(refusal_words(&e));
                    card.focus_frames = FOCUS_FRAMES;
                }
            }
        }
    }

    /// Draws the card, when it is open. Enter is OK and Escape is Cancel.
    pub(crate) fn my_shapes_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.ui.stencils.my_shapes.card.take() else { return };
        card.prepare_box(ctx);
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(280.0, 380.0);
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(&'static str, egui::Rect)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("my_shapes_new_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Add to New Stencil"));
            ui.add_space(8.0);
            ok = card.name_box(ui, &t, &mut seen);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "my_shapes_new", None);
                for (label, key, is_ok) in [(tl!("OK"), "myshapes.ok", true), (tl!("Cancel"), "myshapes.cancel", false)] {
                    let button = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key, button.rect));
                    if button.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in seen {
            self.note(name, rect, true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if cancel {
            return;
        }
        self.ui.stencils.my_shapes.card = Some(card);
        if ok {
            self.apply_new_stencil_card();
            ctx.request_repaint();
        }
    }
}

/// The box's `Id`: the text typed lives under it between frames.
fn name_id() -> Id {
    Id::unique("my_shapes_new_name")
}
