//! The documentation row of the Shape Data window: a box of one line, which shows the first line of a text of several lines and takes no typing then, and the button at its
//! end that opens the card.

use diacraft_engine::draw::shapedata::MAX_VALUE_CHARS;
use diacraft_i18n::tl;
use egui::{Id, Response, RichText, Ui, Vec2, vec2};
use serde_json::json;

use super::super::fields::{BoxLook, BoxRow, Field, Target, field_id};
use super::{FieldView, MARK_ROOM, VALUE_CHARS};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The room of a box's row that the button takes, and the button's own size.
const BUTTON_ROOM: f32 = 32.0;
const BUTTON: Vec2 = vec2(24.0, 20.0);

/// The documentation row as the pane draws it.
pub(super) struct DocumentationRow<'a> {
    pub(super) page: u32,
    /// The shape, or none for the page's own description.
    pub(super) id: Option<u32>,
    /// The shapes a text is written to: that of `id`, or all that are selected.
    pub(super) ids: &'a [u32],
    pub(super) field: &'a FieldView,
    pub(super) label: &'a str,
    pub(super) name: &'a str,
    pub(super) tip: &'a str,
    pub(super) can_set: bool,
}

impl DiacraftApp {
    /// The box and its button. → what takes the keyboard in the box.
    pub(super) fn documentation_box(&mut self, ui: &mut Ui, t: &Tokens, row: DocumentationRow<'_>) -> Id {
        let DocumentationRow { page, id, ids, field, label, name, tip, can_set } = row;
        let first_line = first_line_of(field);
        let why_not = match first_line {
            Some(_) => tl!("A text of several lines is changed with Edit Documentation..."),
            None => tl!("Shape data cannot be entered now"),
        };
        let text_box = Field {
            label,
            name,
            enabled: can_set && first_line.is_none(),
            shown: first_line.or_else(|| Some(field.shown.clone())),
            why_not: Some(why_not),
            target: Some(Target { page, ids }),
        };
        let look = BoxLook { label_lines: true, limit: VALUE_CHARS, send_same: field.differs, ..BoxLook::LINE };
        let room = BUTTON_ROOM + if field.differs { MARK_ROOM } else { 0.0 };
        let editor = field_id(name);
        self.pane_box_then(ui, t, BoxRow { field: text_box, tip: Some(tip), look, room }, |app, ui, _: &Response| {
            app.documentation_button(ui, (page, id, ids), name, can_set);
            if field.differs {
                app.differs_mark(ui, t, name, editor, field.prompted(tip));
            }
        });
        editor
    }

    /// The button at the end of the box, which opens the card on the shape or page of `id`: what the card writes goes to all of `ids`.
    fn documentation_button(&mut self, ui: &mut Ui, (page, id, ids): (u32, Option<u32>, &[u32]), name: &str, enabled: bool) {
        let words = tl!("Edit Documentation...");
        let button = ui.add_enabled(enabled, egui::Button::new(RichText::new("...").font(theme::font(size::LABEL))).min_size(BUTTON));
        crate::window::widgets::name_button(&button, enabled, words);
        self.note(format!("{name}.edit"), button.rect, enabled);
        if button.screen_tip(words).clicked() {
            self.execute_or_say("window.documentation", &json!({"page": page, "id": id}));
            if ids.len() > 1 {
                self.documentation_card_writes_to(ids);
            }
        }
    }
}

/// What the box of one line shows of a text it cannot hold: its first line and an ellipsis. That is a text of several lines, and one the listing has cut at the most a cell holds.
/// `None` for a text the box can hold.
fn first_line_of(field: &FieldView) -> Option<String> {
    let lines = ['\n', '\r'];
    let is_cut = field.value.len() >= MAX_VALUE_CHARS && field.value.chars().count() >= MAX_VALUE_CHARS;
    (is_cut || field.value.contains(lines)).then(|| format!("{}\u{2026}", field.shown.split(lines).next().unwrap_or_default()))
}
