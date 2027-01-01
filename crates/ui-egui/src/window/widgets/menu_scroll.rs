//! A menu that is taller than its window scrolls inside it, shows at once that it goes on, and follows the keyboard.
//!
//! egui moves a popup into the window only as far as the window's edge allows: a menu taller than the window had its top at the top of the window and its last rows below the
//! bottom edge, out of the pointer's reach (the Line menu with its colours is 536 points tall, and the least window the app takes is 320). [`tall_menu`] gives the menu the height a
//! list inside a menu has (`submenu_height`: the window's, less a margin, never less than four rows): a menu that fits is as tall as its rows and is moved up into the window, as it was;
//! one that does not is that tall and scrolls, with a bar that is always drawn.
//!
//! **A list that goes on has an arrow at the edge** ([`list`], `strips`): a narrow strip below when rows are below, one above when rows are above, from the first frame. A pointer that
//! rests on a strip scrolls the list that way, a press on it by a page. A menu that fits has none and looks as it did. The strips stand in bands of their own above and below the rows:
//! both bands are there while the list goes on, so that no row is under a strip and no row moves because a strip comes or goes.
//!
//! **The keys follow.** egui moves the focus to the next row in the menu's layer (`MenuState::handle_keyboard`) and scrolls to none: [`list`] brings the row that has the focus into
//! view, once for each row the focus comes to, so a wheel or a strip that scrolled away is not taken back every frame. Home, End, Page Up and Page Down move the focus too (`keys`).

mod edge;
mod keys;
mod listing;
mod presses;
mod strips;

pub(crate) use edge::Edge;
pub(crate) use listing::Keys;

use core::ops::Range;

use egui::scroll_area::ScrollAreaOutput;
use egui::style::ScrollStyle;
use egui::{Context, Rect, ScrollArea, Ui};

use crate::ribbon::controls::{SUBMENU_MIN_HEIGHT, submenu_height};
use crate::window::theme::Tokens;
use listing::Listing;
use presses::{StripPresses, frame_of};

/// Draws `rows` in a menu `width` points wide (the width of its rows, with no room for a scroll bar), as tall as the window lets a menu be and scrolling past that. Call it from the
/// popup's own `ui`, with the rows in the closure and no `set_width` of their own: the closure's width is `width` whether or not the bar is drawn.
///
/// The room for the bar is added to the width of a menu that scrolls, so its rows are as wide as they were (a row whose label fills the menu would elide it otherwise). Whether the menu
/// scrolls is what its last frame found: a frame is asked for when that changes, once.
pub(crate) fn tall_menu<R>(ui: &mut Ui, t: &Tokens, width: f32, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
    tall_menu_capped(ui, t, width, None, rows)
}

/// [`tall_menu`] for a menu that may be no taller than `cap` points, never less than four rows: the right-click menu the mini toolbar moved down to make room above it.
pub(crate) fn tall_menu_capped<R>(ui: &mut Ui, t: &Tokens, width: f32, cap: Option<f32>, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
    let listing = Listing::load(ui, "tall-menu", Keys::Own);
    let bar = ScrollStyle::solid().allocated_width();
    ui.set_width(width + if listing.strips.overflow { bar } else { 0.0 });
    // The bar is drawn in the colours of the theme and always, and the rows are drawn as they were: the style the bar needs is put back inside.
    let (scroll, handle) = (ui.spacing().scroll, ui.visuals().widgets.inactive.bg_fill);
    ui.style_mut().spacing.scroll = ScrollStyle::solid();
    ui.visuals_mut().widgets.inactive.bg_fill = t.input_border;
    let height = submenu_height(ui.ctx().content_rect().height());
    let height = cap.filter(|cap| cap.is_finite()).map_or(height, |cap| height.min(cap).max(SUBMENU_MIN_HEIGHT));
    listing.bounded(ui, height, |ui| {
        ui.style_mut().spacing.scroll = scroll;
        ui.visuals_mut().widgets.inactive.bg_fill = handle;
        rows(ui)
    })
}

/// A list in a menu: `area` scrolled, with an arrow strip at each edge that has rows past it, the focus brought into view and the keys answered as `keys` says. `name` tells this
/// list from the others drawn in the same place.
pub(crate) fn list<R>(ui: &mut Ui, name: &str, keys: Keys, area: ScrollArea, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
    Listing::load(ui, name, keys).show(ui, area, rows)
}

/// [`list`] for a list that may be as tall as `height` points: the room of the strips is taken out of that, so the menu is no taller for them.
pub(crate) fn bounded<R>(ui: &mut Ui, name: &str, keys: Keys, height: f32, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
    Listing::load(ui, name, keys).bounded(ui, height, rows)
}

/// [`list`] for a list of `total` rows `row_height` tall, of which only those in view are laid out.
pub(crate) fn list_rows<R>(
    ui: &mut Ui,
    name: &str,
    keys: Keys,
    area: ScrollArea,
    (row_height, total): (f32, usize),
    rows: impl FnOnce(&mut Ui, Range<usize>) -> R,
) -> ScrollAreaOutput<R> {
    let mut listing = Listing::load(ui, name, keys);
    let above = listing.open(ui);
    let pitch = row_height + ui.spacing().item_spacing.y;
    let shown = listing.in_room(ui, above, |listing, ui| {
        let area = listing.strips.prepare(area);
        area.show_rows(ui, row_height, total, |ui, range| {
            let start = range.start;
            listing.inside_rows(ui, start, total, pitch, |ui| rows(ui, range))
        })
    });
    listing.close(ui, above, &shown);
    shown
}

/// A list inside a menu that keeps its height whatever its rows become: the focus is brought into view, and it has no strips, whose bands would move the rows under it.
pub(crate) fn followed<R>(ui: &mut Ui, name: &str, area: ScrollArea, rows: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
    let mut listing = Listing::load(ui, name, Keys::Menu);
    listing.bands = false;
    listing.show(ui, area, rows)
}

/// The strips the pass under way has drawn so far in its window, for the program's record of what it draws.
pub(crate) fn drawn_strips(ctx: &Context) -> Vec<(Edge, Rect)> {
    let (window, frame) = (ctx.viewport_id(), frame_of(ctx));
    ctx.with_plugin(|p: &mut StripPresses| p.drawn_in(window, frame).collect()).unwrap_or_default()
}
