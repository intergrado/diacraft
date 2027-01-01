//! The end of a line on a shape whose connection points all stand well inside it, as the points of a weld or of a pipe joint do (`docs/commands/connectors.md`, "The point of a side").
//!
//! Such a shape is taken as one with no point, and the end stands on its outline ([`offers_a_point`]). Where two of the points face each other's way along the line, the line runs through the shape,
//! and its end stands on a point. So does one whose place on the outline is as far inside the box as the points.

use super::P;
use super::by_style::middle;
use super::share::{Whole, first_of};
use super::side_points::{is_well_inside, offers_a_point, shortest_pair};
use crate::draw::read::{ConnectionPoint, Reader};
use crate::draw::route::Dir;

/// The place of an end that the other rules put at `at` on the shape `whole`, whose connection points are `points`.
pub(crate) fn into_the_joint(reader: &Reader<'_>, whole: &Whole<'_>, points: &[ConnectionPoint], at: P) -> P {
    let corners = reader.corners(whole.at);
    let points = first_of(points);
    if offers_a_point(&corners, points) {
        return at;
    }
    let level = comes_level(whole, at);
    let facing = |along: bool| {
        points
            .iter()
            .filter_map(move |p| Dir::from_vector(p.dir_x, p.dir_y).filter(|way| along || way.horizontal() == level).map(|way| (way, (p.x, p.y))))
    };
    let runs_through = facing(false).any(|(way, _)| facing(false).any(|(other, _)| other == way.opposite()));
    if !runs_through && !is_well_inside(&corners, at) {
        return at;
    }
    let places: Vec<P> = facing(!runs_through).map(|(_, place)| place).collect();
    shortest_pair([&places, &[at]], [at; 2]).map_or(at, |(place, _)| place)
}

/// Whether a line comes to `at` on the shape `whole` across the page: the place is farther from the middle of the box across than up or down, as shares of its extents.
fn comes_level(whole: &Whole<'_>, at: P) -> bool {
    let ((lo, hi), from) = (whole.in_box, middle(whole.in_box));
    (at.0 - from.0).abs() * (hi.1 - lo.1) >= (at.1 - from.1).abs() * (hi.0 - lo.0)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/joint/tests.rs"]
mod tests;
