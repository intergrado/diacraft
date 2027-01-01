//! For as long as it lives, what runs on this thread runs inside a group.

use super::{Inside, NOW};
use crate::threads::Replaced;

/// For as long as it lives, what runs on this thread runs inside the group it was made for, or inside none. One inside another leaves the outer one's in place when it ends, also while a panic unwinds.
#[must_use = "the group is left at once when this is dropped"]
pub struct InUse {
    _replaced: Replaced<Inside>,
}

impl InUse {
    pub(super) fn of(inside: Option<Inside>) -> InUse {
        InUse { _replaced: Replaced::enter(&NOW, inside) }
    }
}
