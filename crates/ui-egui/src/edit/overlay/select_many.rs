//! What a selection of more than [`MAX_MARKED`] shapes is drawn and stretched by: the frame round them all, and the shapes on view whose own frames are painted, both as the scene keeps them
//! (`scene/near/many.rs`).

use std::rc::Rc;

use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::overlay::select_look::{Combined, TurnedSet, group_frames};
use crate::edit::scene::{Item, MAX_MARKED, Scene, SetFrame};

/// What the marks of a selection are painted from.
pub(in crate::edit) struct Marks<'a> {
    /// The shapes whose own frames are painted, the primary first.
    pub items: Vec<&'a Item>,
    /// The groups whose frames show thin, as a member of a turned or flipped group is among `items`.
    pub groups: Vec<&'a Item>,
    /// The frame round all the shapes selected.
    pub frame: Option<SetFrame>,
    /// The turned box round them, where one of them is such a member.
    pub turned: Option<Rc<TurnedSet>>,
    /// How many shapes are selected.
    pub count: usize,
}

impl DiacraftApp {
    /// Whether the selection is of more shapes than have frames of their own painted.
    pub(crate) fn is_large_selection(&self) -> bool {
        self.ui.edit.selection().len() > MAX_MARKED
    }

    /// The frame round the shapes selected on the page of `scene`: `None` for none, or a box that is not a number.
    pub(in crate::edit) fn selection_frame(&self, scene: &Scene) -> Option<SetFrame> {
        if self.is_large_selection() {
            return scene.kept_frame(self.ui.edit.selection());
        }
        SetFrame::of(self.selected_items(scene))
    }

    /// The shapes selected whose own frames are painted on the page as `cx` shows it, the primary first: all of a selection of at most [`MAX_MARKED`] shapes, else those of it on view, when no
    /// more than that are.
    pub(in crate::edit) fn marked_items<'a>(&self, cx: &Cx, scene: &'a Scene) -> Vec<&'a Item> {
        if !self.is_large_selection() {
            return self.selected_items(scene);
        }
        let (a, b) = (cx.page_at(cx.area.min), cx.page_at(cx.area.max));
        let view = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
        scene.kept_marked(self.ui.edit.selection(), view).iter().filter_map(|id| scene.get(*id)).collect()
    }

    /// What the marks of the selection are painted from on the page as `cx` shows it.
    pub(in crate::edit) fn marks_to_paint<'a>(&self, cx: &Cx, scene: &'a Scene) -> Marks<'a> {
        let (items, frame) = (self.marked_items(cx, scene), self.selection_frame(scene));
        let turned = frame.and_then(|frame| self.turned_set(scene, &frame));
        let groups = turned.as_ref().map_or_else(Vec::new, |_| group_frames(scene, &items));
        Marks { items, groups, frame, turned, count: self.ui.edit.selection().len() }
    }

    /// The turned box round the selection, where `frame` says a shape of it is in a turned or flipped group: **read once and kept for a large selection**, as its frame is.
    pub(in crate::edit) fn turned_set(&self, scene: &Scene, frame: &SetFrame) -> Option<Rc<TurnedSet>> {
        if !frame.in_turned_group {
            return None;
        }
        let read = || TurnedSet::of(scene, &self.selected_items(scene));
        if self.is_large_selection() {
            return scene.kept_turned(self.ui.edit.selection(), read);
        }
        read().map(Rc::new)
    }

    /// The one box round the selection on `scene`, with the turned set it is of. `None` for none, a box that is not a number, or a turned group's member whose box cannot be turned.
    pub(in crate::edit) fn combined(&self, cx: &Cx, scene: &Scene) -> Option<(Combined, Option<Rc<TurnedSet>>)> {
        let frame = self.selection_frame(scene)?;
        let turned = self.turned_set(scene, &frame);
        if frame.in_turned_group && turned.is_none() {
            return None;
        }
        Some((Combined::of(&frame, turned.as_deref(), cx)?, turned))
    }
}
