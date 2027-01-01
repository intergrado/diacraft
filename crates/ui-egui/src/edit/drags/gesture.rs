//! A drag with the pointer, from the press to the release: selecting, moving, resizing, turning, joining and re-joining.
//!
//! A press decides what the drag is, from what is under the pointer (a handle of the selected shape, a shape, a guide of `guides.rs`, nothing).
//! The drag then only changes what is previewed, and the release sends the one command; Escape in the middle drops the drag and sends nothing.
//! The rules are `docs/commands/shapes.md`, "Handles, selection and the pointer": a turned or flipped shape's handles work in its own frame ([`Basis`]), the
//! rotation handle, the box round several shapes ([`Mode::ResizeSet`] and [`Mode::RotateSet`]) and the second click into a group.
//! Each place of the pointer is worked out once into a [`Landing`] by the engine's snap (`snapping.rs`), which the preview paints and the release sends
//! with `snap`; a move of members of a list also shows where they would join (`list_place.rs`), and a move of lanes where they will land. A move's
//! ghost goes only where its move locks let it, and a sizing handle a size lock leaves nothing to change takes no press (`Item::takes_handle`).

mod along;
mod attach;
mod ends;
mod forbidden;
mod glued_end;
mod guide_drag;
mod handle_cursor;
mod holds;
mod landing;
mod marks;
pub(super) mod phases;
mod release;
mod reshape;
mod set_box;
mod stretched;
mod target;
mod turning;
mod which;

use forbidden::Forbidden;
pub(in crate::edit) use landing::Landing;
pub(in crate::edit) use target::Target;
pub(in crate::edit) use turning::rotation_handle;
use turning::stepped;
pub(in crate::edit) use which::Which;

use std::sync::Arc;

use diacraft_engine::draw::Bow;
use diacraft_engine::draw::move_lock::DragHolds;
use diacraft_engine::snap::{Axis, Extras, Hovered, OwnFrame, Rect, Use, is_square, snaps_in_its_own_axes};
use egui::{Context, CursorIcon, Modifiers, Pos2};
use serde_json::{Value, json};

use super::join_master::JoinMaster;
use super::snapping::{Mark, MoveSubject, sent, view_of};
use crate::app::DiacraftApp;
use crate::edit::connectors::autoconnect::Side;
use crate::edit::drawing::list_place::Dragged;
use crate::edit::geom::{self, Basis, Handle, P};
use crate::edit::handles::bow::bow_cursor_of;
use crate::edit::overlay::select_look::{OnBox, TurnedFrame};
use crate::edit::scene::{GroupsTurn, Item, Kind};
use crate::edit::{Cx, DRAG_START, HANDLE_REACH, HIT_REACH, LEAST_SIZE, POINT_REACH, Tool, inch};
pub(super) use stretched::Stretched;

/// How little a drag may change what it moves for its release to send nothing: **a billionth** (of an inch, or of a degree for a turn), the tolerance the preview and the release are
/// held equal to. A drag that comes back to where it began changes nothing. One that comes to a place a hair from where it began does, since the
/// preview shows that change and draws its marks.
pub(in crate::edit) const NO_CHANGE: f64 = 1.0e-9;

/// How far, in screen points, the rotation handle of a text block is above the top edge of the block. The rotation handle of a shape is the selection look's
/// (`theme::select::ROTATE_CENTRE`).
pub(in crate::edit) const ROTATION_ARM: f32 = 24.0;

/// What the drag does.
#[derive(Clone, Debug)]
pub(in crate::edit) enum Mode {
    /// A rubber band from empty page. `base` is what was selected when it began, kept by Shift or Ctrl.
    Marquee { additive: bool, base: Vec<u32> },
    /// The Lasso Select tool's loop (`region.rs`): the places the pointer went through, in paper inches (the press first), and what was selected when it began, kept by Shift or Ctrl.
    Lasso { base: Vec<u32>, trail: Vec<P> },
    /// The selected shapes follow the pointer, and land where the engine's snap puts their box ([`Landing`]). **`copy`**: the copy key is held in
    /// this frame, so the release leaves the shapes where they are and makes copies the drag's distance away (`shape.duplicate`).
    Move { ids: Vec<u32>, copy: bool },
    /// A handle of the one selected shape, with the shape's frame on the page as it was when the drag began.
    Resize { id: u32, handle: Handle, basis: Basis },
    /// The rotation handle of the one selected shape: the shape turns about `pin`, from the angle it had (`start`, degrees, its own) as the pointer goes
    /// round it from where it was grabbed (`grab`). `groups` is what the groups round it do, which makes a pointer's turn on the page a turn of its own angle.
    Rotate { id: u32, pin: P, grab: P, start: f64, groups: GroupsTurn },
    /// A handle of the combined box of several shapes `ids`: they are stretched as one. `basis` is their joint box laid on the page's own axes as it was when the
    /// drag began (the frame the drag works in), and `margin` how far, in inches, the drawn box and its handles stand off the joint box.
    ResizeSet { ids: Vec<u32>, handle: Handle, basis: Basis, margin: f64, frame: Option<TurnedFrame> },
    /// The rotation handle of the combined box of several shapes `ids`: they turn as one about `pin`, the middle of their joint box, by the angle the pointer goes round it from
    /// where it was grabbed (`grab`).
    RotateSet { ids: Vec<u32>, pin: P, grab: P },
    /// The pin of the one shape selected `id`, dragged (`pin.rs`): `basis` is the shape's frame on the page as it was, and `from` where the pin was.
    Pin { id: u32, basis: Basis, from: P },
    /// The pin of several shapes, dragged: `joint` is their joint box and `from` where the pin was. It is the centre of their next turns and no cell holds it.
    PinSet { joint: (P, P), turned: Option<Basis>, from: P },
    /// A new connector from `from`, of the connector master selected as the drag began, if one was (`join_master.rs`).
    Join { from: Target, master: Option<Arc<JoinMaster>> },
    /// A press on the AutoConnect arrow `side` of shape `from` (`autoconnect.rs`): a click joins its nearest neighbour or makes a copy, a drag onto a shape joins that shape (`anchor`
    /// is the middle of the shape's side, where the drag's line begins).
    Arrow { from: u32, side: Side, anchor: P },
    /// An end of the selected connector.
    Reshape { id: u32, end: Which },
    /// A side handle of the selected shape with two ends, `side` of its frame `basis` as the drag began (`thickness.rs`): the release sends its height.
    Thickness { id: u32, side: Handle, basis: Basis },
    /// The handle on the bow of the selected drawn arc (`bow.rs`), `normal` square to its chord: the release bends the segment.
    Bow { id: u32, bow: Bow, normal: P },
    /// The yellow handle at the end of the leader of the selected callout `id` (`callout.rs`): the release ties the callout to the shape it is on, or leaves its end where it is let go.
    Tip { id: u32 },
    /// The control handle of row `index` (its place in the `Control` section, from 0) of the selected shape `id` (`controls.rs`): the release sends `shape.move_control`.
    Control { id: u32, index: usize },
    /// The handle at the middle of leg `leg` of the selected connector `id` (`legs.rs`): the leg moves across, from the line it lies on (`line`, paper inches: its height for a
    /// level leg, its place along x for an upright one) by as far as the pointer goes.
    Leg { id: u32, leg: usize, level: bool, line: f64 },
    /// The Text tool's press: on a shape (`on`), a click types into it; on bare page, a click makes a box where it is and a drag makes one of the
    /// size dragged. The release opens the text box and sends nothing (`text.box` goes with the text).
    TextBox { on: Option<u32> },
    /// The body of the text block of shape `id` follows the pointer; `centre` is the middle of the block when the drag began.
    BlockMove { id: u32, centre: P },
    /// A handle of the text block of shape `id`, with the block's frame on the page as it was when the drag began.
    BlockResize { id: u32, handle: Handle, basis: Basis },
    /// The rotation handle of the text block of shape `id`: the block turns about `pin`, from the direction the text ran in (`start`, degrees).
    BlockRotate { id: u32, pin: P, grab: P, start: f64 },
    /// A guide dragged along its axis from where it was (`at`, paper inches); `held` are the shapes glued to it, which follow it. `with` are the other guides selected, which move
    /// by the same offset (a line across its own direction only); none for a lone guide.
    Guide { id: u32, axis: Axis, at: f64, held: Vec<u32>, with: Vec<u32> },
    /// The selected guide point dragged by its cross from where it was (`at`, paper inches); `held` and `with` as a guide's. A click that does not drag lets it go.
    GuidePoint { id: u32, at: P, held: Vec<u32>, with: Vec<u32> },
    /// A guide that runs at `angle` (radians), neither level nor upright, dragged by its line: the release puts its pin, which was at `pin`, where it is let go. `held` and `with` as a guide's.
    SlantedGuide { id: u32, pin: P, angle: f64, held: Vec<u32>, with: Vec<u32> },
    /// A drawing tool's press (`draw.rs`): the points the pointer has gone through (the press and the pointer for the tools that read the two ends of a drag), and the path it goes
    /// on from, if the press was on one of its end vertices. The release sends `shape.draw`.
    Draw { tool: diacraft_engine::draw::pen::Tool, stroke: Vec<P>, onto: Option<crate::edit::drawing::draw::Onto> },
    /// A press on the marks the Pencil shows on the shape selected (`points.rs`): a vertex, the middle of a segment, an eccentricity handle, or the outline under Ctrl.
    Points(crate::edit::drawing::points::PointsMode),
}

/// What a drag's landing was worked out for: the pointer's place, Shift, Alt, the document's revision, the zoom (which sets how far a target pulls), the display
/// scaling (which, with zoom, sets the grid pitch), the view (which a size match looks in) and how many answers the page's reader has given (a page
/// that has just been made ready lands the drag again).
#[derive(Clone, Copy, Debug, PartialEq)]
struct LandKey {
    now: P,
    shift: bool,
    alt: bool,
    revision: u64,
    scale: f64,
    scaling: f64,
    view: [f64; 4],
    reads: u64,
}

/// A turn by the rotation handle, as the drag has it now: what is sent and what the preview shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct Turning {
    /// The angle the pointer gives, in degrees, and how far it is from the pin, in inches: the numbers `shape.rotate` is sent, as it is sent them.
    pub raw: f64,
    pub radius: f64,
    /// The angle the shape comes to, in degrees kept from just over -180 up to 180: the engine's `snap_turn`, or the step alone when none is asked.
    pub to: f64,
}

/// A press and what has become of it.
#[derive(Clone, Debug)]
pub(in crate::edit) struct Gesture {
    pub mode: Mode,
    /// Where the press was, on the screen and on the page.
    pub start: Pos2,
    pub origin: P,
    /// Where the pointer is now.
    pub now: P,
    /// The pointer has gone far enough for the press to be a drag.
    pub active: bool,
    /// What a connector end would be glued to, for `Join` and `Reshape`.
    pub target: Target,
    /// Whether the end may join the shape under it, asked as it is dragged (`forbidden.rs`).
    pub forbidden: Forbidden,
    pub shift: bool,
    pub alt: bool,
    /// What the button coming up with no drag does to the selection (the press itself has not).
    pub on_click: OnClick,
    /// Where the drag lands, once it is one.
    pub landing: Landing,
    /// A move: what it snaps, read once for the drag (the shapes' box and their connection points), not at each move of the pointer.
    pub subject: Option<MoveSubject>,
    /// A move: what the insertion bars ask about, read once for the drag (`list_place.rs`).
    pub listed: Option<Dragged>,
    /// A move: where the move locks let each shape go, read once for the drag and again only when the drawing or the copy key changes (the engine's `drag_holds`): what it was read at and it.
    holds: Option<((u64, u64, bool), Arc<DragHolds>)>,
    /// A move of one shape: whether it is a BPMN event, which an activity's outline takes, and the drawing it was read at (`gesture/attach.rs`).
    event: Option<((u64, u64), bool)>,
    /// A move that starts on a member of a group that holds its members (`DontMoveChildren`): it moves nothing and says why once.
    pub held: bool,
}

/// What a press that turns out to be a click does to the selection, when the press itself left it alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit) enum OnClick {
    Nothing,
    /// **The press itself starts the move with the group** (so a drag does not pull a member out of it), and the selection goes to this member when
    /// the button comes up with no drag.
    Select(u32),
    /// A press with Ctrl held on a shape is the start of a copy-drag, so the shape is added to the selection, or dropped from it, only
    /// when the button comes up with no drag: Ctrl-click keeps its meaning.
    Toggle(u32),
    /// A Shift-click on a shape with Area Select or Lasso Select: the shape joins the selection, or leaves it, and no link is followed.
    Shift(u32),
    /// A second click on a group selected alone with `SelectMode` 0 (group only): the release clears the selection, while a drag of the same press moves the group.
    Clear,
}

/// What a press on a group does about its members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit) enum Enter {
    /// Not into a group.
    No,
    /// Select this member at once: a second click inside a member's own group, or the first click on a group whose members come first.
    Now(u32),
    /// The group is selected: move it with the press, and select this member only if the button comes up without a drag.
    OnClick(u32),
}

impl Gesture {
    /// The cursor to show while the drag is on.
    pub fn cursor(&self) -> CursorIcon {
        match &self.mode {
            Mode::Move { copy: true, .. } => CursorIcon::Copy,
            Mode::Move { .. } => CursorIcon::Move,
            Mode::Resize { handle, basis, .. } | Mode::Thickness { side: handle, basis, .. } => resize_cursor(basis, *handle),
            Mode::Bow { normal, .. } => bow_cursor_of(*normal),
            Mode::Rotate { .. } | Mode::RotateSet { .. } | Mode::Pin { .. } | Mode::PinSet { .. } => CursorIcon::Grabbing,
            Mode::ResizeSet { handle, basis, frame, .. } => frame.map_or_else(|| page_cursor(*handle), |_| resize_cursor(basis, *handle)),
            Mode::Marquee { .. } | Mode::Lasso { .. } => CursorIcon::Crosshair,
            Mode::Join { .. }
            | Mode::Reshape { .. }
            | Mode::TextBox { .. }
            | Mode::Arrow { .. }
            | Mode::Draw { .. }
            | Mode::Tip { .. }
            | Mode::Control { .. } => CursorIcon::Crosshair,
            Mode::Points(_) => CursorIcon::PointingHand,
            Mode::Leg { level: true, .. } => CursorIcon::ResizeVertical,
            Mode::Leg { level: false, .. } => CursorIcon::ResizeHorizontal,
            Mode::BlockMove { .. } => CursorIcon::Move,
            Mode::BlockResize { handle, basis, .. } => resize_cursor(basis, *handle),
            Mode::BlockRotate { .. } => CursorIcon::Grabbing,
            Mode::Guide { axis: Axis::X, .. } => CursorIcon::ResizeHorizontal,
            Mode::Guide { axis: Axis::Y, .. } => CursorIcon::ResizeVertical,
            Mode::GuidePoint { .. } | Mode::SlantedGuide { .. } => CursorIcon::Move,
        }
    }

    /// For a move: the distance the pointer has gone, rounded as it is sent (no hold), and with Shift the page axis the move keeps to: the one the **whole drag** has gone
    /// farther along, a tie going to x (`lock`). The axis may change during one drag, and the release takes the axis of the last move.
    pub(crate) fn raw_move(&self) -> (P, Option<Axis>) {
        let (dx, dy) = (self.now.0 - self.origin.0, self.now.1 - self.origin.1);
        let lock = self.shift.then(|| if dx.abs() >= dy.abs() { Axis::X } else { Axis::Y });
        ((sent(dx), sent(dy)), lock)
    }

    /// For a move: the distance the pointer has gone, held to the axis Shift keeps to (the axis it holds still is given), rounded as it is sent. What goes where no snap does:
    /// the engine holds a move sent with `lock` the same way (`shape.move`).
    pub(crate) fn raw_delta(&self) -> (P, Option<Axis>) {
        let (raw, lock) = self.raw_move();
        match lock {
            Some(Axis::X) => ((raw.0, 0.0), Some(Axis::Y)),
            Some(Axis::Y) => ((0.0, raw.1), Some(Axis::X)),
            None => (raw, None),
        }
    }

    /// For a move: by how much the shapes go, where the drag lands.
    pub(crate) fn move_delta(&self) -> P {
        if self.landing.worked_out() { self.landing.delta } else { self.raw_delta().0 }
    }

    /// For a move: the shapes a move lock holds, each with how far it goes when the shapes go `delta` (the ghost of each, `DragPreview::locked`).
    pub(crate) fn locked_moves(&self, delta: P) -> Vec<(u32, P)> {
        if !matches!(self.mode, Mode::Move { .. }) {
            return Vec::new();
        }
        self.holds.as_ref().map_or_else(Vec::new, |(_, holds)| holds.locked(delta))
    }

    /// For a move: how far the shape `id` goes when the shapes go `delta`: no further on an axis its move locks hold.
    pub fn gone(&self, id: u32, delta: P) -> P {
        self.holds.as_ref().map_or(delta, |(_, holds)| holds.gone(id, delta))
    }

    /// For a resize: the box the handle's drag makes before any snap, in the shape's own frame (lower left, upper right); with `keep` in proportion to the box now. The old
    /// box is (0, 0) to the size.
    pub(crate) fn raw_frame_keeping(&self, handle: Handle, basis: Basis, keep: bool) -> (P, P) {
        let (lo, hi) = basis.local_box();
        if keep {
            geom::resized_in_proportion(lo, hi, handle, basis.to_local(self.now), LEAST_SIZE)
        } else {
            geom::resized(lo, hi, handle, basis.to_local(self.now), false, LEAST_SIZE)
        }
    }

    /// For a resize: the box the shape lands in, in its own frame. A drag whose landing is not worked out yet is the box the handle makes, in proportion where it is kept
    /// (a corner always, a side with Shift). The text block's resize makes its own box (`geom::resized`, Shift keeping the proportions at a corner).
    pub fn new_frame(&self, handle: Handle, basis: Basis) -> (P, P) {
        self.landing
            .frame
            .filter(|_| self.landing.worked_out())
            .unwrap_or_else(|| self.raw_frame_keeping(handle, basis, handle.is_corner() || self.shift))
    }
}

impl DiacraftApp {
    /// What a connector end let go at `p` is near: the connection point within reach, else the shape under it, else nothing (`target_at` without the Glue switches). A shape
    /// named in `except` is never the answer (the callout whose end is dragged), and nor is one whose layers allow no glue: the end is free there.
    pub(in crate::edit) fn target_near(&self, cx: &Cx, p: P, except: Option<u32>) -> Target {
        self.target_near_with(cx, p, except, false, true, POINT_REACH)
    }

    /// What a drag from an AutoConnect arrow of shape `from` joins at `p` ([`DiacraftApp::joining_target`]).
    fn target_joining(&self, cx: &Cx, p: P, from: u32, alt: bool) -> Target {
        self.joining_target(cx, p, from, alt)
    }

    /// [`DiacraftApp::target_near`], and with `along` the connectors and lines are targets too: their connection points within reach as any shape's, else **their path within reach**
    /// (`HIT_REACH`, the reach that hits a line) as a place on it (`Target::Along`). The connector named in `except` is never one. With `places` false a line is not taken at a place: it
    /// is a shape like any other (`Target::Shape`). **A drawn line (1-D) is a target without `along` too**, as it was before it was one-dimensional.
    /// A connection point is taken within `points` screen points of `p` (`POINT_REACH` for a connector's end).
    pub(in crate::edit) fn target_near_with(&self, cx: &Cx, p: P, except: Option<u32>, along: bool, places: bool, points: f32) -> Target {
        let (Some(scene), Some(doc)) = (&self.ui.edit.scene, self.session.document()) else { return Target::Free(p) };
        let reach = cx.reach(points);
        let mut best: Option<(f64, Target)> = None;
        // Asked of a connector near the pointer only, so that a page of connectors costs no walk of the page for each.
        let near = |i: &Item| {
            let (lo, hi) = i.bounds;
            let within = reach.max(cx.reach(HIT_REACH));
            p.0 >= lo.0 - within && p.0 <= hi.0 + within && p.1 >= lo.1 - within && p.1 <= hi.1 + within
        };
        let drawn_line = |i: &Item| near(i) && diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, i.id);
        let takes = |i: &&Item| Some(i.id) != except && !scene.standing(i.id).no_glue && (along || i.kind != Kind::Connector || drawn_line(i));
        // The connection points of a group's members are targets too when every group above them reads `IsSnapTarget` 1; the members of a group that reads 0 are not,
        // and an end let go there is glued to the group.
        for item in scene.targets_near(p, reach).filter(takes) {
            let (lo, hi) = item.bounds;
            if p.0 < lo.0 - reach || p.0 > hi.0 + reach || p.1 < lo.1 - reach || p.1 > hi.1 + reach {
                continue;
            }
            if !scene.is_snap_target(item) {
                continue;
            }
            if let Some(point) = scene.nearest_point(doc, item.id, p, reach) {
                let d = geom::distance(point.at, p);
                if best.is_none_or(|(least, _)| d < least) {
                    best = Some((d, Target::Point { id: item.id, index: point.index, at: point.at }));
                }
            }
        }
        if let Some((_, target)) = best {
            return target;
        }
        let under = scene.covering_where(p, cx.reach(HIT_REACH), |i| takes(&i));
        match under {
            // The glue of an end to a connector, or to a line the Line tool drew, is not to the whole of it: a place on its path, which the engine makes a connection point of.
            Some(item) if places && item.takes_places() => {
                scene.nearest_on_path(item, p, cx.reach(HIT_REACH)).map_or(Target::Free(p), |at| Target::Along { id: item.id, at })
            }
            Some(item) => Target::Shape(item.id),
            None => Target::Free(p),
        }
    }

    /// Whether a Ctrl press at `at` with the Pointer Tool is the drawing's: one [`Self::begin_gesture`] takes for anything but a marquee, which is what a press on the
    /// empty page starts. A text box being typed in, the Format Painter, AutoConnect's flyout and arrows, a mark of the one shape selected, the handles round several
    /// shapes and a shape under the pointer each keep the press, so a Ctrl press on a shape copies it wherever the shape lies, across the page's edge too. With Ctrl
    /// held a guide and a guide point take no press. The page's edge takes the rest (`canvas/page_resize.rs`). The scene is made fresh for the page first, as a
    /// press makes it: nothing may be selected, and the last scene made may be of another page or an older drawing.
    pub(crate) fn drawing_owns_press(&mut self, cx: &Cx, at: Pos2) -> bool {
        if self.ui.edit.text.is_some() || self.ui.edit.painter.is_some() || self.auto_in_flyout(at) {
            return true;
        }
        if !self.ensure_scene(cx.page) {
            return false;
        }
        let p = cx.page_at(at);
        self.press_on_arrow(cx, at).is_some()
            || self.single().is_some_and(|item| self.press_on_marks(cx, item, p).is_some())
            || !matches!(self.press_combined(cx, p), OnBox::Off)
            || self.ui.edit.scene.as_ref().is_some_and(|scene| scene.hit(p, cx.reach(HIT_REACH)).is_some())
    }

    /// A press on the drawing area: it starts the drag that fits what is under the pointer.
    pub(in crate::edit) fn begin_gesture(&mut self, cx: &Cx, at: Pos2, mods: Modifiers) {
        let p = cx.page_at(at);
        // A press on AutoConnect's flyout is the flyout's (its tiles take the click), and starts no gesture.
        if self.ui.edit.tool == Tool::Pointer && self.auto_in_flyout(at) {
            return;
        }
        // The Format Painter takes the press: it paints the shape under it, and starts no gesture (`painter.rs`).
        if self.ui.edit.painter.is_some() {
            self.paint_press(cx, p);
            return;
        }
        let additive = mods.shift || mods.command || mods.ctrl;
        // The copy key (Ctrl, or Command on a Mac) starts a copy-drag and is read again on every frame of it, so its state at the release decides.
        let copying = phases::copying(mods);
        let pressed = match self.ui.edit.tool {
            Tool::Connector => Some((self.press_with_connector(cx, p), OnClick::Nothing)),
            Tool::Text | Tool::VerticalText => Some((self.press_with_text(cx, p), OnClick::Nothing)),
            Tool::TextBlock => self.press_with_block(cx, p),
            Tool::Draw(tool) => self.press_drawing(cx, p, tool, mods),
            Tool::AreaSelect => self.press_with_select(cx, additive, copying, false, p),
            Tool::Lasso => self.press_with_select(cx, additive, copying, true, p),
            // An AutoConnect arrow that is showing takes the press before the shape and its handles do (its hit area is clear of the handles).
            Tool::Pointer => match self.press_on_arrow(cx, at) {
                Some(mode) => Some((mode, OnClick::Nothing)),
                None => self.press_with_pointer(cx, p, additive, copying),
            },
        };
        if let Some((mode, on_click)) = pressed {
            let target = match &mode {
                Mode::Join { from, .. } => *from,
                _ => Target::Free(p),
            };
            let held = self.press_is_held(cx, &mode, p);
            self.ui.edit.extend.press();
            self.ui.edit.gesture = Some(Gesture {
                mode,
                start: at,
                origin: p,
                now: p,
                active: false,
                target,
                forbidden: Forbidden::on(cx.page),
                shift: mods.shift,
                alt: mods.alt,
                on_click,
                landing: Landing::default(),
                subject: None,
                listed: None,
                holds: None,
                event: None,
                held,
            });
        }
    }

    /// A press on an AutoConnect arrow that shows: the drag it starts.
    fn press_on_arrow(&self, cx: &Cx, at: Pos2) -> Option<Mode> {
        let (from, side) = self.auto_arrow_at(cx, at)?;
        Some(Mode::Arrow { from, side, anchor: self.auto_anchor(from, side)? })
    }

    /// The Text tool's press: the shape under the pointer, if there is one, and **the member selected when the pointer is on it**, as a double click opens a member's
    /// text: so the Text tool on an org chart position's selected `name` member meets its lock (`LockTextEdit`) and not the group's words.
    fn press_with_text(&self, cx: &Cx, p: P) -> Mode {
        let reach = cx.reach(HIT_REACH);
        let member = self.selected_member_at(cx, p);
        Mode::TextBox { on: member.or_else(|| self.ui.edit.scene.as_ref().and_then(|s| s.hit(p, reach)).map(|item| item.id)) }
    }

    /// The Pointer Tool's press, and the member it would select if it is only a click. `None`: the press changed the selection and starts no drag
    /// (Shift or Ctrl on a selected shape).
    pub(in crate::edit) fn press_with_pointer(&mut self, cx: &Cx, p: P, additive: bool, copying: bool) -> Option<(Mode, OnClick)> {
        if let Some(pressed) = self.press_around_selection(cx, p, additive) {
            return pressed;
        }
        let tolerance = cx.reach(HIT_REACH);
        let entering = if additive { Enter::No } else { self.member_under(p, tolerance) };
        let top = self.ui.edit.scene.as_ref().and_then(|s| s.hit(p, tolerance)).map(|item| item.id);
        // The shape the press is on: the member to select at once, or the group that is selected and moves (a member is chosen only by a click),
        // or what is under the pointer.
        let (pressed_on, on_click) = match entering {
            Enter::Now(member) => (Some(member), OnClick::Nothing),
            Enter::OnClick(member) => (self.single().map(|item| item.id), OnClick::Select(member)),
            Enter::No => (top, OnClick::Nothing),
        };
        let hit = pressed_on.and_then(|id| self.ui.edit.scene.as_ref().and_then(|s| s.get(id))).map(|item| item.id);
        match hit {
            Some(id) => {
                let selected = self.ui.edit.selection.contains(&id);
                self.guides_at_a_press(selected);
                if copying {
                    // Ctrl on a shape: a drag copies what is selected (or this shape, when it is not), a click toggles it in the selection.
                    let ids = if selected { self.ui.edit.selection.clone() } else { vec![id] };
                    return Some((Mode::Move { ids, copy: true }, OnClick::Toggle(id)));
                }
                if additive && selected {
                    self.ui.edit.selection.retain(|s| *s != id);
                    return None;
                }
                if additive {
                    self.ui.edit.selection.push(id);
                } else if !selected {
                    self.ui.edit.selection = vec![id];
                }
                self.ui.edit.selection_page = Some(cx.page);
                // A table is set to group only too, and a second click on it chooses the cell under it.
                let group_only = |item: &Item| item.kind == Kind::Group && item.select_mode == 0 && !self.is_table(cx.page, item.id);
                let on_click = if selected && self.single().is_some_and(group_only) { OnClick::Clear } else { on_click };
                Some((Mode::Move { ids: self.ui.edit.selection.clone(), copy: false }, on_click))
            }
            None => {
                // A guide under the pointer, where no shape is: it is selected, and a drag moves it.
                if !additive && let Some(mode) = self.press_on_guide(cx, p) {
                    return Some((mode, OnClick::Nothing));
                }
                self.ui.edit.guides.clear();
                let base = if additive { self.ui.edit.selection.clone() } else { Vec::new() };
                if !additive {
                    self.ui.edit.selection.clear();
                }
                Some((Mode::Marquee { additive, base }, OnClick::Nothing))
            }
        }
    }

    /// What a press at `p` does about the members of the group under it ("first click
    /// takes the group and second click the member, with Behavior able to set group only, group first or members first").
    ///
    /// * **A second click**: the one shape selected is the group under the pointer, or a member of it, and the pointer is on a member of that group,
    ///   one level down. For a selected **group** the press starts the move of the group and the member is chosen by the click ([`Enter::OnClick`]);
    ///   for a selected **member** the sibling is selected at once, as the person is working inside the group.
    /// * **Members first** (`SelectMode` 2): the first click on such a group selects the member under the pointer, and goes down through the groups
    ///   in it that are of the same mode. A second click on the member that is selected selects its group, and a click on the group's own words or on its own paths, where no
    ///   member is, selects the group at once.
    /// * **Group only** (`SelectMode` 0, here or in any group above): the scene has no members, so there is nothing to enter.
    pub(in crate::edit) fn member_under(&self, p: P, tolerance: f64) -> Enter {
        let Some(scene) = self.ui.edit.scene.as_ref() else { return Enter::No };
        let Some(top) = scene.hit(p, tolerance).filter(|top| top.kind == Kind::Group) else { return Enter::No };
        if let Some(selected) = self.single() {
            let group = if selected.kind == Kind::Group { Some(selected.id) } else { selected.parent };
            if let Some(group) = group.filter(|group| scene.root_of(*group) == Some(top.id)) {
                let members_first = scene.get(group).is_some_and(|g| g.select_mode == 2);
                return match scene.hit_child(group, p, tolerance) {
                    Some(member) if selected.kind == Kind::Group => Enter::OnClick(member.id),
                    // Members first: a second click on the member that is selected picks its group; the press still starts the member's move.
                    Some(member) if members_first && member.id == selected.id => Enter::OnClick(group),
                    Some(member) => Enter::Now(member.id),
                    None => Enter::No,
                };
            }
        }
        // Members first.
        let (mut found, mut at) = (None, top);
        for _ in 0..=crate::edit::scene::MAX_GROUP_DEPTH {
            if at.select_mode != 2 {
                break;
            }
            match scene.hit_child(at.id, p, tolerance) {
                Some(member) => {
                    found = Some(member.id);
                    at = member;
                }
                None => break,
            }
        }
        found.map_or(Enter::No, Enter::Now)
    }

    /// What a right click at `p` is on (ours; `SelectMode`): the shape whose menu it opens, which is selected if it is not.
    ///
    /// * **A shape selected under the pointer keeps the selection**, and the menu is the deepest such shape's: the member a second click selected, or the group selected
    ///   (a right click never goes into a group, as a second left click does), or a top-level shape of several selected.
    /// * Otherwise **what a left click would select**: a sibling of the member selected, the member under the pointer in a group of members first ([`Self::member_under`]),
    ///   or the top-level shape under the pointer (a group of group first or group only is the group).
    ///
    /// `None` where no shape is under the pointer: the page's menu.
    pub(in crate::edit) fn context_pick(&self, p: P, tolerance: f64) -> Option<u32> {
        let scene = self.ui.edit.scene.as_ref()?;
        let top = scene.hit(p, tolerance)?;
        let under = |item: &&Item| item.id == top.id || (scene.root_of(item.id) == Some(top.id) && scene.meets(item, p, tolerance));
        let selected: Vec<&Item> = self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).filter(under).collect();
        // The deepest: a member before the group it is in. The chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
        let depth = |item: &Item| {
            let mut at = item.parent;
            let mut n = 0_usize;
            while let Some(parent) = at
                && n <= crate::edit::scene::MAX_GROUP_DEPTH
            {
                n = n.saturating_add(1);
                at = scene.get(parent).and_then(|item| item.parent);
            }
            n
        };
        if let Some(kept) = selected.iter().max_by_key(|item| depth(item)) {
            return Some(kept.id);
        }
        match self.member_under(p, tolerance) {
            Enter::Now(member) => Some(member),
            Enter::No | Enter::OnClick(_) => Some(top.id),
        }
    }

    /// The pointer moved with the button down.
    pub(in crate::edit) fn update_gesture(&mut self, cx: &Cx, at: Pos2, mods: Modifiers) {
        let now = cx.page_at(at);
        let target = match self.ui.edit.gesture.as_ref().map(|g| &g.mode) {
            // The end of a connector let go on another connector or a line glues to a place on it: the one being dragged is never its own target.
            Some(Mode::Join { .. }) => Some(self.target_ending(cx, now, None)),
            Some(Mode::Reshape { id, .. }) => Some(self.target_ending(cx, now, Some(*id))),
            // A drag from an arrow joins what it is let go on, whatever the Glue switch says: it is a command of its own, with the Connector tool's rule under Alt and no Raised Bed or pipe fitting.
            Some(Mode::Arrow { from, .. }) => Some(self.target_joining(cx, now, *from, mods.alt)),
            // The end of a callout's leader is dropped on the shape it is let go on, the callout itself never.
            Some(Mode::Tip { id }) => Some(self.target_near(cx, now, Some(*id))),
            _ => None,
        };
        let Some(gesture) = self.ui.edit.gesture.as_mut() else { return };
        gesture.now = now;
        gesture.shift = mods.shift;
        gesture.alt = mods.alt;
        gesture.set_copy_key(mods);
        let mut says_held = false;
        if !gesture.active && (at - gesture.start).length() >= DRAG_START {
            gesture.active = true;
            says_held = gesture.held;
        }
        if let Some(target) = target {
            gesture.target = target;
        }
        // A drag of a member that its group holds moves nothing, and the status bar says why, once.
        if says_held && self.held_drag_is_over() {
            return;
        }
        self.lasso_follow(cx, now);
        self.draw_follow(cx, now);
        self.extend_follow(cx, now, mods.alt);
        self.land(cx);
        self.ask_forbidden();
    }

    /// Works out where the drag lands, if the pointer, the keys or the document changed since it last was.
    fn land(&mut self, cx: &Cx) {
        let Some(mut gesture) = self.ui.edit.gesture.take() else { return };
        let key = LandKey {
            now: gesture.now,
            shift: gesture.shift,
            alt: gesture.alt,
            revision: self.session.revision(),
            scale: cx.view.scale(),
            scaling: self.scaling(),
            view: view_of(cx),
            reads: self.ui.edit.reads_done,
        };
        if gesture.active && gesture.landing.key != Some(key) {
            gesture.landing = self.landing_of(cx, &mut gesture);
            gesture.landing.key = Some(key);
        }
        self.ui.edit.gesture = Some(gesture);
    }

    /// The shapes of `ids` that a move moves: not a connector with both ends glued, which stays with its shapes.
    pub(in crate::edit) fn moving_of(&self, ids: &[u32]) -> Vec<u32> {
        match &self.ui.edit.scene {
            Some(scene) => ids.iter().copied().filter(|id| scene.get(*id).is_some_and(Item::moves_by_itself)).collect(),
            None => Vec::new(),
        }
    }

    /// Where the drag `g` lands (`snapping.rs`).
    fn landing_of(&mut self, cx: &Cx, g: &mut Gesture) -> Landing {
        let mut out = Landing { snap: !g.alt, ..Landing::default() };
        if let Mode::Move { ids, copy } = &g.mode {
            // A move of a held member lands nowhere: the shape stays where it is.
            if g.held {
                return out;
            }
            let (ids, copy) = (ids.clone(), *copy);
            self.land_move(cx, g, &ids, copy, &mut out);
            self.land_holds(cx.page, g, &ids, copy, &mut out);
            self.land_places(cx, g, &ids, copy, &mut out);
            out.group = self.land_group(cx, g, &ids, copy);
            self.land_attach(cx, g, &ids, copy, &mut out);
            return out;
        }
        let g: &Gesture = g;
        match &g.mode {
            Mode::Move { .. } => {}
            Mode::Resize { id, handle, basis } => self.land_resize(cx, g, (Stretched::Shape(*id), *handle, *basis), &mut out),
            Mode::Rotate { id, pin, grab, start, .. } => self.land_rotate(cx, g, *id, (*pin, *grab, *start), &mut out),
            Mode::ResizeSet { ids, handle, basis, margin, frame } => {
                self.land_resize(cx, g, (Stretched::of_set(ids, *margin, *frame), *handle, *basis), &mut out)
            }
            Mode::RotateSet { pin, grab, .. } => Self::land_rotate_set(cx, g, (*pin, *grab), &mut out),
            Mode::Pin { .. } | Mode::PinSet { .. } => self.land_pin(cx, g, &mut out),
            Mode::Join { from, .. } => {
                let mut snap = out.snap;
                out.start = Some(self.land_end(cx, *from, &[], g.alt, &mut Vec::new(), &mut snap));
                let mut marks = Vec::new();
                out.end = Some(self.land_end(cx, g.target, &[], g.alt, &mut marks, &mut snap));
                (out.marks, out.snap) = (marks, snap);
            }
            // The end is where the pointer is, joined to what is under it: the command takes no `snap`.
            Mode::Arrow { .. } | Mode::Tip { .. } => {
                out.end = Some(g.target);
                out.snap = false;
            }
            Mode::Reshape { id, end } => self.land_reshape(cx, g, (*id, *end), &mut out),
            Mode::Leg { id, leg, level, line } => self.land_leg(cx, g, (*id, *leg, *level, *line), &mut out),
            Mode::Control { .. } | Mode::Thickness { .. } | Mode::Bow { .. } => self.land_handle(cx, g, &mut out),
            Mode::Points(mode) => self.land_points(cx, g, *mode, &mut out),
            // The box is dragged out from where the press landed (a place), and its moved sides snap as a resize's do, to the size of a shape in the view too.
            Mode::TextBox { on: None } => {
                let first = self.land_place(cx, g.origin, g.alt, &[], &mut Vec::new());
                let now = (sent(g.now.0), sent(g.now.1));
                let landed = if g.alt { None } else { self.text_box_snap(cx.page, first, now, cx.view.scale(), view_of(cx)) };
                let (second, marks) = landed.unwrap_or((g.now, Vec::new()));
                out.corners = Some((first, second));
                out.marks = marks;
            }
            Mode::Guide { .. } | Mode::GuidePoint { .. } | Mode::SlantedGuide { .. } => self.land_guide(cx, g, &mut out),
            // The two ends of a drag with a drawing tool: the places they land and the connection points they come to (`draw.rs`).
            Mode::Draw { tool, stroke, onto } => self.land_draw(cx, g, (*tool, stroke.as_slice(), *onto), &mut out),
            // The text block's commands take no `snap`: its middle (a move) or the handle (a resize) is snapped as a place, its own shape no target, and
            // the result is sent.
            Mode::BlockMove { id, centre } => {
                let ((dx, dy), held) = g.raw_delta();
                let mut marks = Vec::new();
                let landed = self.land_place(cx, (centre.0 + dx, centre.1 + dy), g.alt, &[*id], &mut marks);
                // An axis Shift holds still stays still.
                out.delta = (
                    if held == Some(Axis::X) { 0.0 } else { sent(landed.0 - centre.0) },
                    if held == Some(Axis::Y) { 0.0 } else { sent(landed.1 - centre.1) },
                );
                out.marks = marks;
                out.snap = false;
            }
            Mode::BlockResize { id, handle, basis } => {
                let mut marks = Vec::new();
                let to = self.land_place(cx, g.now, g.alt, &[*id], &mut marks);
                let (lo, hi) = basis.local_box();
                out.frame = Some(geom::resized(lo, hi, *handle, basis.to_local(to), g.shift, LEAST_SIZE));
                out.marks = marks;
                out.snap = false;
            }
            _ => {}
        }
        out
    }

    /// A move's landing: the box of the shapes that move, where the drag puts them, with their own connection points and, for one turned shape, its own frame, as
    /// `shape.move` snaps them. The box, the points and the frame are read once for the drag (`MoveSubject`, again only if the document changed), and not under Alt or
    /// for more shapes than `snap` takes. **Shift is the engine's `lock`**: the move keeps to the page axis the whole drag has gone farther along, and
    /// the free axis snaps. While the page is not ready the drag goes as the pointer made it (held to its axis), and the release is sent without `snap`.
    fn land_move(&mut self, cx: &Cx, g: &mut Gesture, ids: &[u32], copy: bool, out: &mut Landing) {
        let (raw, lock) = g.raw_move();
        let held = held_to(raw, lock);
        (out.raw, out.lock, out.delta) = (raw, lock, held);
        if !out.snap {
            return;
        }
        let key = (self.ui.generation, self.session.revision(), copy);
        if g.subject.as_ref().is_none_or(|s| s.key != key) {
            let moving = if copy { ids.to_vec() } else { self.moving_of(ids) };
            g.subject = Some(self.move_subject(cx.page, moving, copy));
        }
        let Some(subject) = g.subject.as_ref() else { return };
        if subject.ids.len() > diacraft_engine::snap::MAX_SNAPPED_SHAPES {
            out.snap = false;
            return;
        }
        let Some(now) = subject.now else { return };
        // The box where the held distance puts it, as `shape.move` makes it from the distance it is sent.
        let moved = Rect { x0: now.x0 + held.0, y0: now.y0 + held.1, x1: now.x1 + held.0, y1: now.y1 + held.1 };
        // The shapes' own connection points and the shape's own frame where the move puts them: the same shift, to the last bit.
        let own: Vec<P> = subject.own.iter().map(|p| (p.0 + held.0, p.1 + held.1)).collect();
        let frame = subject.frame.map(|f| OwnFrame { centre: (f.centre.0 + held.0, f.centre.1 + held.1), ..f });
        // A copy's originals stay where they are, and are what it lines up with: they are targets, so no shapes are named as moving.
        let query_ids: Vec<u32> = if copy { Vec::new() } else { self.moving_with_guides(&subject.ids) };
        let extras = Extras { lock, view: Some(view_of(cx)), frame, ..Extras::default() };
        let Some(snapped) = self.snap_box(cx.page, moved, &query_ids, &own, cx.view.scale(), extras) else {
            out.snap = false;
            return;
        };
        out.delta = (held.0 + snapped.dx, held.1 + snapped.dy);
        (out.marks, out.guide_held) = (snapped.marks, !snapped.holds.is_empty());
    }

    /// The insertion bars of a move, at the distance the move lands at: what is dragged is read once for the drag (again if the drawing changes), and the answers are the landing's,
    /// so a still pointer asks nothing (`list_place.rs`).
    fn land_places(&self, cx: &Cx, g: &mut Gesture, ids: &[u32], copy: bool, out: &mut Landing) {
        let key = (self.ui.generation, self.session.revision(), copy);
        if g.listed.as_ref().is_none_or(|d| !d.is_for(key)) {
            g.listed = Some(self.dragged_shapes(cx.page, ids, copy));
        }
        out.places = g.listed.as_ref().map_or_else(Vec::new, |d| self.move_places(cx.page, d, out.delta, cx.view.scale()));
    }

    /// A resize's landing, as the release leaves it: [`Self::land_resize_asked`]'s box, then what one shape's size locks make of it: a kept axis stays
    /// as it was, a shape locked in proportion is sized by one factor, a size the locks keep whole is no change. The release sends the box asked ([`Landing::asked`]), and the
    /// engine does the same with it. The box round several shapes has no locks of its own: each of its shapes is left as its locks say.
    fn land_resize(&mut self, cx: &Cx, g: &Gesture, (stretched, handle, basis): (Stretched, Handle, Basis), out: &mut Landing) {
        self.land_resize_asked(cx, g, (stretched, handle, basis), out);
        out.asked = out.sized;
        let Stretched::Shape(id) = stretched else { return };
        let asked = out.asked;
        let locks = self.ui.edit.scene.as_ref().and_then(|scene| scene.get(id)).map(|item| item.size_locks);
        if let (Some(locks), Some(asked)) = (locks.filter(|l| l.any()), out.frame) {
            let (lo, hi) = locks.frame_of((basis.w, basis.h), asked);
            out.frame = Some((lo, hi));
            out.sized = Some(stretched.sent_box(basis, (lo, hi)));
        }
        if let (Some(doc), Some(asked)) = (self.session.document(), asked) {
            stretched::hold_guarded(doc, cx.page, stretched, basis, asked, out);
        }
    }

    /// A resize's landing: the box the handle makes, its moved edges snapped as `shape.resize` snaps them (one shape turned or flipped along its own axes, a width or
    /// height stopping at that of a shape in the view; the box round several shapes square to the page, whatever its shapes are). **A corner keeps the proportions with no
    /// key and a side with Shift**: the engine works the kept box out, from the box the handle made, and snaps inside the proportions; where no snap is
    /// sent (Alt, the Snap switch off, shapes the engine does not snap, a page not ready yet) the window keeps them itself and sends the box it made.
    fn land_resize_asked(&mut self, cx: &Cx, g: &Gesture, (stretched, handle, basis): (Stretched, Handle, Basis), out: &mut Landing) {
        let keep = handle.is_corner() || g.shift || stretched.must_keep();
        out.keep = keep;
        let snappable = match stretched {
            Stretched::Shape(id) => self.session.document().is_some_and(|doc| is_square(doc, cx.page, id) || snaps_in_its_own_axes(doc, cx.page, id)),
            Stretched::Shapes(ids, _) => ids.len() <= diacraft_engine::snap::MAX_SNAPPED_SHAPES,
            // A turned box has no side along a line of the page.
            Stretched::Turned(ids, _, frame) => frame.degrees.abs() < 1.0e-9 && ids.len() <= diacraft_engine::snap::MAX_SNAPPED_SHAPES,
        };
        let engine = out.snap && snappable && self.snap_settings_now().is_some_and(|s| s.snap);
        out.snap = engine;
        // The window's own box is in proportion where they are kept; the engine is sent the box as the handle made it and keeps them itself.
        let own = stretched.raw_box(g, handle, basis, keep);
        let asked = if engine { stretched.raw_box(g, handle, basis, false) } else { own };
        let raw = stretched.sent_box(basis, asked);
        (out.raw_sized, out.sized, out.frame) = (Some(raw), Some(raw), Some(asked));
        if !engine {
            return;
        }
        let extras = Extras { view: Some(view_of(cx)), keep, ..Extras::default() };
        match self.resize_snap(cx.page, stretched, raw, cx.view.scale(), extras) {
            // Not ready: the window keeps the proportions itself, and the release is what it shows.
            None => {
                out.snap = false;
                let sized = stretched.sent_box(basis, own);
                (out.raw_sized, out.sized, out.frame) = (Some(sized), Some(sized), Some(own));
            }
            // No edge moves, or the snap would collapse the box: as dragged, which is what the command does too.
            Some(None) => {}
            Some(Some((snapped, sized))) => {
                out.sized = Some(sized);
                let low = stretched.to_frame(basis, (sized.0, sized.1));
                out.frame = Some((low, (low.0 + sized.2, low.1 + sized.3)));
                out.marks = snapped.marks;
            }
        }
    }

    /// The landing of a turn of several shapes by the rotation handle: how far the pointer has gone round the middle of their joint box (`raw`, degrees, as sent) and the
    /// turn it comes to, in the step the distance from the pin gives, kept from just over -180 up to 180. **The engine's `snap_turn` is for the angle of one shape,
    /// so the release is sent with no `snap`**: the turn is the step the preview showed, and the shapes keep the angles they differ by.
    fn land_rotate_set(cx: &Cx, g: &Gesture, (pin, grab): (P, P), out: &mut Landing) {
        out.snap = false;
        let raw = sent(g.turn_raw(pin, grab, 0.0));
        let radius = sent(geom::distance(g.now, pin));
        out.turn = Some(Turning { raw, radius, to: stepped(raw, radius * cx.view.scale()) });
    }

    /// A turn's landing: the angle the pointer gives (as it is sent) and the angle the shape comes to, which is `snap_turn`'s: another shape's angle within reach, else the
    /// step the distance from the pin gives. Under Alt, and while the page is not ready, the step alone, and the release is sent without `snap`.
    fn land_rotate(&mut self, cx: &Cx, g: &Gesture, id: u32, (pin, grab, start): (P, P, f64), out: &mut Landing) {
        let raw = sent(g.turn_raw(pin, grab, start));
        let radius = sent(geom::distance(g.now, pin));
        let zoom = cx.view.scale();
        let mut to = stepped(raw, radius * zoom);
        if out.snap {
            match self.turn_snap(cx.page, id, raw, radius, zoom) {
                Some(snapped) => {
                    to = geom::normal_degrees(snapped.turned.map_or(raw, f64::to_degrees));
                    out.marks = snapped.marks;
                }
                None => out.snap = false,
            }
        }
        out.turn = Some(Turning { raw, radius, to });
    }

    /// Where a connector's end `target` lands: a free end is snapped as the end of a connector (`Use::Connect`, the shapes `ids` never targets),
    /// and becomes the glue that the boxes under Glue to make of it there; an end glued to a shape stays so. **Alt held pulls it nowhere** (the grid, the guides and every other target are
    /// off), **but an end that is on a connection point or an edge is still glued to it** ([`DiacraftApp::point_under`]). `snap` is made false when the page
    /// is not ready to snap it yet: the end is then where the pointer is, and the release is sent without `snap`.
    pub(in crate::edit) fn land_end(&mut self, cx: &Cx, target: Target, ids: &[u32], alt: bool, marks: &mut Vec<Mark>, snap: &mut bool) -> Target {
        let Target::Free(p) = target else { return target };
        if alt {
            return self.point_under(cx, p, ids.first().copied()).unwrap_or(target);
        }
        let hovered = self.ui.edit.extend.for_end();
        match self.snap_place(cx, p, Use::Connect, ids, hovered) {
            Some(mut snapped) => {
                marks.append(&mut snapped.marks);
                self.landed_end(cx, &snapped, p, ids.first().copied())
            }
            None => {
                *snap = false;
                target
            }
        }
    }

    /// Where a place put down lands (`Use::Place`, as a drawing tool's point; the shapes `ids` are no targets); Alt held leaves it where it is, and so does a page that is
    /// not ready yet.
    pub(in crate::edit) fn land_place(&mut self, cx: &Cx, p: P, alt: bool, ids: &[u32], marks: &mut Vec<Mark>) -> P {
        if alt {
            return p;
        }
        self.land_at(cx, p, ids, self.ui.edit.extend.for_tool(false), marks)
    }

    /// Where a drawing tool's place lands, with no Alt held: the place of its press (`press`) or the pointer's, each pulled along the extension lines of the shapes the pointer had
    /// come near by then (`extend.rs`). `own` is the line that the stroke goes on from, whose end is drawn and which does not pull it.
    pub(in crate::edit) fn land_tool(&mut self, cx: &Cx, p: P, (press, own): (bool, Option<u32>), marks: &mut Vec<Mark>) -> P {
        self.land_at(cx, p, own.as_slice(), self.ui.edit.extend.for_tool(press), marks)
    }

    fn land_at(&mut self, cx: &Cx, p: P, ids: &[u32], hovered: Hovered, marks: &mut Vec<Mark>) -> P {
        match self.snap_place(cx, p, Use::Place, ids, hovered) {
            Some(snapped) => {
                marks.extend(snapped.marks);
                snapped.at
            }
            None => p,
        }
    }

    /// The `snap` a command of the drag is sent with: the view's zoom, the display's scaling (the grid drawn depends on it) and the visible part of the page, so that the
    /// engine snaps as the preview did; and the window's own Guides box, where the drawing says otherwise.
    pub(in crate::edit) fn snap_param(&self, cx: &Cx) -> Value {
        let mut snap = json!({"zoom": cx.view.scale(), "scaling": self.scaling(), "view": view_of(cx)});
        if let (Some(shown), Some(words)) = (self.guides_shown_apart(), snap.as_object_mut()) {
            words.insert("guides_shown".to_owned(), json!(shown));
        }
        snap
    }

    /// Keeps the `snap` of a command's answer, for `ui.inspect` and the tests: what the release snapped to and the shapes it held to guides.
    pub(in crate::edit) fn noted_snap(&mut self, answer: &Value) {
        self.ui.edit.last_snap = answer.get("snap").cloned();
    }

    /// The button is coming up on the second click of a double click: **it does not go in to the member under the pointer** (`OnClick::Select`) and does not
    /// clear the selection of a group set to group only (`OnClick::Clear`). A press on a selected group chooses the member or clears only when the button comes up
    /// with no drag, so the double click that follows would find the selection changed and edit it in place of the group that was double clicked. With the group
    /// still selected, the double click sends the text where the group's `IsTextEditTarget` says, while a member that was already selected
    /// by an earlier click is edited as itself (`edit_text_at`).
    pub(in crate::edit) fn keep_group_for_double_click(&mut self) {
        if let Some(gesture) = self.ui.edit.gesture.as_mut()
            && matches!(gesture.on_click, OnClick::Select(_) | OnClick::Clear)
        {
            gesture.on_click = OnClick::Nothing;
        }
    }

    /// The button came up: the drag ends, and the one command it makes goes.
    pub(in crate::edit) fn finish_gesture(&mut self, ctx: &Context, cx: &Cx, at: Pos2, mods: Modifiers) {
        self.update_gesture(cx, at, mods);
        let Some(gesture) = self.ui.edit.gesture.take().filter(|g| !self.dropped_on_tabs(g, at)) else { return };
        self.finish_drag_keyboard(ctx, &gesture);
        if self.finish_text_box_press(cx, &gesture)
            || self.finish_add_point_press(cx, &gesture)
            || self.finish_arrow_press(cx, &gesture)
            || self.finish_guide_point_click(cx, &gesture)
            || self.finish_click(cx, &gesture)
        {
            return;
        }
        match gesture.mode.clone() {
            Mode::Marquee { additive, base } => self.finish_marquee(cx, &gesture, additive, base),
            Mode::Lasso { base, trail } => self.finish_lasso(cx, base, trail),
            Mode::Move { ids, copy, .. } => self.drop_move(cx, &gesture, &ids, copy),
            Mode::Resize { id, basis, .. } => self.finish_resize(cx, &gesture, Stretched::Shape(id), basis),
            Mode::Rotate { id, pin, grab, start, .. } => self.finish_rotate(cx, &gesture, id, (pin, grab, start)),
            Mode::ResizeSet { ids, basis, margin, frame, .. } => self.finish_resize(cx, &gesture, Stretched::of_set(&ids, margin, frame), basis),
            Mode::RotateSet { ids, pin, .. } => self.finish_rotate_set(cx, &gesture, &ids, pin),
            Mode::Pin { id, from, .. } => self.finish_pin(cx, &gesture, (id, from)),
            Mode::PinSet { joint, turned, .. } => self.finish_pin_set(&gesture, joint, turned),
            Mode::Join { from, master } => self.finish_join(cx, &gesture, from, master.as_deref()),
            Mode::Arrow { .. } => {}
            Mode::Reshape { id, end } => self.finish_reshape(cx, &gesture, id, end),
            Mode::Tip { id } => self.finish_tip(cx, &gesture, id),
            Mode::Control { id, index } => self.finish_control(cx, &gesture, (id, index)),
            Mode::Thickness { id, basis, .. } => self.finish_side(cx, &gesture, (id, basis)),
            Mode::Bow { id, bow, .. } => self.finish_bow(cx, &gesture, (id, bow)),
            Mode::Leg { id, leg, line, .. } => self.finish_leg(cx, &gesture, (id, leg, line)),
            Mode::BlockMove { id, .. } => self.finish_block_move(cx, &gesture, id),
            Mode::BlockResize { id, handle, basis } => self.finish_block_resize(cx, &gesture, id, handle, basis),
            Mode::BlockRotate { id, pin, grab, start } => self.finish_block_rotate(cx, &gesture, id, (pin, grab, start)),
            Mode::Guide { .. } | Mode::GuidePoint { .. } | Mode::SlantedGuide { .. } => self.finish_guide_drag(cx, &gesture),
            Mode::Draw { .. } => self.finish_draw(cx, &gesture),
            Mode::Points(mode) => self.finish_points(cx, &gesture, mode),
            Mode::TextBox { .. } => {}
        }
    }

    /// Escape in the middle of a drag.
    pub(in crate::edit) fn cancel_gesture(&mut self) -> bool {
        self.ui.edit.gesture.take().is_some()
    }

    /// The button came up on a net: the shapes the engine says it takes (`select.by_region`, `region.rs`) are selected, after those kept by Shift or Ctrl.
    fn finish_marquee(&mut self, cx: &Cx, gesture: &Gesture, additive: bool, base: Vec<u32>) {
        let (lo, hi) = geom::ordered(gesture.origin, gesture.now);
        let base = if additive { base } else { Vec::new() };
        self.select_region(cx.page, &[lo, (hi.0, lo.1), hi, (lo.0, hi.1)], base);
    }

    /// Whether shapes are being moved with the pointer at `pointer`: a drag of them is on, or the pointer is now far enough from the press to make it one. The page tabs ask before the
    /// drawing area has read the frame's pointer, and a drag's move to a tab and its release can come in one frame.
    pub(crate) fn is_moving_shapes(&self, pointer: Option<Pos2>) -> bool {
        self.ui.edit.gesture.as_ref().is_some_and(|gesture| {
            let far = |at: Pos2| (at - gesture.start).length() >= DRAG_START;
            matches!(gesture.mode, Mode::Move { .. }) && (gesture.active || pointer.is_some_and(far))
        })
    }

    /// A handle of a resize was let go: the shape, or the shapes by the joint box of them, are sized to the box the drag made (`shape.resize`, with `id` or `ids`). With
    /// `snap` the box the handle made is sent and the engine snaps its moved edges as the preview did, keeping the proportions where a corner (or Shift on a side) asks;
    /// without, the box the preview showed. A drag that lands on the box they have is not sent.
    fn finish_resize(&mut self, cx: &Cx, gesture: &Gesture, stretched: Stretched, basis: Basis) {
        let landing = &gesture.landing;
        // The box asked, before the size locks: the engine applies them, and says why when they hold the shape (the status bar shows its words).
        let (Some(raw), Some(sized)) = (landing.raw_sized, landing.asked) else { return };
        let low = stretched.to_frame(basis, (sized.0, sized.1));
        let same_size = (sized.2 - basis.w).abs() < NO_CHANGE && (sized.3 - basis.h).abs() < NO_CHANGE;
        if geom::distance(low, stretched.to_frame(basis, basis.origin)) < NO_CHANGE && same_size {
            return;
        }
        // `x` and `y` are where the corner at (0, 0) of the box's frame goes on the page. With `snap` the box the handle made is sent
        // and the engine snaps its moved edges as the preview did; without, the box the preview showed.
        let (x, y, width, height) = if landing.snap { raw } else { sized };
        let mut params = stretched.named();
        let Some(map) = params.as_object_mut() else { return };
        for (name, value) in [("x", x), ("y", y), ("width", width), ("height", height)] {
            map.insert(name.to_owned(), json!(inch(value)));
        }
        map.insert("page".to_owned(), json!(cx.page));
        if landing.snap {
            // `keep` is the proportions a corner always keeps and a side with Shift: the engine works the kept box out of the box the handle made.
            let mut snap = self.snap_param(cx);
            if let (true, Some(words)) = (landing.keep, snap.as_object_mut()) {
                words.insert("keep".to_owned(), json!("proportions"));
            }
            map.insert("snap".to_owned(), snap);
        }
        if let Some(answer) = self.run_edit("shape.resize", &params) {
            self.noted_snap(&answer);
            self.keep_preview(cx.page, stretched.ids());
        }
    }

    /// The rotation handle was let go: the shape is turned to the angle the drag made. With `snap` the angle the pointer gave is sent, with how far the pointer was from
    /// the pin, and the engine turns it to another shape's angle or to the step as the preview did; without (Alt, or a page that was not ready) the angle the preview showed.
    fn finish_rotate(&mut self, cx: &Cx, gesture: &Gesture, id: u32, (pin, grab, start): (P, P, f64)) {
        let to = gesture.turn_to(cx, pin, grab, start);
        if (to - start).abs() < NO_CHANGE {
            return;
        }
        let params = match gesture.landing.turn.filter(|_| gesture.landing.snap && gesture.landing.worked_out()) {
            Some(turning) => {
                let mut snap = self.snap_param(cx);
                if let Some(words) = snap.as_object_mut() {
                    words.insert("radius".to_owned(), json!(turning.radius));
                }
                json!({"ids": [id], "angle": inch(turning.raw), "page": cx.page, "snap": snap})
            }
            None => json!({"ids": [id], "angle": to, "page": cx.page}),
        };
        if let Some(answer) = self.run_edit("shape.rotate", &params) {
            self.noted_snap(&answer);
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// The rotation handle of the combined box of several shapes was let go: they are turned by the step the preview showed, about the point it turned them about
    /// (`shape.rotate` with `by` and `about`).
    fn finish_rotate_set(&mut self, cx: &Cx, gesture: &Gesture, ids: &[u32], pin: P) {
        let Some(turning) = gesture.landing.turn.filter(|_| gesture.landing.worked_out()) else { return };
        if turning.to.abs() < NO_CHANGE {
            return;
        }
        let params = json!({"ids": ids, "by": inch(turning.to), "about": {"x": inch(pin.0), "y": inch(pin.1)}, "page": cx.page});
        if self.run_edit("shape.rotate", &params).is_some() {
            self.keep_preview(cx.page, ids);
        }
    }
}

/// The distance `raw` held to the page axis `lock` keeps a move to: the other axis does not move at all.
fn held_to(raw: P, lock: Option<Axis>) -> P {
    match lock {
        Some(Axis::X) => (raw.0, 0.0),
        Some(Axis::Y) => (0.0, raw.1),
        None => raw,
    }
}

/// The cursor for a handle of a shape laid on the page as `basis` lays it: the one of the four whose line the handle's direction from the middle
/// of the shape is nearest.
pub(in crate::edit) fn resize_cursor(basis: &Basis, handle: Handle) -> CursorIcon {
    let (lo, hi) = basis.local_box();
    let (at, middle) = (basis.to_page(handle.at(lo, hi)), basis.to_page(((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0)));
    let degrees = (at.1 - middle.1).atan2(at.0 - middle.0).to_degrees().rem_euclid(180.0);
    // The page's y is up, so a direction up and to the right is the diagonal that runs from the lower left to the upper right on the screen.
    match ((degrees + 22.5) / 45.0).floor() as i32 % 4 {
        1 => CursorIcon::ResizeNeSw,
        2 => CursorIcon::ResizeVertical,
        3 => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeHorizontal,
    }
}

/// The cursor for a handle of a box that is square to the page (the combined box of several shapes): the two-headed arrow along the handle's own direction, diagonal at a corner
/// whatever the box's proportions (a turned shape's [`resize_cursor`] is the line its handle's direction from the middle is nearest).
pub(in crate::edit) fn page_cursor(handle: Handle) -> CursorIcon {
    match handle {
        Handle::NorthWest | Handle::SouthEast => CursorIcon::ResizeNwSe,
        Handle::NorthEast | Handle::SouthWest => CursorIcon::ResizeNeSw,
        Handle::North | Handle::South => CursorIcon::ResizeVertical,
        Handle::East | Handle::West => CursorIcon::ResizeHorizontal,
    }
}

/// The handle of a 2-D shape's box that `p` is on, if any: one that is shown (`geom::visible_handles`). The box is the shape's own, where its
/// turn and its flips put it.
pub(in crate::edit) fn handle_at(basis: &Basis, p: P, cx: &Cx) -> Option<Handle> {
    handle_at_sized(basis, p, cx, crate::edit::overlay::paint::HANDLE)
}

/// [`handle_at`] for handles `size` points across: the handles of a text block are small ones and a shape's are the selection look's (`theme::select::HANDLE`), and the
/// ones shown are the ones that fit.
pub(in crate::edit) fn handle_at_sized(basis: &Basis, p: P, cx: &Cx, size: f32) -> Option<Handle> {
    handle_at_where(basis, p, cx, size, |_| true)
}

/// [`handle_at_sized`] among the handles `takes` says take a press: one that a size lock holds takes none, so that the press goes on to what lies there without it.
fn handle_at_where(basis: &Basis, p: P, cx: &Cx, size: f32, takes: impl Fn(Handle) -> bool) -> Option<Handle> {
    let reach = cx.reach(HANDLE_REACH);
    let (lo, hi) = basis.local_box();
    geom::visible_handles(lo, hi, cx.view.scale(), f64::from(size))
        .into_iter()
        .filter(|h| takes(*h))
        .map(|h| (geom::distance(basis.to_page(h.at(lo, hi)), p), h))
        .filter(|(d, _)| *d <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, h)| h)
}

/// The end of a connector that `p` is on, if any.
pub(in crate::edit) fn end_at(item: &Item, p: P, reach: f64) -> Option<Which> {
    let (begin, end) = item.ends?;
    let (db, de) = (geom::distance(begin, p), geom::distance(end, p));
    match (db <= reach, de <= reach) {
        (true, true) => Some(if db <= de { Which::Begin } else { Which::End }),
        (true, false) => Some(Which::Begin),
        (false, true) => Some(Which::End),
        (false, false) => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drags/gesture/tests.rs"]
mod tests;
