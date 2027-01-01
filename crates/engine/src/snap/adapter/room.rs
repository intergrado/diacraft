//! The dynamic grid inside a container: the lines of the room a container leaves for its members.
//!
//! The container a shape would join gives six lines: the sides of its room for the matching edges of the shape, and its two middle lines for the shape's middles. The page's
//! target set is never made again for a container. The room's lines are asked of the library in **a second query of six lines**, with the subject, the constraint and the zoom of the
//! page's query, and the two answers are put together: axis by axis when the move is free (the nearer line of the stronger kind wins, and at one distance the container's), and as
//! one move when a key press, a resize that keeps its proportions or a turned shape's own sides decide it. A line of the room runs across the room and ends at its sides.

use std::sync::Arc;

use craft_snap as cs;
use kurbo::Rect as KRect;

use super::{Axis, Call, Hit, Opts, Part, Query, Snapped, Subject, Target, Use, rank_of, with_marks_of};
use crate::snap::SnapMark;
use crate::snap::rooms::Chosen;

/// The `ID` the room's lines carry in their target set: no shape has it.
const ROOM_ID: cs::Id = cs::Id(0);

/// How near two distances are to be one, in paper inches.
const SAME: f64 = 1.0e-9;

/// The room chosen for a call, and its lines.
pub(super) struct RoomCall {
    chosen: Chosen,
    targets: cs::Targets,
}

impl Call<'_> {
    /// The room of the container the subject of `query` would join, found once for the call: the subject is the same in each query a call makes. `None` when the call draws
    /// no room: Snap or the dynamic grid off, a page that forbids snapping to shapes, a point, or no container that leaves a room at that place.
    pub(super) fn room_for(&mut self, query: &Query<'_>) -> Option<Arc<RoomCall>> {
        if let Some(known) = &self.room {
            return known.clone();
        }
        let made = self.make_room(query).map(Arc::new);
        self.room = Some(made.clone());
        made
    }

    fn make_room(&mut self, query: &Query<'_>) -> Option<RoomCall> {
        let (doc, page, settings) = (self.doc, self.page, self.settings);
        if !(settings.snap && settings.dynamic_grid && !page.inhibit && query.using == Use::Place && !matches!(query.subject, Subject::Point(_))) {
            return None;
        }
        let rooms = page.rooms(doc);
        let choice = rooms.choose(&query.subject, query.moving);
        self.spent.rooms_looked = choice.looked;
        self.spent.cut |= rooms.left_out();
        let chosen = choice.room?;
        let inner = KRect::new(chosen.inner.x0, chosen.inner.y0, chosen.inner.x1, chosen.inner.y1);
        let mut b = cs::TargetsBuilder::new(cs::Limits::default());
        // Four sides and two middles, each of its side, so that a left side meets a left side only. A number the builder refuses is no line, and no room.
        b.frame(Some(ROOM_ID), cs::TurnedBox::from_rect(inner), cs::Kind::Edge, true).ok()?;
        Some(RoomCall { chosen, targets: b.build() })
    }

    /// `main`, what the page's targets gave for `query` (asked of the library as `asked`), put together with what the lines of `room` give for the same question.
    pub(super) fn with_room(&mut self, query: &Query<'_>, asked: &cs::Query<'_>, opts: Opts, room: &RoomCall, main: Snapped) -> Snapped {
        // A place (a connection point, a vertex, a handle, a crossing, a guide point) pulls both axes and outranks every line, the room's too. The outlines asked apart are no answer
        // for a line. And the room's question is one of the call's [`MAX_LIBRARY_QUERIES`](crate::snap::MAX_LIBRARY_QUERIES): where they are spent the page's answer stands.
        if main.hits.iter().any(Hit::is_place) || opts.part == Part::Outlines || !self.queries_left() {
            return main;
        }
        let ask = cs::Query { lattices: &[], view: None, budget: self.spent.budget(), ..asked.clone() };
        let res = cs::snap(&room.targets, &ask, &mut cs::NoDetail);
        self.spent.add(&res.work);
        self.spent.cut |= res.work.truncated;
        let mut theirs = Snapped::default();
        self.map_result(query, &res, false, &mut theirs);
        name_the_container(&mut theirs, &room.chosen);
        if theirs.hits.is_empty() {
            return main;
        }
        let as_one =
            opts.nudge.is_some() || self.subject_frame().is_some() || !matches!(opts.constraint, cs::Constraint::None | cs::Constraint::Axis(_));
        let mut out = if as_one { as_one_move(main, theirs, opts.nudge.is_some()) } else { by_axis(main, theirs) };
        out.holds = super::holds_of(&out.hits, (out.dx, out.dy), self.settings, self.page, query);
        out
    }
}

/// Tells a hit or a mark of the room's lines by the container: a margin of that container, running across the room from side to side.
fn name_the_container(s: &mut Snapped, chosen: &Chosen) {
    for h in &mut s.hits {
        if h.target == Target::Alignment {
            h.target = Target::PageMargin;
            h.shape = Some(chosen.id);
            h.span = h.axis.map(|axis| along_room(chosen, axis));
        }
    }
    for m in &mut s.marks {
        let SnapMark::Line { axis, normal: None, from, to, targets, shape, .. } = m else { continue };
        *shape = Some(chosen.id);
        targets.retain(|t| *t != Target::Alignment);
        if !targets.contains(&Target::PageMargin) {
            targets.insert(0, Target::PageMargin);
        }
        // An upright line (`Axis::X`) runs the room's height, and a level one its width.
        let (lo, hi) = along_room(chosen, *axis);
        if *axis == Axis::X {
            (from.1, to.1) = (lo, hi);
        } else {
            (from.0, to.0) = (lo, hi);
        }
    }
}

/// How far a line of `axis` of the room runs along its length: from one side of the room to the other, so that it never touches the heading or the border.
fn along_room(chosen: &Chosen, axis: Axis) -> (f64, f64) {
    if axis == Axis::X { (chosen.inner.y0, chosen.inner.y1) } else { (chosen.inner.x0, chosen.inner.x1) }
}

/// How far the subject moved on `axis`.
fn delta(s: &Snapped, axis: Axis) -> f64 {
    match axis {
        Axis::X => s.dx,
        Axis::Y => s.dy,
    }
}

/// Each axis is taken from the answer that wins on it: the stronger kind, and of one kind the nearer line, the room's at one distance.
fn by_axis(main: Snapped, theirs: Snapped) -> Snapped {
    let mut out = main;
    for axis in [Axis::X, Axis::Y] {
        let Some(h2) = theirs.hits.iter().find(|h| h.axis == Some(axis)).copied() else { continue };
        let wins = match out.hits.iter().find(|h| h.axis == Some(axis)) {
            None => true,
            Some(h1) => {
                let (r1, r2) = (rank_of(h1.target), rank_of(h2.target));
                r2 < r1 || (r2 == r1 && delta(&theirs, axis).abs() <= delta(&out, axis).abs() + SAME)
            }
        };
        if !wins {
            continue;
        }
        out.hits.retain(|h| h.axis != Some(axis));
        out.hits.push(h2);
        match axis {
            Axis::X => out.dx = theirs.dx,
            Axis::Y => out.dy = theirs.dy,
        }
        out.marks = with_marks_of(std::mem::take(&mut out.marks), &theirs.marks, axis);
    }
    out.hits.sort_by_key(|h| h.axis == Some(Axis::Y));
    out
}

/// The best a hit of `s` is, as (rank, distance): the stronger kind, then the nearer.
fn best(s: &Snapped) -> Option<(u8, f64)> {
    s.hits
        .iter()
        .map(|h| {
            let d = h.axis.map_or_else(|| s.dx.hypot(s.dy), |axis| delta(s, axis).abs());
            (rank_of(h.target), d)
        })
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
}

/// One of the two answers, for a move the two cannot be put together axis by axis (a key press, a resize that keeps its proportions, a turned shape's own sides): the one with the
/// stronger hit and of one kind the nearer; for a key press the nearer stop, whatever its kind. The room's wins at one distance.
fn as_one_move(main: Snapped, theirs: Snapped, key: bool) -> Snapped {
    let Some((r2, d2)) = best(&theirs) else { return main };
    let wins = match best(&main) {
        None => true,
        Some((r1, d1)) if key => d2 < d1 - SAME || (d2 <= d1 + SAME && r2 <= r1),
        Some((r1, d1)) => r2 < r1 || (r2 == r1 && d2 <= d1 + SAME),
    };
    if wins { Snapped { truncated: main.truncated || theirs.truncated, ..theirs } } else { main }
}
