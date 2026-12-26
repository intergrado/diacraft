//! The rows of Process, Link to Existing: the heading, the pages of the drawing with a tick where every shape selected links to the page, and the line over the items.
//! Browse to Other Document and Edit Link are the control's own items (`spec/process.rs`).

use egui::{Align2, Sense, Stroke, Ui, pos2, vec2};

use diacraft_i18n::tc;

use crate::app::DiacraftApp;
use crate::ribbon::controls::{self, Cx, elided};
use crate::ribbon::spec::Body;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The width of the menu.
pub(crate) const WIDTH: f32 = 230.0;

/// Draws the rows when `body` is the menu's of Link to Existing.
pub(crate) fn body(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, body: Body) {
    if body != Body::SubprocessPages {
        return;
    }
    dim_line(ui, cx, tc!("ribbon", "Pages in This Document"));
    let pages = app.subprocess_menu_pages();
    if pages.is_empty() {
        let rect = dim_line(ui, cx, tc!("ribbon", "No other page"));
        app.note("menu.SubprocessNoOtherPage", rect, false);
    }
    for page in &pages {
        if row(app, ui, cx, &page.name, page.ticked, page.id) {
            app.link_to_subprocess(page.id);
            controls::chosen(app, ui);
        }
    }
    ui.separator();
}

/// A line of the menu that is no item. → where it was drawn.
fn dim_line(ui: &mut Ui, cx: Cx, words: &str) -> egui::Rect {
    ui.label(egui::RichText::new(words).font(theme::font(size::GROUP)).color(cx.t.text_dim)).rect
}

/// The row of one page: whether it was clicked.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, name: &str, ticked: bool, id: u32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(WIDTH - 12.0), 24.0), Sense::click());
    widgets::name_toggle(&resp, true, ticked, name);
    paint_button_bg(ui, rect, &resp, true, false, &cx.t, 3);
    if ticked {
        widgets::paint_tick(ui.painter(), pos2(rect.left() + 14.0, rect.center().y), 1.0, Stroke::new(1.6, cx.t.text));
    }
    let font = theme::font(size::LABEL);
    let label = elided(ui, name, &font, rect.width() - 36.0);
    ui.painter().text(pos2(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, label, font, label_colour(&cx.t, true));
    app.note(format!("menu.SubprocessPage.{id}"), rect, true);
    resp.clicked()
}
