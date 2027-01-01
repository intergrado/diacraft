//! Edit Points in the window: the Pencil tool on one selected shape shows its
//! vertices, the middle of each segment and the control points of its curves and ellipses, and reshapes the shape by them; on a connector it shows an end
//! mark at each end and one on its middle leg (`connector.rs`), and a drag on a selected group moves it (`press.rs`).
//!
//! The rules are `docs/commands/draw.md`, "Edit Points". **The window is thin**: it reads the list the engine gives
//! (`diacraft_engine::draw::pen::vertices::list`: the vertices and control points on the page, turned and flipped with the shape, and
//! whether each may be edited) and sends `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and
//! `shape.arc_eccentricity`, one undo step each; every refusal is in the engine's words, in the status bar. **The preview is the engine's**:
//! while a drag is on, the window asks for the outline the release would make (`vertices::outline`) and for the box of it (`vertices::box_after`),
//! from the numbers it will send (`preview.rs`). The two ends of an open path keep their own marks (`draw.rs`): a press on the end vertex goes
//! on drawing from it, and so does a press on the first vertex of a drawn line, unless that vertex is selected, which the drag
//! moves. With its vertices locked a shape shows its corner marks alone and no mark takes a press: the Pencil draws over them.

mod connector;
mod keys;
mod marks;
mod press;
mod preview;
mod tell;

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::draw::pen::vertices::{self as engine, Ellipse, Listing};
use diacraft_i18n::tl;
use egui::{CursorIcon, Key, Modifiers, Painter};
use serde_json::{Value, json};

use self::connector::Link;
use self::marks::{ellipse_of, has_row, is_ellipse, marks, paint_control, paint_handles, paint_point, paint_vertex, point_of, row_of};
use self::press::Hit;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE};
use crate::edit::geom::{self, P};
use crate::edit::scene::Kind;
use crate::edit::{Cx, HANDLE_REACH, HIT_REACH, Tool, inch};
use crate::window::theme::Tokens;
use crate::{app::DiacraftApp, help::tips::TipThing};

/// The longest path the preview of a drag is asked for each frame: a longer one is shown by its marks alone.
const PREVIEW_ROWS: usize = 600;

/// The least ratio the minor handle may give, and the most: the engine takes up to 1,000.
const LEAST_RATIO: f64 = 0.001;
const MOST_RATIO: f64 = 1_000.0;

/// What the window keeps of the points of the shape selected.
#[derive(Default)]
pub(in crate::edit) struct Points {
    /// The list the engine gave for the shape, with the drawing's generation, the revision, the page and the shape it was read for.
    listed: Option<Listed>,
    /// The connector selected, when the Pencil marks its ends and its middle leg.
    link: Option<Link>,
    /// The vertex selected: its section and its row.
    pub(in crate::edit) vertex: Option<(u32, u32)>,
    /// The control point selected, numbered from 1, of the row of `vertex` (which then stands for no vertex).
    pub(in crate::edit) point: Option<u32>,
    /// The elliptical arc whose eccentricity handles show: its section and its row.
    pub(in crate::edit) ecc: Option<(u32, u32)>,
    /// The keys of the vertex editor that the window took before egui read them (Tab, the arrows and Insert, `points_input`), waiting for the frame to act on them.
    keys: Vec<(Key, Modifiers)>,
}

struct Listed {
    key: (u64, u64, u32, u32),
    /// The tool whose marks the listing was cut down to.
    tool: PenTool,
    listing: Listing,
}

/// The two handles of an elliptical arc: the end of the half-axis the arc's axis angle points along, and the end of the half-axis across it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit) enum Handle {
    Major,
    Minor,
}

/// What a press on the marks of a shape starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) enum PointsMode {
    /// A vertex of row `row` of section `section` of shape `id`: a click selects it, a drag moves it.
    Vertex { id: u32, section: u32, row: u32 },
    /// The control point `point` (from 1) of row `row`: an inner point of a curve or an end of an ellipse's axis, which a click selects and a drag moves.
    Point { id: u32, section: u32, row: u32, point: u32 },
    /// The round mark of the segment that ends at row `row`: a drag bends it.
    Bend { id: u32, section: u32, row: u32 },
    /// An eccentricity handle of the elliptical arc at row `row`.
    Eccentricity { id: u32, section: u32, row: u32, handle: Handle },
    /// A Ctrl press on the outline: the release adds a vertex where it was pressed.
    Add { id: u32 },
}

impl DiacraftApp {
    /// Once a frame: reads the list of the shape selected when the Pencil is on and one shape is selected (and no text is being typed), once for each revision, and forgets the
    /// vertex selected when the shape is another or the drawing is. A drawn line (1-D) and a group with no members take marks as a shape with a box does; a
    /// connector takes its own (`connector.rs`).
    pub(crate) fn points_update(&mut self, cx: &Cx) {
        let marking = match self.ui.edit.tool {
            Tool::Draw(tool) if tool.goes_on() && self.ui.edit.text.is_none() => Some(tool),
            _ => None,
        };
        let id = match self.single() {
            Some(item) if marking.is_some() => match item.kind {
                Kind::Shape | Kind::Group if self.ui.edit.scene.as_ref().is_some_and(|s| s.children_of(item.id).next().is_none()) => Some(item.id),
                Kind::Connector if item.glue == [None, None] => {
                    self.session.document().filter(|doc| diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, item.id)).map(|_| item.id)
                }
                _ => None,
            },
            _ => None,
        };
        let Some((id, tool)) = id.zip(marking).filter(|_| self.ui.edit.scene.as_ref().is_some_and(|s| s.page == cx.page)) else {
            let link = marking.and_then(|_| self.link_for(cx));
            self.ui.edit.points = Points { link, ..Points::default() };
            return;
        };
        let key = (self.ui.generation, self.session.revision(), cx.page, id);
        if self.ui.edit.points.listed.as_ref().is_some_and(|l| l.key == key && l.tool == tool) {
            return;
        }
        let same_shape = self.ui.edit.points.listed.as_ref().is_some_and(|l| (l.key.0, l.key.2, l.key.3) == (key.0, key.2, key.3));
        let listing = self.session.document().and_then(|doc| engine::list(doc, cx.page, id).ok()).map(|listing| shown_to(listing, tool));
        let points = &mut self.ui.edit.points;
        points.link = None;
        points.listed = listing.map(|listing| Listed { key, tool, listing });
        // A vertex stays selected through an edit of its own shape, as long as the row is still there.
        let there = |at: Option<(u32, u32)>, listing: Option<&Listing>| at.filter(|(s, r)| listing.is_some_and(|l| has_row(l, *s, *r)));
        let listing = points.listed.as_ref().map(|l| &l.listing);
        // With the vertices locked none is selected and no handle shows.
        let free = same_shape && listing.is_some_and(|l| !l.vertex_lock);
        let (vertex, ecc) = if free { (there(points.vertex, listing), there(points.ecc, listing)) } else { (None, None) };
        let point =
            points.point.filter(|n| vertex.zip(listing).is_some_and(|((s, r), l)| row_of(l, s, r).and_then(|row| point_of(row, *n)).is_some()));
        (points.vertex, points.point, points.ecc) = (vertex, point, ecc);
    }

    /// Brings the listing of the points to the revision of the page on view and says the page and where it is on the screen.
    fn points_current(&mut self) -> Option<(u32, Cx)> {
        let cx = self.current_page().and_then(|page| self.cx_of(page))?;
        self.ensure_scene(cx.page);
        self.points_update(&cx);
        Some((cx.page, cx))
    }

    /// The places of the marks the Pencil takes hold of on the shape selected, in paper inches.
    pub(in crate::edit) fn points_marks(&self) -> Vec<P> {
        let mut out: Vec<P> = self.ui.edit.points.link.iter().flat_map(|l| [l.begin, l.end]).collect();
        let listed = self.points_listing().filter(|l| !l.vertex_lock).map_or_else(Vec::new, |listing| marks(listing).collect::<Vec<_>>());
        out.extend(listed.iter().flat_map(|m| (!m.whole).then_some(m.row.at).into_iter().chain(m.points.iter().copied()).chain(m.control)));
        out
    }

    /// Whether a drawing tool shows marks on the shape selected: the selection is then drawn as its box alone, with no handles. With Line, Arc and Freeform on, a shape with no
    /// corner to mark (an ellipse) shows its box alone too.
    pub(in crate::edit) fn points_shown(&self) -> bool {
        let pencil = self.ui.edit.tool == Tool::Draw(PenTool::Pencil);
        let marked = |l: &Listing| !pencil || marks(l).any(|m| !m.whole || !m.points.is_empty());
        self.ui.edit.points.link.is_some() || self.points_listing().is_some_and(marked)
    }

    /// Where the vertex selected is, in paper inches, while the Pencil shows marks.
    pub(in crate::edit) fn points_selected_at(&self) -> Option<P> {
        let (section, row) = self.ui.edit.points.vertex.filter(|_| self.ui.edit.points.point.is_none())?;
        row_of(self.points_listing()?, section, row).map(|r| r.at)
    }

    /// Selects the vertex of a row, or with `point` a control point of it.
    fn points_select(&mut self, vertex: Option<(u32, u32)>, point: Option<u32>) {
        (self.ui.edit.points.vertex, self.ui.edit.points.point) = (vertex, point);
    }

    /// The vertex whose mark is under the paper place `p`, if the Pencil takes it.
    fn vertex_at(&self, cx: &Cx, p: P) -> Option<(u32, u32)> {
        match self.hit_at(cx, p)? {
            (Hit::Vertex { section, row }, true) => Some((section, row)),
            _ => None,
        }
    }

    /// A click on a vertex that is marked selects it: the next drag moves it. Whether one was there.
    pub(in crate::edit) fn points_select_at(&mut self, cx: &Cx, p: P) -> bool {
        let Some(vertex) = self.vertex_at(cx, p) else { return false };
        self.points_select(Some(vertex), None);
        true
    }

    /// The listing of the shape the marks are drawn for, if the Pencil shows them.
    fn points_listing(&self) -> Option<&Listing> {
        self.ui.edit.points.listed.as_ref().map(|l| &l.listing)
    }

    /// The mark of a listing under a screen place (page inches `p`): the eccentricity handles first, then the nearest vertex or control point, then the nearest round mark, each
    /// within reach.
    fn hit_at(&self, cx: &Cx, p: P) -> Option<(Hit, bool)> {
        // A mark of a shape with locked vertices takes no press.
        let listing = self.points_listing().filter(|l| !l.vertex_lock)?;
        let reach = cx.reach(HANDLE_REACH);
        if let Some((section, row)) = self.ui.edit.points.ecc
            && let Some(e) = ellipse_of(listing, section, row)
        {
            for (handle, at) in [(Handle::Major, e.major), (Handle::Minor, e.minor)] {
                if geom::distance(at, p) <= reach {
                    return Some((Hit::Handle { section, row, handle }, true));
                }
            }
        }
        let near = |at: P, hit: Hit, editable: bool| (geom::distance(at, p) <= reach).then(|| (geom::distance(at, p), hit, editable));
        let corners = marks(listing).flat_map(|m| {
            let (section, row, editable) = (m.section, m.row.row, m.row.editable);
            let vertex = (!m.closing && !m.whole).then(|| near(m.row.at, Hit::Vertex { section, row }, editable)).flatten();
            let points = (1_u32..).zip(m.points).filter_map(move |(point, at)| near(*at, Hit::Point { section, row, point }, editable));
            vertex.into_iter().chain(points)
        });
        let controls = marks(listing).filter_map(|m| near(m.control?, Hit::Control { section: m.section, row: m.row.row }, m.row.editable));
        let nearest = |a: &(f64, Hit, bool), b: &(f64, Hit, bool)| a.0.total_cmp(&b.0);
        corners.min_by(nearest).or_else(|| controls.min_by(nearest)).map(|(_, hit, editable)| (hit, editable))
    }

    /// Whether a place is within reach of the outline of shape `id` (Ctrl+click adds a vertex only there).
    fn near_outline(&self, cx: &Cx, id: u32, p: P) -> bool {
        self.session.document().is_some_and(|doc| engine::on_outline(doc, cx.page, id, p, cx.reach(HIT_REACH)))
    }

    /// The vertex a drag with the pointer at `now` lands on, and the marks the snap drew: where the vertex goes (snapped as a place is, the shape's own other vertices too).
    pub(in crate::edit) fn land_points(&mut self, cx: &Cx, g: &Gesture, mode: PointsMode, out: &mut Landing) {
        out.snap = false;
        match mode {
            PointsMode::Vertex { .. } | PointsMode::Point { .. } => {
                let mut marks = Vec::new();
                out.vertex = Some(self.land_place(cx, g.now, g.alt, &[], &mut marks));
                out.marks = marks;
            }
            PointsMode::Bend { .. } => out.vertex = Some(g.now),
            PointsMode::Eccentricity { section, row, handle, .. } => {
                out.ecc = self.points_listing().and_then(|l| ellipse_of(l, section, row)).and_then(|e| eccentricity_for(&e, handle, g.now));
            }
            PointsMode::Add { .. } => {}
        }
    }

    /// The button came up on the marks of a shape. A vertex or a bend that did not go anywhere, and a drag that came back to where it began, send nothing.
    pub(in crate::edit) fn finish_points(&mut self, cx: &Cx, gesture: &Gesture, mode: PointsMode) {
        let page = cx.page;
        match mode {
            PointsMode::Add { id } => {
                let params =
                    json!({"id": id, "x": inch(gesture.origin.0), "y": inch(gesture.origin.1), "reach": inch(cx.reach(HIT_REACH)), "page": page});
                self.points_command("shape.vertex_add", &params, id, cx);
            }
            _ if !gesture.active => {}
            PointsMode::Vertex { id, section, row } => {
                let to = gesture.landing.vertex.unwrap_or(gesture.now);
                if unmoved(self.points_listing().and_then(|l| row_of(l, section, row)).map(|r| r.at), to) {
                    return;
                }
                let params = json!({"id": id, "section": section, "row": row, "x": inch(to.0), "y": inch(to.1), "page": page});
                self.points_command("shape.vertex_move", &params, id, cx);
            }
            PointsMode::Point { id, section, row, point } => {
                let to = gesture.landing.vertex.unwrap_or(gesture.now);
                if unmoved(self.points_listing().and_then(|l| row_of(l, section, row)).and_then(|r| point_of(r, point)), to) {
                    return;
                }
                let params = json!({"id": id, "section": section, "row": row, "point": point, "x": inch(to.0), "y": inch(to.1), "page": page});
                self.points_command("shape.vertex_move", &params, id, cx);
            }
            PointsMode::Bend { id, section, row } => {
                let to = gesture.landing.vertex.unwrap_or(gesture.now);
                if unmoved(self.points_listing().and_then(|l| row_of(l, section, row)).and_then(|r| r.control), to) {
                    return;
                }
                let params = json!({"id": id, "section": section, "row": row, "x": inch(to.0), "y": inch(to.1), "page": page});
                self.points_command("shape.segment_bend", &params, id, cx);
            }
            PointsMode::Eccentricity { id, section, row, .. } => {
                let Some((angle, ratio)) = gesture.landing.ecc else { return };
                let params = json!({"id": id, "section": section, "row": row, "angle": angle, "ratio": ratio, "page": page});
                self.points_command("shape.arc_eccentricity", &params, id, cx);
            }
        }
    }

    /// Runs one of the commands and keeps the shape's outline painted until the picture of the new revision is on the screen.
    fn points_command(&mut self, command: &str, params: &Value, id: u32, cx: &Cx) {
        if self.run_edit(command, params).is_some() {
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// Delete with a vertex selected takes the vertex out (`shape.vertex_delete`). `false` when no vertex is selected, so that Delete deletes the shape as it does.
    pub(crate) fn points_delete_vertex(&mut self) -> bool {
        let Some((page, _)) = self.points_current() else { return false };
        let (Some((section, row)), Some(id)) = (self.ui.edit.points.vertex, self.ui.edit.selection.first().copied()) else { return false };
        if self.ui.edit.points.point.is_some() {
            self.set_notice(tl!("A control point of a curve or an ellipse can only be moved."));
            return true;
        }
        if self.run_edit("shape.vertex_delete", &json!({"id": id, "section": section, "row": row, "page": page})).is_some() {
            self.ui.edit.points.vertex = None;
            self.keep_preview(page, &[id]);
        }
        true
    }

    /// Escape: clears the vertex selected and the handles shown. `true` when it did, so that the tool stays on for this Escape.
    pub(crate) fn points_clear(&mut self) -> bool {
        let points = &mut self.ui.edit.points;
        let had = points.vertex.is_some() || points.ecc.is_some();
        (points.vertex, points.point, points.ecc) = (None, None, None);
        had
    }

    /// What hovering a mark says: why a greyed vertex is not edited.
    pub(in crate::edit) fn points_tip(&self, cx: &Cx, p: P) -> Option<(TipThing, String)> {
        if self.ui.edit.gesture.is_some() {
            return None;
        }
        let listing = self.points_listing()?;
        let (hit, editable) = self.hit_at(cx, p)?;
        if editable {
            return None;
        }
        let (section, row) = match hit {
            Hit::Vertex { section, row } | Hit::Point { section, row, .. } | Hit::Control { section, row } | Hit::Handle { section, row, .. } => {
                (section, row)
            }
        };
        row_of(listing, section, row).and_then(|r| r.reason.clone()).map(|why| (TipThing::Mark { page: cx.page, section, row }, why))
    }

    /// The cursor over a mark the Pencil would take hold of.
    pub(in crate::edit) fn points_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        let Tool::Draw(tool) = self.ui.edit.tool else { return None };
        if tool == PenTool::Pencil
            && let Some(cursor) = self.link_cursor(cx, p)
        {
            return Some(cursor);
        }
        let (hit, editable) = self.hit_at(cx, p)?;
        let selected = self.ui.edit.points.point.is_none() && self.vertex_at(cx, p).is_some_and(|v| self.ui.edit.points.vertex == Some(v));
        self.takes_drag(tool, hit, selected).then_some(if editable { CursorIcon::PointingHand } else { CursorIcon::NotAllowed })
    }

    /// Paints the marks: a square at each vertex and a round mark at the middle of each segment, the control points of curves and ellipses, the mark selected filled, a mark the
    /// engine will not edit grey, the two handles of the arc whose eccentricity shows, and the marks of a connector.
    pub(in crate::edit) fn paint_vertex_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let moving = self.ui.edit.gesture.as_ref().filter(|g| g.active);
        // The marks stay while the path they are on is drawn on, and go while a new shape is drawn.
        if self.ui.edit.text.is_some() || moving.is_some_and(|g| matches!(g.mode, Mode::Draw { onto: None, .. })) {
            return;
        }
        self.paint_link_marks(painter, t, cx);
        let Some(listing) = self.points_listing() else { return };
        for m in marks(listing) {
            let chosen = self.ui.edit.points.vertex == Some((m.section, m.row.row));
            if !m.closing && !m.whole {
                paint_vertex(painter, t, cx.screen_at(m.row.at), chosen && self.ui.edit.points.point.is_none(), m.lit);
            }
            for (number, at) in (1_u32..).zip(m.points) {
                let selected = chosen && self.ui.edit.points.point == Some(number);
                paint_point(painter, t, cx.screen_at(*at), is_ellipse(m.row), selected, m.row.editable);
            }
            if let Some(control) = m.control {
                paint_control(painter, t, cx.screen_at(control), false, m.row.editable);
            }
        }
        if let Some((section, row)) = self.ui.edit.points.ecc
            && let Some(e) = ellipse_of(listing, section, row)
        {
            let editable = row_of(listing, section, row).is_some_and(|r| r.editable);
            paint_handles(painter, t, cx, &e, editable);
        }
    }
}

/// What `tool` shows of the listing of a shape: Line and Arc its corners and ends alone, Freeform the control points of its curves too, the Pencil everything.
fn shown_to(mut listing: Listing, tool: PenTool) -> Listing {
    if tool != PenTool::Pencil {
        for row in listing.sections.iter_mut().flat_map(|section| section.rows.iter_mut()) {
            (row.control, row.ellipse) = (None, None);
            if tool != PenTool::Freeform {
                row.points.clear();
            }
        }
    }
    listing
}

/// Whether a drag let go at `to` came to the place `from` the mark already stands at.
fn unmoved(from: Option<P>, to: P) -> bool {
    from.is_some_and(|f| (f.0 - to.0).abs() < NO_CHANGE && (f.1 - to.1).abs() < NO_CHANGE)
}

/// The axis angle (degrees) and the ratio a handle dragged to `to` gives: the major handle turns the axis to point at `to`; the minor handle stretches the half-axis across, so
/// that pulling it out makes the arc rounder (a smaller ratio) and pushing it in makes it more eccentric.
fn eccentricity_for(e: &Ellipse, handle: Handle, to: P) -> Option<(f64, f64)> {
    let (dx, dy) = (to.0 - e.centre.0, to.1 - e.centre.1);
    if !(dx.is_finite() && dy.is_finite()) {
        return None;
    }
    match handle {
        Handle::Major => {
            if dx.hypot(dy) < 1.0e-9 {
                return None;
            }
            Some((dy.atan2(dx).to_degrees(), e.ratio))
        }
        Handle::Minor => {
            let across = (e.minor.0 - e.centre.0, e.minor.1 - e.centre.1);
            let was = across.0.hypot(across.1);
            // How far `to` is from the centre along the across axis.
            let unit = (across.0 / was.max(1.0e-12), across.1 / was.max(1.0e-12));
            let now = (dx * unit.0 + dy * unit.1).abs();
            (was > 1.0e-9 && now > 1.0e-9).then(|| (e.angle, (e.ratio * was / now).clamp(LEAST_RATIO, MOST_RATIO)))
        }
    }
}
