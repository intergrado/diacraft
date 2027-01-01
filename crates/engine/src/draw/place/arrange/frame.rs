//! The turn that the groups round a shape give its frame: what a turn, a stretch and a snap of a member read to go from its own
//! cells to the page and back, and the middle that a flip mirrors about.

use diacraft_doc::{Document, Owner, ShapeRef};

use super::{Rect, Target, flip_points};
use crate::draw::Problem;
use crate::draw::guard_hold::keeps;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;

/// How the groups a shape is in stand together on the page, from the outermost in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupTurn {
    /// The direction of their x axis on the page, in radians counterclockwise.
    pub angle: f64,
    /// Whether they mirror, as one flip does and two do not.
    pub mirrored: bool,
}

impl GroupTurn {
    /// The turn of the groups round the shape at `at`: none for a shape of the page.
    pub(crate) fn of(reader: &Reader<'_>, at: &ShapeRef) -> GroupTurn {
        let x = reader.parent_vector_to_page(at, (1.0, 0.0));
        let y = reader.parent_vector_to_page(at, (0.0, 1.0));
        GroupTurn { angle: x.1.atan2(x.0), mirrored: x.0 * y.1 - x.1 * y.0 < 0.0 }
    }

    /// Whether the groups leave the frame of the shape's parent as the page's.
    pub fn is_none(self) -> bool {
        !self.mirrored && self.angle.abs() < 1.0e-12
    }

    /// 1, or -1 where the groups mirror: a turn counterclockwise on the page is this many times that turn in the frame of the shape's parent.
    pub fn sense(self) -> f64 {
        if self.mirrored { -1.0 } else { 1.0 }
    }

    /// Where the direction `own` (radians, in the frame of the shape's parent) points on the page.
    pub fn on_page(self, own: f64) -> f64 {
        self.angle + self.sense() * own
    }

    /// The direction in the frame of the shape's parent that points `page` radians on the page.
    pub fn in_parent(self, page: f64) -> f64 {
        self.sense() * (page - self.angle)
    }
}

/// The direction of the own x axis of the shape at `at` on the page, in radians: its turn and flips and those of the groups it is in.
pub(crate) fn own_axis_on_page(reader: &Reader<'_>, at: &ShapeRef) -> f64 {
    let x = reader.vector_to_page(at, (1.0, 0.0));
    x.1.atan2(x.0)
}

/// The [`GroupTurn`] of the shape `id` on `page`: `None` when there is no such shape.
pub fn groups_turn_of(doc: &Document, page: u32, id: u32) -> Option<GroupTurn> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Some(GroupTurn::of(&Reader::new(doc), &at))
}

/// The middle of the joint box of the targets of a flip, as a point of the page. Where all are members of one group it is the box in that group's frame, so that a second flip gives the first
/// picture back, and else the box on the page.
pub(super) fn flip_middle(reader: &Reader<'_>, targets: &[Target]) -> Result<P, Problem> {
    let parent = |t: &Target| t.at.path.split_last().map(|(_, up)| up.to_vec()).unwrap_or_default();
    let one = targets.first().filter(|first| targets.iter().all(|t| parent(t) == parent(first)));
    let points = targets.iter().flat_map(|t| flip_points(reader, t));
    Ok(match one {
        Some(first) => {
            let own = Rect::of(points.map(|p| reader.point_from_page(&first.at, p)))?.middle();
            reader.parent_to_page(&first.at, own)
        }
        None => Rect::of(points)?.middle(),
    })
}

/// The pin that a flip of a two-dimensional shape gives it, where `mirror` mirrors a point of the frame of its parent and `flag` is the flip's cell. A flip mirrors the pin. **Where a `GUARD` keeps
/// the flip or the angle, the pin goes where the middle of the box then lands mirrored**: else a shape whose local pin is off its middle would move without turning over.
pub(super) fn flipped_pin(reader: &Reader<'_>, t: &Target, flag: &str, mirror: &dyn Fn(P) -> P) -> P {
    let pose = reader.pose(&t.sheet);
    let (kept, turned) = (keeps(reader, &t.sheet, flag), keeps(reader, &t.sheet, "Angle"));
    if !kept && !turned {
        return mirror(pose.pin);
    }
    let after = Pose {
        flip_x: pose.flip_x != (flag == "FlipX" && !kept),
        flip_y: pose.flip_y != (flag == "FlipY" && !kept),
        angle: if turned { pose.angle } else { -pose.angle },
        ..pose
    };
    let half = (reader.number(&t.sheet, "Width") / 2.0 - pose.loc.0, reader.number(&t.sheet, "Height") / 2.0 - pose.loc.1);
    let was = pose.up_vector(half);
    let middle = mirror((pose.pin.0 + was.0, pose.pin.1 + was.1));
    let now = after.up_vector(half);
    (middle.0 - now.0, middle.1 - now.1)
}
