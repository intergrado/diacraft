//! What the end of a line let go at a place is glued to, by the Glue settings of the drawing: a connection point, a vertex, a handle or the edge of a shape,
//! a place on a line, the whole of a shape or a guide. What each box makes of a shape there is the engine's ([`EndBoxes`]).

use diacraft_engine::draw::{End, EndBoxes, LetGo, line_kinds, vertex_near};
use diacraft_engine::snap::hold::EndGuides;

use super::Target;
use crate::app::DiacraftApp;
use crate::edit::drags::snapping::PointSnap;
use crate::edit::geom::{self, P};
use crate::edit::scene::{Item, Kind};
use crate::edit::{Cx, HIT_REACH, POINT_REACH, Tool};

/// How much farther than its strength the edge of a shape is met, in screen points: a pointer is on whole pixels, and the edge is not.
const HALF_PIXEL: f32 = 0.5;

/// How far the places of a shape take an end, in screen points.
#[derive(Clone, Copy, Debug)]
struct Pull {
    /// The vertices and the handles.
    points: f32,
    /// The edge; `None` where it takes none.
    edge: Option<f32>,
    /// Whether a corner takes a connector's end for any box that is ticked, and not only for those that make it a target. With Shape vertices ticked it glues the end there instead.
    corners: bool,
    /// Whether the path of a line and of a connector takes the end here, as the edge of a shape does. Where not, the snap has the end that is nearest to one: it says whether a vertex of the
    /// path goes before the glue.
    lines: bool,
}

impl DiacraftApp {
    /// What a connector end dropped at `p` would be glued to: the connection point within reach, else what the other boxes under Glue to make of the shape near it (`pulled_to`), else the shape
    /// under it, else nothing.
    ///
    /// **The document's Glue settings decide, as they do for the engine's `snap`**: with the Glue switch off nothing is glued (the
    /// end is free, and is snapped as a free end is); a connection point is taken only with glue to connection points on (`glue_connection_points`, flag
    /// 8 of `GlueSettings`, the option `snap` glues a free end to a point by); and **the whole of a shape only with that option on, but at a corner** (ours, no
    /// specification says which option governs glue to the whole of a shape). An end is free on a shape that takes no glue there ([`Target::taken`]).
    pub(in crate::edit) fn target_at(&self, cx: &Cx, p: P) -> Target {
        self.end_target(cx, p, None, false, false)
    }

    /// [`DiacraftApp::target_at`] for the end of a connector that is being dragged or made, which may be let go on **another connector or a line** (the project rule: the
    /// same switches as a connection point, since the engine makes one for it): the connection point within reach (a connector's own points count, and win), else the point of
    /// the path of the connector under the pointer nearest it. `moving` is the connector whose end is dragged, which is never its own target.
    pub(in crate::edit) fn target_ending(&self, cx: &Cx, p: P, moving: Option<u32>) -> Target {
        self.end_target(cx, p, moving, true, false)
    }

    /// What a drag from an AutoConnect arrow of shape `from` joins at `p`. With the Glue switch off it still joins as a command of its own: a connection point within reach or
    /// the whole of a shape as before, and no edge. With Glue on the boxes under Glue to decide, as for the Connector tool's end. With Alt held the Connector tool's rule applies.
    pub(in crate::edit) fn joining_target(&self, cx: &Cx, p: P, from: u32, alt: bool) -> Target {
        let doc = self.session.document();
        if alt {
            return self.target_ending(cx, p, Some(from)).joined(doc, cx.page, from, p);
        }
        if self.snap_settings_now().is_some_and(|s| s.glue) {
            return self.end_target(cx, p, Some(from), false, true);
        }
        self.target_near_with(cx, p, Some(from), false, false, POINT_REACH).joined(doc, cx.page, from, p)
    }

    /// What an end let go at `p` is glued to by the Glue settings of the drawing: a connection point, a vertex, a handle or the edge of a shape, a place on a connector or a line,
    /// the whole of a shape or a guide. With `joining` the end is that of a connector a drag from an AutoConnect arrow joins: it takes a drawn line whole, and joins only what a
    /// connector may join ([`Target::joined`]).
    pub(in crate::edit) fn end_target(&self, cx: &Cx, p: P, moving: Option<u32>, along: bool, joining: bool) -> Target {
        let Some(settings) = self.snap_settings_now().filter(|s| s.glue) else { return Target::Free(p) };
        let near = if settings.glue_connection_points {
            if joining {
                self.target_near_with(cx, p, moving, false, false, POINT_REACH)
            } else {
                self.target_near_with(cx, p, moving, along, true, POINT_REACH)
            }
        } else {
            Target::Free(p)
        };
        let (points, edge) = (f32::from(settings.strength.points), f32::from(settings.strength.geometry) + HALF_PIXEL);
        let on_line = |id: u32| self.session.document().is_some_and(|doc| diacraft_engine::draw::pen::is_drawn_line(doc, cx.page, id));
        let on_shape = match near {
            Target::Point { .. } => None,
            // On a line that lies over a shape the end of a connector is on the line, but for a vertex that takes it as it takes the end of a line.
            Target::Along { .. } if !settings.glue_vertices && !self.ends_a_line(cx, moving) => None,
            Target::Along { .. } => self.pulled_to(cx, p, moving, Pull { points, edge: None, corners: false, lines: false }),
            // A drag from an arrow takes a drawn line as a whole, and the pointer puts its loose end on the line.
            Target::Shape(id) if joining && on_line(id) => None,
            // The shape in front is taken as a whole already, and one behind it has no say in its corners.
            Target::Shape(_) => self.pulled_to(cx, p, moving, Pull { points, edge: Some(edge), corners: false, lines: false }),
            // The near target is never one of guides: those are found where the end lands ([`DiacraftApp::landed_end`]).
            Target::Free(_) | Target::Guides { .. } => self.pulled_to(cx, p, moving, Pull { points, edge: Some(edge), corners: true, lines: false }),
        };
        let target = on_shape.unwrap_or(near);
        let doc = self.session.document();
        if joining && let Some(from) = moving {
            return target.joined(doc, cx.page, from, p);
        }
        target.taken(doc, cx.page, p)
    }

    /// The connection point an end is **on** at `p`, within the reach that hits a line (`HIT_REACH`, less than the `POINT_REACH` a connector's end is taken from, and less than the
    /// pull of a connection point that the engine's snap has without Alt), or what the other boxes under Glue to make of the shape it is on so, as a drawing tool's end is glued while Alt holds
    /// every pull off: `None` with the Glue switch or the option of each off, on a shape whose layers allow no glue, and on a page that is not read yet. `except` is a shape
    /// that is never the answer.
    pub(in crate::edit) fn point_under(&self, cx: &Cx, p: P, except: Option<u32>) -> Option<Target> {
        let settings = self.snap_settings_now().filter(|s| s.glue)?;
        if settings.glue_connection_points
            && let point @ Target::Point { .. } =
                self.target_near_with(cx, p, except, true, false, HIT_REACH).taken(self.session.document(), cx.page, p)
        {
            return Some(point);
        }
        self.pulled_to(cx, p, except, Pull { points: HIT_REACH, edge: Some(HIT_REACH), corners: true, lines: true })
    }

    /// What the end that the snap put at `snapped`, with the pointer at `p`, is glued to, the guides that hold it, or free at it: what a shape takes goes before a guide. `moving` is
    /// the line whose end is dragged, `None` for one that is being drawn.
    pub(super) fn landed_end(&self, cx: &Cx, snapped: &PointSnap, p: P, moving: Option<u32>) -> Target {
        if let Some((id, index)) = snapped.glued {
            return Target::Point { id, index, at: snapped.at }.taken(self.session.document(), cx.page, snapped.at);
        }
        let on_shape = snapped.on.and_then(|id| self.glued_on(cx, (id, snapped.at), p, moving));
        // The end of a line in a group is held by no guide, and that of a connector by no guide point.
        let on_the_page =
            |id: u32| self.session.document().and_then(|doc| doc.page(cx.page)).is_some_and(|page| page.shapes.iter().any(|s| s.id == id));
        let takes = |by: &EndGuides| moving.is_none_or(on_the_page) && (by.holds_a_connector() || self.ends_a_line(cx, moving));
        let held = || snapped.guides.filter(takes).map(|by| Target::Guides { by, at: snapped.at });
        on_shape.or_else(held).unwrap_or(Target::Free(snapped.at))
    }

    /// Whether the end is that of a line and not of a connector: the end of what a drawing tool draws, or of the shape `moving` when no program routes it.
    fn ends_a_line(&self, cx: &Cx, moving: Option<u32>) -> bool {
        match moving {
            Some(id) => self.session.document().is_some_and(|doc| line_kinds(doc, cx.page, &[id]).1),
            None => matches!(self.ui.edit.tool, Tool::Draw(_)),
        }
    }

    /// The boxes under Glue to that are ticked, for the end of the line or the connector `moving`.
    fn end_boxes(&self, cx: &Cx, moving: Option<u32>) -> Option<EndBoxes> {
        Some(EndBoxes::of(&self.snap_settings_now()?, !self.ends_a_line(cx, moving)))
    }

    /// What the ticked boxes under Glue to make of the shape nearest `p`, each within its reach by `pull`: the vertex, the handle and the edge, in that order, as the engine's snap pulls an end.
    /// The first that takes the end has it.
    fn pulled_to(&self, cx: &Cx, p: P, except: Option<u32>, pull: Pull) -> Option<Target> {
        let (doc, boxes) = (self.session.document()?, self.end_boxes(cx, except)?);
        let glued = |place: Option<(u32, P)>| place.and_then(|place| self.glued_on(cx, place, p, except));
        let vertex = || {
            let corner = (pull.corners && boxes.takes_corners()).then_some(f32::from(EndBoxes::CORNER_PIXELS));
            let reach = boxes.vertices.then_some(pull.points).into_iter().chain(corner).reduce(f32::max)?;
            self.nearest_place(cx, p, except, reach, |item, reach| vertex_near(doc, cx.page, item.id, p, reach))
        };
        let handle =
            || if boxes.handles { self.nearest_place(cx, p, except, pull.points, |item, reach| nearest_handle(item, p, reach)) } else { None };
        let on_edge = || {
            let (reach, scene) = (pull.edge.filter(|_| boxes.geometry)?, self.ui.edit.scene.as_ref()?);
            let nearest = self.nearest_place(cx, p, except, reach, |item, reach| scene.nearest_on_path(item, p, reach));
            let is_line = |id: u32| scene.get(id).is_none_or(Item::takes_places);
            nearest.filter(|(id, _)| pull.lines || !is_line(*id))
        };
        glued(vertex()).or_else(|| glued(handle())).or_else(|| glued(on_edge()))
    }

    /// Of the places that `place` gives for the shapes near `p`, each within the reach it is told, the nearest: that of the front one of two as near. `None` where no shape that takes such glue
    /// has one. `except` is never the answer.
    fn nearest_place(&self, cx: &Cx, p: P, except: Option<u32>, points: f32, place: impl Fn(&Item, f64) -> Option<P>) -> Option<(u32, P)> {
        let scene = self.ui.edit.scene.as_ref()?;
        let reach = cx.reach(points);
        let near = scene.targets_near(p, reach).filter_map(|item| {
            let (lo, hi) = item.bounds;
            let within = p.0 >= lo.0 - reach && p.0 <= hi.0 + reach && p.1 >= lo.1 - reach && p.1 <= hi.1 + reach;
            let standing = scene.standing(item.id);
            if !within || Some(item.id) == except || standing.no_glue || standing.hidden || !scene.is_snap_target(item) {
                return None;
            }
            let at = place(item, reach)?;
            Some((geom::distance(at, p), item.id, at))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id, at)| (id, at))
    }

    /// The end at the place `on` of a shape, let go with the pointer at `p`, glued as the engine glues it by the boxes that are ticked: `None` where none of them takes it.
    fn glued_on(&self, cx: &Cx, (id, at): (u32, P), p: P, except: Option<u32>) -> Option<Target> {
        let strength = self.snap_settings_now()?.strength.geometry;
        let let_go = LetGo { pulled: at, pointer: p, pixel: cx.reach(1.0), strength };
        match self.end_boxes(cx, except)?.glue(self.session.document()?, cx.page, id, &let_go, except)? {
            End::Along { id, x, y } => Some(Target::Along { id, at: (x, y) }),
            End::Shape { id, point: None } => Some(Target::Shape(id)),
            End::Shape { .. } | End::Point { .. } => None,
        }
    }
}

/// The handle of the box of `item` nearest `p`, a corner or the middle of a side, within `reach` inches of it. A connector and a line have none.
fn nearest_handle(item: &Item, p: P, reach: f64) -> Option<P> {
    let sides = item.corners.iter().zip(item.corners.iter().cycle().skip(1));
    let middles = sides.map(|(a, b)| (a.0.midpoint(b.0), a.1.midpoint(b.1)));
    let near = item.corners.iter().copied().chain(middles).map(|at| (geom::distance(at, p), at)).filter(|(far, _)| *far <= reach);
    if item.kind == Kind::Connector { None } else { near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at)| at) }
}
