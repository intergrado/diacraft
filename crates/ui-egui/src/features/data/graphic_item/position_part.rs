//! The Position part of Edit Item: Use default position and the two lists.

use diacraft_engine::draw::data_graphic::definition::{Horizontal, ItemType, Vertical};
use diacraft_i18n::tl;
use egui::Ui;

use super::{DataGraphicItemDialog, Press, Seen, captioned, heading, label_text, list};
use crate::features::data::graphic_captions::shown_caption;
use crate::window::theme::Tokens;

/// The Position part: Use default position and the two lists, which it greys and fills with the default.
pub(super) fn position_part(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    heading(ui, t, tl!("Position"));
    let drawn = d.kind != ItemType::ColorByValue;
    let Some((own, uses)) = d.draft().map(|draft| (draft.item.position, draft.item.use_default_position)) else { return };
    let mut use_default = !drawn || uses;
    let check = ui.add_enabled(drawn, egui::Checkbox::new(&mut use_default, label_text(tl!("Use default position"), t)));
    seen.push(("dgitem.use_default".to_owned(), check.rect, drawn));
    if check.changed()
        && let Some(item) = d.item_mut()
    {
        item.use_default_position = use_default;
        d.error = None;
        press.changed = true;
    }
    let live = drawn && !use_default;
    let at = if use_default { d.default } else { own };
    captioned(ui, t, tl!("Horizontal"), |ui| {
        let entries: Vec<(String, String, bool)> = Horizontal::ALL
            .iter()
            .map(|h| (format!("dgitem.horizontal.{}", h.word()), shown_caption(h.caption()).to_owned(), *h == at.horizontal))
            .collect();
        let picked = ui
            .add_enabled_ui(live, |ui| {
                list(ui, "dgitem.horizontal", tl!("Horizontal"), shown_caption(at.horizontal.caption()), &entries, 150.0, seen)
            })
            .inner;
        if let Some(h) = picked.and_then(|n| Horizontal::ALL.get(n))
            && let Some(item) = d.item_mut()
        {
            item.position.horizontal = *h;
            press.changed = true;
        }
    });
    captioned(ui, t, tl!("Vertical"), |ui| {
        // Top to bottom, Above Shape first.
        let places: Vec<Vertical> = Vertical::ALL.iter().rev().copied().collect();
        let entries: Vec<(String, String, bool)> =
            places.iter().map(|v| (format!("dgitem.vertical.{}", v.word()), shown_caption(v.caption()).to_owned(), *v == at.vertical)).collect();
        let picked = ui
            .add_enabled_ui(live, |ui| list(ui, "dgitem.vertical", tl!("Vertical"), shown_caption(at.vertical.caption()), &entries, 150.0, seen))
            .inner;
        if let Some(v) = picked.and_then(|n| places.get(n))
            && let Some(item) = d.item_mut()
        {
            item.position.vertical = *v;
            press.changed = true;
        }
    });
}
