//! Under the grid of the Symbol dialog: the character chosen, 40 points high in its face, and the box **Character code**.

use diacraft_i18n::tl;
use egui::text::{CCursor, CCursorRange};
use egui::{Id, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2};

use super::dialog::SymbolDialog;
use super::face::FaceData;
use super::grid::paint_letters;
use crate::window::theme::{self, Tokens, size};

/// The side of the box of the character chosen, and the size of its letter, in points.
const SIDE: f32 = 52.0;
const LETTER: f32 = 40.0;
/// The most characters the code box takes: eight digits, `U+` and some blanks.
const CODE_CHARS: usize = 16;

/// The character chosen beside the code box, and under them why a code went nowhere.
pub(super) fn chosen_and_code(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, data: Option<&FaceData>, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal(|ui| {
        chosen(ui, t, dialog, data);
        ui.vertical(|ui| code_box(ui, t, dialog, data, seen));
    });
    if let Some(note) = &dialog.note {
        let words = RichText::new(note.as_str()).font(theme::font(size::LABEL)).color(t.notice_text);
        let label = ui.add(egui::Label::new(words).wrap());
        seen.push(("symbol.code.note".to_owned(), label.rect, true));
    }
}

/// The box that shows the character chosen.
fn chosen(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, data: Option<&FaceData>) {
    let (rect, resp) = ui.allocate_exact_size(vec2(SIDE, SIDE), Sense::hover());
    ui.painter().rect(rect, 3.0, t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let Some(c) = dialog.selected else { return };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, c.to_string()));
    if let Some(data) = data {
        paint_letters(ui, t, rect, (SIDE, LETTER), &[c], data, dialog);
    }
}

/// The code box: it holds the code of the character chosen; a code typed is taken on Enter or when the box is left.
fn code_box(ui: &mut Ui, t: &Tokens, dialog: &mut SymbolDialog, data: Option<&FaceData>, seen: &mut Vec<(String, Rect, bool)>) {
    let words = tl!("Character code");
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    let id = Id::unique("symbol_code");
    let edit = TextEdit::singleline(&mut dialog.code).id(id).desired_width(110.0).char_limit(CODE_CHARS);
    let resp = ui.add(edit.font(theme::font(size::LABEL)));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, words));
    seen.push(("symbol.code".to_owned(), resp.rect, true));
    if resp.gained_focus() {
        // What is typed replaces the code shown.
        let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
        state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(dialog.code.chars().count()))));
        state.store(ui.ctx(), id);
    }
    if resp.changed() {
        dialog.code_edited = true;
        dialog.error = None;
    }
    if resp.lost_focus() && dialog.code_edited {
        // The Enter that ends the typing is not the dialog's Insert.
        ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        match data {
            Some(data) => dialog.go_to_code(data),
            None => dialog.code_wanted = true,
        }
    }
}
