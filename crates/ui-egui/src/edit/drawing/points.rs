//! Edit Points in the window: the Pencil tool on one selected shape shows its
//! vertices and the middle of each segment, and reshapes the shape by them.
//!
//! The rules are `docs/commands/draw.md`, "Edit Points". **The window is thin**: it reads the list the engine gives
//! (`diacraft_engine::draw::pen::vertices::list`: the vertices and control points on the page, turned and flipped with the shape, and
//! whether each may be edited) and sends `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and
//! `shape.arc_eccentricity`, one undo step each; every refusal is in the engine's words, in the status bar. **The preview is the engine's**:
//! while a drag is on, the window asks for the outline the release would make (`vertices::outline`) and for the box of it (`vertices::box_after`),
//! from the numbers it will send (`preview.rs`). The two ends of an open path keep their own marks (`draw.rs`): a press on the end vertex goes
//! on drawing from it, and so does a press on the first vertex of a drawn line, unless that vertex is selected, which the drag
//! moves. With its vertices locked a shape shows its corner marks alone and no mark takes a press: the Pencil draws over them.

mod keys;
mod preview;

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::draw::pen::vertices::{self as engine, Ellipse, ListedRow, Listing};
use diacraft_i18n::{filled, tl};
use egui::{CursorIcon, Key, Modifiers, Painter, Pos2, Rect, Role, Sense, Stroke, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use crate::edit::drags::gesture::{Gesture, Landing, Mode, NO_CHANGE};
use crate::edit::geom::{self, P};
use crate::edit::overlay::paint::{DASH, GAP, clipped_dashes};
use crate::edit::scene::Kind;
use crate::edit::{Cx, HANDLE_REACH, HIT_REACH, Tool, inch};
use crate::panes::measure::length_text;
use crate::window::theme::Tokens;
use crate::{app::DiacraftApp, help::tips::TipThing};

/// Half the side of the square at a vertex, in screen points.
const VERTEX_HALF: f32 = 4.0;

/// The radius of the round mark at the middle of a segment, in screen points.
const CONTROL_RADIUS: f32 = 3.5;

/// The most rows of one shape whose marks are drawn and pressed: the engine's cap.
const MOST_MARKS: usize = 4_096;

/// The most vertices a screen reader is told of: a path of more is read from the ShapeSheet.
const MOST_NODES: usize = 256;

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
    /// The vertex selected: its section and its row.
    pub(in crate::edit) vertex: Option<(u32, u32)>,
    /// The elliptical arc whose eccentricity handles show: its section and its row.
    pub(in crate::edit) ecc: Option<(u32, u32)>,
    /// The keys of the vertex editor that the window took before egui read them (Tab, the arrows and Insert, `points_input`), waiting for the frame to act on them.
    keys: Vec<(Key, Modifiers)>,
}

struct Listed {
    key: (u64, u64, u32, u32),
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
    /// The round mark of the segment that ends at row `row`: a drag bends it.
    Bend { id: u32, section: u32, row: u32 },
    /// An eccentricity handle of the elliptical arc at row `row`.
    Eccentricity { id: u32, section: u32, row: u32, handle: Handle },
    /// A Ctrl press on the outline: the release adds a vertex where it was pressed.
    Add { id: u32 },
}

/// What a press is on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Vertex { section: u32, row: u32 },
    Control { section: u32, row: u32 },
    Handle { section: u32, row: u32, handle: Handle },
}

/// One mark of the listing, as the window draws and presses it.
struct Mark<'a> {
    section: u32,
    row: &'a ListedRow,
    /// The row ends a closed path on its first vertex: its vertex is the first row's, and it is drawn once.
    closing: bool,
    /// The middle of the row's segment: none where the vertices are locked.
    control: Option<P>,
    /// The vertex is painted as a mark that takes a drag: it does, or the vertices are locked and the mark keeps its look.
    lit: bool,
}

impl DiacraftApp {
    /// Once a frame: reads the list of the shape selected when the Pencil is on and one shape is selected (and no text is being typed), once for each revision, and forgets the
    /// vertex selected when the shape is another or the drawing is. A drawn line (1-D) and a group with no members take marks as a shape with a box does; a connector has none.
    pub(crate) fn points_update(&mut self, cx: &Cx) {
        let id = match self.single() {
            Some(item) if self.ui.edit.tool == Tool::Draw(PenTool::Pencil) && self.ui.edit.text.is_none() => match item.kind {
                Kind::Shape | Kind::Group if self.ui.edit.scene.as_ref().is_some_and(|s| s.children_of(item.id).next().is_none()) => Some(item.id),
                Kind::Connector if item.glue == [None, None] => {
                    self.session.document().filter(|doc| diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, item.id)).map(|_| item.id)
                }
                _ => None,
            },
            _ => None,
        };
        let Some(id) = id.filter(|_| self.ui.edit.scene.as_ref().is_some_and(|s| s.page == cx.page)) else {
            self.ui.edit.points = Points::default();
            return;
        };
        let key = (self.ui.generation, self.session.revision(), cx.page, id);
        if self.ui.edit.points.listed.as_ref().is_some_and(|l| l.key == key) {
            return;
        }
        let same_shape = self.ui.edit.points.listed.as_ref().is_some_and(|l| (l.key.0, l.key.2, l.key.3) == (key.0, key.2, key.3));
        let listing = self.session.document().and_then(|doc| engine::list(doc, cx.page, id).ok());
        let points = &mut self.ui.edit.points;
        points.listed = listing.map(|listing| Listed { key, listing });
        // A vertex stays selected through an edit of its own shape, as long as the row is still there.
        let there = |at: Option<(u32, u32)>, listing: Option<&Listing>| at.filter(|(s, r)| listing.is_some_and(|l| has_row(l, *s, *r)));
        let listing = points.listed.as_ref().map(|l| &l.listing);
        // With the vertices locked none is selected and no handle shows.
        let free = same_shape && listing.is_some_and(|l| !l.vertex_lock);
        let (vertex, ecc) = if free { (there(points.vertex, listing), there(points.ecc, listing)) } else { (None, None) };
        (points.vertex, points.ecc) = (vertex, ecc);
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
        let listed = self.points_listing().filter(|l| !l.vertex_lock).map_or_else(Vec::new, |listing| marks(listing).collect::<Vec<_>>());
        listed.iter().flat_map(|m| std::iter::once(m.row.at).chain(m.control)).collect()
    }

    /// Whether the Pencil shows marks on the shape selected: the selection is then drawn as its box alone, with no handles.
    pub(in crate::edit) fn points_shown(&self) -> bool {
        self.points_listing().is_some_and(|l| marks(l).next().is_some())
    }

    /// Where the vertex selected is, in paper inches, while the Pencil shows marks.
    pub(in crate::edit) fn points_selected_at(&self) -> Option<P> {
        let (section, row) = self.ui.edit.points.vertex?;
        row_of(self.points_listing()?, section, row).map(|r| r.at)
    }

    /// The vertex whose mark is under the paper place `p`, if the Pencil takes it.
    fn vertex_at(&self, cx: &Cx, p: P) -> Option<(u32, u32)> {
        match self.hit_at(cx, p)? {
            (Hit::Vertex { section, row }, true) => Some((section, row)),
            _ => None,
        }
    }

    /// A click on the end of a path that a drawing tool would draw on from selects that vertex: the next drag moves it.
    pub(in crate::edit) fn points_select_at(&mut self, cx: &Cx, p: P) {
        if let Some(vertex) = self.vertex_at(cx, p) {
            self.ui.edit.points.vertex = Some(vertex);
        }
    }

    /// The listing of the shape the marks are drawn for, if the Pencil shows them.
    fn points_listing(&self) -> Option<&Listing> {
        self.ui.edit.points.listed.as_ref().map(|l| &l.listing)
    }

    /// The mark of a listing under a screen place (page inches `p`): the eccentricity handles first, then the nearest vertex, then the nearest round mark, each within reach.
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
        let nearest = |controls: bool| {
            marks(listing)
                .filter(|m| controls || !m.closing)
                .filter_map(|m| {
                    let at = if controls { m.control? } else { m.row.at };
                    let hit = if controls {
                        Hit::Control { section: m.section, row: m.row.row }
                    } else {
                        Hit::Vertex { section: m.section, row: m.row.row }
                    };
                    Some((geom::distance(at, p), hit, m.row.editable))
                })
                .filter(|(d, _, _)| *d <= reach)
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        nearest(false).or_else(|| nearest(true)).map(|(_, hit, editable)| (hit, editable))
    }

    /// The press of a drawing tool, first asked whether it is on the marks of the shape selected: **`None`**, it is not and the tool draws as it does; **`Some(None)`**, the press is the
    /// marks' and starts no drag (a greyed mark, the handles of an arc shown); **`Some(Some(mode))`**, the drag it starts.
    pub(in crate::edit) fn press_on_points(&mut self, cx: &Cx, p: P, tool: PenTool, ctrl: bool) -> Option<Option<Mode>> {
        if tool != PenTool::Pencil || self.points_listing().is_none_or(|l| l.vertex_lock) {
            return None;
        }
        // The end vertex of an open path, and the first vertex of a drawn line, draw on from them (`draw.rs`), unless that vertex is the one selected.
        let selected = self.vertex_at(cx, p).is_some_and(|v| self.ui.edit.points.vertex == Some(v));
        if self.onto_at(cx, p, tool).is_some() && !selected {
            return None;
        }
        let id = *self.ui.edit.selection.first()?;
        match self.hit_at(cx, p) {
            Some((_, false)) => Some(None),
            Some((Hit::Vertex { section, row }, true)) => {
                self.ui.edit.points.vertex = Some((section, row));
                Some(Some(Mode::Points(PointsMode::Vertex { id, section, row })))
            }
            Some((Hit::Control { section, row }, true)) if ctrl && self.is_elliptical(section, row) => {
                self.ui.edit.points.ecc = Some((section, row));
                Some(None)
            }
            Some((Hit::Control { section, row }, true)) => Some(Some(Mode::Points(PointsMode::Bend { id, section, row }))),
            Some((Hit::Handle { section, row, handle }, true)) => Some(Some(Mode::Points(PointsMode::Eccentricity { id, section, row, handle }))),
            None if ctrl && self.near_outline(cx, id, p) => Some(Some(Mode::Points(PointsMode::Add { id }))),
            None => None,
        }
    }

    /// Whether the row of the listing is an elliptical arc (it has an ellipse).
    fn is_elliptical(&self, section: u32, row: u32) -> bool {
        self.points_listing().is_some_and(|l| ellipse_of(l, section, row).is_some())
    }

    /// Whether a place is within reach of the outline of shape `id` (Ctrl+click adds a vertex only there).
    fn near_outline(&self, cx: &Cx, id: u32, p: P) -> bool {
        self.session.document().is_some_and(|doc| engine::on_outline(doc, cx.page, id, p, cx.reach(HIT_REACH)))
    }

    /// The vertex a drag with the pointer at `now` lands on, and the marks the snap drew: where the vertex goes (snapped as a place is, the shape's own other vertices too).
    pub(in crate::edit) fn land_points(&mut self, cx: &Cx, g: &Gesture, mode: PointsMode, out: &mut Landing) {
        out.snap = false;
        match mode {
            PointsMode::Vertex { .. } => {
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
                let from = self.points_listing().and_then(|l| row_of(l, section, row)).map(|r| r.at);
                if from.is_some_and(|f| (f.0 - to.0).abs() < NO_CHANGE && (f.1 - to.1).abs() < NO_CHANGE) {
                    return;
                }
                let params = json!({"id": id, "section": section, "row": row, "x": inch(to.0), "y": inch(to.1), "page": page});
                self.points_command("shape.vertex_move", &params, id, cx);
            }
            PointsMode::Bend { id, section, row } => {
                let to = gesture.landing.vertex.unwrap_or(gesture.now);
                let from = self.points_listing().and_then(|l| row_of(l, section, row)).and_then(|r| r.control);
                if from.is_some_and(|f| (f.0 - to.0).abs() < NO_CHANGE && (f.1 - to.1).abs() < NO_CHANGE) {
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
        (points.vertex, points.ecc) = (None, None);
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
            Hit::Vertex { section, row } | Hit::Control { section, row } | Hit::Handle { section, row, .. } => (section, row),
        };
        row_of(listing, section, row).and_then(|r| r.reason.clone()).map(|why| (TipThing::Mark { page: cx.page, section, row }, why))
    }

    /// The cursor over a mark the Pencil would take hold of.
    pub(in crate::edit) fn points_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        let (_, editable) = self.hit_at(cx, p)?;
        Some(if editable { CursorIcon::PointingHand } else { CursorIcon::NotAllowed })
    }

    /// Paints the marks: a square at each vertex and a round mark at the middle of each segment, the vertex selected filled, a mark the engine will not edit grey, and the two
    /// handles of the arc whose eccentricity shows.
    pub(in crate::edit) fn paint_vertex_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let (Some(listing), true) = (self.points_listing(), self.ui.edit.text.is_none()) else { return };
        let moving = self.ui.edit.gesture.as_ref().filter(|g| g.active);
        if moving.is_some_and(|g| matches!(g.mode, Mode::Draw { .. })) {
            return;
        }
        for m in marks(listing) {
            let selected = self.ui.edit.points.vertex == Some((m.section, m.row.row));
            if !m.closing {
                paint_vertex(painter, t, cx.screen_at(m.row.at), selected, m.lit);
            }
            if let Some(control) = m.control {
                paint_control(painter, t, cx.screen_at(control), m.row.editable);
            }
        }
        if let Some((section, row)) = self.ui.edit.points.ecc
            && let Some(e) = ellipse_of(listing, section, row)
        {
            let editable = row_of(listing, section, row).is_some_and(|r| r.editable);
            paint_handles(painter, t, cx, &e, editable);
        }
    }

    /// Names each vertex to a screen reader "vertex n of m" with its point in the page's measurement unit, and says which is selected. The nodes only read: they
    /// take no pointer and no keyboard focus, so the keys of the drawing stay the drawing's.
    pub(crate) fn points_accessibility(&self, ui: &Ui, cx: &Cx) {
        let Some(listing) = self.points_listing() else { return };
        let vertices: Vec<Mark<'_>> = marks(listing).filter(|m| !m.closing).take(MOST_NODES).collect();
        let total = vertices.len();
        let unit = cx.settings.ruler_unit;
        for (i, m) in vertices.iter().enumerate() {
            let at = cx.screen_at(m.row.at);
            if !(at.x.is_finite() && at.y.is_finite()) {
                continue;
            }
            let selected = self.ui.edit.points.vertex == Some((m.section, m.row.row));
            let (x, y) = (length_text(m.row.at.0, unit), length_text(m.row.at.1, unit));
            // i18n: What a screen reader says of a vertex of a path. {n}: its place; {total}: how many there are; {x} and {y}: where it is.
            let form = tl!("vertex {n} of {total}, at {x}, {y}");
            let name = filled(form, &[("n", &(i + 1).to_string()), ("total", &total.to_string()), ("x", &x), ("y", &y)]);
            let id = egui::Id::unique(("edit-point", listing.id, m.section, m.row.row));
            let rect = Rect::from_center_size(at, vec2(2.0 * VERTEX_HALF, 2.0 * VERTEX_HALF));
            ui.interact(rect, id, Sense::hover()).widget_info(|| WidgetInfo::selected(Role::ListItem, m.row.editable, selected, name.clone()));
        }
    }

    /// What `ui.inspect` tells of the marks: the shape, the vertex selected, the arc whose handles show and each mark (`section`, `row`, `kind`, `at` in inches, `editable`).
    /// The handles say whether the vertex lock lets them be dragged. `null` when the Pencil shows none.
    pub(crate) fn points_state(&self) -> Value {
        let Some(listing) = self.points_listing() else { return Value::Null };
        let list: Vec<Value> = marks(listing)
            .flat_map(|m| {
                let mut out = Vec::new();
                if !m.closing {
                    out.push(json!({"section": m.section, "row": m.row.row, "kind": "vertex", "at": [inch(m.row.at.0), inch(m.row.at.1)], "editable": m.row.editable}));
                }
                if let Some(c) = m.control {
                    out.push(json!({"section": m.section, "row": m.row.row, "kind": "control", "at": [inch(c.0), inch(c.1)], "editable": m.row.editable}));
                }
                out
            })
            .collect();
        let handles = self.ui.edit.points.ecc.and_then(|(s, r)| {
            let e = ellipse_of(listing, s, r)?;
            let editable = row_of(listing, s, r).is_some_and(|r| r.editable);
            Some(json!({
                "centre": [inch(e.centre.0), inch(e.centre.1)],
                "major": [inch(e.major.0), inch(e.major.1)],
                "minor": [inch(e.minor.0), inch(e.minor.1)],
                "editable": editable
            }))
        });
        json!({"shape": listing.id, "vertex": self.ui.edit.points.vertex, "ecc": self.ui.edit.points.ecc, "handles": handles, "marks": list})
    }
}

/// The marks of a listing, the hidden sections left out and at most [`MOST_MARKS`] of them.
fn marks(listing: &Listing) -> impl Iterator<Item = Mark<'_>> {
    let locked = listing.vertex_lock;
    listing
        .sections
        .iter()
        .filter(|section| !section.no_show)
        .flat_map(move |section| {
            let last = section.rows.len().saturating_sub(1);
            section.rows.iter().enumerate().map(move |(i, row)| Mark {
                section: section.section,
                row,
                closing: section.closed && last > 0 && i == last,
                control: row.control.filter(|_| !locked),
                lit: row.editable || locked,
            })
        })
        .take(MOST_MARKS)
}

fn has_row(listing: &Listing, section: u32, row: u32) -> bool {
    row_of(listing, section, row).is_some()
}

/// The row `row` of the section `section` of a listing.
fn row_of(listing: &Listing, section: u32, row: u32) -> Option<&ListedRow> {
    listing.sections.iter().find(|s| s.section == section)?.rows.iter().find(|r| r.row == row)
}

/// The ellipse of an elliptical arc row.
fn ellipse_of(listing: &Listing, section: u32, row: u32) -> Option<Ellipse> {
    row_of(listing, section, row)?.ellipse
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

/// A vertex: a square, filled where the vertex is selected, grey where it takes no edit.
fn paint_vertex(painter: &Painter, t: &Tokens, at: Pos2, selected: bool, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let ink = if editable { t.select_frame } else { t.select_box };
    let fill = if selected && editable { t.select_frame } else { t.handle_fill };
    let square = Rect::from_center_size(at, vec2(2.0 * VERTEX_HALF, 2.0 * VERTEX_HALF));
    painter.rect(square, egui::CornerRadius::ZERO, fill, Stroke::new(1.5, ink), egui::StrokeKind::Middle);
}

/// The control point of a segment: a round mark.
fn paint_control(painter: &Painter, t: &Tokens, at: Pos2, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let ink = if editable { t.bend_handle } else { t.select_box };
    painter.circle(at, CONTROL_RADIUS, t.handle_fill, Stroke::new(1.5, ink));
}

/// The two eccentricity handles of an arc: yellow diamonds on the ends of the half-axes, joined to the centre by a dashed line; grey, as the marks are, when the vertex lock
/// leaves them no drag.
fn paint_handles(painter: &Painter, t: &Tokens, cx: &Cx, e: &Ellipse, editable: bool) {
    let centre = cx.screen_at(e.centre);
    for at in [e.major, e.minor] {
        let end = cx.screen_at(at);
        if ![centre, end].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            continue;
        }
        painter.extend(clipped_dashes(painter.clip_rect(), &[centre, end], Stroke::new(1.0, t.edit_line), DASH, GAP));
        crate::edit::handles::controls::paint_control_diamond(painter, t, end, editable);
    }
}
