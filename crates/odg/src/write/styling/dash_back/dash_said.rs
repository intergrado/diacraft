//! The dash that a style names, found among those that the file defines.

use std::collections::HashMap;
use std::sync::Arc;

use crate::read::styling::dash::DashRead;
use crate::read::styling::props::own_dash;
use crate::read::styling::styles::Dash;

/// A dash that a style names. It holds no name: a name is as long as the file likes, and many styles take one from the style above them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DashSaid {
    /// One that the file defines.
    Defined(Dash),
    /// One of DiaCraft's own, of this pattern, that the save puts into the file.
    Own(u8),
    /// One that the file has not.
    Missing,
}

impl DashSaid {
    /// The dash called `name`, where the file defines `dashes`.
    pub(super) fn named(name: &str, dashes: &HashMap<Arc<str>, Dash>) -> DashSaid {
        match (dashes.get(name), own_dash(name)) {
            (Some(dash), _) => DashSaid::Defined(*dash),
            (None, Some((pattern, _))) => DashSaid::Own(pattern),
            (None, None) => DashSaid::Missing,
        }
    }

    /// The `LinePattern` that a reader makes of it on a line of `weight` inches, `capped` or not.
    pub(super) fn pattern(self, weight: f64, capped: bool) -> u8 {
        match self {
            DashSaid::Defined(dash) => DashRead::of(Some(&dash), weight, capped).pattern,
            DashSaid::Own(pattern) => pattern,
            DashSaid::Missing => DashRead::of(None, weight, capped).pattern,
        }
    }
}
