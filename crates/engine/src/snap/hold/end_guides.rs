//! The guides that hold a line's end.

use super::super::page::SnapPage;
use super::super::{Axis, Hit, SnapSettings, Target};
use super::ON_LINE;

/// The guides that hold a line's end: a level or an upright one, one of each where they cross, one that is neither level nor upright, or a guide point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndGuides {
    One(u32),
    Crossing { upright: u32, level: u32 },
    Slanted(u32),
    Point(u32),
}

impl EndGuides {
    /// The guides that hold an end which came to rest on `page` by `hits`: the guide point it is on ([`point_under`]), else the level and the upright guides, else the one at another angle
    /// ([`super::pull_to_slanted`]), with the Glue switch and glue to guides on and the guides shown. `None` for an end that came to no guide, to another place (a connection point, a vertex), or
    /// to a page that lets nothing snap (`inhibit`).
    pub fn pulled(hits: &[Hit], settings: &SnapSettings, page: &SnapPage) -> Option<EndGuides> {
        if !settings.guides_hold() || page.inhibit {
            return None;
        }
        if let Some(place) = hits.iter().find(|h| h.is_place()) {
            return point_under(page, place).map(EndGuides::Point);
        }
        let on = |axis: Axis| hits.iter().find(|h| h.target == Target::Guide && h.axis == Some(axis)).and_then(|h| h.shape);
        match (on(Axis::X), on(Axis::Y)) {
            (Some(upright), Some(level)) => Some(EndGuides::Crossing { upright, level }),
            (Some(one), None) | (None, Some(one)) => Some(EndGuides::One(one)),
            (None, None) => hits.iter().find(|h| h.target == Target::Guide && h.normal.is_some()).and_then(|h| h.shape).map(EndGuides::Slanted),
        }
    }

    /// Whether the end of a connector that is let go on them is held, as that of any other line is: a guide point holds no connector.
    pub fn holds_a_connector(self) -> bool {
        !matches!(self, EndGuides::Point(_))
    }

    /// The `ID`s of the guides, an upright one first.
    pub fn ids(self) -> Vec<u32> {
        match self {
            EndGuides::One(one) | EndGuides::Slanted(one) | EndGuides::Point(one) => vec![one],
            EndGuides::Crossing { upright, level } => vec![upright, level],
        }
    }
}

/// The guide point of `page` that the place `place` is on: the one that pulled the end, or one that stands where a stronger place took it, as the end of another line that the point holds does.
fn point_under(page: &SnapPage, place: &Hit) -> Option<u32> {
    if place.target == Target::Guide {
        return place.shape;
    }
    let at = place.at?;
    page.points.iter().find(|point| (point.at.0 - at.0).hypot(point.at.1 - at.1) <= ON_LINE).map(|point| point.id)
}
