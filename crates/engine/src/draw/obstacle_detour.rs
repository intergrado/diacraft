//! A bounded second try for a top-level right-angle connector whose existing route would enter an obstacle.

use diacraft_route::{Dir, DirSet, End, Outcome, Point, Rect, Request, Wires, Work, enters_any, route};

use super::connectors::EndFacts;
use super::hand::MAX_HAND_POINTS;
use super::route::{self as legacy_route, P};
use super::route_clear;
use super::route_scene::Scene;

/// Membership checks in the router are linear in the exemptions. A stack of many boxes covering the ends keeps the old route.
const MAX_EXEMPT: usize = 16;

/// Keeps the existing route (`None`) unless it enters an obstacle and the router finds a detour.
/// The caller supplies the existing route in page coordinates, after resolving glue and routing round the glued shapes.
pub(super) fn detour(scene: &Scene, work: &mut Work, legacy: &[P], ends: [&EndFacts; 2], glued: [Option<u32>; 2]) -> Option<Vec<P>> {
    let obstacles = scene.obstacles();
    if !scene.is_complete() || obstacles.is_empty() || !(2..=legacy_route::MAX_POINTS).contains(&legacy.len()) {
        return None;
    }
    let [from, to] = ends;
    let begin = *legacy.first()?;
    let end = *legacy.last()?;
    let [start, finish] = [begin, end].map(|(x, y)| Point::new(x, y));
    if !start.is_ok() || !finish.is_ok() || start == finish {
        return None;
    }

    // An endpoint inside a box must be able to leave it; just touching an edge does not exempt the box.
    // This also covers a glued point on a rotated shape whose axis-aligned box surrounds the point.
    let mut exempt = Vec::new();
    for point in [start, finish] {
        let query = obstacles.query(&Rect::of(point, point), work);
        if query.cut || work.is_spent() {
            return None;
        }
        exempt.extend(query.hits.into_iter().filter_map(|obstacle| {
            let rect = obstacle.rect;
            (rect.x0 < point.x && point.x < rect.x1 && rect.y0 < point.y && point.y < rect.y1).then_some(obstacle.id)
        }));
    }
    exempt.sort_unstable();
    exempt.dedup();
    if exempt.len() > MAX_EXEMPT {
        return None;
    }

    // The existing route already handles glued shapes using their actual quadrilaterals, not the scene's larger boxes.
    let first_try_exempt: Vec<_> = exempt.iter().copied().chain(glued.into_iter().flatten()).collect();
    let points: Vec<_> = legacy.iter().map(|&(x, y)| Point::new(x, y)).collect();
    if !enters_any(obstacles, &points, &first_try_exempt, work) || work.is_spent() {
        return None;
    }

    let request = Request { begin: search_end(start, from, glued[0]), end: search_end(finish, to, glued[1]), exempt, glued };
    // The first pass avoids shapes only. The existing wires include this connector's previous path.
    let wires = Wires::new(Vec::new());
    let Outcome::Routed { points, .. } = route(obstacles, &wires, &request, &scene.settings(), work) else { return None };
    // Fixed routes must still be able to follow a moved glued end after this route is saved.
    if points.len() > MAX_HAND_POINTS {
        return None;
    }
    let detour: Vec<P> = points.into_iter().map(|point| (point.x, point.y)).collect();

    // An exempt axis-aligned box may still hold a glued shape the route must not cross.
    (!route_clear::crosses(&detour, begin, from.dir, end, to.dir, from.quad.as_ref(), to.quad.as_ref())).then_some(detour)
}

fn search_end(at: Point, facts: &EndFacts, stands_on: Option<u32>) -> End {
    let ways = facts.dir.map_or(DirSet::ANY, |dir| {
        DirSet::only(match dir {
            legacy_route::Dir::Right => Dir::Right,
            legacy_route::Dir::Up => Dir::Up,
            legacy_route::Dir::Left => Dir::Left,
            legacy_route::Dir::Down => Dir::Down,
        })
    });
    End { at, ways, stands_on }
}
