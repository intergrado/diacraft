//! The ends of a connector (S-R30, S-R31): where each end is, and its glue.
//!
//! * **Floating** (the style names no point): of a straight or a curved connector, where the line from the shape's centre toward the next point of the route crosses
//!   its outline ([`perimeter`]); of a right-angle one, where draw.io's bends put it ([`right_angle`]). Glued to the whole shape (`ToPart` 3), so that the engine places
//!   it by its own rule when the shape moves.
//! * **Fixed** (`exitX` and `exitY`, or `entryX` and `entryY`): that point of the box plus `Dx` and `Dy` px, turned and mirrored as draw.io does ([`Posed`]), moved to the
//!   outline when the perimeter is on, glued to the `Connection` row there or to one the reader adds. **Constrained** ([`sides`]): a floating end of a connector
//!   that reads a `portConstraint`, on the side draw.io takes, by point glue, so that it stays on that side when the shape moves. **On a stem**, the line of a
//!   lifeline below its head: any floating end, by point glue, so that each message keeps its height when the lifeline moves.
//! * **On another connector** ([`onto`](super::onto)), placed before these. **Free**: at its own point, with no glue. An end that names no shape is
//!   free at its point, the nearest waypoint, the other end or the page's origin, and is counted in `drawio_end_unresolved`.

mod conn;
mod given;
mod looped;
mod placing;
mod right_angle;
mod sides;
mod tgt;
mod which;

pub use right_angle::{EndBox, orthogonal_route};

use crate::model::Builder;
pub(in crate::model) use conn::Conn;
pub(in crate::model) use given::Given;
use placing::Placing;
use right_angle::{Bends, RightAngle};
use sides::Other;
use std::collections::hash_map::Entry;
use tgt::Tgt;
pub(in crate::model) use which::Which;

use super::edges::Page;
use super::perimeter::{self, Outline, Rim, Xf};
use super::points::{Cp, Grid, Posed, outward};
use super::route::{self, Axis};
use crate::error::DrawioError;
use crate::model::figures::outlines::Family;
use crate::model::figures::stencil;
use crate::model::passes::shapes::{Turned, figure_of};
use crate::model::passes::walk::Walk;
use crate::read::cells::{CellId, Graph, Link, Role};
use crate::read::geom::{Pt, clamp_px};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

const NORTH: u8 = 1;
const SOUTH: u8 = 2;
const EAST: u8 = 4;
const WEST: u8 = 8;

/// The longest value of a port constraint that is looked at, in characters.
const MOST_CONSTRAINT_CHARS: usize = 256;

const BOTH: [Which; 2] = [Which::Source, Which::Target];

/// What an end is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Glue {
    /// Nothing: plain values.
    Free,
    /// The whole of the shape with this `ID`.
    Whole(u32),
    /// Row `IX` of the shape's `Connection` section: the shape's `ID` and the row.
    Point(u32, u32),
}

/// An end, placed.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct End {
    /// Where it is on the page, in px.
    pub(in crate::model) at: Pt,
    pub(in crate::model) glue: Glue,
    /// The axis the route leaves along (a source) or arrives along (a target) when the end is fixed on a side: the axis of that side's normal.
    pub(in crate::model) axis: Option<Axis>,
    /// Whether the end has a place of the file's: false for an unresolved end that has no point, which has the place a guess gives it.
    pub(in crate::model) placed: bool,
}

/// The two ends of a connector, and which of them name no shape and hold no place of their own.
pub(in crate::model) struct Resolved {
    pub(in crate::model) ends: [End; 2],
    pub(in crate::model) unresolved: [bool; 2],
    /// draw.io's bends of an edge style or a loop, which are the route in place of the waypoints; `None` for a connector whose route runs through its waypoints, and
    /// for one that the engine routes.
    bends: Option<Vec<Pt>>,
}

/// What a connector's cells say about one end.
struct Spec<'a> {
    tgt: Option<Tgt<'a>>,
    /// The place `exitX` and `exitY` (or `entryX` and `entryY`) name, in the shape's own frame.
    fixed: Option<Cp>,
    /// The sides of the page the end may use, as bits of [`port_sides`]; 0 for any, and for a connector that reads none.
    sides: u8,
    /// The side of the parent's box a port is on, when an entity-relation end names a shape placed by shares of it.
    port_half: Option<u8>,
    /// The end's own point, on the page.
    point: Option<Pt>,
    unresolved: bool,
}

/// What the ends of a connector are placed against: the page's cells and what the first pass made of them.
pub(in crate::model) struct Ctx<'a> {
    pub(in crate::model) graph: &'a Graph,
    pub(in crate::model) walk: &'a Walk,
}

impl Resolved {
    /// The points the route runs through between the two ends: those that stand in place of the waypoints, else the waypoints `mids`.
    pub(in crate::model) fn way<'a>(&'a self, mids: &'a [Pt]) -> &'a [Pt] {
        self.bends.as_deref().unwrap_or(mids)
    }

    /// Whether the route is draw.io's own: it runs straight through its bends, and the engine does not make it again.
    pub(in crate::model) fn drawn(&self) -> bool {
        self.bends.is_some()
    }
}

impl Page {
    /// Whether the cell is a group: whether any child of it is a shape, a port or a connector, or a cell that is neither and holds one (such a cell hands its own to its parent). Each shape's
    /// children are looked at once, whatever number of connectors ask; the cells looked at are charged.
    pub(in crate::model) fn is_group(&mut self, reading: &mut Reading<'_>, graph: &Graph, cid: CellId) -> Result<bool, DrawioError> {
        if let Some(known) = self.groups.get(&cid.index()) {
            return Ok(*known);
        }
        let mut found = false;
        let mut stack = vec![cid];
        'scan: while let Some(top) = stack.pop() {
            for child in graph.children(top) {
                reading.charge(Unit::ModelCells, 1)?;
                match graph.cell(*child).map(|c| c.role) {
                    Some(Role::Shape | Role::Port | Role::Connector) => {
                        found = true;
                        break 'scan;
                    }
                    Some(Role::Neither) => stack.push(*child),
                    _ => {}
                }
            }
        }
        self.groups.insert(cid.index(), found);
        Ok(found)
    }
}

impl Builder {
    /// Whether the source of the connector with `style`, attached at `source`, is fixed at the middle of its shape's bottom side on the page, as the ends place it.
    pub(in crate::model) fn source_at_bottom_middle(
        reading: &mut Reading<'_>,
        page: &mut Page,
        cx: &Ctx<'_>,
        source: Link,
        style: &Style,
    ) -> Result<bool, DrawioError> {
        let Link::Cell(cid) = source else { return Ok(false) };
        Ok(Self::target(reading, page, cx, cid)?.is_some_and(|tgt| exit_at_bottom_middle(style, &tgt)))
    }

    /// The shape that cell `cid` is, for an end to name: `None` for a cell that is no shape (a layer, a connector, a label, a cell with neither flag, one left out).
    fn target<'a>(reading: &mut Reading<'_>, page: &mut Page, cx: &Ctx<'a>, cid: CellId) -> Result<Option<Tgt<'a>>, DrawioError> {
        let Some(cell) = cx.graph.cell(cid) else { return Ok(None) };
        if !matches!(cell.role, Role::Shape | Role::Port) {
            return Ok(None);
        }
        let i = cid.index();
        let (Some(place), Some(Some(style))) = (cx.walk.places.get(i), cx.walk.styles.get(i)) else { return Ok(None) };
        let style: &Style = style;
        // A cell with a picture that is not a picture shape is a group of itself and the picture.
        let pictured = style.text(Key::Image).is_some() && Family::of(style.text(Key::Shape)) != Family::Image;
        let group = pictured || page.is_group(reading, cx.graph, cid)?;
        let flip = if group { (false, false) } else { style.flips() };
        let box_xf = Xf { centre: place.rect.centre(), w: place.rect.width, h: place.rect.height, rotation: place.rotation, flip };
        // An annotation turned by `direction` has its points where draw.io turns them to: in the frame it is drawn in, turned, with the flips changed about.
        let turned = Turned::of(style, group);
        let xf = match turned {
            Some(turned) => {
                let (w, h) = turned.size((place.rect.width, place.rect.height));
                Xf { w, h, rotation: place.rotation + turned.degrees(), flip: turned.flips(flip), ..box_xf }
            }
            None => box_xf,
        };
        // A library shape drawn as a figure has the figure's outline; any other has the one its name says.
        let family = figure_of(style, group).map_or_else(|| Family::of(style.text(Key::Shape)), |(_, family)| family);
        // The points are the shape's own cell's, not its front cell's.
        let posed = Posed::of(cx.walk.fronts.get(&i).map_or(style, |front| front.own.as_ref()), group);
        Ok(Some(Tgt { index: i, id: place.id, cell, style, family, group, xf, posed, rect: place.rect }))
    }

    /// What the connector's cells say about the end `which` of a connector of `kind`.
    fn spec<'a>(
        reading: &mut Reading<'_>,
        page: &mut Page,
        cx: &Ctx<'a>,
        conn: &Conn<'_>,
        which: Which,
        kind: Option<RightAngle>,
    ) -> Result<Spec<'a>, DrawioError> {
        let (cell, style) = (conn.cell, conn.style);
        let geometry = cell.geometry.as_deref();
        let (link, own_point, keys, constraint) = match which {
            Which::Source => (
                cell.source,
                geometry.and_then(|g| g.source_point),
                (Key::ExitX, Key::ExitY, Key::ExitDx, Key::ExitDy, Key::ExitPerimeter),
                Key::SourcePortConstraint,
            ),
            Which::Target => (
                cell.target,
                geometry.and_then(|g| g.target_point),
                (Key::EntryX, Key::EntryY, Key::EntryDx, Key::EntryDy, Key::EntryPerimeter),
                Key::TargetPortConstraint,
            ),
        };
        let point = own_point.map(|p| Pt { x: clamp_px(conn.frame.x + p.x), y: clamp_px(conn.frame.y + p.y) });
        let tgt = match link {
            Link::Cell(cid) => Self::target(reading, page, cx, cid)?,
            Link::None | Link::Missing => None,
        };
        let Some(tgt) = tgt else {
            // No shape: free at its point; an end that names a cell or a missing one is unresolved, and so is one that names nothing and has no point.
            let named = !matches!(link, Link::None);
            return Ok(Spec { tgt: None, fixed: None, sides: 0, port_half: None, point, unresolved: named || point.is_none() });
        };
        let (kx, ky, kdx, kdy, kper) = keys;
        let fixed = match (style.num(kx), style.num(ky)) {
            (Some(x), Some(y)) => {
                let given = Cp { x, y, dx: style.num(kdx).unwrap_or(0.0), dy: style.num(kdy).unwrap_or(0.0), perimeter: style.flag(kper) };
                Some(tgt.posed.place(given))
            }
            _ => None,
        };
        let sides = kind.filter(|k| k.reads_sides()).map_or(0, |_| sides::allowed(tgt.style, style.text(constraint)));
        let port_half = kind.filter(|k| *k == RightAngle::EntityRelation).and_then(|_| sides::port_half(cx, &tgt));
        Ok(Spec { tgt: Some(tgt), fixed, sides, port_half, point, unresolved: false })
    }

    /// Glues an end at `local` of `tgt` (px in its box, y down), whose outline is `outline`, to the row there, or to one the reader adds: the row's place is where the end is. A shape that
    /// holds as many rows as a section can has the end glued to the whole shape at the place, and says so.
    fn glue_at(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, rim: &Rim, local: Pt) -> Result<End, DrawioError> {
        let at = tgt.xf.to_page(local);
        let across = if rim.stem_holds(local) { stem_axis(tgt, rim.outline()) } else { None };
        let axis = Some(across.unwrap_or_else(|| side_axis(tgt, local)));
        if let Entry::Vacant(slot) = page.grids.entry(tgt.index) {
            let base = stencil::base(self, reading, tgt.style, tgt.cell.connectable, tgt.posed)?;
            let text_len = tgt.style.text(Key::Points).map_or(0, str::len);
            reading.charge(Unit::StyleBytes, u64::try_from(text_len).unwrap_or(u64::MAX))?;
            reading.charge(Unit::ModelItems, u64::try_from(base.count()).unwrap_or(u64::MAX).saturating_add(1))?;
            slot.insert(Grid::new(&base, &tgt.xf));
        }
        let Some(grid) = page.grids.get_mut(&tgt.index) else { return Ok(End { at, glue: Glue::Whole(tgt.id), axis, placed: true }) };
        if let Some((ix, row_at)) = grid.find(at, reading)? {
            return Ok(End { at: row_at, glue: Glue::Point(tgt.id, ix), axis, placed: true });
        }
        if grid.has_room() {
            let ix = grid.add(local, at);
            return Ok(End { at, glue: Glue::Point(tgt.id, ix), axis, placed: true });
        }
        let label = &self.label;
        reading.note_lazy(crate::model::warn::TOO_MANY_CONNECTIONS, || crate::report::page_case(label, &tgt.cell.id));
        Ok(End { at, glue: Glue::Whole(tgt.id), axis, placed: true })
    }

    /// A fixed end: the box point with its offset, moved out to the outline when the perimeter is on, glued to its row. The box is the one grown by the shape's own
    /// `perimeterSpacing` (S-R63 point 4). Also the place itself on the page, which a row within half a px of it can stand a little off.
    fn fixed_end(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, fixed: &Cp) -> Result<(End, Pt), DrawioError> {
        // The connector's own spacings do not reach a fixed end (S-R63 point 5).
        let rim = tgt.rim(0.0, false);
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(rim.outline().size()).unwrap_or(u64::MAX)))?;
        let ((left, wide), (top, high)) = tgt.grown_box();
        let point = Pt { x: clamp_px(left + fixed.x * wide + fixed.dx), y: clamp_px(top + fixed.y * high + fixed.dy) };
        let local = if fixed.perimeter || tgt.is_centre() { rim.meet(point) } else { point };
        Ok((self.glue_at(reading, page, tgt, &rim, local)?, tgt.xf.to_page(local)))
    }

    /// A floating end at `at`, a place of the page: glued to the whole shape, and on a stem to the point there, so that it keeps its height when the lifeline moves.
    fn floating_end(&mut self, reading: &mut Reading<'_>, page: &mut Page, tgt: &Tgt<'_>, rim: &Rim, at: Pt) -> Result<End, DrawioError> {
        let local = tgt.xf.to_local(at);
        if rim.stem_holds(local) {
            return self.glue_at(reading, page, tgt, rim, local);
        }
        Ok(End { at, glue: Glue::Whole(tgt.id), axis: None, placed: true })
    }

    /// The first step: the ends that are fixed, those at the middle of a shape that has no line to meet, and those that are free at a point of their own, which need nothing else to
    /// be placed.
    fn place_fixed(&mut self, reading: &mut Reading<'_>, page: &mut Page, pair: &[Spec<'_>; 2], st: &mut Placing) -> Result<(), DrawioError> {
        for w in BOTH {
            let Some(spec) = pair.get(w.index()).filter(|_| st.end(w).is_none()) else { continue };
            let placed = match (&spec.tgt, &spec.fixed, spec.point) {
                (Some(tgt), Some(fixed), _) => {
                    let (end, aim) = self.fixed_end(reading, page, tgt, fixed)?;
                    st.set_aim(w, aim);
                    Some(end)
                }
                // It stays glued to the whole shape, and the route takes it as a point, as it takes a fixed end.
                (Some(tgt), None, _) if tgt.is_centre() => Some(End { at: tgt.xf.centre, glue: Glue::Whole(tgt.id), axis: None, placed: true }),
                (None, _, Some(p)) => Some(End { at: p, glue: Glue::Free, axis: None, placed: true }),
                _ => None,
            };
            let anchor = st.aim(w).or(placed.map(|e| e.at)).or_else(|| spec.tgt.as_ref().map(|t| t.xf.centre));
            st.set(w, placed, anchor);
        }
        Ok(())
    }

    /// The third step: the other floating ends, which aim at what the ones before them found: the target first, then the source, which aims at the target's end. The ends of a loop
    /// aim at its bends; a loop draw.io gives no bends to leaves the right side, by its upper and lower quarters ([`perimeter::loop_end`]).
    fn place_floating(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        (conn, bends): (&Conn<'_>, Option<&Bends>),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        for w in [Which::Target, Which::Source] {
            let Some(spec) = pair.get(w.index()) else { continue };
            let Some(tgt) = spec.tgt.as_ref().filter(|_| st.end(w).is_none()) else { continue };
            let rim = tgt.rim(conn.spacing(w), conn.in_line());
            reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(rim.outline().size()).unwrap_or(u64::MAX)))?;
            let aim = bends.filter(|_| conn.looped).and_then(|b| b.aim(w == Which::Source));
            let at = if conn.looped && aim.is_none() {
                perimeter::loop_end(&tgt.outline(), tgt.xf, w == Which::Target)
            } else {
                // Where the outline is met for the place the end aims at.
                tgt.xf.to_page(rim.meet(tgt.xf.to_local(aim.unwrap_or_else(|| st.toward(conn, w, tgt)))))
            };
            let end = self.floating_end(reading, page, tgt, &rim, at)?;
            // The other end aims at this one as it is found.
            st.set(w, Some(end), Some(end.at));
        }
        Ok(())
    }

    /// Places the two ends of the connector `conn`: see the module's rules. `given` are the ends that were placed on another connector, which the others aim at.
    /// Each end is charged to `Unit::ModelItems` before it is placed: its steps and the pieces of the outline it walks.
    pub(in crate::model) fn resolve_ends(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        cx: &Ctx<'_>,
        conn: &Conn<'_>,
        given: [Option<Given>; 2],
    ) -> Result<Resolved, DrawioError> {
        let kind = RightAngle::of(conn);
        let pair = [Self::spec(reading, page, cx, conn, Which::Source, kind)?, Self::spec(reading, page, cx, conn, Which::Target, kind)?];
        let mut unresolved = [pair.first().is_some_and(|s| s.unresolved), pair.get(1).is_some_and(|s| s.unresolved)];
        let mut st = Placing::default();
        for (w, given) in BOTH.into_iter().zip(given) {
            if let Some(given) = given {
                st.set_given(w, given);
                if let Some(slot) = unresolved.get_mut(w.index()) {
                    *slot = false;
                }
            }
        }
        self.place_fixed(reading, page, &pair, &mut st)?;
        let on_bottom = match pair.get(Which::Source.index()) {
            Some(Spec { tgt: Some(tgt), fixed: Some(fixed), .. }) => route::at_bottom_middle(*fixed, tgt.xf.flip.1),
            _ => false,
        };
        // draw.io draws no line for some loops: the floating end lies on the fixed point. Others it routes to the middle of the bottom side.
        if route::draws_nothing(conn.style, conn.same_shape(), conn.mids.len(), on_bottom)
            && let Some(source) = st.end(Which::Source)
        {
            st.set(Which::Target, Some(source), Some(source.at));
        } else if route::routes_to_bottom(conn.style, conn.same_shape(), conn.mids.len(), on_bottom)
            && let Some(tgt) = pair.get(Which::Target.index()).and_then(|spec| spec.tgt.as_ref())
        {
            let below = Cp { x: 0.5, y: if tgt.xf.flip.1 { 0.0 } else { 1.0 }, dx: 0.0, dy: 0.0, perimeter: false };
            let (end, aim) = self.fixed_end(reading, page, tgt, &below)?;
            st.set_aim(Which::Target, aim);
            st.set(Which::Target, Some(end), Some(aim));
        }
        let bends = match kind {
            Some(kind) => self.place_right_angle(reading, page, &pair, conn, kind, &mut st)?,
            None => None,
        };

        let bends = match bends {
            None if conn.looped => loop_bends(&pair, conn, &st),
            other => other,
        };
        self.place_floating(reading, page, &pair, (conn, bends.as_ref()), &mut st)?;
        // Last the ends with no place: the first waypoint or the last, else the other end's place, else the page's origin.
        for w in BOTH {
            if st.end(w).is_none() {
                let at = conn.way_ref(w).or(st.end(w.other()).map(|e| e.at)).unwrap_or_default();
                st.set(w, Some(End { at, glue: Glue::Free, axis: None, placed: false }), None);
            }
        }
        let [Some(first), Some(second)] = st.ends else { return Err(DrawioError::too_complex("A connector's ends could not be placed.")) };
        let through = !conn.mids.is_empty() || conn.style.flag(Key::Curved);
        let bends = bends.map(|b| b.finish(first.at, second.at, through));
        Ok(Resolved { ends: [first, second], unresolved, bends })
    }
}

/// draw.io's bends of a loop: with both ends placed, the straight line through the waypoints; else two bends beside the source's shape. `None` for one with no shape to measure by,
/// and where `segment` is no number.
fn loop_bends(pair: &[Spec<'_>; 2], conn: &Conn<'_>, st: &Placing) -> Option<Bends> {
    if BOTH.into_iter().all(|w| st.end(w).is_some()) {
        return Bends::squared(conn.mids.to_vec());
    }
    let tgt = pair.first().and_then(|spec| spec.tgt.as_ref())?;
    let segment = conn.style.num(Key::Segment);
    if segment.is_none() && conn.style.own_value("segment").is_some() {
        return None;
    }
    let [first, second] = looped::bends(conn.style, tgt.rect, tgt.routing_centre(), conn.mids.first().copied(), segment.unwrap_or(conn.grid));
    Bends::squared(vec![first, second])
}

/// Whether the fixed exit point of `style` is the middle of the bottom side of `tgt` on the page: placed as the ends themselves place it, after the shape's direction and flips.
fn exit_at_bottom_middle(style: &Style, tgt: &Tgt<'_>) -> bool {
    let (Some(x), Some(y)) = (style.num(Key::ExitX), style.num(Key::ExitY)) else { return false };
    let dx = style.num(Key::ExitDx).unwrap_or(0.0);
    let dy = style.num(Key::ExitDy).unwrap_or(0.0);
    let perimeter = style.flag(Key::ExitPerimeter);
    route::at_bottom_middle(tgt.posed.place(Cp { x, y, dx, dy, perimeter }), tgt.xf.flip.1)
}

/// The sides a `portConstraint` value allows (S-R30): `north`, `south`, `east` and `west` are looked for anywhere in it (at most its first 256 characters), and 0 is returned when it holds
/// none of them or all four, which is no constraint.
pub(in crate::model) fn port_sides(text: &str) -> u8 {
    let cut = text.char_indices().nth(MOST_CONSTRAINT_CHARS).map_or(text.len(), |(i, _)| i);
    let seen = text.get(..cut).unwrap_or(text);
    let mut bits = 0u8;
    for (word, bit) in [("north", NORTH), ("south", SOUTH), ("east", EAST), ("west", WEST)] {
        if seen.contains(word) {
            bits |= bit;
        }
    }
    if bits == NORTH | SOUTH | EAST | WEST { 0 } else { bits }
}

/// The axis on the page of a leg that stands at a right angle to the stem of `tgt`; `None` for a stem of no length and for every other outline.
fn stem_axis(tgt: &Tgt<'_>, outline: &Outline) -> Option<Axis> {
    let Outline::Stem { from, to } = *outline else { return None };
    let (dx, dy) = tgt.xf.dir_to_page(to.x - from.x, to.y - from.y);
    (dx != 0.0 || dy != 0.0).then_some(if dx.abs() > dy.abs() { Axis::Upright } else { Axis::Level })
}

/// The side an end that is at `local` of the shape is on, as the axis of that side's normal on the page.
fn side_axis(tgt: &Tgt<'_>, local: Pt) -> Axis {
    let (dx, dy_up) = outward(local, tgt.xf.w, tgt.xf.h);
    let (px, py) = tgt.xf.dir_to_page(dx, -dy_up);
    if px.abs() >= py.abs() { Axis::Level } else { Axis::Upright }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/ends/tests.rs"]
mod tests;
