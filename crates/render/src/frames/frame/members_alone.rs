//! The members of one group drawn alone, where they stand on their page: what a window that shows a group holds.

use diacraft_doc::{Member, Owner, ShapeRef};
use kurbo::Affine;

use super::{Flips, Frame, Work, local_transform};
use crate::cells::read::sheet_of;
use crate::painting::target::Target;

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws the members of the group `group` of the page `page_id`, each with what is in it, turned and flipped as the group and the groups round it are: not the group's own drawing, and
    /// nothing else of the page. A group that is not on the page draws nothing.
    pub(crate) fn draw_members_alone(&mut self, page_id: u32, group: u32) {
        let mut ctx = self.page_ctx(page_id);
        let owner = Owner::Page(page_id);
        let at = self.cx.res.find_shape(owner, group);
        if let Some((at, shape)) = at.and_then(|at| self.cx.res.shape(&at).map(|shape| (at, shape))) {
            let (mut affine, mut flips) = (Affine::IDENTITY, Flips::default());
            // The group and the groups round it, the outermost first.
            for path in (1..=at.path.len()).filter_map(|levels| at.path.get(..levels)) {
                let sheet = sheet_of(&ShapeRef { owner, path: path.to_vec() });
                affine *= local_transform(self.cx, &sheet);
                flips = flips.then(Flips::of(self.cx, &sheet));
            }
            let depth = at.path.len();
            let (members, may_be_entered) = self.members_to_queue(shape, &at, 0, depth.saturating_sub(1));
            let mut stack = Vec::with_capacity(members.len());
            for member in members.into_iter().rev().filter(|_| may_be_entered) {
                let (Member::Local(child) | Member::Omitted(child)) = member;
                // Some of the members alone, where the frame is of a choice of them.
                if self.choice.is_some_alone() && !self.cx.res.shape(&child).is_some_and(|shape| self.choice.takes(shape.id)) {
                    continue;
                }
                stack.push(Work::Enter { at: child, parent: affine, flips, depth });
            }
            self.pushed = self.pushed.saturating_add(stack.len());
            self.walk_stack(&mut ctx, &mut stack);
        }
        self.publish();
    }
}
