//! Our own figures of this stencil's masters, written from the words of each look in its spec (M18) and the points it records (`facts.rs`).

use super::super::kit::Cv;

/// The step as the page shows it after the quarter turn on drop: the length of the frame runs up the page, and its height from the right to the left.
pub(in crate::stencil) fn step_function(c: &mut Cv) {
    let (w, h) = (c.w, c.h);
    c.line(&[(w * 0.02, h * 0.95), (w * 0.02, h * 0.5), (w * 0.98, h * 0.5), (w * 0.98, h * 0.05)]);
}

/// The classic magnet's line is thin, so its pole letters stay small beside it.
pub(in crate::stencil) fn permanent_magnet(c: &mut Cv) {
    super::super::parts::magnet(c, 0.3, 0.55);
}

/// The half-loops stand on the line between the leads, in the classic master's own box (`coil.rs`).
pub(in crate::stencil) fn inductor(c: &mut Cv) {
    super::super::coil::inductor(c);
}
