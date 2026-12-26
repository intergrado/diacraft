//! A Protection lock (section `Protection`) that one of the routes here reads.

/// A Protection lock (section `Protection`) that one of the routes here reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// `LockWidth`: the width is kept in sizing, and a line keeps its length and its direction.
    Width,
    /// `LockHeight`: the height is kept in sizing.
    Height,
    /// `LockAspect`: sized in proportion only.
    Aspect,
    /// `LockMoveX`: not moved left or right. A move reads it through `move_lock`; a flip left to right reads it here.
    MoveX,
    /// `LockMoveY`: not moved up or down. As [`Lock::MoveX`], for a flip top to bottom.
    MoveY,
    /// `LockRotate`: not turned, and not flipped (a flip counts as a turn).
    Rotate,
    /// `LockBegin`: a line's begin point stays put.
    Begin,
    /// `LockEnd`: a line's end point stays put.
    End,
    /// `LockDelete`: not deleted.
    Delete,
    /// `LockSelect`: not selected, while Protect Document's shapes are on.
    Select,
    /// `LockFormat`: not formatted.
    Format,
    /// `LockCustProp`: Define Shape Data is off for it.
    CustProp,
    /// `LockGroup`: not ungrouped, and its members are not deleted, taken out or added to.
    Group,
    /// `LockFromGroupFormat`: a format given to its group does not reach it.
    FromGroupFormat,
}

impl Lock {
    /// The cell that holds the lock.
    pub const fn cell(self) -> &'static str {
        match self {
            Lock::Width => "LockWidth",
            Lock::Height => "LockHeight",
            Lock::Aspect => "LockAspect",
            Lock::MoveX => "LockMoveX",
            Lock::MoveY => "LockMoveY",
            Lock::Rotate => "LockRotate",
            Lock::Begin => "LockBegin",
            Lock::End => "LockEnd",
            Lock::Delete => "LockDelete",
            Lock::Select => "LockSelect",
            Lock::Format => "LockFormat",
            Lock::CustProp => "LockCustProp",
            Lock::Group => "LockGroup",
            Lock::FromGroupFormat => "LockFromGroupFormat",
        }
    }

    /// What the lock is against, in the words "locked against ...".
    pub(super) const fn against(self) -> &'static str {
        match self {
            Lock::Width => crate::said!("changes to its width"),
            Lock::Height => crate::said!("changes to its height"),
            Lock::Aspect => crate::said!("sizing out of proportion"),
            Lock::MoveX => crate::said!("moving left and right"),
            Lock::MoveY => crate::said!("moving up and down"),
            Lock::Rotate => crate::said!("turning and flipping"),
            Lock::Begin => crate::said!("moving its begin point"),
            Lock::End => crate::said!("moving its end point"),
            Lock::Delete => crate::said!("deletion"),
            Lock::Select => crate::said!("selection"),
            Lock::Format => crate::said!("formatting"),
            Lock::CustProp => crate::said!("changes to its Shape Data fields"),
            Lock::Group => crate::said!("changes to its members"),
            Lock::FromGroupFormat => crate::said!("formatting from its group"),
        }
    }
}
