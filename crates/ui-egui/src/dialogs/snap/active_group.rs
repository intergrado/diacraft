//! The group Currently active of the General tab: Snap, Glue and Dynamic grid, which are the drawing's, and Drawing aids, which is the person's.

use egui::Ui;

use diacraft_i18n::{n_, text, tl};

use super::check_box::{Shown, check_box, option_box};
use super::{GLUE_SWITCH, Row, SNAP_SWITCH, SnapDialog, option};
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The boxes under the two switches, in order.
const DYNAMIC_GRID: Row = ("dynamic_grid", n_!("Dynamic grid"));
const DRAWING_AIDS: Row = ("drawing_aids", n_!("Drawing aids"));

/// The four boxes. Dynamic grid and Drawing aids do not work while Snap is clear, and keep their ticks.
pub(super) fn active_group(ui: &mut Ui, t: &Tokens, d: &mut SnapDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, tl!("Currently active"));
    let width = ui.available_width();
    let snap = d.draft.snap;
    for (row, works) in [(SNAP_SWITCH, true), (GLUE_SWITCH, true), (DYNAMIC_GRID, snap)] {
        let on = option(&d.draft, row.0);
        option_box(ui, t, d, Shown { row, on, works, accessible: text(row.1), width }, seen);
    }
    let aids = Shown { row: DRAWING_AIDS, on: d.aids.1, works: snap, accessible: text(DRAWING_AIDS.1), width };
    if check_box(ui, t, aids, seen) {
        d.aids.1 = !d.aids.1;
    }
    ui.add_space(8.0);
}
