//! What a resize drag stretches: one shape, or several by the handle box round them.

use diacraft_engine::doc::Document;
use diacraft_engine::draw::guarded_resize;
use diacraft_engine::snap::BoxAt;
use serde_json::{Value, json};

use super::{Gesture, Landing};
use crate::edit::drags::snapping::sent;
use crate::edit::geom::{Basis, Handle, P};
use crate::edit::overlay::select_look::TurnedFrame;

/// The shapes a resize stretches. One shape's box is in the frame of its own axes, where the box now is (0, 0) to its size; the joint box of several shapes is square to the
/// page, or in its own axes too where it is turned.
#[derive(Clone, Copy)]
pub(in crate::edit) enum Stretched<'a> {
    /// One shape.
    Shape(u32),
    /// Several shapes, and how far (inches) the handle box stands off their joint box.
    Shapes(&'a [u32], f64),
    /// Several shapes by a box turned as the set is.
    Turned(&'a [u32], f64, TurnedFrame),
}

impl<'a> Stretched<'a> {
    /// The shapes of a set, by a box square to the page or, with `frame`, turned.
    pub(super) fn of_set(ids: &'a [u32], margin: f64, frame: Option<TurnedFrame>) -> Stretched<'a> {
        frame.map_or(Stretched::Shapes(ids, margin), |frame| Stretched::Turned(ids, margin, frame))
    }

    /// Whether every handle keeps the proportions: a turned box with a shape in it that lies otherwise than along it.
    pub(super) fn must_keep(self) -> bool {
        matches!(self, Self::Turned(_, _, frame) if !frame.aligned)
    }

    /// The shapes.
    pub(in crate::edit) fn ids(&self) -> &[u32] {
        match self {
            Self::Shape(id) => std::slice::from_ref(id),
            Self::Shapes(ids, _) | Self::Turned(ids, ..) => ids,
        }
    }

    /// The box the handle's drag makes before any snap; with `keep` in proportion to the box now.
    pub(super) fn raw_box(self, g: &Gesture, handle: Handle, basis: Basis, keep: bool) -> (P, P) {
        match self {
            Self::Shape(_) => g.raw_frame_keeping(handle, basis, keep),
            Self::Shapes(_, margin) => g.raw_joint_keeping(handle, basis, margin, keep),
            Self::Turned(_, margin, _) => g.raw_turned_keeping(handle, basis, margin, keep),
        }
    }

    /// The point of the box's frame at the page point `p`.
    pub(super) fn to_frame(self, basis: Basis, p: P) -> P {
        match self {
            Self::Shape(_) | Self::Turned(..) => basis.to_local(p),
            Self::Shapes(..) => p,
        }
    }

    /// The numbers sent for a box of the frame: where its lower left is on the page, then its width and height.
    pub(super) fn sent_box(self, basis: Basis, (lo, hi): (P, P)) -> BoxAt {
        let corner = match self {
            Self::Shape(_) | Self::Turned(..) => basis.to_page(lo),
            Self::Shapes(..) => lo,
        };
        (sent(corner.0), sent(corner.1), sent(hi.0 - lo.0), sent(hi.1 - lo.1))
    }

    /// The parameters of `shape.resize` that name the shapes.
    pub(super) fn named(self) -> Value {
        match self {
            Self::Shape(id) => json!({ "id": id }),
            Self::Shapes(ids, _) => json!({ "ids": ids }),
            Self::Turned(ids, _, frame) => json!({ "ids": ids, "angle": frame.degrees }),
        }
    }
}

/// Puts into the landing of a resize of one shape what a `GUARD` leaves of the box `asked`, so that the preview is what the release does. Nothing for a shape with no guard.
pub(super) fn hold_guarded(doc: &Document, page: u32, stretched: Stretched, basis: Basis, asked: BoxAt, out: &mut Landing) {
    let Stretched::Shape(id) = stretched else { return };
    let Some((x, y, width, height)) = guarded_resize(doc, page, id, asked) else { return };
    let low = stretched.to_frame(basis, (x, y));
    (out.sized, out.frame) = (Some((x, y, width, height)), Some((low, (low.0 + width, low.1 + height))));
}
