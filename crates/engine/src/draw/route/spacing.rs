//! What a page says of the lengths of its routes, read once for the routes made on it.

use diacraft_doc::{ShapeRef, SheetRef};

use super::free_line::{FreeLine, ways};
use super::lengths::LEAST_STEP;
use super::turn::Turning;
use super::{Axis, Dir, Lengths, P, routing};
use crate::draw::glue::from_odg;
use crate::draw::read::Reader;
use crate::draw::style::{PathStyle, RouteStyle};

/// What a page says of the lengths of its routes, in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw) struct Spacing {
    per_inch: f64,
    /// `AvenueSizeX` and `AvenueSizeY`.
    avenue: P,
    /// `LineToNodeX` and `LineToNodeY`.
    node: P,
    /// `BlockSizeX` and `BlockSizeY`.
    shape_size: P,
    /// Whether the page has a color scheme, as one with a theme has.
    has_scheme: bool,
}

impl Spacing {
    pub(in crate::draw) fn of(reader: &Reader<'_>, page: u32) -> Spacing {
        Spacing {
            per_inch: reader.units_per_inch(page),
            avenue: routing::avenue_for_routes(reader, page),
            node: routing::node_for_routes(reader, page),
            shape_size: routing::shape_size_for_routes(reader, page),
            has_scheme: is_scheme(reader.number(&SheetRef::Page(page), "ColorSchemeIndex")),
        }
    }

    /// The least last leg of a line that turns once between two shapes side by side, along x and along y: what a line that turns asks for past its turn.
    pub(in crate::draw) fn least_leg(&self) -> P {
        self.of_turns().node
    }

    /// [`Spacing::least_leg`] along `axis` without the least length that a color scheme gives it: the page's own Connector to shape.
    pub(in crate::draw) fn own_leg(&self, axis: Axis) -> f64 {
        let (across, up) = Lengths::of_turns(self.per_inch, self.avenue, self.node).node;
        if axis == Axis::X { across } else { up }
    }

    /// Whether the page has a color scheme, which gives the legs of a line their least length.
    pub(in crate::draw) fn has_scheme(&self) -> bool {
        self.has_scheme
    }

    /// How a right-angle connector on the page, and in no group, turns that is routed by `route`.
    pub(in crate::draw) fn turning_on_page(&self, route: RouteStyle) -> Turning {
        Turning { style: route, is_curved: false, upright: Axis::Y, avenue: self.avenue.0, per_inch: self.per_inch }
    }

    /// The lengths of a line that turns by its style on the page.
    fn of_turns(&self) -> Lengths {
        let least = if self.has_scheme { LEAST_STEP * self.per_inch } else { 0.0 };
        Lengths::of_turns(self.per_inch, self.avenue, self.node).no_less_than(least)
    }

    /// The page's average shape size and its space between shapes together, along x and along y.
    pub(in crate::draw) fn pitch(&self) -> P {
        (self.shape_size.0 + self.avenue.0, self.shape_size.1 + self.avenue.1)
    }

    /// How a right-angle connector on the page, and in no group, runs between two free places.
    pub(in crate::draw) fn free_line_on_page(&self) -> FreeLine {
        FreeLine::new(self.per_inch, (self.shape_size, self.avenue), self.has_scheme, [Dir::Right, Dir::Down])
    }

    /// How connector `at`, routed by `route`, runs between two free places: `None` for a connector whose style is no right angle, which runs as its style says.
    pub(in crate::draw) fn free_line(&self, reader: &Reader<'_>, at: &ShapeRef, route: RouteStyle) -> Option<FreeLine> {
        let [right, down] = [Dir::Right, Dir::Down].map(|way| reader.vector_from_page(at, way.vector()));
        (route == RouteStyle::RightAngle).then(|| FreeLine::new(self.per_inch, (self.shape_size, self.avenue), self.has_scheme, ways(right, down)))
    }

    /// How connector `at`, drawn by `style` and routed by `route`, turns: `None` for a line of one leg, and for one of an `.odg` drawing, whose middle leg stands half way as
    /// LibreOffice has it.
    pub(in crate::draw) fn turning(&self, reader: &Reader<'_>, at: &ShapeRef, style: PathStyle, route: RouteStyle) -> Option<Turning> {
        if !matches!(style, PathStyle::RightAngle | PathStyle::Curved) || from_odg(reader, at) {
            return None;
        }
        // In a group turned by a quarter the frame of the connector lies on its side.
        let up = if at.path.len() > 1 { Dir::Up.in_frame(|v| reader.vector_from_page(at, v)) } else { Dir::Up };
        let upright = if up.horizontal() { Axis::X } else { Axis::Y };
        Some(Turning { style: route, is_curved: style == PathStyle::Curved, upright, avenue: self.avenue.0, per_inch: self.per_inch })
    }

    /// The lengths of a connector that turns as `turning` says.
    pub(in crate::draw) fn lengths(&self, turning: Option<&Turning>) -> Lengths {
        match turning {
            Some(turning) if turning.upright == Axis::X => self.of_turns().changed_over(),
            Some(_) => self.of_turns(),
            None => Lengths::of_quarter_inches(self.per_inch, self.node),
        }
    }
}

/// Whether a page whose `ColorSchemeIndex` is `code` has a color scheme: 1 to 60 are those of the VSDX application's themes, and 1001 and more those of DiaCraft's and of color sets. A 0 and the numbers
/// between are none.
fn is_scheme(code: f64) -> bool {
    (1.0..=60.0).contains(&code) || code >= 1001.0
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/spacing/kani_proofs.rs"]
mod kani_proofs;
