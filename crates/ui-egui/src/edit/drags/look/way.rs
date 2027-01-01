//! Shapes of a drag that go the same way.

use crate::edit::geom::P;

/// Shapes of a drag that go the same way, and are drawn as one: what lies over what among them stays as it is on the page.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::edit) struct Way {
    /// The group that they are members of; `None` for shapes at the top of the page.
    pub(super) group: Option<u32>,
    pub(super) shapes: Vec<u32>,
    /// Where an inch to the right and an inch up take them: less where a move lock holds them.
    pub(super) goes: [P; 2],
}

impl Way {
    /// Adds the shape `id` of the group `group`, which goes as `goes` says, to the way it goes among `ways`.
    pub(super) fn add(ways: &mut Vec<Way>, id: u32, group: Option<u32>, goes: [P; 2]) {
        match ways.iter_mut().find(|way| way.group == group && way.goes == goes) {
            Some(way) => way.shapes.push(id),
            None => ways.push(Way { group, shapes: vec![id], goes }),
        }
    }

    /// How far the shapes go when the pointer goes `by`.
    pub(in crate::edit) fn gone(&self, by: P) -> P {
        gone(self.goes, by)
    }
}

/// Where the distance `by` takes what an inch to the right and an inch up take as `goes` says.
pub(super) fn gone([right, up]: [P; 2], by: P) -> P {
    (right.0 * by.0 + up.0 * by.1, right.1 * by.0 + up.1 * by.1)
}
