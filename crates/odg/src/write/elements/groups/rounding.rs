//! Whether two places on the page are the same but for the rounding of the cells that give them.

use super::{FRAME_RELATIVE, FRAME_TOLERANCE};
use crate::write::elements::own::Pose;

/// Whether two page poses differ by no more than the rounding of cells measured in another frame: the engine keeps the cells of a group's members to nine places, each in the frame of
/// the group around it, so a shape that was not moved is off the file's by that much once its frame is another. A length is held to `by` or a billionth of itself, a turn to a hundred millionth.
pub(crate) fn pose_rounded(old: &Pose, new: &Pose, by: f64) -> bool {
    let lengths = [(old.centre.0, new.centre.0), (old.centre.1, new.centre.1), (old.size.0, new.size.0), (old.size.1, new.size.1)];
    lengths.iter().all(|&(a, b)| rounded_by(a, b, by)) && old.lin.iter().zip(&new.lin).all(|(a, b)| (a - b).abs() <= 1e-8)
}

/// [`pose_rounded`] for the two ends of a line or a connector.
pub(crate) fn ends_rounded(old: &[(f64, f64); 2], new: &[(f64, f64); 2], by: f64) -> bool {
    old.iter().zip(new).all(|(p, q)| rounded_by(p.0, q.0, by) && rounded_by(p.1, q.1, by))
}

/// [`rounded_by`] what the frame of a group may be off the box of its members ([`FRAME_TOLERANCE`]).
pub(crate) fn rounded(a: f64, b: f64) -> bool {
    rounded_by(a, b, FRAME_TOLERANCE)
}

/// Whether two lengths in inches differ by no more than `by`, or than a billionth of the longer.
fn rounded_by(a: f64, b: f64, by: f64) -> bool {
    let off = (a - b).abs();
    off.is_finite() && off <= by.max(FRAME_RELATIVE * a.abs().max(b.abs()))
}
