//! Places the floating ends of a right-angle connector, and gives the bends that are its route where they are draw.io's.

use super::super::{Builder, End, Glue, Other, Page, Placing, Spec, Which, side_axis, sides};
use super::terminal::Body;
use super::{IN_LINE, RightAngle, Terminal, aim, boxes, middle, segments};
use crate::error::DrawioError;
use crate::model::connectors::ends::{BOTH, Conn, EAST, WEST};
use crate::model::connectors::points::WITHIN;
use crate::model::connectors::route::Axis;
use crate::read::geom::Pt;
use crate::report::{Reading, Unit};

impl Builder {
    /// Places every floating end of the right-angle connector `conn` of the kind `kind`: on a side of its shape, or on the bend next to it. The answer is the bends that are the route
    /// in place of the waypoints: of a connector with a middle leg that has waypoints, and of one whose waypoints are moved in line with its ends on stems.
    pub(in crate::model::connectors::ends) fn place_right_angle(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        conn: &Conn<'_>,
        kind: RightAngle,
        st: &mut Placing,
    ) -> Result<Option<Vec<Pt>>, DrawioError> {
        let [first, second] = pair;
        let mut route = None;
        let terminals = [terminal(first, conn, Which::Source, st, second), terminal(second, conn, Which::Target, st, first)];
        let [source, target] = &terminals;
        match kind {
            RightAngle::Boxes => {
                let allowed = [first, second].map(|s| if s.fixed.is_none() { s.sides } else { 0 });
                let taken = boxes::sides(source, target, allowed);
                for (w, side) in BOTH.into_iter().zip(taken) {
                    self.place_on_side(reading, page, pair, w, (side, false), st)?;
                }
            }
            RightAngle::EntityRelation => {
                for w in BOTH {
                    let (Some(spec), Some(far)) = (pair.get(w.index()), pair.get(w.other().index())) else { continue };
                    let Some(tgt) = spec.tgt.as_ref() else { continue };
                    let other = Other::new(far, st.end(w.other()), st.anchor(w.other()));
                    let side = sides::entity_relation(w, spec, tgt, &other);
                    self.place_on_side(reading, page, pair, w, (side, true), st)?;
                }
            }
            RightAngle::Segments => {
                reading.charge(Unit::ModelItems, 4u64.saturating_mul(u64::try_from(conn.mids.len().saturating_add(2)).unwrap_or(u64::MAX)))?;
                let bends = segments::bends(source, target, conn.mids);
                self.place_on_bends(reading, page, pair, (&terminals, &bends), st)?;
                route = in_line_with_stems(pair, st, conn.mids);
            }
            RightAngle::Middle { top_to_bottom, overruled } => {
                reading.charge(Unit::ModelItems, 8)?;
                let bends = middle::bends(source, target, conn.mids.first().copied(), top_to_bottom, overruled);
                self.place_on_bends(reading, page, pair, (&terminals, &bends), st)?;
                if !conn.mids.is_empty() {
                    route = in_line_with_stems(pair, st, &bends).or(Some(bends));
                }
            }
        }
        Ok(route)
    }

    /// The floating end `w`, on the side `side` of its shape, in line with its centre, or level with its routing centre when `routed`: by point glue when a `portConstraint` holds it,
    /// so that it stays on that side.
    fn place_on_side(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        w: Which,
        (side, routed): (u8, bool),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let Some(spec) = pair.get(w.index()) else { return Ok(()) };
        let Some(tgt) = spec.tgt.as_ref().filter(|_| spec.fixed.is_none()) else { return Ok(()) };
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX)))?;
        let local = sides::point(tgt.xf, &outline, side, if routed { tgt.routing_centre() } else { tgt.xf.centre });
        let on_stem = outline.stem_holds(local);
        let mut end = if spec.sides == 0 && !on_stem {
            End { at: tgt.xf.to_page(local), glue: Glue::Whole(tgt.id), axis: Some(side_axis(tgt, local)), placed: true }
        } else {
            self.glue_at(reading, page, tgt, &outline, local)?
        };
        // At a corner of the box the end is still on the side it was given, so its leg leaves across it.
        if routed && !on_stem {
            end.axis = Some(if side == EAST || side == WEST { Axis::Level } else { Axis::Upright });
        }
        st.set(w, Some(end), Some(end.at));
        Ok(())
    }

    /// The floating ends on the bends next to them: with no bend the target aims at the source, and the source at the target's end.
    fn place_on_bends(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        (terminals, bends): (&[Terminal; 2], &[Pt]),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let [source, target] = terminals;
        let (from_target, from_source) = match (bends.first(), bends.last()) {
            (Some(&first), Some(&last)) => (Some(first), last),
            _ => (None, source.routing_centre()),
        };
        self.place_at_bend(reading, page, pair, (Which::Target, from_source), st)?;
        let toward = from_target.or_else(|| st.end(Which::Target).map(|e| e.at)).unwrap_or_else(|| target.routing_centre());
        self.place_at_bend(reading, page, pair, (Which::Source, toward), st)
    }

    /// The floating end `w` aiming at `toward`, glued to the whole of its shape, or to a point of a stem, with the axis of the leg that meets it.
    fn place_at_bend(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        (w, toward): (Which, Pt),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let Some(spec) = pair.get(w.index()) else { return Ok(()) };
        let Some(tgt) = spec.tgt.as_ref().filter(|_| st.end(w).is_none()) else { return Ok(()) };
        let outline = tgt.outline();
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(outline.size()).unwrap_or(u64::MAX).saturating_mul(2)))?;
        let local = aim::end(tgt.xf, &outline, toward);
        let anchor = st.anchor(w);
        if outline.stem_holds(local) {
            let end = self.glue_at(reading, page, tgt, &outline, local)?;
            st.set(w, Some(end), anchor);
            return Ok(());
        }
        let at = tgt.xf.to_page(local);
        let axis = if (at.y - toward.y).abs() < IN_LINE {
            Axis::Level
        } else if (at.x - toward.x).abs() < IN_LINE {
            Axis::Upright
        } else {
            side_axis(tgt, local)
        };
        st.set(w, Some(End { at, glue: Glue::Whole(tgt.id), axis: Some(axis), placed: true }), anchor);
        Ok(())
    }
}

/// The points `way` of a route with the first and the last moved in line with an end on a stem that they are less than half a px off, as an end is where the row it is glued to has it: the
/// file says that place in four decimals. `None` when neither moves.
fn in_line_with_stems(pair: &[Spec<'_>; 2], st: &Placing, way: &[Pt]) -> Option<Vec<Pt>> {
    let mut moved: Option<Vec<Pt>> = None;
    for w in BOTH {
        let Some((spec, end)) = pair.get(w.index()).zip(st.end(w)) else { continue };
        let on_stem = spec.fixed.is_none() && spec.tgt.as_ref().is_some_and(|tgt| tgt.is_on_stem(end.at));
        let next = match w {
            Which::Source => 0,
            Which::Target => way.len().saturating_sub(1),
        };
        let Some(&at) = way.get(next).filter(|_| on_stem) else { continue };
        let to = match end.axis {
            Some(Axis::Upright) => Pt { x: end.at.x, ..at },
            _ => Pt { y: end.at.y, ..at },
        };
        let off = (to.x - at.x).abs() + (to.y - at.y).abs();
        if off > 0.0
            && off <= WITHIN
            && let Some(slot) = moved.get_or_insert_with(|| way.to_vec()).get_mut(next)
        {
            *slot = to;
        }
    }
    moved
}

/// What the end `w` of `spec` is to the bends: the floating shape, else the place it was given, else the next point of the route or where the other end is.
fn terminal(spec: &Spec<'_>, conn: &Conn<'_>, w: Which, st: &Placing, other: &Spec<'_>) -> Terminal {
    let tgt = spec.tgt.as_ref();
    let floating = tgt.is_some() && spec.fixed.is_none() && st.end(w).is_none();
    let at = st
        .end(w)
        .map(|e| e.at)
        .or_else(|| tgt.map(|t| t.xf.centre))
        .or(spec.point)
        .or_else(|| conn.way_ref(w))
        .or_else(|| other.tgt.as_ref().map(|t| t.xf.centre))
        .or(other.point)
        .unwrap_or_default();
    let shape = tgt.map(|tgt| Body { xf: tgt.xf, rect: tgt.rect, routing_centre: tgt.routing_centre() });
    Terminal { shape, floating, at }
}
