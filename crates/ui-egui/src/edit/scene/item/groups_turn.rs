//! What the groups a shape is in do to its frame on the page: the turn they give it, and whether they show it as a mirror image.

use diacraft_engine::draw::Pose;

/// The turn and the mirroring that the groups round a shape give it. A shape in no group has neither. A member's own `Angle` is in its group's frame, so the
/// angle it lies at on the page is [`GroupsTurn::page`], and a turn of the pointer by `by` changes its own angle by [`GroupsTurn::own_turn`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupsTurn {
    /// The turn the groups add, in degrees counterclockwise, the flips left out.
    pub degrees: f64,
    /// Whether an odd number of the groups are flipped once, so that they mirror what is in them.
    pub mirrored: bool,
}

impl GroupsTurn {
    /// What the groups with the poses `groups`, the innermost first, do. A group flipped one way mirrors, and so runs the angles inside it the other way; one flipped both
    /// ways is turned by a half turn and mirrors nothing.
    pub(in crate::edit::scene) fn of(groups: &[Pose]) -> GroupsTurn {
        groups.iter().fold(GroupsTurn::default(), |within, group| {
            let mirrors = group.flip_x != group.flip_y;
            GroupsTurn {
                degrees: group.angle.to_degrees() + if mirrors { -within.degrees } else { within.degrees },
                mirrored: within.mirrored != mirrors,
            }
        })
    }

    /// How far a shape whose own angle is `own` degrees lies turned on the page, in degrees counterclockwise, however it and its groups are flipped: the way its upper side faces.
    pub fn page(self, own: f64) -> f64 {
        self.degrees + self.own_turn(own)
    }

    /// The change of a shape's own angle that a turn of `by` degrees counterclockwise on the page makes, and the other way round: it is the same number, or its opposite in a mirrored group.
    pub fn own_turn(self, by: f64) -> f64 {
        if self.mirrored { -by } else { by }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/scene/item/groups_turn/tests.rs"]
mod tests;
