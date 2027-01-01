//! A selection of very many shapes is drawn and stretched without every shape being read: the frame round them all is found from where each shape is (`near.rs`) and a read of those alone that
//! can widen it, and the marks of single shapes are given when no more than [`MAX_MARKED`] of the selected shapes are on the screen. A scene keeps what it last read of a selection, so that a
//! frame of a page at rest costs what is on view and not what is selected.

mod gathering;

use std::collections::HashSet;
use std::rc::Rc;

use gathering::{Gathering, reach};

use crate::edit::geom::P;
use crate::edit::overlay::select_look::TurnedSet;
use crate::edit::scene::{Item, Scene};

/// The most shapes of a selection whose own frames are painted; past it the frame round them all and the count of them say what is selected.
pub const MAX_MARKED: usize = 1_000;

/// The frame round a set of shapes, and what the handles on it go by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetFrame {
    /// The joint box: the smallest box on the page that holds the shapes' boxes, a connector counting by its two ends, lower left and upper right in inches.
    pub joint: (P, P),
    /// Whether some shape has sizing and rotation handles.
    pub handled: bool,
    /// Whether some shape with handles can turn.
    pub rotates: bool,
    /// Whether some shape has no `LockRotate` and no line's lock against turning.
    pub unlocked: bool,
    /// Whether a stretch would resize some shape.
    pub stretches: bool,
    /// Whether some shape is in a turned or flipped group.
    pub in_turned_group: bool,
}

/// What a scene last read of a selection: the frame round its shapes, and the shapes of it on view.
#[derive(Default)]
pub(in crate::edit::scene) struct Kept {
    /// The shapes, and the frame round them.
    frame: Option<(Vec<u32>, Option<SetFrame>)>,
    /// The shapes, the box of the page on view, and the shapes of them to mark.
    marked: Option<Marked>,
    /// The shapes, and the turned box round them, where a member of a turned or flipped group is among them.
    turned: Option<Turned>,
}

/// The turned box of a selection: of which shapes, and the box.
type Turned = (Vec<u32>, Option<Rc<TurnedSet>>);

/// The shapes of a selection that were marked: of which shapes, for which box of the page on view, and which.
type Marked = (Vec<u32>, (P, P), Vec<u32>);

impl SetFrame {
    /// The frame round `items`: `None` for none, or a box that is not a number.
    pub fn of<'a>(items: impl IntoIterator<Item = &'a Item>) -> Option<SetFrame> {
        let mut found = Gathering::default();
        items.into_iter().for_each(|item| found.take(Some(item)));
        found.done()
    }
}

impl Scene {
    /// The frame round the shapes `ids`, read once for them: what [`Scene::frame_of`] gives.
    pub(in crate::edit) fn kept_frame(&self, ids: &[u32]) -> Option<SetFrame> {
        if let Some((known, frame)) = &self.many.borrow().frame
            && known == ids
        {
            return *frame;
        }
        let frame = self.frame_of(ids);
        self.many.borrow_mut().frame = Some((ids.to_vec(), frame));
        frame
    }

    /// The turned box of the shapes `ids`, made by `read` once for them.
    pub(in crate::edit) fn kept_turned(&self, ids: &[u32], read: impl FnOnce() -> Option<TurnedSet>) -> Option<Rc<TurnedSet>> {
        if let Some((known, set)) = &self.many.borrow().turned
            && known == ids
        {
            return set.clone();
        }
        let set = read().map(Rc::new);
        self.many.borrow_mut().turned = Some((ids.to_vec(), set.clone()));
        set
    }

    /// The shapes of `ids` to mark in the box `view`, read once for them and the box: what [`Scene::marked_in`] gives.
    pub(in crate::edit) fn kept_marked(&self, ids: &[u32], view: (P, P)) -> Vec<u32> {
        if let Some((known, seen, marked)) = &self.many.borrow().marked
            && *seen == view
            && known == ids
        {
            return marked.clone();
        }
        let marked = self.marked_in(ids, view);
        self.many.borrow_mut().marked = Some((ids.to_vec(), view, marked.clone()));
        marked
    }

    /// The frame round the shapes `ids`, as [`SetFrame::of`] has it for their items, **reading only those that can widen it**, and the shapes left while one of the handle flags is
    /// still false: a shape is read where its circle reaches past the box of what was read, the farthest on each side first, and where where it is cannot be told without a read. A shape
    /// that is not one of the page's own is read.
    fn frame_of(&self, ids: &[u32]) -> Option<SetFrame> {
        let mut found = Gathering::default();
        let mut waiting: Vec<(usize, (P, P))> = Vec::with_capacity(ids.len());
        for id in ids {
            match self.index.get(id) {
                Some(&at) => match self.items.tops().get(at).and_then(|top| top.near.outer()) {
                    Some(outer) => waiting.push((at, outer)),
                    None => found.take(self.item_at(at)),
                },
                None => found.take(self.get(*id)),
            }
        }
        let mut read = HashSet::new();
        for side in 0..4 {
            if let Some(&(at, _)) = waiting.iter().max_by(|a, b| reach(side, a.1).total_cmp(&reach(side, b.1))) {
                found.take(self.item_at(at));
                read.insert(at);
            }
            for &(at, outer) in &waiting {
                if found.may_widen(side, outer) {
                    found.take(self.item_at(at));
                    read.insert(at);
                }
            }
        }
        if !found.complete() {
            for &(at, _) in &waiting {
                if !read.insert(at) {
                    continue;
                }
                found.take(self.item_at(at));
                if found.complete() {
                    break;
                }
            }
        }
        found.done()
    }

    /// The shapes of `ids` to mark in the box `view` (lower left and upper right, inches): those that may be in it, being those whose place says so and any whose place cannot be told before it is
    /// read. **None when the view holds more than [`MAX_MARKED`]**: marks on some of them would say that the others are not selected.
    fn marked_in(&self, ids: &[u32], view: (P, P)) -> Vec<u32> {
        let meets = |(lo, hi): (P, P)| lo.0 <= view.1.0 && hi.0 >= view.0.0 && lo.1 <= view.1.1 && hi.1 >= view.0.1;
        let shown = |id: &u32| self.index.get(id).and_then(|&at| self.items.tops().get(at)?.near.outer()).is_none_or(meets);
        let marked: Vec<u32> = ids.iter().copied().filter(shown).take(MAX_MARKED + 1).collect();
        if marked.len() > MAX_MARKED { Vec::new() } else { marked }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/scene/near/many/tests.rs"]
mod tests;
