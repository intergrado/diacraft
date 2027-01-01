//! Why a master is not drawn as a line end, and what is drawn in its place.

use crate::frames::skips::SkipKind;

/// Why a master is not drawn as a line end: every one of them is number 4 with the note, except [`Refusal::NotFound`] and [`Refusal::Budget`], which draw nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The `USE` names a master that the drawing does not hold: its pattern was deleted.
    NotFound,
    /// The cell names no master at all, or the master's `PatternFlags` lack 2.
    NotAnEnd,
    /// The master holds no top shape or nothing that paints.
    NoGeometry,
    /// More sections, rows, shapes or levels than the caps, or a line of more pieces than copies of the end are drawn on.
    PastCaps,
    /// The master's box has no height, or the scale the line's weight asks for is no number a drawing can hold.
    Unusable,
    /// The frame's work budget has no room for the master's rows.
    Budget,
}

impl Refusal {
    /// The number of the line end drawn in the place of the master, and the kind and the words of the frame's note; `None` where nothing is drawn and the budget has said so.
    pub(crate) fn stand_in(self) -> Option<(i64, SkipKind, &'static str)> {
        match self {
            Refusal::Budget => None,
            Refusal::NotFound => Some((0, SkipKind::LineEndMissing, "a line end whose master is not in the drawing")),
            Refusal::NotAnEnd | Refusal::NoGeometry | Refusal::PastCaps | Refusal::Unusable => {
                Some((4, SkipKind::CustomLineEnd, "a master as a line end"))
            }
        }
    }
}
