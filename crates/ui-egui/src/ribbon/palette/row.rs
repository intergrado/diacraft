//! A row of the palette menu that is not a swatch: Use Default, No Fill or No Line, and More Colors....

use egui::{Align2, Painter, Rect, Sense, Ui, pos2, vec2};

use super::WIDTH;
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::Cx;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The height of a row.
const ROW: f32 = 24.0;

/// A row of the palette menu: its element name, label, mark and why it cannot be pressed, where it cannot.
pub(super) struct RowCall<'a> {
    pub element: String,
    pub label: &'a str,
    pub marked: bool,
    pub refusal: Option<&'a str>,
}

/// A row of the menu with a mark at its left (Use Default, No Fill) or none (More Colors...). → whether it was pressed. A row of a command that cannot run is grey and its tip says why.
pub(super) fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, call: RowCall<'_>, mark: impl FnOnce(&Painter, Rect)) -> bool {
    let enabled = call.refusal.is_none();
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH, ROW), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, enabled, call.label);
    paint_button_bg(ui, rect, &resp, enabled, call.marked, &cx.t, 3);
    mark(ui.painter(), Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(14.0, 14.0)));
    ui.painter().text(
        pos2(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        call.label,
        theme::font(size::LABEL),
        label_colour(&cx.t, enabled),
    );
    app.keytips_row(&call.element, resp.id, enabled);
    app.note(call.element, rect, enabled);
    let pressed = resp.clicked() && enabled;
    if let Some(why) = call.refusal {
        resp.menu_tip(why.to_owned());
    }
    pressed
}
