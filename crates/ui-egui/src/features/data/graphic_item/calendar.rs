//! The calendar of an operand of a rule that compares with a date.

use diacraft_engine::draw::data_graphic::definition::{Operand, OperandKind};
use diacraft_i18n::tc;
use egui::{RichText, Sense, Stroke, Ui, vec2};
use jiff::ToSpan;
use jiff::civil::Date;

use super::{DataGraphicItemDialog, Editing, Press, Seen, button, label_text};
use crate::window::i18n::month_and_year;
use crate::window::theme::{self, Tokens, size};

/// The calendar of an operand: a month, with the buttons before and after it, and its days.
pub(super) fn calendar(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    let Some(Editing::Date { rule, which, month }) = d.editing.clone() else { return };
    let mut turn: i64 = 0;
    let mut day: Option<i8> = None;
    egui::Frame::new().stroke(Stroke::new(1.0, t.input_border)).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            if button(ui, "dgitem.calendar.prev", "<", true, seen) {
                turn = -1;
            }
            ui.add_sized(vec2(130.0, 22.0), egui::Label::new(label_text(&month_and_year(month), t)));
            if button(ui, "dgitem.calendar.next", ">", true, seen) {
                turn = 1;
            }
        });
        let cell = vec2(30.0, 20.0);
        egui::Grid::new("data_graphic_item_calendar").spacing(vec2(2.0, 2.0)).show(ui, |ui| {
            for name in [
                tc!("weekday", "Mo"),
                tc!("weekday", "Tu"),
                tc!("weekday", "We"),
                tc!("weekday", "Th"),
                tc!("weekday", "Fr"),
                tc!("weekday", "Sa"),
                tc!("weekday", "Su"),
            ] {
                ui.add_sized(cell, egui::Label::new(RichText::new(name).font(theme::font(size::GROUP)).color(t.text_dim)));
            }
            ui.end_row();
            let lead = usize::try_from(month.weekday().to_monday_zero_offset()).unwrap_or(0);
            for _ in 0..lead {
                ui.allocate_exact_size(cell, Sense::hover());
            }
            for n in 1..=month.days_in_month() {
                let resp = ui.add_sized(cell, egui::Button::new(label_text(&n.to_string(), t)));
                seen.push((format!("dgitem.calendar.day.{n}"), resp.rect, true));
                if resp.clicked() {
                    day = Some(n);
                }
                if (lead + usize::try_from(n).unwrap_or(0)) % 7 == 0 {
                    ui.end_row();
                }
            }
        });
    });
    if turn != 0
        && let Ok(next) = month.checked_add(turn.months())
    {
        d.editing = Some(Editing::Date { rule, which, month: next });
        press.changed = true;
    }
    if let Some(date) = day.and_then(|n| Date::new(month.year(), month.month(), n).ok()) {
        if let Some(operand) = d.operand_mut(rule, which) {
            *operand = Some(Operand { kind: OperandKind::Date, text: date.strftime("%Y-%m-%d").to_string() });
        }
        d.editing = None;
        press.changed = true;
    }
}
