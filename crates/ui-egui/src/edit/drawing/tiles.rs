//! The tiles of the Shapes window: dragged onto the page they drop a shape; the masters selected are inserted by Ctrl+Enter at the middle of
//! what is in view. A click selects and places nothing (`shapes_window.rs`, and -35).
//!
//! A tile is enabled when its master is one `stencil.list` gives and a drawing is open. The drop is `shape.drop` by the master's id, one undo
//! step, and the new shape is selected; it is sent with `snap`, and the ghost stands where the engine's snap puts the box (`snapping.rs`),
//! unless Alt is held. **The ghost is the shape the drop makes**, its outline dashed: a master is not always
//! dropped at the size it is listed at, so the engine drops it on a copy of the document once for a drag (`TileShape`). A page-sized master's
//! ghost is a small square instead, and no AutoConnect arrow takes it. A door, a window, an
//! opening or a wall fixture over a wall or a side of a room is drawn as it will sit there (`snap::Seats`). A Member or a
//! Separator over a classifier shows where it would join (`list_place.rs`), and a lane over lanes where it would go in.
//! An event held over the outline of an activity is pulled onto it and the side is lit, and the drop attaches it. A drop of a stencil whose file has not
//! come waits (`stencil_host.rs`), and is made when it comes ([`DiacraftApp::finish_drop`]). Ctrl+Enter inserts the masters selected (`insert.rs`).

mod asks;
mod behind;
mod insert;
mod into_window;
mod step;

mod ghost_box;
mod ghost_figure;

pub(crate) use step::TileStep;

use std::sync::Arc;

use diacraft_engine::draw::attached::AttachPlace;
use diacraft_engine::draw::container::ListPlace;
use diacraft_engine::draw::container::swimlane::LaneTargets;
use diacraft_engine::snap::{DropPreview, Extras, Rect as SnapRect, Seat, Seats, drop_preview, drop_preview_unseated, size_on_paper};
use diacraft_engine::stencil::Units;
use egui::{CursorIcon, Id, LayerId, Order, Pos2, Rect, Response, Shape, Stroke, Ui, vec2};
use serde_json::{Value, json};

use ghost_figure::{placed_in, turned_about};

use super::list_place::paint_places;
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::edit::drags::phase_line::SplitGhost;
use crate::edit::drags::snapping::{Mark, sent, view_of};
use crate::edit::geom::P;
use crate::edit::{HIT_REACH, inch};
use crate::host::stencil_host::PersonDrop;
use crate::stencils::{Figure, MasterInfo};
use crate::window::theme::Tokens;

/// How many steps down and to the right an insert looks for a free place before it settles for the middle.
const FREE_PLACE_TRIES: u32 = 24;
/// How near, in inches, another shape's middle may be for a place to count as taken.
const TAKEN: f64 = 0.2;
/// The side, in inches on paper, of the square a page-sized master is previewed as while it is held: 4 in, 101.6 mm.
const PAGE_SIZED_GHOST: f64 = 4.0;
/// The dash and the gap of the preview's outline, in points.
const DASH: f32 = 4.0;
const GAP: f32 = 3.0;

/// A tile being dragged from the Shapes window.
#[derive(Clone)]
pub(crate) struct TileDrag {
    pub master: MasterInfo,
}

/// The view parameters supplied to both the preview snap and the engine drop that commits it.
#[derive(Clone, Copy, PartialEq)]
struct DropView {
    zoom: f64,
    scaling: f64,
    bounds: [f64; 4],
    /// Whether the window's guides show, where the drawing says otherwise.
    guides_shown: Option<bool>,
}

/// What dropping the master of the tile being dragged would make, on one page: the box's size on paper (the engine's drop on a copy of the document: `preview`, or, when the drop
/// cannot be made there, the size the range of eight gives the master) and the preview, which gives the places the master brings.
#[derive(Clone)]
pub(crate) struct TileShape {
    preview: Option<Arc<DropPreview>>,
    /// The drop gives the shape the page's size and no snap pulls it, so none pulls the ghost, which is a small square instead.
    page_sized: bool,
    /// The figure a page-sized master draws at the size of that square, drawn inside it. `None` for any other master, and where it cannot be had.
    figure: Option<Arc<Figure>>,
    /// The walls and the sides of rooms that take the master of a door, a window, an opening or a wall fixture. `None` for any other master, and on a page with none.
    seats: Option<Arc<Seats>>,
    /// The structures that take the master of a Swimlane or a Lane as a lane. `None` for any other master, and on a page with none.
    lanes: Option<Arc<LaneTargets>>,
    /// The size of the new shape's box, in paper inches.
    width: f64,
    height: f64,
    /// The units of the page the box is of: the outline drawn in it is that of the same units.
    units: Units,
}

/// A `TileShape` and what it was made for: the master, the page, the drawing's generation and revision, and the stencil files that had come. A frame with all of them as they
/// were makes no drop.
pub(crate) struct TileShapeKept {
    key: TileSource,
    shape: TileShape,
}

/// The inputs to a held frame's snap. An unchanged frame reuses the landing.
#[derive(PartialEq)]
struct LandingKey {
    source: TileSource,
    at: P,
    alt: bool,
    view: DropView,
    reads_done: u64,
}

/// The last page landing shown for the dragged tile.
pub(crate) struct TileLanding {
    key: LandingKey,
    landing: DropLanding,
    /// Whether the landing is the engine's snap, and not the drop as the pointer made it (Alt held, or the page not ready yet): **the release is sent with `snap` only when
    /// the ghost it shows was snapped**, since a release that snapped what the ghost did not would land somewhere the ghost never was.
    snapped: bool,
    /// Where the shape would join a classifier list if it were dropped at the landing, or a lane go into its list (`list_place.rs`).
    place: Option<ListPlace>,
    /// Where the shape would sit in the wall under the landing.
    seat: Option<Seat>,
    /// Whether the drop would hold the new shape to a guide, as the engine's snap says it.
    guide_held: bool,
    /// The outline of the activity the event would be attached to, pulled to which the ghost stands.
    attach: Option<AttachPlace>,
    /// The pointer is on an AutoConnect arrow, whose release places the shape beside the arrow's shape: no bar.
    on_arrow: bool,
}

/// Where a master dropped now would land: the page, its centre there, and what the snap pulled it to.
type DropLanding = (u32, P, Vec<Mark>);

/// The master, page, drawing generation and revision used for a preview, and how many stencil files had come.
type TileSource = (String, u32, u64, u64, u64);

impl TileLanding {
    /// The place whose insertion bar shows.
    pub(in crate::edit) fn place(&self) -> Option<ListPlace> {
        self.place.filter(|_| !self.on_arrow)
    }

    /// The activity whose side lights, and which the drop attaches the event to.
    pub(in crate::edit) fn attach(&self) -> Option<AttachPlace> {
        self.attach.filter(|_| !self.on_arrow)
    }
}

impl DiacraftApp {
    /// The pointer's work on one tile. In a Shapes window that stands outside the program's window it is noted, and done in the program's window once the pass of the other has ended.
    pub(crate) fn tile_input(&mut self, ui: &Ui, response: &Response, master: &MasterInfo) {
        // A drag that another stencil took over goes on without its tile (`step.rs`).
        if self.ui.stencils.drops.carried {
            return;
        }
        let step = TileStep::of(response);
        if self.ui.panes.outside.here().is_none() {
            self.tile_drag(ui.ctx(), step, master);
        } else if step.is_any() {
            self.ui.panes.outside.tile_step = Some((step, master.clone()));
        }
    }

    /// The drag of a tile: it begins, a ghost of the shape follows the pointer, and the release over the page drops it.
    fn tile_drag(&mut self, ctx: &egui::Context, step: TileStep, master: &MasterInfo) {
        if step.started && !self.says_the_drawing_is_locked() {
            self.ui.edit.tile = Some(TileDrag { master: master.clone() });
        }
        if step.held && self.ui.edit.tile.is_some() {
            // A master held at an edge of the drawing area moves the view before its place there is worked out (`canvas/scroll.rs`).
            self.follow_drag_at_the_edge(ctx);
            let over = self.canvas_page_point(ctx);
            let lands = over.is_some() || self.master_would_land_in(ctx).is_some();
            let of_stencil = self.tile_over_a_stencil(ctx, master);
            self.show_drag_cursor(ctx, of_stencil.unwrap_or(if lands { CursorIcon::Copy } else { CursorIcon::NoDrop }));
            let behind = if over.is_none() { self.shape_behind(ctx, master) } else { None };
            let shape = behind.or_else(|| self.tile_shape(master, over.map(|(_, at)| (sent(at.0), sent(at.1)))));
            let landing = over.map(|(cx, at)| self.drop_landing(ctx, &cx, master, at, shape.as_ref()));
            if landing.is_none() {
                self.ui.edit.tile_landing = None;
            }
            let pointer = self.pointer_at(ctx);
            let joins = joins_on_arrow(master, shape.as_ref().is_some_and(|s| s.page_sized));
            let on_arrow = joins && over.zip(pointer).is_some_and(|((cx, _), at)| self.auto_arrow_at(&cx, at).is_some());
            if let Some(kept) = self.ui.edit.tile_landing.as_mut() {
                kept.on_arrow = on_arrow;
            }
            self.ui.edit.tile_ghost = self.paint_tile_ghost(ctx, master, landing.as_ref(), shape.as_ref());
        }
        if step.let_go && self.ui.edit.tile.take().is_some() {
            // Whether the drop of this master takes the page, as the drag's ghost was drawn by: read before what was kept for the drag goes.
            let page_sized = self.tile_shape(master, None).is_some_and(|s| s.page_sized);
            self.ui.edit.tile_ghost = None;
            self.ui.edit.tile_shape = None;
            let shown = self.ui.edit.tile_landing.take();
            // A master let go inside the Shapes window changes its group (across the divider), and is not dropped on the page.
            if self.drop_on_a_stencil(ctx, master) || self.drop_in_gallery(ctx, master) || self.drop_in_window_behind(ctx, master) {
                return;
            }
            // A master let go on a shape's AutoConnect arrow is placed beside the shape and joined to it.
            if joins_on_arrow(master, page_sized) && self.auto_drop_master(ctx, master) {
                return;
            }
            if let Some((cx, at)) = self.canvas_page_point(ctx) {
                let alt = self.pointer_has_alt(ctx);
                let attach = shown.as_ref().filter(|t| t.key.source == self.tile_source(cx.page, master)).and_then(TileLanding::attach);
                let (centre, snap) = match shown.filter(|t| !alt && t.key.source == self.tile_source(cx.page, master)) {
                    // The command repeats the last visible snap, even if the display changed on release.
                    // A ghost drawn before the reader was ready still goes without snap.
                    Some(t) => (t.key.at, t.snapped.then_some(t.key.view)),
                    None => ((sent(at.0), sent(at.1)), (!alt).then(|| self.drop_view(&cx))),
                };
                // A master that reached the page takes the keyboard with it: the search box stays as it is, and the keys that act on the drawing are the drawing's.
                let (centre, snap) = attach.map_or((centre, snap), |place| (place.at, None));
                if self.drop_master(cx.page, master, centre, snap, Some(at), attach) {
                    self.give_keyboard_to_drawing(ctx);
                }
            }
        }
    }

    /// The page on view and the point of it under the pointer, if the pointer is over the drawing area.
    pub(crate) fn canvas_page_point(&mut self, ctx: &egui::Context) -> Option<(crate::edit::Cx, P)> {
        let page = self.current_page()?;
        let cx = self.cx_of(page)?;
        let pointer = self.pointer_at(ctx)?;
        cx.area.contains(pointer).then(|| (cx, cx.page_at(pointer)))
    }

    /// The front-most shape of the page of `cx` at the page point `p`, as a drop on a shape meets it (inside its outline, filled or not) and with the reach of a click: what a row dragged
    /// out of the External Data window is let go on (`external_data/drag.rs`).
    pub(crate) fn shape_under(&mut self, cx: &crate::edit::Cx, p: P) -> Option<u32> {
        self.ensure_scene(cx.page);
        self.ui.edit.scene.as_ref().and_then(|scene| scene.covering_where(p, cx.reach(HIT_REACH), |_| true)).map(|item| item.id)
    }

    /// The smallest box that holds shape `id` of the page on view, in inches of the page: lower left, then upper right. `None` for a shape the page's scene does not hold.
    pub(crate) fn scene_box(&self, id: u32) -> Option<(P, P)> {
        self.ui.edit.scene.as_ref()?.get(id).map(|item| item.bounds)
    }

    fn tile_source(&self, page: u32, master: &MasterInfo) -> TileSource {
        (master.key(), page, self.ui.generation, self.session.revision(), self.ui.stencil_files.arrivals)
    }

    fn drop_view(&self, cx: &crate::edit::Cx) -> DropView {
        DropView { zoom: cx.view.scale(), scaling: self.scaling(), bounds: view_of(cx), guides_shown: self.guides_shown_apart() }
    }

    /// What dropping `master` on the page on view would make, worked out **once for a drag**: the engine drops the master on a copy of the document (`snap::drop_preview`, which
    /// counts it: `snap::counts`), and the box and the places it makes are kept while the master, the page and the drawing (its generation and revision, which a change of the
    /// page's scale is) stay as they are. `centre` is where the drop is made on the copy, the pointer's place over the page and the middle of the page elsewhere: the box and the
    /// places are the same wherever the shape goes, moved by the distance (`DropPreview::rect_at`, `points_at`). `None` with no drawing, or no page.
    fn tile_shape(&mut self, master: &MasterInfo, centre: Option<P>) -> Option<TileShape> {
        let page = self.current_page()?;
        let key = self.tile_source(page, master);
        if let Some(kept) = self.ui.edit.tile_shape.as_ref().filter(|kept| kept.key == key) {
            return Some(kept.shape.clone());
        }
        let doc = self.session.document()?;
        let centre = centre.or_else(|| self.page_settings_now(page).map(|s| (sent(s.size.0 / 2.0), sent(s.size.1 / 2.0))))?;
        let seats = if master.stencil.is_none() { Seats::of(doc, page, &master.id).map(Arc::new) } else { None };
        // A master that sits in walls is sized off them all, and the seat under the pointer says how thick it stands where it is.
        let ask = if seats.is_some() { drop_preview_unseated } else { drop_preview };
        let preview = self.ask_of_master(master, |doc, made| ask(doc, page, made, centre));
        // A drop that cannot be made on the copy (a page that is full, a master with no shape) is drawn at the size the range of eight gives the master.
        let (width, height) = match &preview {
            Some(p) => (p.width(), p.height()),
            None => size_on_paper(doc, page, (master.width.max(0.0), master.height.max(0.0))),
        };
        let page_sized = preview.as_ref().is_some_and(DropPreview::page_sized);
        let figure = if page_sized { self.square_figure(doc, page, master) } else { None };
        let lanes = self.tile_lanes(page, master);
        let units = Units::of_page(doc, page);
        let shape = TileShape { preview: preview.map(Arc::new), page_sized, figure, seats, lanes, width, height, units };
        self.ui.edit.tile_shape = Some(TileShapeKept { key, shape: shape.clone() });
        Some(shape)
    }

    /// Where a master dropped centred at `at` lands: its box (`shape`'s size, which is the size of the shape the drop makes) snapped by the engine's snap on the kept page, as `shape.drop`
    /// snaps it, with the master's own connection points pulled with it (the places the new shape will have, which the command reads off the shape it makes: `shape`'s preview, moved
    /// to `at`). Alt held leaves it where it is. Worked out again only when the pointer, Alt, the zoom, the view or the drawing changed.
    fn drop_landing(&mut self, ctx: &egui::Context, cx: &crate::edit::Cx, master: &MasterInfo, at: P, shape: Option<&TileShape>) -> DropLanding {
        let at = (sent(at.0), sent(at.1));
        let alt = self.pointer_has_alt(ctx);
        let page = cx.page;
        let view = self.drop_view(cx);
        let key = LandingKey { source: self.tile_source(page, master), at, alt, view, reads_done: self.ui.edit.reads_done };
        if let Some(kept) = self.ui.edit.tile_landing.as_ref().filter(|t| t.key == key) {
            return kept.landing.clone();
        }
        // A page-sized frame is not snapped by its drop, so its ghost is not pulled either; nor is a master a rule places where the pointer is.
        let by_rule = self.placed_by_rule(page, master, at);
        let mut guide_held = false;
        let (landing, snapped) = match (alt || by_rule || shape.is_some_and(|s| s.page_sized), shape) {
            (false, Some(shape)) => {
                // The box of the shape the drop makes, on paper, where it will be, and the places it will have there: what the drop on a copy of the document made of the master (beyond
                // the range of eight of the page's scale its size on paper, and for a group of compartments that follow their text the height their text makes it).
                let (rect, own) = match &shape.preview {
                    Some(preview) => (preview.rect_at(at), preview.points_at(at)),
                    None => (
                        SnapRect {
                            x0: at.0 - shape.width / 2.0,
                            y0: at.1 - shape.height / 2.0,
                            x1: at.0 + shape.width / 2.0,
                            y1: at.1 + shape.height / 2.0,
                        },
                        Vec::new(),
                    ),
                };
                match self.snap_box(page, rect, &[], &own, view.zoom, Extras { view: Some(view.bounds), drop: true, ..Extras::default() }) {
                    Some(snapped) => {
                        guide_held = !snapped.holds.is_empty();
                        ((page, (at.0 + snapped.dx, at.1 + snapped.dy), snapped.marks), true)
                    }
                    None => ((page, at, Vec::new()), false),
                }
            }
            // Alt held or a rule of the drop leaves it where it is, and a drag with nothing to drop on a copy of (no drawing) has nothing to snap.
            _ => ((page, at, Vec::new()), false),
        };
        // An event over the outline of an activity is pulled onto it, by the pointer's own place, whatever else would have pulled it.
        let attach = shape.and_then(|s| s.preview.as_ref()).filter(|p| p.is_event()).and_then(|_| self.event_place(cx, at));
        let (landing, snapped) = match attach {
            Some(to) => ((page, to.at, Vec::new()), false),
            None => (landing, snapped),
        };
        // Where the new shape, with its middle where the ghost is, would join a classifier list: asked once for each landing, with the categories the drop preview names.
        // A lane goes by the pointer's own place, as its drop does, and asks the engine nothing here.
        let place = shape
            .and_then(|s| s.preview.as_ref())
            .and_then(|p| self.tile_place(page, landing.1, p.categories(), view.zoom))
            .or_else(|| shape.and_then(|s| s.lanes.as_ref()?.place_at(at)));
        let seat = shape.and_then(|s| s.seats.as_ref()?.at(landing.1, (s.width, s.height)));
        self.ui.edit.tile_landing = Some(TileLanding { key, landing: landing.clone(), snapped, place, seat, guide_held, attach, on_arrow: false });
        landing
    }

    /// Whether the drop of `master` at `at` is placed by a rule where the pointer is, which no snap moves: a Swimlane and a Separator are put in a flowchart and a Pool
    /// makes one; a Lane is put into a pool under the pointer, and anywhere else is the shape its master draws.
    fn placed_by_rule(&mut self, page: u32, master: &MasterInfo, at: P) -> bool {
        master.stencil.is_none()
            && match master.id.as_str() {
                "xfunc.swimlane" | "xfunc.swimlane-vertical" | "xfunc.separator" | "xfunc.separator-vertical" | "bpmn.pool" => true,
                "bpmn.lane" => self.over_pool(page, at),
                _ => false,
            }
    }

    /// A master a finger puts on `page` at `centre` (paper inches), as one drop: snapped by the document's settings in the view `cx` when `cx` is given,
    /// and where `centre` is when it is not. → whether a shape was made.
    pub(crate) fn drop_by_finger(&mut self, page: u32, master: &MasterInfo, centre: P, cx: Option<&crate::edit::Cx>) -> bool {
        let snap = cx.map(|cx| self.drop_view(cx));
        // A finger that lets go over a group that takes drops is the pointer of that rule; a master put at the middle of the page by a tap has no finger over anything.
        let pointer = cx.map(|_| centre);
        // A finger that lets an event go on the outline of an activity attaches it, as the pointer does.
        let attach = cx.and_then(|cx| {
            self.tile_shape(master, Some(centre)).and_then(|s| s.preview).filter(|p| p.is_event()).and_then(|_| self.event_place(cx, centre))
        });
        self.drop_master(page, master, (sent(centre.0), sent(centre.1)), snap, pointer, attach)
    }

    /// Drops the master centred at `centre` on `page` and selects it; with `snap`, the engine snaps it by the document's settings in that view. → whether
    /// the drop made a shape. A drop that waits for its stencil's file is not made yet, and is followed when it is.
    fn drop_master(
        &mut self,
        page: u32,
        master: &MasterInfo,
        centre: P,
        snap: Option<DropView>,
        pointer: Option<P>,
        attach: Option<AttachPlace>,
    ) -> bool {
        let mut params = Self::drop_params(page, master, centre, snap);
        // The band below a classifier list is a length of the screen, so a drop with no snap, whose words would name the zoom, names it by itself.
        if snap.is_none()
            && let (Some(cx), Some(map)) = (self.cx_of(page), params.as_object_mut())
        {
            map.insert("zoom".to_owned(), json!(cx.view.scale()));
        }
        // A master let go over a group that takes drops joins it, in the same step as the drop: the group is the one under the pointer.
        if let (None, Some(group), Some(map)) = (attach, pointer.and_then(|at| self.group_under_drop(page, at)), params.as_object_mut()) {
            map.insert("into_group".to_owned(), json!(group));
        }
        if let (Some(place), Some(map)) = (attach, params.as_object_mut()) {
            map.insert("attach".to_owned(), Self::attach_param(place));
        }
        let Some(answer) = self.run_drop("shape.drop", &params, PersonDrop::One { page }) else { return false };
        let made = self.finish_drop(page, &answer);
        if let (true, Some(place)) = (made, attach) {
            self.say_attached(page, place.activity);
        }
        made
    }

    /// Runs `id`, a drop a person made: if it waits for a stencil's file, it is followed as a person's drop when it is made.
    pub(in crate::edit) fn run_drop(&mut self, id: &str, params: &Value, drop: PersonDrop) -> Option<Value> {
        self.ui.stencil_files.person_drop = Some(drop);
        let answer = self.run_edit(id, params);
        self.ui.stencil_files.person_drop = None;
        answer
    }

    /// What the window does after a drop a person made on `page`, whose `shape.drop` answered `answer`: the snap it took, the words of a report with nothing to report, the
    /// preview kept until the picture shows the shape, the shape selected, and the dialog the drop asks for. → whether a shape was made.
    pub(crate) fn finish_drop(&mut self, page: u32, answer: &Value) -> bool {
        self.ui.edit.last_snap = answer.get("snap").cloned();
        // A report master that found nothing to report places nothing and says so: its words are the notice, set after the command that
        // took the last one away.
        if let Some(words) = report_words(answer) {
            self.set_notice(&words);
        }
        let Some(id) = id_of(answer, "id") else { return false };
        self.keep_preview(page, &[id]);
        self.select(&[id]);
        // The dialog the master declares, or the values it asks for on drop (`dialogs::drop::OWN`).
        self.after_user_drop(page, &[id], answer);
        true
    }

    /// What `shape.drop` takes to drop `master` centred at `centre` on `page`.
    fn drop_params(page: u32, master: &MasterInfo, centre: P, snap: Option<DropView>) -> Value {
        let mut params = json!({"master": master.id, "page": page, "x": inch(centre.0), "y": inch(centre.1)});
        // A master of a stencil file is dropped from that stencil, and a built-in one whose membership differs from the stencil that lists it.
        if let (Some(stencil), Some(map)) = (master.stencil.as_ref().or(master.member_of.as_ref()), params.as_object_mut()) {
            map.insert("stencil".to_owned(), json!(stencil));
        }
        // `snap` carries the zoom, the display's scaling and the visible part of the page (`view`: a drop has no use for it, and the window sends it with every snapping
        // command).
        if let (Some(view), Some(map)) = (snap, params.as_object_mut()) {
            let mut words = json!({"zoom": view.zoom, "scaling": view.scaling, "view": view.bounds});
            if let (Some(shown), Some(words)) = (view.guides_shown, words.as_object_mut()) {
                words.insert("guides_shown".to_owned(), json!(shown));
            }
            map.insert("snap".to_owned(), words);
        }
        params
    }

    /// The preview of the shape that would be dropped: its outline at the page's zoom and the size the drop makes it, filled with the
    /// editing tint and drawn dashed; over the page where the snap puts it, or where the wall under it does, turned to the wall and as thick, with what it snapped to,
    /// elsewhere following the pointer.
    fn paint_tile_ghost(
        &mut self,
        ctx: &egui::Context,
        master: &MasterInfo,
        landing: Option<&DropLanding>,
        shape: Option<&TileShape>,
    ) -> Option<Rect> {
        let (Some(pointer), Some(scale)) = (self.pointer_at(ctx), self.current_scale()) else { return None };
        // A page-sized master is drawn as the square itself, and inside it the figure it draws at that size.
        let page_sized = shape.is_some_and(|s| s.page_sized);
        // A line with two ends is held as the straight line between them, and a block arrow, or a line with marks along it, as its figure.
        let is_line = |figure: &Figure| master.directed_preview() && figure.areas.is_empty() && figure.lines.len() <= 1;
        let units = shape.map_or_else(|| self.tile_units(), |s| s.units);
        let outline = if page_sized { None } else { self.outline_in(master, units).filter(|figure| figure.has_outline() && !is_line(figure)) };
        let t = Tokens::get(ctx);
        // The size of the shape the drop makes, in paper inches (`tile_shape`): the master's own only when there is no drawing to drop it on. A page-sized master's drop
        // fills the page, and its ghost is a small square.
        let (width, height) =
            if page_sized { (PAGE_SIZED_GHOST, PAGE_SIZED_GHOST) } else { shape.map_or((master.width, master.height), |s| (s.width, s.height)) };
        let over = landing.and_then(|(page, at, marks)| self.cx_of(*page).map(|cx| (cx, *at, marks)));
        // A Separator held over a flowchart is drawn as the line it would make, across the phase under it (`phase_line.rs`).
        let separator = matches!(master.id.as_str(), "xfunc.separator" | "xfunc.separator-vertical") && master.stencil.is_none();
        match over.as_ref().filter(|_| separator).map(|(cx, at, _)| (*cx, self.separator_ghost(cx.page, *at))) {
            Some((cx, SplitGhost::Line(a, b))) => return Some(paint_split(ctx, &cx, a, b)),
            Some((_, SplitGhost::Refused)) => return None,
            _ => {}
        }
        let seat = self.ui.edit.tile_landing.as_ref().and_then(|t| t.seat).filter(|_| over.is_some());
        let height = seat.map_or(height, |s| s.height);
        // A drop with two ends can have a frame of no height and be drawn beside its line (Simple Arrow): the ghost is then as high as the figure's box, about the line.
        let beside = outline.as_deref().filter(|figure| height <= 1.0e-9 && figure.aspect.0 > 1.0e-9);
        let height = beside.map_or(height, |figure| width * figure.aspect.1 / figure.aspect.0);
        let size = vec2(width as f32 * scale as f32, height as f32 * scale as f32);
        let centre = over.as_ref().map_or(pointer, |(cx, at, _)| cx.screen_at(seat.map_or(*at, |s| s.centre)));
        let rect = Rect::from_center_size(centre, size);
        let turn = turned_about(centre, seat.map_or(0.0, |s| s.angle));
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("tile_ghost")));
        // A page-sized master's ghost: over the page, it stays inside the drawing area.
        let painter = match (&over, page_sized) {
            (Some((cx, ..)), true) => painter.with_clip_rect(cx.area),
            _ => painter,
        };
        let colour = if over.is_some() { t.edit_line } else { t.text_disabled };
        let pen = Stroke::new(1.0, colour);
        let dashed = |path: &[Pos2]| painter.extend(crate::edit::overlay::paint::clipped_dashes(painter.clip_rect(), path, pen, DASH, GAP));
        if let Some(figure) = outline {
            let flat = placed_in(&figure, rect);
            let place = |p: &P| turn(flat(p));
            for (area, (ring, _)) in figure.areas.iter().enumerate() {
                let Some((points, triangles)) = figure.area_fill(area) else { continue };
                let mut mesh = egui::Mesh::default();
                for p in points {
                    mesh.colored_vertex(place(p), t.edit_fill);
                }
                for [a, b, c] in triangles {
                    if let (Ok(a), Ok(b), Ok(c)) = (u32::try_from(*a), u32::try_from(*b), u32::try_from(*c))
                        && [a, b, c].iter().all(|n| (*n as usize) < points.len())
                    {
                        mesh.add_triangle(a, b, c);
                    }
                }
                painter.add(Shape::mesh(mesh));
                for path in figure.accents.outline_of_area(area, ring) {
                    dashed(&path.iter().map(&place).collect::<Vec<_>>());
                }
            }
            crate::stencils::paint_fills(&painter, &figure, &place, colour);
            for line in &figure.lines {
                dashed(&line.iter().map(&place).collect::<Vec<_>>());
            }
        } else if master.directed_preview() {
            dashed(&[rect.left_center(), rect.right_center()]);
        } else {
            let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()].map(&turn);
            if seat.is_some() {
                painter.add(Shape::convex_polygon(corners.to_vec(), t.edit_fill, Stroke::NONE));
            } else {
                painter.rect_filled(rect, 2.0, t.edit_fill);
            }
            let [a, b, c, d] = corners;
            dashed(&[a, b, c, d, a]);
        }
        // The figure a page-sized master draws, inside its square: its outline alone, since the square is tinted already.
        if let Some(figure) = shape.and_then(|s| s.figure.as_deref()) {
            let place = placed_in(figure, rect);
            for path in figure.areas.iter().map(|(points, _)| points).chain(&figure.lines) {
                dashed(&path.iter().map(&place).collect::<Vec<_>>());
            }
        }
        if let Some((cx, _, marks)) = &over {
            self.paint_over_ghost(&painter.with_clip_rect(cx.area), &t, cx, marks, pointer);
        }
        Some(Rect::from_points(&[rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()].map(&turn)))
    }

    /// What stands over the ghost of a dragged tile on page `cx`: the marks of its landing, the bar of a list, the side of an activity, the group that would take the shape,
    /// and the tip that names the place held.
    fn paint_over_ghost(&self, painter: &egui::Painter, t: &Tokens, cx: &crate::edit::Cx, marks: &[Mark], pointer: Pos2) {
        crate::edit::overlay::paint::paint_marks(painter, t, cx, marks);
        // The insertion bar of a classifier, over the ghost and the shapes.
        let place: Option<ListPlace> = self.ui.edit.tile_landing.as_ref().and_then(TileLanding::place);
        paint_places(painter, t, cx, place.as_slice());
        // The side of the activity an event would attach to (`paint/attach.rs`).
        let side = self.ui.edit.tile_landing.as_ref().and_then(TileLanding::attach);
        crate::edit::overlay::paint::attach::paint_attach(painter, t, cx, side.as_ref());
        // The group that will take the shape if the button comes up now.
        self.paint_group_mark(painter, t, cx, self.group_under_drop(cx.page, cx.page_at(pointer)));
        let guide_held = self.ui.edit.tile_landing.as_ref().is_some_and(|t| t.guide_held);
        self.paint_drop_tip(painter, t, cx, marks, guide_held);
    }

    /// Points to an inch on the page on view.
    fn current_scale(&self) -> Option<f64> {
        let page = self.ui.page?;
        self.ui.views.get(&page).map(crate::canvas::view::View::scale)
    }
}

/// The line a Separator held over a flowchart would make, dashed as the ghost of a shape is, inside the drawing area. → where it was drawn.
fn paint_split(ctx: &egui::Context, cx: &crate::edit::Cx, a: P, b: P) -> Rect {
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("tile_ghost"))).with_clip_rect(cx.area);
    let line = [cx.screen_at(a), cx.screen_at(b)];
    let pen = Stroke::new(1.0, Tokens::get(ctx).edit_line);
    painter.extend(crate::edit::overlay::paint::clipped_dashes(painter.clip_rect(), &line, pen, DASH, GAP));
    Rect::from_two_pos(line[0], line[1])
}

/// What a drop of a report master said when it placed nothing: its message, or for a table that was placed none.
fn report_words(answer: &Value) -> Option<String> {
    (answer.get("id").is_none()).then(|| answer.get("message").and_then(Value::as_str).map(str::to_owned)).flatten()
}

/// Whether an AutoConnect arrow takes `master` let go on it: not a part of a structure, which is no shape to join, nor a page-sized master, whose drop stands on the page
/// wherever it is let go, nor a Raised Bed or a part of a drain, which no connector joins. Each is dropped as a drop of it is.
fn joins_on_arrow(master: &MasterInfo, page_sized: bool) -> bool {
    !master.part && !page_sized && !diacraft_engine::draw::is_unjoined_master(&master.id)
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drawing/tiles/seams.rs"]
mod seams;
