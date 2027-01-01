//! Places the floating ends of a right-angle connector, and gives the bends that are its route where they are draw.io's.

use super::super::{Builder, End, Glue, Other, Page, Placing, Spec, Which, side_axis, sides};
use super::body::Body;
use super::{Bends, IN_LINE, RightAngle, Terminal, isometric, middle, orth, relation, segments, sequence, tidy};
use crate::error::DrawioError;
use crate::model::connectors::ends::{BOTH, Conn, EAST, WEST};
use crate::model::connectors::points::WITHIN;
use crate::model::connectors::route::Axis;
use crate::read::geom::Pt;
use crate::report::{Reading, Unit};
use crate::style::Key;

/// The jetty of an end whose own is no number, which places its side still, in px.
const JETTY: f64 = 10.0;

/// How far off the outline is measured from, for the top and the foot of a message's end.
const FAR: f64 = 100_000.0;

/// How far right of a shape its outline is measured from for a message to itself, in px.
const SELF_REACH: f64 = 30.0;

impl Builder {
    /// Places every floating end of the connector `conn` of the kind `kind`, and gives the bends that are its route in place of the waypoints: draw.io's own, or `None` for the
    /// engine to route.
    pub(in crate::model::connectors::ends) fn place_right_angle(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        pair: &[Spec<'_>; 2],
        conn: &Conn<'_>,
        kind: RightAngle,
        st: &mut Placing,
    ) -> Result<Option<Bends>, DrawioError> {
        let [first, second] = pair;
        let terminals = [terminal(first, conn, Which::Source, st, second), terminal(second, conn, Which::Target, st, first)];
        let [source, target] = &terminals;
        let waypoint = conn.mids.first().copied();
        let bends = match kind {
            RightAngle::Orthogonal => return self.place_orthogonal(reading, page, (pair, conn), &terminals, st),
            RightAngle::EntityRelation => {
                reading.charge(Unit::ModelItems, 8)?;
                return self.place_relation(reading, page, (pair, conn), &terminals, st);
            }
            RightAngle::Segments => {
                reading.charge(Unit::ModelItems, 4u64.saturating_mul(u64::try_from(conn.mids.len().saturating_add(2)).unwrap_or(u64::MAX)))?;
                segments::bends(source, target, conn.mids, !conn.style.flag(Key::Curved))
            }
            RightAngle::Middle { top_to_bottom, overruled } => {
                reading.charge(Unit::ModelItems, 8)?;
                middle::bends(source, target, waypoint, top_to_bottom, overruled)
            }
            RightAngle::Isometric => {
                reading.charge(Unit::ModelItems, 8)?;
                isometric::bends(source, target, waypoint, conn.style.text(Key::Elbow) == Some("vertical"))
            }
            RightAngle::Sequence => {
                reading.charge(Unit::ModelItems, 4u64.saturating_mul(u64::try_from(conn.mids.len().saturating_add(4)).unwrap_or(u64::MAX)))?;
                sequence::bends(&terminals, conn.mids, conn.same_shape(), |end, level| reach(pair, end, level))
            }
        };
        self.place_on_bends(reading, page, (pair, conn), (&terminals, &bends), st)?;
        let bends = in_line_with_stems(pair, st, &bends).unwrap_or(bends);
        let bends = in_line_with_rows(st, bends);
        Ok(if matches!(kind, RightAngle::Isometric | RightAngle::Sequence) { Bends::slanting(bends) } else { Bends::squared(bends) })
    }

    /// An `orthogonalEdgeStyle` connector with no waypoints: the bends, and each floating end on the bend next to it, or by point glue on the side the router took when a
    /// `portConstraint` holds it. Two points too near for the jetties are joined as through waypoints. `None`, for the engine to route, when a jetty is no number.
    fn place_orthogonal(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        (pair, conn): (&[Spec<'_>; 2], &Conn<'_>),
        terminals: &[Terminal; 2],
        st: &mut Placing,
    ) -> Result<Option<Bends>, DrawioError> {
        reading.charge(Unit::ModelItems, 16)?;
        let [source, target] = terminals;
        let own = BOTH.map(|w| orth::jetty(conn.style, w == Which::Source));
        let [mut near, mut far] = own.map(|jetty| jetty.unwrap_or(JETTY));
        if conn.same_shape() {
            near = near.max(far);
            far = near;
        }
        let points = [source, target].map(|end| (!end.floating).then_some(end.at));
        let too_near = matches!(points, [Some(a), Some(b)] if (b.x - a.x).hypot(b.y - a.y) < near + far);
        let bends = if too_near {
            segments::bends(source, target, &[], false)
        } else {
            let allowed = pair.each_ref().map(|spec| spec.sides);
            let (bends, taken) = orth::bends(terminals, [near, far], allowed);
            for ((w, side), spec) in BOTH.into_iter().zip(taken).zip(pair) {
                if spec.sides != 0 && st.end(w).is_none() {
                    self.place_on_side(reading, page, (pair, conn), w, (side.bit(), false), st)?;
                }
            }
            bends
        };
        self.place_on_bends(reading, page, (pair, conn), (terminals, &bends), st)?;
        if own.contains(&None) {
            return Ok(None);
        }
        Ok(Bends::squared(in_line_with_rows(st, in_line_with_stems(pair, st, &bends).unwrap_or(bends))))
    }

    /// An entity-relation connector: the side of each stub, the bends, and each floating end level with the bend next to it, by point glue when a `portConstraint` holds it. `None`,
    /// for the engine to route, when `segment` is no number or a bend is none.
    fn place_relation(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        (pair, conn): (&[Spec<'_>; 2], &Conn<'_>),
        terminals: &[Terminal; 2],
        st: &mut Placing,
    ) -> Result<Option<Bends>, DrawioError> {
        let left = stubs_left(pair, st);
        let stub = conn.style.num(Key::Segment);
        let bends = relation::bends(terminals, left, stub.unwrap_or(relation::STUB));
        for (w, leftward) in BOTH.into_iter().zip(left) {
            let held = pair.get(w.index()).is_some_and(|spec| spec.sides != 0);
            let next = if w == Which::Source { bends.first() } else { bends.last() };
            match next {
                Some(&toward) if !held => self.place_at_bend(reading, page, (pair, conn), (w, toward), st)?,
                _ => self.place_on_side(reading, page, (pair, conn), w, (if leftward { WEST } else { EAST }, true), st)?,
            }
        }
        let unusable = stub.is_none() && conn.style.own_value("segment").is_some();
        Ok(if unusable { None } else { Bends::slanting(in_line_with_rows(st, bends)) })
    }

    /// The floating end `w`, on the side `side` of its shape, in line with its centre, or level with its routing centre when `routed`: by point glue when a `portConstraint` holds it,
    /// so that it stays on that side.
    fn place_on_side(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        (pair, conn): (&[Spec<'_>; 2], &Conn<'_>),
        w: Which,
        (side, routed): (u8, bool),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let Some(spec) = pair.get(w.index()) else { return Ok(()) };
        let Some(tgt) = spec.tgt.as_ref().filter(|_| spec.fixed.is_none() && st.end(w).is_none()) else { return Ok(()) };
        let rim = tgt.rim(conn.spacing(w), conn.in_line());
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(rim.outline().size()).unwrap_or(u64::MAX)))?;
        let local = sides::point(tgt.xf, &rim, side, if routed { tgt.routing_centre() } else { tgt.xf.centre });
        let on_stem = rim.stem_holds(local);
        let mut end = if spec.sides == 0 && !on_stem {
            End { at: tgt.xf.to_page(local), glue: Glue::Whole(tgt.id), axis: Some(side_axis(tgt, local)), placed: true }
        } else {
            self.glue_at(reading, page, tgt, &rim, local)?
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
        (pair, conn): (&[Spec<'_>; 2], &Conn<'_>),
        (terminals, bends): (&[Terminal; 2], &[Pt]),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let [source, target] = terminals;
        let (from_target, from_source) = match (bends.first(), bends.last()) {
            (Some(&first), Some(&last)) => (Some(first), last),
            _ => (None, source.routing_centre()),
        };
        self.place_at_bend(reading, page, (pair, conn), (Which::Target, from_source), st)?;
        let toward = from_target.or(st.aim(Which::Target)).or_else(|| st.end(Which::Target).map(|e| e.at)).unwrap_or_else(|| target.routing_centre());
        self.place_at_bend(reading, page, (pair, conn), (Which::Source, toward), st)
    }

    /// The floating end `w` aiming at `toward`, glued to the whole of its shape, or to a point of a stem, with the axis of the leg that meets it.
    fn place_at_bend(
        &mut self,
        reading: &mut Reading<'_>,
        page: &mut Page,
        (pair, conn): (&[Spec<'_>; 2], &Conn<'_>),
        (w, toward): (Which, Pt),
        st: &mut Placing,
    ) -> Result<(), DrawioError> {
        let Some(spec) = pair.get(w.index()) else { return Ok(()) };
        let Some(tgt) = spec.tgt.as_ref().filter(|_| st.end(w).is_none()) else { return Ok(()) };
        let rim = tgt.rim(conn.spacing(w), conn.in_line());
        reading.charge(Unit::ModelItems, 8u64.saturating_add(u64::try_from(rim.outline().size()).unwrap_or(u64::MAX).saturating_mul(2)))?;
        let local = rim.meet(tgt.xf.to_local(toward));
        let anchor = st.anchor(w);
        if rim.stem_holds(local) {
            let end = self.glue_at(reading, page, tgt, &rim, local)?;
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

/// What the outline of the end `end` gives a message at the height `level`: where it is met from far above and below, and from the right.
fn reach(pair: &[Spec<'_>; 2], end: usize, level: f64) -> Option<sequence::Reach> {
    let tgt = pair.get(end)?.tgt.as_ref()?;
    let rim = tgt.rim(0.0, false);
    let centre = tgt.xf.centre;
    let met = |p: Pt| tgt.xf.to_page(rim.crossing(tgt.xf.to_local(p)));
    let top = met(Pt { x: centre.x, y: centre.y - FAR }).y;
    let foot = met(Pt { x: centre.x, y: centre.y + FAR }).y;
    let beside = met(Pt { x: centre.x + tgt.xf.w / 2.0 + SELF_REACH, y: level }).x;
    Some(sequence::Reach { top, foot, beside })
}

/// Which stubs of an entity-relation connector go left: a floating end by the side it takes (S-R30), a fixed one by where the other end lies, and a free one the target's left and
/// the source's right.
fn stubs_left(pair: &[Spec<'_>; 2], st: &Placing) -> [bool; 2] {
    BOTH.map(|w| {
        let (Some(spec), Some(far)) = (pair.get(w.index()), pair.get(w.other().index())) else { return false };
        // An end on another connector is left to the left.
        let Some(tgt) = spec.tgt.as_ref() else { return w == Which::Target || st.given(w).is_some() };
        let other = Other::new(far, st.end(w.other()), st.anchor(w.other()));
        match (spec.fixed.is_some() || tgt.is_centre(), spec.port_half, st.end(w)) {
            (true, Some(half), _) => half == WEST,
            (true, None, Some(own)) => {
                let compared = w == Which::Target || far.tgt.is_some();
                compared && other.right_edge().is_some_and(|x| x < own.at.x)
            }
            _ => sides::entity_relation(w, spec, tgt, &other) == WEST,
        }
    })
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

/// The points `way` of a route with a leg that is level or upright with a fixed end's own place kept so where the row the end is glued to stands a little off it.
fn in_line_with_rows(st: &Placing, mut way: Vec<Pt>) -> Vec<Pt> {
    let last = way.len().saturating_sub(1);
    for (w, next) in [(Which::Source, 0), (Which::Target, last)] {
        let (Some(aim), Some(end), Some(bend)) = (st.aim(w), st.end(w), way.get_mut(next)) else { continue };
        if (bend.x - aim.x).abs() <= tidy::IN_LINE {
            bend.x = end.at.x;
        }
        if (bend.y - aim.y).abs() <= tidy::IN_LINE {
            bend.y = end.at.y;
        }
    }
    way
}

/// What the end `w` of `spec` is to the bends: the floating shape, else the place it was given, else the next point of the route or where the other end is.
fn terminal(spec: &Spec<'_>, conn: &Conn<'_>, w: Which, st: &Placing, other: &Spec<'_>) -> Terminal {
    let tgt = spec.tgt.as_ref();
    let given = st.given(w);
    let floating = given.map_or_else(|| tgt.is_some() && spec.fixed.is_none() && st.end(w).is_none(), |given| given.floats);
    let at = st
        .aim(w)
        .or_else(|| st.end(w).map(|e| e.at))
        .or_else(|| tgt.map(|t| t.xf.centre))
        .or(spec.point)
        .or_else(|| conn.way_ref(w))
        .or_else(|| other.tgt.as_ref().map(|t| t.xf.centre))
        .or(other.point)
        .unwrap_or_default();
    let shape = tgt
        .map(|tgt| Body { xf: tgt.xf, rect: tgt.rect, routing_centre: tgt.routing_centre() })
        .or_else(|| given.map(|given| Body::boxed(given.around)));
    Terminal { shape, floating, at }
}
