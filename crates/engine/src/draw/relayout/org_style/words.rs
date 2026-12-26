//! The words of a style change that a position's tree is too large for.

use super::{Parts, org_group};

/// The words a style change refuses a position whose tree is past what its parts are read to ((7)).
pub(super) fn capped_words(position: u32, parts: &Parts) -> String {
    if parts.count > org_group::MAX_MEMBERS {
        format!(
            crate::said!("position {position} is a group of {count} members, more than the {max} a style changes: nothing was changed"),
            position = position,
            count = parts.count,
            max = org_group::MAX_MEMBERS
        )
    } else {
        format!(
            crate::said!(
                "position {position} holds more than {shapes} shapes, or shapes more than {levels} levels deep, more than a style changes: nothing was changed"
            ),
            position = position,
            shapes = org_group::MAX_PART_SHAPES,
            levels = org_group::MAX_PART_DEPTH
        )
    }
}
