//! The tip by the pointer that names what the point held is near, while a drag or a dragged master holds it; `tip_word.rs` has the words.

mod tip_word;

use diacraft_engine::snap::{Extension, Target as SnapTarget};
use diacraft_i18n::text;
use egui::{CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

use self::tip_word::{Place, TipWord, handle_at};
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::drags::gesture::{Gesture, Mode, Target};
use crate::edit::drags::snapping::Mark;
use crate::edit::geom::P;
use crate::window::theme::{self, Tokens, size};

/// The room round the words inside the tip.
const PAD: Vec2 = vec2(6.0, 3.0);
/// How far from the pointer the tip stands, across and down.
const AWAY: Vec2 = vec2(14.0, 18.0);
/// How far from the point held the tip keeps, in points.
const CLEAR: f32 = 8.0;
/// How near a glued end is to a mark to stand at the same place, in paper inches.
const SAME_PLACE: f64 = 1.0e-4;

/// What the tip names, and where on the page the point held is, where the snap gives a place.
#[derive(Clone, Copy, Debug)]
struct Held {
    word: TipWord,
    at: Option<P>,
}

impl DiacraftApp {
    /// The words the tip says now: `None` with no drag, with nothing near that has a name, and with Show other ScreenTips off.
    pub(crate) fn snap_tip_words(&self) -> Option<&'static str> {
        let cx = self.ui.page.and_then(|page| self.cx_of(page))?;
        self.held_near(&cx).map(|held| text(held.word.words()))
    }

    /// Paints the tip of the drag in hand by the pointer, over everything else in the drawing area.
    pub(in crate::edit) fn paint_snap_tip(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        if let Some(held) = self.held_near(cx) {
            paint_tip(painter, t, cx, held);
        }
    }

    /// Paints the tip of a dragged master whose ghost is pulled by the marks `marks`, held to a guide if `guide_held`.
    pub(in crate::edit) fn paint_drop_tip(&self, painter: &Painter, t: &Tokens, cx: &Cx, marks: &[Mark], guide_held: bool) {
        if let Some(held) = self.other_tips().then(|| self.held_to_marks(marks, guide_held)).flatten() {
            paint_tip(painter, t, cx, held);
        }
    }

    /// What the drag in hand holds near. A glued end says "Glue" by the place it stands on; anything else says what the marks name.
    fn held_near(&self, cx: &Cx) -> Option<Held> {
        if !self.other_tips() {
            return None;
        }
        let g = self.ui.edit.gesture.as_ref().filter(|g| g.active)?;
        match self.glued_end(cx, g) {
            Some(Target::Shape(_)) => None,
            Some(Target::Point { at, .. }) => Some(self.glued_at(&g.landing.marks, at, Place::ConnectionPoint)),
            Some(Target::Along { id, at }) => Some(self.glued_at(&g.landing.marks, at, self.along_place(id, at))),
            Some(Target::Guides { at, .. }) => Some(Held { word: TipWord::GlueGuide, at: Some(at) }),
            Some(Target::Free(_)) | None => self.held_to_marks(g.landing.marks.get(g.landing.held_from..).unwrap_or_default(), g.landing.guide_held),
        }
    }

    /// Where the end that the drag holds would be glued if the button came up now, as the preview's mark says it (`paint_rubber_line`, `paint_draw`): `None` for a drag with no
    /// end, an end that stays free, and an end that may not join its shape.
    fn glued_end(&self, cx: &Cx, g: &Gesture) -> Option<Target> {
        let end = match g.mode {
            Mode::Draw { .. } => self.draw_end_glue(cx, g),
            Mode::Join { .. } | Mode::Reshape { .. } | Mode::Arrow { .. } | Mode::Tip { .. } => g.landing.end,
            _ => None,
        };
        end.filter(|target| !matches!(target, Target::Free(_))).filter(|_| g.forbidden.refused().is_none())
    }

    /// The tip of an end that would be glued at `at`: by what the snap named there (a vertex, a handle, a guide), else by the place `other` the glue itself is. An outline names no place of
    /// its own: a corner and the middle of a side are on it too.
    fn glued_at(&self, marks: &[Mark], at: P, other: Place) -> Held {
        let same = |p: P| (p.0 - at.0).abs() <= SAME_PLACE && (p.1 - at.1).abs() <= SAME_PLACE;
        let named = marks.iter().filter_map(|mark| self.place_of(mark, false)).filter(|(place, p)| *place != Place::Edge && p.is_some_and(same));
        let place = named.map(|(place, _)| place).next().unwrap_or(other);
        // Every place that has a point glues; only an alignment box, which has none, has no word.
        Held { word: TipWord::of(place, true).unwrap_or(TipWord::GlueGeometry), at: Some(at) }
    }

    /// The place on the line or shape `id` at `at` that a glue to its path stands on: an end of a line, a corner or the middle of a side of a shape, else its outline.
    fn along_place(&self, id: u32, at: P) -> Place {
        let Some(item) = self.ui.edit.scene.as_ref().and_then(|scene| scene.get(id)) else { return Place::Edge };
        let same = |p: P| (p.0 - at.0).abs() <= SAME_PLACE && (p.1 - at.1).abs() <= SAME_PLACE;
        match item.ends {
            Some((begin, end)) if same(begin) || same(end) => Place::Vertex,
            Some(_) => Place::Edge,
            None => match handle_at(&item.corners, at) {
                Place::Handle => Place::Edge,
                found => found,
            },
        }
    }

    /// The first in the tips' order of what the marks `marks` name, where letting go glues only what a moved shape is held to (`guide_held`).
    fn held_to_marks(&self, marks: &[Mark], guide_held: bool) -> Option<Held> {
        let alignment_box = self.snap_settings_now().is_some_and(|s| s.alignment_box);
        let held = marks.iter().filter_map(|mark| {
            let (place, at) = self.place_of(mark, alignment_box)?;
            let word = TipWord::of(place, place == Place::Guide && guide_held)?;
            Some(Held { word, at })
        });
        held.min_by_key(|held| held.word)
    }

    /// The kind of place a mark that the subject was pulled to names, and where; `None` for a kind with no tip. An alignment line has one only with `alignment_box`,
    /// since the dynamic grid lines up by the same boxes.
    fn place_of(&self, mark: &Mark, alignment_box: bool) -> Option<(Place, Option<P>)> {
        match mark {
            Mark::Place { at, target, shape, hit: true, .. } => {
                let place = match target {
                    SnapTarget::ConnectionPoint => Place::ConnectionPoint,
                    SnapTarget::Vertex => Place::Vertex,
                    SnapTarget::Handle => self.handle_of(*shape, *at),
                    SnapTarget::Outline => Place::Edge,
                    SnapTarget::Guide => Place::Guide,
                    _ => return None,
                };
                Some((place, Some(*at)))
            }
            Mark::Line { targets, hit: true, .. } => {
                if targets.contains(&SnapTarget::Guide) {
                    Some((Place::Guide, None))
                } else {
                    (alignment_box && targets.contains(&SnapTarget::Alignment)).then_some((Place::AlignmentBox, None))
                }
            }
            Mark::Extension { kind, points, hit: true, .. } => {
                let place = match kind {
                    Extension::SegmentEnd => Place::SegmentEnd,
                    Extension::SegmentMidpoint => Place::SegmentMiddle,
                    Extension::EllipseCentre => Place::Centre,
                    _ => return None,
                };
                Some((place, points.first().copied()))
            }
            _ => None,
        }
    }

    /// Which handle of the box of shape `shape` the place `at` is.
    fn handle_of(&self, shape: Option<u32>, at: P) -> Place {
        let item = shape.and_then(|id| self.ui.edit.scene.as_ref().and_then(|scene| scene.get(id)));
        item.map_or(Place::Handle, |item| handle_at(&item.corners, at))
    }
}

/// The words of `held` on a plate by the pointer, clear of it and of the point held. egui keeps the text laid out while the words stay the same.
fn paint_tip(painter: &Painter, t: &Tokens, cx: &Cx, held: Held) {
    let Some(pointer) = painter.ctx().input(|i| i.pointer.latest_pos()) else { return };
    let galley = painter.layout_no_wrap(text(held.word.words()).to_owned(), theme::font(size::LABEL), t.text);
    let tip = placed(cx.area, pointer, held.at.map(|at| cx.screen_at(at)), galley.size() + 2.0 * PAD);
    painter.rect(tip, CornerRadius::same(3), t.panel_fill, Stroke::new(1.0, t.separator), StrokeKind::Inside);
    painter.galley(tip.min + PAD, galley, t.text);
}

/// Where a tip `size` large stands: below and right of the pointer, else above it, else left of it, inside `area` and clear of the pointer and of the point held; else
/// below and right of the pointer as far as `area` lets it.
fn placed(area: Rect, pointer: Pos2, held: Option<Pos2>, size: Vec2) -> Rect {
    let (right, left) = (pointer.x + AWAY.x, pointer.x - AWAY.x - size.x);
    let (below, above) = (pointer.y + AWAY.y, pointer.y - AWAY.y - size.y);
    let spots = [pos2(right, below), pos2(right, above), pos2(left, below), pos2(left, above)];
    let clear = |tip: &Rect| area.contains_rect(*tip) && !tip.contains(pointer) && held.is_none_or(|p| !tip.expand(CLEAR).contains(p));
    let found = spots.into_iter().map(|at| Rect::from_min_size(at, size)).find(clear);
    found.unwrap_or_else(|| Rect::from_min_size(pos2(right, below).min(area.max - size).max(area.min), size))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/overlay/snap_tip/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/overlay/snap_tip/kani_proofs.rs"]
mod kani_proofs;
