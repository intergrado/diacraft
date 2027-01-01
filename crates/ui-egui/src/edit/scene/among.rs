//! The list a scene's own shapes are in: the page's top level, or the members of the one group that the window shows (`window/drawing_views/group_view.rs`).

use diacraft_engine::doc::{Document, Owner, Resolver, ShapeList, ShapeRef, SheetRef};
use diacraft_engine::draw::Pose;
use diacraft_engine::draw::worked::Worked;

use super::read::read_pose;
use super::{Scene, number};

/// The list a scene's own shapes are in. The page's top level is in no group.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Among {
    /// The group whose members they are.
    pub(super) group: Option<u32>,
    /// The path to the group: empty for the page's top level.
    path: Vec<u32>,
    /// The poses of the group and of the groups round it, the innermost first.
    pub(super) groups: Vec<Pose>,
    /// Whether the group holds its members where they are (`DontMoveChildren`).
    holds_members: bool,
}

impl Among {
    /// The list of page `page` that is the page's top level, or with `group` the members of that group, and the shapes in it. `None` for a page or a group that is not there.
    pub(super) fn of(doc: &Document, page: u32, group: Option<u32>) -> Option<(Among, &ShapeList)> {
        let Some(id) = group else { return Some((Among::default(), &doc.page(page)?.shapes)) };
        let owner = Owner::Page(page);
        let at = doc.find_shape(owner, id)?;
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        let round = (1..=at.path.len()).rev().filter_map(|levels| at.path.get(..levels));
        let groups = round.map(|path| read_pose(&res, &worked, &SheetRef::Shape(ShapeRef { owner, path: path.to_vec() }))).collect();
        let holds_members = number(&res, &worked, &SheetRef::Shape(at.clone()), "DontMoveChildren") != 0.0;
        let members = &doc.shape(&at)?.children;
        Some((Among { group, path: at.path, groups, holds_members }, members))
    }

    /// The path of the shape at place `at` of the list.
    pub(super) fn path_to(&self, at: u32) -> Vec<u32> {
        self.path.iter().copied().chain([at]).collect()
    }

    /// The poses that the members of a shape of the list, whose own is `pose`, are carried through: its own first.
    pub(super) fn below(&self, pose: Pose) -> Vec<Pose> {
        std::iter::once(pose).chain(self.groups.iter().copied()).collect()
    }

    /// Whether what was read of the shapes of this list is what a read of those of `now` gives, where the shapes are the same: they are carried to the page the same way.
    pub(super) fn carries_as(&self, now: &Among) -> bool {
        self.group == now.group && self.groups == now.groups
    }
}

impl Scene {
    /// Whether the scene's own shapes are the members of a group that holds them where they are.
    pub(in crate::edit) fn holds_its_shapes(&self) -> bool {
        self.among.holds_members
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/among/tests.rs"]
mod tests;
