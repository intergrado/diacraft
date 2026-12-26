//! What the Print view's summary says of a page's sheets.
//!
//! The first line counts them. A page and a paper held different ways take a second line that says so, since the page then takes sheets that it would not
//! take with the paper turned. Nothing is asked: the print goes as the page's cells have it.

use diacraft_engine::print::{Orientation, PagePlan};
use diacraft_i18n::{filled, tl, tn};

/// The lines for `page`.
pub(super) fn of(page: &PagePlan) -> impl Iterator<Item = String> {
    let n = page.sheets.len();
    let count = tn!(u64::try_from(n).unwrap_or(u64::MAX), "{n} sheet", "{n} sheets");
    let takes = if n == 1 {
        tl!("Takes 1 sheet.").to_owned()
    } else {
        let across = page.across.to_string();
        let down = page.down.to_string();
        filled(tl!("Takes {count}: {across} across and {down} down."), &[("count", &count), ("across", &across), ("down", &down)])
    };
    let (width, height) = page.page_size;
    // A square page is held no way of its own.
    let way = Orientation::of(width, height);
    let turned = ((width - height).abs() > 1.0e-9 && way != page.orientation).then(|| {
        let form = tl!("The page is {way} and its paper {paper}: it takes {count}.");
        filled(form, &[("way", orientation_word(way)), ("paper", orientation_word(page.orientation)), ("count", &count)])
    });
    std::iter::once(takes).chain(turned)
}

/// The word for the way a page or a sheet is held.
pub(super) fn orientation_word(way: Orientation) -> &'static str {
    match way {
        // i18n: The way a page or a sheet of paper is held, in a sentence of the Print view.
        Orientation::Portrait => tl!("portrait"),
        // i18n: The way a page or a sheet of paper is held, in a sentence of the Print view.
        Orientation::Landscape => tl!("landscape"),
    }
}
