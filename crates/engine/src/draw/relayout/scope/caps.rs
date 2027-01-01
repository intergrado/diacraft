//! How many shapes a reading of a layout's scope takes.

use diacraft_doc::MAX_SHAPES_PER_PAGE;

/// The most shapes a layout lays out at once.
pub const MAX_NODES: usize = 20_000;

/// The most shapes at the top of a page that are read to find the shapes, the connectors and the rest of it.
pub const MAX_PAGE_SHAPES: usize = 60_000;

/// How many shapes a reading of the scope takes: of those it keeps, and of the page's top list. A layout places [`MAX_NODES`] of [`MAX_PAGE_SHAPES`]; Auto Align and Auto Space, whose work
/// grows with the number, take a page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Caps {
    pub(super) kept: usize,
    pub(super) tops: usize,
}

impl Caps {
    pub(super) const LAYOUT: Caps = Caps { kept: MAX_NODES, tops: MAX_PAGE_SHAPES };
    pub(super) const ALIGNING: Caps = Caps { kept: MAX_SHAPES_PER_PAGE, tops: MAX_SHAPES_PER_PAGE };
}
