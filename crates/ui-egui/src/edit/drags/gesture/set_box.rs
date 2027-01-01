//! What a drag of a handle makes of the box round several shapes: square to the page, or turned as the set is.

use super::Gesture;
use crate::edit::LEAST_SIZE;
use crate::edit::geom::{self, Basis, Handle, P};
use crate::edit::overlay::select_look::TurnedFrame;

impl Gesture {
    /// For a resize of several shapes: where the pointer puts the edges of their joint box that the handle moves. The handle is on the box that is drawn, which stands `margin`
    /// inches off the joint box on every side, so the pointer is that far outside the edge it moves.
    pub(crate) fn joint_pointer(&self, handle: Handle, margin: f64) -> P {
        let (ex, ey) = handle.edges();
        (self.now.0 - f64::from(ex) * margin, self.now.1 - f64::from(ey) * margin)
    }

    /// For a resize of several shapes: the joint box the handle's drag makes before any snap, lower left and upper right on the page; with `keep` in proportion to the box now.
    pub(crate) fn raw_joint_keeping(&self, handle: Handle, basis: Basis, margin: f64, keep: bool) -> (P, P) {
        let (lo, hi) = (basis.origin, (basis.origin.0 + basis.w, basis.origin.1 + basis.h));
        let to = self.joint_pointer(handle, margin);
        if keep { geom::resized_in_proportion(lo, hi, handle, to, LEAST_SIZE) } else { geom::resized(lo, hi, handle, to, false, LEAST_SIZE) }
    }

    /// For a resize of several shapes: the joint box they land in, on the page. A drag whose landing is not worked out yet is the box the handle makes, in proportion where it
    /// is kept (a corner always, a side with Shift).
    pub(crate) fn new_joint(&self, handle: Handle, basis: Basis, margin: f64) -> (P, P) {
        self.landing
            .frame
            .filter(|_| self.landing.worked_out())
            .unwrap_or_else(|| self.raw_joint_keeping(handle, basis, margin, handle.is_corner() || self.shift))
    }

    /// [`Gesture::raw_joint_keeping`] for a turned box: the box in its own axes, (0, 0) to its size now.
    pub(crate) fn raw_turned_keeping(&self, handle: Handle, basis: Basis, margin: f64, keep: bool) -> (P, P) {
        let (lo, hi) = basis.local_box();
        let (ex, ey) = handle.edges();
        let at = basis.to_local(self.now);
        let to = (at.0 - f64::from(ex) * margin, at.1 - f64::from(ey) * margin);
        if keep { geom::resized_in_proportion(lo, hi, handle, to, LEAST_SIZE) } else { geom::resized(lo, hi, handle, to, false, LEAST_SIZE) }
    }

    /// [`Gesture::new_joint`] for a turned box, in its own axes. A side handle keeps the proportions too where a shape lies otherwise than along the box.
    pub(crate) fn new_turned(&self, handle: Handle, basis: Basis, margin: f64, frame: TurnedFrame) -> (P, P) {
        let keep = handle.is_corner() || self.shift || !frame.aligned;
        self.landing.frame.filter(|_| self.landing.worked_out()).unwrap_or_else(|| self.raw_turned_keeping(handle, basis, margin, keep))
    }
}
