//! The line that stands for a connector while a shape it is glued to is dragged.

use diacraft_engine::doc::Document;
use diacraft_engine::draw::{ConnectorPath, PathStyle, curved_line, followed_route, resting_path};

use super::way::gone;
use crate::edit::geom::P;

/// The line that stands for a connector while a shape it is glued to is dragged. The connector itself stays as it is, and is laid anew at the release.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::edit) struct GrayLine {
    pub(super) id: u32,
    /// Where the connector begins and ends as it is, in paper inches.
    ends: [P; 2],
    /// Where an inch to the right and an inch up take each of its ends; `None` for an end that stays.
    goes: [Option<[P; 2]>; 2],
}

impl GrayLine {
    /// The line of connector `id`, whose ends go as `goes` says. `None` for a connector whose path cannot be read.
    pub(super) fn of(doc: &Document, page: u32, id: u32, goes: [Option<[P; 2]>; 2]) -> Option<GrayLine> {
        let path = resting_path(doc, page, id)?;
        Some(GrayLine { id, ends: [*path.points.first()?, *path.points.last()?], goes })
    }

    /// The line when the pointer has gone `by`, in paper inches: by the newest route that is known, `route`, with the place of the pointer it is of, and else straight. A route of another
    /// place is followed to this one, so that the line never comes off the shape.
    pub(super) fn at(&self, by: P, route: Option<(P, &ConnectorPath)>) -> Vec<P> {
        let laid = route.and_then(|(of, path)| {
            let since = (by.0 - of.0, by.1 - of.1);
            let ends = self.moved([*path.points.first()?, *path.points.last()?], since);
            let points = if since == (0.0, 0.0) { path.points.clone() } else { followed_route(&path.points, ends[0], ends[1])? };
            Some(if path.style == PathStyle::Curved { curved_line(&points) } else { points })
        });
        laid.unwrap_or_else(|| self.moved(self.ends, by).to_vec())
    }

    /// The two ends when the pointer has gone `by` since they were at `ends`.
    fn moved(&self, ends: [P; 2], by: P) -> [P; 2] {
        let to = |p: P, goes: Option<[P; 2]>| {
            let (dx, dy) = goes.map_or((0.0, 0.0), |goes| gone(goes, by));
            (p.0 + dx, p.1 + dy)
        };
        let ([begin, end], [begin_goes, end_goes]) = (ends, self.goes);
        [to(begin, begin_goes), to(end, end_goes)]
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/look/gray_line/tests.rs"]
mod tests;
