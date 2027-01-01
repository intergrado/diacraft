//! What the line jumps of a page's routes go over, for a file that can say a jump only over a connector drawn before the one that jumps.

use std::collections::HashMap;

use diacraft_doc::{Document, SectionKey, SheetRef};

use super::drawn::is_legs_and_jumps;
use super::{MAX_JUMP_ROWS, MAX_WORK, Part, crossing, overlap, participants, spend};
use crate::draw::connector_split::distance;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::route_clear::extent;

/// How near, drawing units, a crossed leg passes the straight piece of the jump that goes over it.
const THROUGH: f64 = 1.0e-3;

/// The most boxes of routes looked at to find what the jumps of a page go over: each jump looks at the box of every connector that takes part.
const MAX_LOOKS: u64 = 16 * MAX_WORK;

/// What the jumps on the route of one connector go over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Jumped {
    /// A connector drawn before it, or nothing that could be found or looked for.
    pub earlier: bool,
    /// A connector drawn after it.
    pub later: bool,
    /// The first jump is on an upright leg.
    pub upright: bool,
}

/// The line jumps the routes of a page carry.
#[derive(Debug, Default)]
pub(crate) struct Crossed {
    /// By the connector's `ID`; only the connectors with a jump on their route.
    pub jumped: HashMap<u32, Jumped>,
    /// A connector's own `ConLineJumpCode` gives it the jump (2) or the other one (3), whatever the page says.
    pub chosen: bool,
}

/// The line jumps of the connectors of page `page`. Past the rows jumps are made for it finds none; past the budget of the search, a jump is taken for one draw.io draws.
pub(crate) fn crossed_jumps(doc: &Document, reader: &Reader<'_>, page: u32) -> Crossed {
    let mut rows_left = MAX_JUMP_ROWS;
    let Some(parts) = participants(doc, reader, page, &mut rows_left, &mut |_, _| true) else { return Crossed::default() };
    let chosen = parts.iter().any(|part| matches!(part.code, 2 | 3));
    let (mut looks, mut work) = (MAX_LOOKS, MAX_WORK);
    let mut jumped = HashMap::new();
    for me in &parts {
        let Some((pieces, upright)) = pieces(reader, me) else { continue };
        let found = over(me, &pieces, &parts, (&mut looks, &mut work)).unwrap_or(Jumped { earlier: true, ..Jumped::default() });
        jumped.insert(me.id, Jumped { upright, ..found });
    }
    Crossed { jumped, chosen }
}

/// Whether the route of the connector at `sheet`, its `Geometry` section `ix`, is straight legs and line jumps and nothing else.
pub(crate) fn draws_only_jumps(reader: &Reader<'_>, sheet: &SheetRef, ix: Option<u32>) -> bool {
    let section = SectionKey::new("Geometry", ix);
    reader.resolver().effective_rows(sheet, &section).is_some_and(|rows| is_legs_and_jumps(reader, sheet, &section, &rows))
}

/// The straight piece of each jump on the route of `part`, from its begin to its end, on the page, and whether the first stands on an upright leg; `None` for a route with none.
fn pieces(reader: &Reader<'_>, part: &Part) -> Option<(Vec<(P, P)>, bool)> {
    let sheet = SheetRef::Shape(part.at.clone());
    let section = SectionKey::new("Geometry", Some(0));
    let rows = reader.resolver().effective_rows(&sheet, &section)?;
    if !is_legs_and_jumps(reader, &sheet, &section, &rows) {
        return None;
    }
    let (mut pieces, mut upright) = (Vec::new(), false);
    let mut pen: Option<P> = None;
    for effective in &rows {
        let row = reader.worked().row(&sheet, &section, effective);
        let to = part.pose.up((row.number("X")?, row.number("Y")?));
        if let Some(from) = pen
            && matches!(effective.row_type.as_deref(), Some("ArcTo" | "MoveTo" | "PolylineTo"))
        {
            if pieces.is_empty() {
                upright = (to.0 - from.0).abs() < (to.1 - from.1).abs();
            }
            pieces.push((from, to));
        }
        pen = Some(to);
    }
    (!pieces.is_empty()).then_some((pieces, upright))
}

/// What the jumps of `me`, whose straight pieces are `pieces`, go over among `parts`; `None` when the boxes of `looks` or the legs of `work` are spent, and then nothing is looked
/// for again.
fn over(me: &Part, pieces: &[(P, P)], parts: &[Part], (looks, work): (&mut u64, &mut u64)) -> Option<Jumped> {
    let mut found = Jumped::default();
    let every = u64::try_from(parts.len()).unwrap_or(u64::MAX);
    for &piece in pieces {
        *looks = looks.checked_sub(every)?;
        let (left, bottom, right, top) = extent(&[piece.0, piece.1]);
        let reach = (left - THROUGH, bottom - THROUGH, right + THROUGH, top + THROUGH);
        let mut any = false;
        for other in parts.iter().filter(|part| part.id != me.id && overlap(reach, part.bbox)) {
            if !spend(work, other.points.len()) {
                *looks = 0;
                return None;
            }
            if other.points.windows(2).any(|leg| passes((leg[0], leg[1]), piece)) {
                any = true;
                found.later |= other.stack > me.stack;
                found.earlier |= other.stack < me.stack;
            }
        }
        found.earlier |= !any;
    }
    Some(found)
}

/// Whether `leg` crosses the straight piece of a jump between the two ends of the piece, with `THROUGH` as the room: a leg that only touches an end of it is not one the jump
/// goes over.
fn passes(leg: (P, P), (from, to): (P, P)) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    // Twice the room comes off each end, so that a leg through an end is farther than the room from what is left.
    let cut = (2.0 * THROUGH / dx.hypot(dy)).min(0.5);
    let inner = ((from.0 + dx * cut, from.1 + dy * cut), (to.0 - dx * cut, to.1 - dy * cut));
    let gaps =
        [distance(leg.0, inner.0, inner.1), distance(leg.1, inner.0, inner.1), distance(inner.0, leg.0, leg.1), distance(inner.1, leg.0, leg.1)];
    crossing(inner, leg).is_some() || gaps.iter().any(|&gap| gap < THROUGH)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/jumps/jumped/tests.rs"]
mod tests;
