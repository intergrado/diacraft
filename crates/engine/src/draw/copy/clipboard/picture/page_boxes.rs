//! The box round what a page and the backgrounds behind it show, in paper inches: what a picture of a copy with nothing selected asks before it draws.

use diacraft_doc::Document;
use diacraft_render::limits::MAX_BACKGROUNDS;

use crate::draw::arrange::Rect;
use crate::draw::page::fit_drawing::contents_box;
use crate::draw::read::units_per_inch;

/// The box round what page `page` of `view` and the backgrounds behind it show, in paper inches: the shapes as Fit to Drawing measures them (guides,
/// deleted shapes and shapes on hidden layers left out), each page at its own drawing scale. `None` with no such shape.
pub(super) fn of(view: &Document, page: u32) -> Option<Rect> {
    let backgrounds = view.background_chain(page).into_iter().take(MAX_BACKGROUNDS).map(|p| p.id);
    std::iter::once(page)
        .chain(backgrounds)
        .filter_map(|id| {
            // A page whose boxes cannot be read is not estimated: what it draws is measured and held to the bounds then.
            let shown = contents_box(view, id, units_per_inch(view, id)).ok().flatten()?;
            Some(Rect { x0: shown.left, y0: shown.bottom, x1: shown.right, y1: shown.top })
        })
        .reduce(Rect::union)
}
