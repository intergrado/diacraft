//! Where a shape stands in the frame of its parent, and how large it is.

use diacraft_doc::SheetRef;

use crate::draw::{Pose, Reader};

/// The pose and size of a shape, and its ends when it is a line.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stance {
    pub(super) pose: Pose,
    pub(super) size: (f64, f64),
    /// `BeginX`, `BeginY`, `EndX` and `EndY` of a line.
    pub(super) ends: Option<[f64; 4]>,
}

impl Stance {
    /// What `sheet` reads.
    pub(super) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> Stance {
        let n = |name: &str| reader.number(sheet, name);
        let ends = reader.is_one_d(sheet).then(|| [n("BeginX"), n("BeginY"), n("EndX"), n("EndY")]);
        Stance { pose: reader.pose(sheet), size: (n("Width"), n("Height")), ends }
    }

    /// Where the pose `member`, of a shape in the frame of this one, stands in this one's parent: its pin, its turn and its flips.
    pub(super) fn carry(&self, member: &Pose) -> Pose {
        let turns_back = self.pose.flip_x != self.pose.flip_y;
        let angle = if turns_back { self.pose.angle - member.angle } else { self.pose.angle + member.angle };
        Pose {
            pin: self.pose.up(member.pin),
            loc: member.loc,
            angle,
            flip_x: self.pose.flip_x != member.flip_x,
            flip_y: self.pose.flip_y != member.flip_y,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/master_window/recast/stance/tests.rs"]
mod tests;
