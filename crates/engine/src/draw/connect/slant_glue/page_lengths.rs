//! The lengths of a page that decide which sides a line between two whole shapes joins (`docs/commands/connectors.md`, "On a slant or side by side").

use super::side_by_side::LEAST_STRETCH;
use super::{Box2, GAP_TOLERANCE, P, gap, shorter_side};
use crate::draw::read::Reader;
use crate::draw::route::Axis;
use crate::draw::route::spacing::Spacing;

/// The lengths of a page that decide which sides a line between two whole shapes joins, in drawing units, along x and along y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageLengths {
    /// The drawing units to an inch on paper.
    pub(crate) per_inch: f64,
    /// The least leg at the corner of a line that turns once: what a line that turns asks for past its turn.
    pub(super) leg: P,
    /// The page's average shape size and its space between shapes together.
    pub(super) pitch: P,
    /// What the page says of the lengths of its routes, by which a line has room between two boxes or goes round them. `None` for a line that nobody routes: it goes through any gap.
    pub(super) spacing: Option<Spacing>,
}

impl PageLengths {
    /// The lengths of page `page`.
    pub(crate) fn of(reader: &Reader<'_>, page: u32) -> PageLengths {
        let spacing = Spacing::of(reader, page);
        PageLengths { per_inch: reader.units_per_inch(page), leg: spacing.least_leg(), pitch: spacing.pitch(), spacing: Some(spacing) }
    }

    /// The same lengths for a line that nobody routes, which goes through every gap.
    pub(crate) fn through_every_gap(self) -> PageLengths {
        PageLengths { spacing: None, ..self }
    }

    /// Whether a line of one leg has room in a gap of `room` along `axis`: it is as long as the least leg on a page with a color scheme, and as short as it likes on any other.
    pub(super) fn has_room_for_a_leg(&self, axis: Axis, room: f64) -> bool {
        let Some(spacing) = self.spacing else { return true };
        room > GAP_TOLERANCE && (!spacing.has_scheme() || room >= self.leg_along(axis) - GAP_TOLERANCE)
    }

    /// The least leg at the corner of a line that turns once, for a leg along `axis`.
    pub(super) fn leg_along(&self, axis: Axis) -> f64 {
        along(axis, self.leg)
    }

    /// Whether two boxes apart by `gap` along `axis`, the axis of a flowchart's or an organization chart's flow, are too close together for the three legs of its line: by twice the least
    /// leg or less.
    pub(super) fn is_close(&self, axis: Axis, gap: f64) -> bool {
        gap <= 2.0 * self.leg_along(axis) + GAP_TOLERANCE
    }

    /// Whether the one bend between boxes `a` and `b` goes across the page first: where they are apart across it by the page's pitch or more, less what they have to share for a line that does not
    /// turn, and by less than that up and down.
    pub(super) fn is_across_first(&self, a: Box2, b: Box2) -> bool {
        let (across, up) = (gap((a.0.0, a.1.0), (b.0.0, b.1.0)), gap((a.0.1, a.1.1), (b.0.1, b.1.1)));
        let stretch = LEAST_STRETCH * (shorter_side(a) + shorter_side(b));
        across >= self.pitch.0 - stretch - GAP_TOLERANCE && up < self.pitch.1 - stretch - GAP_TOLERANCE
    }
}

/// The one of the two lengths `(x, y)` that goes along `axis`.
fn along(axis: Axis, (x, y): P) -> f64 {
    if axis == Axis::X { x } else { y }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/page_lengths/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/connect/slant_glue/page_lengths/kani_proofs.rs"]
mod kani_proofs;
