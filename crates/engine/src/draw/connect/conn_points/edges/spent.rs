//! The limit of a call that was spent (see [`OutlineWork`](crate::draw::connect::conn_points::edges::OutlineWork)).

use super::{MAX_ARC_CALLS, MAX_OUTLINE_ROWS, MAX_OUTLINE_STEPS, MAX_OUTLINE_WORK};

/// The limit of a call that was spent (see [`OutlineWork`](crate::draw::connect::conn_points::edges::OutlineWork)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spent {
    Rows,
    Steps,
    Work,
    ArcCalls,
}

impl Spent {
    /// What the call ran out of, in words.
    pub fn words(self) -> String {
        match self {
            Spent::Rows => format!(
                crate::said!("the call has read the most rows of outline it may ({MAX_OUTLINE_ROWS}): ask for fewer shapes"),
                MAX_OUTLINE_ROWS = MAX_OUTLINE_ROWS
            ),
            Spent::Steps => format!(
                crate::said!("the call has drawn the most steps of outline it may ({MAX_OUTLINE_STEPS}): ask for fewer shapes"),
                MAX_OUTLINE_STEPS = MAX_OUTLINE_STEPS
            ),
            Spent::Work => format!(
                crate::said!("the call has spent the most spline work on outlines it may ({MAX_OUTLINE_WORK}): ask for fewer shapes"),
                MAX_OUTLINE_WORK = MAX_OUTLINE_WORK
            ),
            Spent::ArcCalls => {
                format!(
                    crate::said!(
                        "the call has made the most arc length and nearest place calls on outlines it may ({MAX_ARC_CALLS}): ask for fewer shapes"
                    ),
                    MAX_ARC_CALLS = MAX_ARC_CALLS
                )
            }
        }
    }
}
