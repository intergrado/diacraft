//! The boxes of the field that the Define Shape Data dialog's list has chosen.

use diacraft_i18n::{context_text, filled, tl};
use egui::{RichText, TextEdit, Ui, vec2};

use super::offered::Offered;
use super::{Boxes, CalendarBox, Draft, calendar_combo, calendar_key, calendar_shown};
use crate::insert::links::{MAX_CHARS, edit_row, heading};
use crate::window::language_list::{LanguageBox, language_box};
use crate::window::theme::{self, Tokens, size};

/// The boxes of the field the list has chosen, in the order a person meets them. `filter` is the find box of the Language list.
pub(super) fn field_boxes(
    ui: &mut Ui,
    t: &Tokens,
    draft: &mut Draft,
    boxes: &Boxes,
    filter: &mut String,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    edit_row(ui, t, tl!("Label"), &mut draft.label, "data.label", seen);
    if boxes.developer {
        name_box(ui, t, draft, seen);
    }
    type_box(ui, t, draft, &boxes.offered, seen);
    let live = boxes.offered.live(&draft.kind);
    heading(ui, t, tl!("Language"));
    let picked = {
        let this = LanguageBox {
            name: "data.language",
            languages: &boxes.languages,
            kept: [Some(&draft.was_lang_id), Some(&draft.lang_id)],
            chosen: (!draft.lang_id.is_empty()).then_some(draft.lang_id.as_str()),
            enabled: live.language,
            width: ui.available_width() - 8.0,
            caption: None,
        };
        language_box(ui, &this, filter, seen)
    };
    if let Some(tag) = picked {
        draft.lang_id = tag;
    }
    ui.add_space(4.0);
    format_box(ui, t, draft, &boxes.offered, seen);
    calendar_box(ui, t, draft, &boxes.offered, seen);
    edit_row(ui, t, tl!("Value"), &mut draft.value, "data.value", seen);
    edit_row(ui, t, tl!("Prompt"), &mut draft.prompt, "data.prompt", seen);
    if boxes.developer {
        edit_row(ui, t, tl!("Sort key"), &mut draft.sort_key, "data.sort_key", seen);
    }
    let hidden = ui.checkbox(&mut draft.invisible, RichText::new(tl!("Hidden")).font(theme::font(size::LABEL)).color(t.text));
    seen.push(("data.hidden".to_owned(), hidden.rect, true));
    let asked = ui.checkbox(&mut draft.ask, RichText::new(tl!("Ask on drop")).font(theme::font(size::LABEL)).color(t.text));
    seen.push(("data.ask".to_owned(), asked.rect, true));
}

/// The Name box: typed for a field made here, and read-only for a field the shape has, whose row is never renamed.
fn name_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    match &draft.row {
        None => {
            // i18n: Prop.<name> is how formulas name the field: keep "Prop." and <name>.
            let words = tl!("Name (formulas read it as Prop.<name>; empty makes one of the label)");
            edit_row(ui, t, words, &mut draft.name, "data.name", seen)
        }
        Some(row) => {
            heading(ui, t, tl!("Name"));
            let shown = ui.label(RichText::new(format!("Prop.{row}")).font(theme::font(size::LABEL)).color(t.text_dim));
            seen.push(("data.name".to_owned(), shown.rect, false));
            ui.add_space(4.0);
        }
    }
}

fn type_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, offered: &Offered, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, tl!("Type"));
    let current = offered.types.iter().find(|ty| ty.id == draft.kind);
    // A type the engine does not list is a `Type` cell that holds another number, or none.
    let unknown = draft.type_code.map_or_else(|| tl!("Unknown").to_owned(), |n| filled(tl!("Unknown ({number})"), &[("number", &n.to_string())]));
    let combo = egui::ComboBox::from_id_salt("define_data_type")
        .selected_text(RichText::new(current.map_or(unknown.as_str(), |ty| ty.label.as_str())).font(theme::font(size::LABEL)))
        .width(ui.available_width() - 8.0);
    let shown = combo.show_ui(ui, |ui| {
        for ty in &offered.types {
            let resp = ui.selectable_label(ty.id == draft.kind, &ty.label);
            seen.push((format!("data.type.{}", ty.id), resp.rect, true));
            if resp.clicked() {
                draft.kind.clone_from(&ty.id);
            }
        }
    });
    shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, tl!("Type")));
    seen.push(("data.type".to_owned(), shown.response.rect, true));
    ui.add_space(4.0);
}

/// The Format box, a picture or a list's items, with the **List formats** button beside it: its menu holds the examples the engine made, and a pick puts the picture into the box.
fn format_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, offered: &Offered, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const BUTTON_W: f32 = 96.0;
    let list = offered.types.iter().any(|ty| ty.id == draft.kind && ty.list);
    let words = if list { tl!("List items, apart at semicolons") } else { tl!("Format") };
    heading(ui, t, words);
    let formats = offered.type_of(&draft.kind).map_or(&[][..], |ty| ty.formats.as_slice());
    let live = offered.live(&draft.kind).list_formats && !formats.is_empty();
    ui.horizontal(|ui| {
        let out = TextEdit::singleline(&mut draft.format)
            .font(theme::font(size::LABEL))
            .text_color(t.text)
            .desired_width((ui.available_width() - BUTTON_W - 24.0).max(60.0))
            .char_limit(MAX_CHARS)
            .show(ui);
        out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, words));
        seen.push(("data.format".to_owned(), out.response.rect, true));
        let button =
            ui.add_enabled(live, egui::Button::new(RichText::new(tl!("List formats")).font(theme::font(size::LABEL))).min_size(vec2(BUTTON_W, 22.0)));
        seen.push(("data.formats".to_owned(), button.rect, live));
        egui::Popup::menu(&button).show(|ui| {
            egui::ScrollArea::vertical().id_salt("define_data_formats").max_height(420.0).show(ui, |ui| {
                for (at, (picture, label)) in formats.iter().enumerate() {
                    let r = ui.add(
                        egui::Button::selectable(*picture == draft.format, RichText::new(format_words(label)).font(theme::font(size::LABEL)))
                            .min_size(vec2(180.0, 18.0)),
                    );
                    seen.push((format!("data.format.{at}"), r.rect, true));
                    if r.clicked() {
                        draft.format.clone_from(picture);
                        ui.close();
                    }
                }
            });
        });
    });
    ui.add_space(4.0);
}

/// The Calendar list: Gregorian and the calendar the field holds, greyed for a type that reads no calendar. A number the engine does not name says Unknown.
fn calendar_box(ui: &mut Ui, t: &Tokens, draft: &mut Draft, offered: &Offered, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, tl!("Calendar"));
    let live = offered.live(&draft.kind).calendar;
    let calendars = offered.calendars.get(&calendar_key(draft.was_calendar)).map_or(&[][..], Vec::as_slice);
    let current = draft.calendar.unwrap_or(0);
    let shown = calendar_shown(calendars, current);
    let this = CalendarBox { name: "data.calendar", calendars, chosen: Some(current), shown, enabled: live, width: ui.available_width() - 8.0 };
    if let Some(code) = calendar_combo(ui, &this, seen) {
        draft.calendar = Some(code);
    }
    ui.add_space(4.0);
}

/// `label`, a row of the List formats menu, in the window's language: its words, then the example in brackets as it is.
fn format_words(label: &str) -> String {
    let whole = context_text("data.format", label);
    match label.strip_suffix(')').and_then(|_| label.rsplit_once(" (")) {
        Some((words, example)) if whole == label => format!("{} ({example}", context_text("data.format", words)),
        _ => whole.to_owned(),
    }
}
