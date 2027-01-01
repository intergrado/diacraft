//! The numbers of a page's `mxGraphModel`: its paper, its scale and its grid, each held to the limits.

use crate::limits::{MAX_PAGE_SCALE, MIN_PAGE_PX, MIN_PAGE_SCALE};
use crate::read::cells::PageReading;
use crate::read::geom::parse_px;

/// A grid size in px: draw.io takes 10 for one that is missing, no number or 0; it is held to the limits' `max_page_px` either way.
pub(super) fn grid_size(text: &str, pr: &mut PageReading<'_, '_>) -> f64 {
    let most = pr.reading.limits.max_page_px;
    let read = parse_px(text, pr.reading.limits.max_number_bytes).filter(|n| *n != 0.0 && n.is_finite());
    read.map_or(10.0, |n| n.clamp(-most, most))
}

/// A page size in px: a decimal number held to 1 and the limits' `max_page_px`; anything else is `default`; each repair is counted. → the size, and whether it is the file's
/// own number, read with no repair.
pub(super) fn page_size(text: &str, default: f64, pr: &mut PageReading<'_, '_>) -> (f64, bool) {
    let limits = pr.reading.limits;
    let Some(n) = parse_px(text, limits.max_number_bytes) else {
        pr.bad_number();
        return (default, false);
    };
    let held = n.clamp(MIN_PAGE_PX, limits.max_page_px.max(MIN_PAGE_PX));
    if held != n {
        pr.bad_number();
    }
    (held, held == n)
}

/// A page scale: a decimal number held to `MIN_PAGE_SCALE` and `MAX_PAGE_SCALE`; anything else is 1; each repair is counted.
pub(super) fn page_scale(text: &str, pr: &mut PageReading<'_, '_>) -> f64 {
    let Some(n) = parse_px(text, pr.reading.limits.max_number_bytes) else {
        pr.bad_number();
        return 1.0;
    };
    let held = n.clamp(MIN_PAGE_SCALE, MAX_PAGE_SCALE);
    if held != n {
        pr.bad_number();
    }
    held
}
