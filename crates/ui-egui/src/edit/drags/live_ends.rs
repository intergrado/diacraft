//! The ends of the one line selected as they are now: as the drawing holds them, or where a drag of one of them puts it.

use diacraft_engine::doc::Document;
use diacraft_engine::draw::{PathStyle, connector_style, line_kinds};

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Mode, Target, Which};
use crate::edit::geom::P;
use crate::edit::{Cx, Tool};

impl DiacraftApp {
    /// The ends of the one selected shape when it is one-dimensional, **as they are now**: while an end of it is dragged, the end that stays and the place the drag puts the
    /// other, as the preview draws it.
    pub(crate) fn live_ends(&self) -> Option<(P, P)> {
        let item = self.single()?;
        let (begin, end) = item.ends?;
        Some(match self.reshaping(item.id) {
            Some((Which::Begin, to)) => (to, end),
            Some((Which::End, to)) => (begin, to),
            None => (begin, end),
        })
    }

    /// The angle the status bar says of the selected shape `id` while no rotation handle is dragged: the direction from end to end while an end of it is dragged, else
    /// the shape's `own`.
    pub(in crate::edit) fn live_degrees(&self, id: u32, own: f64) -> f64 {
        match self.live_ends().filter(|_| self.reshaping(id).is_some()) {
            Some((begin, end)) => (end.1 - begin.1).atan2(end.0 - begin.0).to_degrees(),
            None => own,
        }
    }

    /// The other end of `id` when a dragged end `end` of it takes the Drawing aids: a drawn line of one straight segment, or a straight connector
    /// that is routed straight. An arc, a path of several segments and a 1-D shape whose ends are its own take none.
    pub(in crate::edit) fn drawing_aid_start(&self, cx: &Cx, id: u32, end: Which) -> Option<P> {
        if self.ui.edit.tool != Tool::Pointer {
            return None;
        }
        let (begin, last) = self.ui.edit.scene.as_ref()?.get(id)?.ends?;
        let doc = self.session.document()?;
        if diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, id) {
            if !one_straight_segment(doc, cx.page, id) {
                return None;
            }
        } else if !line_kinds(doc, cx.page, &[id]).0
            || !matches!(connector_style(doc, cx.page, id).ok()?.draws, PathStyle::Straight | PathStyle::CentreToCentre)
        {
            return None;
        }
        Some(if end == Which::Begin { last } else { begin })
    }

    /// The end of line `id` that a drag moves, and where it puts it.
    fn reshaping(&self, id: u32) -> Option<(Which, P)> {
        let gesture = self.ui.edit.gesture.as_ref().filter(|g| g.active)?;
        match gesture.mode {
            Mode::Reshape { id: dragged, end } if dragged == id => Some((end, end_of(gesture).1)),
            _ => None,
        }
    }
}

/// What the end that `gesture` drags would be joined to, and where it goes: the place the snap puts it (a free place, a connection point, a place along a line), the pointer's
/// own for a target that is a whole shape.
pub(in crate::edit) fn end_of(gesture: &Gesture) -> (Target, P) {
    let target = gesture.landing.end.filter(|_| gesture.landing.worked_out()).unwrap_or(gesture.target);
    let at = match target {
        Target::Point { at, .. } | Target::Free(at) | Target::Along { at, .. } | Target::Guides { at, .. } => at,
        Target::Shape(_) => gesture.now,
    };
    (target, at)
}

/// Whether drawn shape `id` is one straight segment: one open section of a move and a line.
fn one_straight_segment(doc: &Document, page: u32, id: u32) -> bool {
    let Ok(listing) = diacraft_engine::draw::pen::vertices::list(doc, page, id) else { return false };
    let [section] = listing.sections.as_slice() else { return false };
    let [first, second] = section.rows.as_slice() else { return false };
    !section.closed
        && !section.no_show
        && matches!(first.kind.as_str(), "MoveTo" | "RelMoveTo")
        && matches!(second.kind.as_str(), "LineTo" | "RelLineTo")
}

/// What the end that `gesture` drags is sent as when it is let go: where the pointer was with a command that takes `snap`, which works out there what the preview showed, else what the preview
/// showed itself. A pulled end is sent where the direction put it, on the guide that holds it if it is on one. With Alt held nothing is snapped, and an end that is on the path of a line is
/// glued to it all the same.
pub(in crate::edit::drags) fn sent_end(gesture: &Gesture) -> Target {
    if gesture.landing.snap { gesture.target } else { end_of(gesture).0 }
}
