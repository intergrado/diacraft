//! A shape that lands on a connector's route, or leaves it (the cause C, item 2): the one place that says, at the end of an edit, which
//! connectors are routed again for a shape that moved, came or went.
//!
//! The order is the rule's. The drop or the move that brings one shape splits the connector it lands on first, where the page, the shape and the connector allow it (`connector_split.rs`).
//! When the edit is done, this module reads what it moved from the page's routing scene: each obstacle whose box came to meet a leg of a connector
//! that its box before the edit did not meet, and each obstacle that moved or went with a leg of a connector within the clearance of its box before the edit (the connectors that went
//! round it). Such a connector is routed again ([`goes_round`]) or stays as it is, and every connector the edit routed or split already stays as the edit left it.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef, SheetRef};
use diacraft_route::{Obstacle, Point, Rect, Work, enters};

use crate::draw::connectors::Which;
use crate::draw::hand::base_route;
use crate::draw::read::Reader;
use crate::draw::reroute::{Reroute, dynamics_off, ends_differ};
use crate::draw::route_scene::{ConnectorFacts, Pending, with_scene};
use crate::draw::sheet::changed_pages;
use crate::draw::style::PathStyle;
use crate::draw::{Problem, page_index, scan, settle};

/// The most pages one edit's landings are looked for on: an edit of more pages (a theme, a renumbering) lands nothing on any of them.
const MAX_PAGES: usize = 64;

/// What a leg's distance from a box is allowed past the clearance and still be within it: the router puts a leg at the clearance, give or take the rounding of the numbers.
const NEAR: f64 = 1.0e-6;

/// Routes again, on every page the edit changed, the connectors that go round a shape that landed on them and those that went round a shape that moved away or
/// went (item 2). `before` is the drawing the edit began with.
pub(crate) fn route_landed(doc: &mut Document, before: &Document) -> Result<(), Problem> {
    let pages = changed_pages(before, doc);
    if pages.len() > MAX_PAGES {
        return Ok(());
    }
    for page in pages {
        let asked = landed_on(doc, before, page)?;
        if asked.is_empty() {
            continue;
        }
        // Each starts from where the glue of its ends puts them: a way past other shapes may have moved an end glued to the whole of a shape to another side of it
        // (item 5), and a connector the shape left goes back to the first try.
        let placed = doc.clone();
        let moved = crate::draw::glue::place_new_ends(doc, page, &asked, &[Which::Begin, Which::End])?;
        // Ends put back are worked out with what reads them before the routes are made; with none, the routes are made at once.
        if moved {
            settle::settle_forced(doc, &placed, page, &[], &asked, &asked)?;
        } else {
            settle::route_after(doc, &placed, page, &[], &[], &asked)?;
        }
    }
    Ok(())
}

/// The connectors of page `page` that a shape landed on or left in the edit, in the order of their `ID`s.
fn landed_on(doc: &Document, before: &Document, page: u32) -> Result<Vec<u32>, Problem> {
    // A page with no one-dimensional shape has no connector to land on, and its scene is not read.
    if page_index::ask(|index| index.chunks_with_ends(doc, page)).is_none_or(|chunks| chunks.is_empty()) {
        return Ok(Vec::new());
    }
    let off = dynamics_off(&Reader::new(doc), page);
    let met = with_scene(page, |scene| {
        let pending = settle::with_edit_work(|work| {
            scene.put_right(doc, page, work);
            scene.take_pending()
        });
        // `DynamicsOff` 1 turns cause C into nothing; a scene put right in part, or that lost count of what moved, says nothing either.
        if off || pending.cut || !scene.is_complete() {
            return Vec::new();
        }
        settle::with_edit_work(|work| asked(&pending, scene, work))
    });
    untouched(doc, before, page, met)
}

/// The connectors a changed obstacle asks to be routed again, each one that is routed again ([`goes_round`]) and not glued to the shape: one whose leg its box meets now and did not
/// meet before the edit, with an end that the box does not hold ([`lands`]); and one that went round the box the router held for it, which the shape left ([`went_round`]).
fn asked(pending: &Pending, scene: &crate::draw::route_scene::Scene, work: &mut Work) -> Vec<u32> {
    let mut met: Vec<u32> = Vec::new();
    let (cx, cy) = scene.settings().clearance;
    let near = Rect { x0: -cx - NEAR, y0: -cy - NEAR, x1: cx + NEAR, y1: cy + NEAR };
    let gone_round = |facts: &ConnectorFacts, shape: u32| goes_round(facts) && !facts.glue.contains(&Some(shape));
    for change in &pending.obstacles {
        if let (Some(now), Some(obstacle)) = (change.new, scene.obstacles().get(change.id).copied()) {
            let was = change.old.map(|rect| Obstacle { rect, ..obstacle });
            let mut under = scene.wires().meeting(&now, work);
            under.extend(scene.wires().slants_meeting(&now, work));
            for wire in under {
                if scene.connector(wire).is_some_and(|facts| gone_round(&facts, change.id) && lands(&facts, &obstacle, was.as_ref())) {
                    met.push(wire);
                }
            }
        }
        if work.is_spent() {
            break;
        }
    }
    // The box a shape left is the one the router held, and else the one it was settled on. A slanted leg is not asked for: a line that went round the shape has right angles there.
    let mut left: BTreeMap<u32, Rect> = pending.obstacles.iter().filter_map(|change| change.old.map(|old| (change.id, old))).collect();
    left.extend(pending.held.iter().map(|(id, held)| (*id, *held)));
    for (shape, old) in left {
        let around = Rect { x0: old.x0 + near.x0, y0: old.y0 + near.y0, x1: old.x1 + near.x1, y1: old.y1 + near.y1 };
        for wire in scene.wires().meeting(&around, work) {
            if scene.connector(wire).is_some_and(|facts| gone_round(&facts, shape) && went_round(&facts, &old, &around)) {
                met.push(wire);
            }
        }
        if work.is_spent() {
            break;
        }
    }
    met.sort_unstable();
    met.dedup();
    met
}

/// Whether the connector went round the box `old` of a shape before the edit: a leg of it meets `around`, that box grown by the clearance, its sides included, and none goes into the
/// box. A connector that ran through the shape did not go round it, and a shape already across a leg asks nothing when it moves.
fn went_round(facts: &ConnectorFacts, old: &Rect, around: &Rect) -> bool {
    let was = Obstacle { id: 0, rect: *old, pass_level: false, pass_upright: false };
    facts.legs.iter().any(|&(a, b)| around.meets_leg(a, b)) && !facts.legs.iter().any(|&(a, b)| enters(a, b, &was))
}

/// **The second row**: a connector that a shape lands on goes round it when it is DiaCraft's (one of a file keeps the route its file gave it), on the page and not in a
/// group, drawn with right angles or curved, and set to reroute freely or as needed. Set never or on crossover, straight or centre to centre, it stays as it is (the third row).
fn goes_round(facts: &ConnectorFacts) -> bool {
    let set = matches!(facts.setting, Reroute::Freely | Reroute::AsNeeded);
    facts.ours && set && matches!(facts.style, PathStyle::RightAngle | PathStyle::Curved)
}

/// Whether the box of `obstacle` meets a leg of the connector that the box `was` did not meet (none: the shape was no obstacle before), and holds neither of its ends.
fn lands(facts: &ConnectorFacts, obstacle: &Obstacle, was: Option<&Obstacle>) -> bool {
    let (Some(first), Some(last)) = (facts.legs.first(), facts.legs.last()) else { return false };
    if holds(&obstacle.rect, first.0) || holds(&obstacle.rect, last.1) {
        return false;
    }
    facts.legs.iter().any(|&(a, b)| enters(a, b, obstacle) && !was.is_some_and(|was| enters(a, b, was)))
}

/// Whether `at` is inside `rect`, its sides left out.
fn holds(rect: &Rect, at: Point) -> bool {
    rect.x0 < at.x && at.x < rect.x1 && rect.y0 < at.y && at.y < rect.y1
}

/// The connectors of `met` that the edit did not change: one the edit routed, split or wrote is as the edit left it, and one the edit made keeps the rows it was made with. What an edit
/// changes of a connector is its route, its ends and its glue: a line jump made or taken away changes none of them.
fn untouched(doc: &Document, before: &Document, page: u32, met: Vec<u32>) -> Result<Vec<u32>, Problem> {
    if met.is_empty() {
        return Ok(met);
    }
    let wanted: HashSet<u32> = met.iter().copied().collect();
    let (now, was) = (scan::find_named(doc, page, &wanted)?, scan::find_named(before, page, &wanted)?);
    let (glue_now, glue_was) = (glue_of(doc, page, &wanted), glue_of(before, page, &wanted));
    let (reader, old) = (Reader::new(doc), Reader::new(before));
    let same = |id: &u32| {
        let (Some(at), Some(before_at)) = (now.get(id), was.get(id)) else { return false };
        match (doc.shape(at), before.shape(before_at)) {
            (Some(a), Some(b)) if std::sync::Arc::ptr_eq(a, b) => true,
            (Some(_), Some(_)) => {
                !ends_differ(&reader, &SheetRef::Shape(at.clone()), &old, &SheetRef::Shape(before_at.clone()))
                    && glue_now.get(id) == glue_was.get(id)
                    && same_legs(path_of(&reader, at), path_of(&old, before_at))
            }
            _ => false,
        }
    };
    Ok(met.into_iter().filter(same).collect())
}

/// For each of the connectors `wanted` of page `page` that has glue, the cells it is glued by and the shapes it is glued to.
fn glue_of<'a>(doc: &'a Document, page: u32, wanted: &HashSet<u32>) -> HashMap<u32, Vec<(Option<&'a str>, u32)>> {
    let mut glue: HashMap<u32, Vec<(Option<&'a str>, u32)>> = HashMap::new();
    for row in doc.page(page).into_iter().flat_map(|p| p.connects.iter()).filter(|row| wanted.contains(&row.from_sheet)) {
        glue.entry(row.from_sheet).or_default().push((row.from_cell.as_deref(), row.to_sheet));
    }
    for rows in glue.values_mut() {
        rows.sort_unstable();
    }
    glue
}

/// The corners of the route of the connector at `at`, its line jumps left out.
fn path_of(reader: &Reader<'_>, at: &ShapeRef) -> Option<Vec<(f64, f64)>> {
    let sheet = SheetRef::Shape(at.clone());
    base_route(reader, &sheet, &reader.pose(&sheet))
}

/// Whether two routes have the same corners.
fn same_legs(now: Option<Vec<(f64, f64)>>, was: Option<Vec<(f64, f64)>>) -> bool {
    match (now, was) {
        (Some(now), Some(was)) => now.len() == was.len() && now.iter().zip(&was).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR),
        (now, was) => now == was,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/landing/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/landing/kani_proofs.rs"]
mod kani_proofs;
