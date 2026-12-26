//! A connection point of a group as the caller of a save works it out.

use std::collections::HashMap;
use std::sync::Arc;

/// One connection point of a group ([`crate::WriteOptions::group_points`]), on the page: inches, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupPoint {
    /// The `IX` of its row in the group's `Connection` section, which a connector's `ToPart` names (100 plus it).
    pub row: u32,
    /// Where it is on the page.
    pub place: (f64, f64),
    /// The way a connector leaves it, as the page has it (y up, no unit length); `None` for a point with none.
    pub way: Option<(f64, f64)>,
}

/// The connection points of groups, by the `ID` of the page and of the group ([`crate::WriteOptions::group_points`]).
pub type GroupPoints = Arc<HashMap<(u32, u32), Vec<GroupPoint>>>;
