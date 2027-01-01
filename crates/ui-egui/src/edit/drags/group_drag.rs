//! What a drag does with the settings of a group: members that a drag does not move and the group that takes the shapes let go over it,
//! with the mark it wears while a drag is over it.
//!
//! The rules are the engine's (`crates/engine/src/draw/group/group_drop.rs` for the group, the cell `DontMoveChildren` read into the scene): this file asks them and shows the answer.

use diacraft_engine::draw::group_drop::target_at;
use diacraft_i18n::n_;
use egui::{Painter, Pos2, Shape, Stroke};

use super::gesture::{Gesture, Mode};
use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::overlay::paint::clipped_dashes;
use crate::edit::{Cx, HIT_REACH};
use crate::window::theme::Tokens;

/// What the status bar says when a drag that starts on a member of a group that holds its members is let go: once for the press.
const HELD_WORDS: &str = n_!(
    "The members of this group are held where they are, so a drag does not move them. Drag the group, or move the member with the arrow keys or Size & Position."
);
/// The width, dash and gap of the mark a group wears while a drag over it would drop shapes into it, in points.
const DROP_MARK_WIDTH: f32 = 5.0;
const DROP_MARK_DASH: f32 = 1.5;
const DROP_MARK_GAP: f32 = 1.5;

impl DiacraftApp {
    /// Whether the shape `id` is a member of a group that holds its members (`DontMoveChildren`): the nearest group decides, so a group inside it is a member of it, and its own
    /// cell is for its own members.
    pub(in crate::edit) fn is_held_member(&self, id: u32) -> bool {
        let Some((scene, item)) = self.ui.edit.scene.as_ref().and_then(|scene| scene.get(id).map(|item| (scene, item))) else { return false };
        item.parent.map_or_else(|| scene.holds_its_shapes(), |parent| scene.get(parent).is_some_and(|group| group.holds_members))
    }

    /// The member selected alone, when `p` meets it: what the Text tool's press and a double click there open in place of its group.
    pub(in crate::edit) fn selected_member_at(&self, cx: &Cx, p: P) -> Option<u32> {
        let item = self.single().filter(|item| item.parent.is_some())?;
        self.ui.edit.scene.as_ref()?.meets(item, p, cx.reach(HIT_REACH)).then_some(item.id)
    }

    /// Whether the move that a press at `p` starts is held: it starts on one of the shapes selected, and that shape is a member of a group that holds its members. In the simulation view every
    /// press is held but one that selects.
    pub(in crate::edit) fn press_is_held(&self, cx: &Cx, mode: &Mode, p: P) -> bool {
        if self.is_drawing_locked() {
            return !matches!(mode, Mode::Marquee { .. } | Mode::Lasso { .. });
        }
        let (Mode::Move { ids, .. }, Some(scene)) = (mode, self.ui.edit.scene.as_ref()) else { return false };
        let reach = cx.reach(HIT_REACH);
        ids.iter().find(|id| scene.get(**id).is_some_and(|item| scene.meets(item, p, reach))).is_some_and(|id| self.is_held_member(*id))
    }

    /// Says why the drag that has begun moves nothing. → whether the drag is over with that: in the simulation view nothing follows the pointer.
    pub(in crate::edit) fn held_drag_is_over(&mut self) -> bool {
        if self.says_the_drawing_is_locked() {
            self.ui.edit.gesture = None;
            return true;
        }
        self.set_notice(diacraft_i18n::text(HELD_WORDS));
        false
    }

    /// The group the shapes `ids` of the move `gesture` would join if the button came up now: the engine's answer for the pointer's place (`draw::group_drop::target_at`).
    pub(in crate::edit) fn land_group(&self, cx: &Cx, gesture: &Gesture, ids: &[u32], copy: bool) -> Option<u32> {
        // In the window of a group every shape is the group's already.
        let doc = self.session.document().filter(|_| self.group_on_view(cx.page).is_none())?;
        let moving = if copy { ids.to_vec() } else { self.moving_of(ids) };
        target_at(doc, cx.page, &moving, gesture.now)
    }

    /// The group a master dropped with the pointer at `at` would join, for the mark and for the drop.
    pub(crate) fn group_under_drop(&self, page: u32, at: P) -> Option<u32> {
        target_at(self.session.document().filter(|_| self.group_on_view(page).is_none())?, page, &[], at)
    }

    /// The mark of the group that will take the shape: its box in a broad stippled outline of black dashes over a white line, which shows on the page and on the dark
    /// ground, while a drag is over it.
    pub(in crate::edit) fn paint_group_mark(&self, painter: &Painter, t: &Tokens, cx: &Cx, group: Option<u32>) {
        let Some(corners) = group.and_then(|id| self.scene_corners(id)) else { return };
        let mut path: Vec<Pos2> = corners.iter().map(|p| cx.screen_at(*p)).collect();
        if let Some(first) = path.first().copied() {
            path.push(first);
        }
        painter.add(Shape::closed_line(path.clone(), Stroke::new(DROP_MARK_WIDTH, t.group_drop_ground)));
        let stroke = Stroke::new(DROP_MARK_WIDTH, t.group_drop_mark);
        painter.extend(clipped_dashes(painter.clip_rect(), &path, stroke, DROP_MARK_DASH, DROP_MARK_GAP));
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drags/group_drag/seams.rs"]
mod seams;
