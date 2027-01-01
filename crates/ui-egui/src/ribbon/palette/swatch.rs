//! One square of the palette: a colour the person can press, or a grey one while the command behind the menu cannot run.

use diacraft_engine::formatting::Rgb;
use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::Cx;
use crate::window::theme;
use crate::window::widgets;

/// A swatch of the palette: its element name, colour, tooltip, mark and why it cannot be pressed, where it cannot.
pub(super) struct SwatchCall<'a> {
    pub name: String,
    pub colour: Option<Rgb>,
    pub tooltip: &'a str,
    pub marked: bool,
    pub refusal: Option<&'a str>,
}

/// One swatch in `rect`. → whether it was pressed. A swatch the theme cannot answer is drawn empty and quiet; one of a command that cannot run is grey and its tip says why.
pub(super) fn swatch(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, rect: Rect, call: SwatchCall<'_>) -> bool {
    let usable = call.refusal.is_none() && call.colour.is_some();
    let resp = ui.interact(rect, ui.scope_id().with(("swatch", &call.name)), if usable { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, usable, call.tooltip);
    let painter = ui.painter();
    match call.colour {
        Some(_) if call.refusal.is_some() => {
            painter.rect_filled(rect, CornerRadius::same(2), cx.t.icon_fill_disabled);
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, cx.t.text_disabled), StrokeKind::Inside);
        }
        Some(Rgb(r, g, b)) => {
            painter.rect_filled(rect, CornerRadius::same(2), theme::document_colour(r, g, b));
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
        }
        None => {
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, cx.t.text_disabled), StrokeKind::Inside);
        }
    }
    if call.marked {
        painter.rect_stroke(rect.expand(2.0), CornerRadius::same(3), Stroke::new(2.0, cx.t.accent), StrokeKind::Inside);
    } else if resp.hovered() && usable {
        painter.rect_stroke(rect.expand(1.0), CornerRadius::same(2), Stroke::new(1.5, cx.t.text), StrokeKind::Inside);
    }
    app.note(call.name, rect, usable);
    let pressed = resp.clicked() && usable;
    resp.menu_tip(call.refusal.unwrap_or(call.tooltip).to_owned());
    pressed
}
