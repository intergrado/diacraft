//! Where a pool, a lane or a shape stands, as far as it is known.

use crate::limits::MAX_COORDINATE;
use crate::model::Point;
use crate::raw::Bounds;
use crate::xpdl::given::{NodeEntry, Number};

/// Where a pool, a lane or a shape stands, as far as it is known.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Spot<'a> {
    /// What the program whose places are used says of it.
    pub(super) entry: Option<NodeEntry<'a>>,
    /// The page it is on, as its place in the list of the pages.
    pub(super) page: Option<usize>,
    /// Its upper left corner by the numbers of the file.
    pub(super) written: Option<Point>,
    /// Its upper left corner on the page.
    pub(super) corner: Option<Point>,
    /// Its width and its height. A pool or a lane that is not given one has 0.
    pub(super) size: (f64, f64),
    /// Whether the file gives both its width and its height.
    pub(super) is_sized: bool,
    /// Whether the file gives it a width or a height that is no length.
    pub(super) is_misshapen: bool,
}

impl<'a> Spot<'a> {
    /// The spot that `entry` gives an element, which is as large as `usual` where it does not say.
    pub(super) fn new(entry: Option<NodeEntry<'a>>, usual: (f64, f64)) -> Spot<'a> {
        let (width, height) = entry.map_or((Number::Missing, Number::Missing), |entry| (entry.width, entry.height));
        let point = entry.and_then(|entry| entry.point);
        Spot {
            entry,
            page: None,
            written: point,
            corner: point,
            size: (length(width).unwrap_or(usual.0), length(height).unwrap_or(usual.1)),
            is_sized: length(width).is_some() && length(height).is_some(),
            is_misshapen: [width, height].into_iter().any(|given| given != Number::Missing && length(given).is_none()),
        }
    }

    /// Whether the file hides it.
    pub(super) fn is_hidden(&self) -> bool {
        self.entry.is_some_and(|entry| !entry.is_visible)
    }

    /// The lane it names.
    pub(super) fn lane(&self) -> Option<usize> {
        self.entry?.lane
    }

    /// Its box on the page.
    pub(super) fn bounds(&self) -> Option<Bounds> {
        bounds(self.corner?, self.size)
    }

    /// Its box on the page, were its corner `corner`.
    pub(super) fn bounds_at(&self, corner: Point) -> Option<Bounds> {
        bounds(corner, self.size)
    }

    /// Its box by the numbers of the file, when the file gives all four.
    pub(super) fn written_bounds(&self) -> Option<Bounds> {
        bounds(self.written?, self.size).filter(|_| self.is_sized)
    }

    /// Puts it in `bounds`.
    pub(super) fn stand(&mut self, bounds: &Bounds) {
        self.corner = Some((bounds.x, bounds.y));
        self.size = (bounds.width, bounds.height);
    }
}

/// The box at `corner` as large as `size`, when it has a width and a height.
fn bounds((x, y): Point, (width, height): (f64, f64)) -> Option<Bounds> {
    (width > 0.0 && height > 0.0).then_some(Bounds { x, y, width, height })
}

/// The length `number` gives, when it is one.
fn length(number: Number) -> Option<f64> {
    match number {
        Number::Is(value) if value > 0.0 && value <= MAX_COORDINATE => Some(value),
        _ => None,
    }
}
