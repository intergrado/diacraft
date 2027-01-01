//! The bends of `orthogonalEdgeStyle` with no waypoints (S-R64): a pen leaves the jetty line of the source and makes the moves that the two
//! sides ask for, turned by where the target lies.
//!
//! Adapted from draw.io's `mxEdgeStyle.OrthConnector` and `getJettySize` (`src/main/webapp/mxgraph/src/view/mxEdgeStyle.js`, commit
//! `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

mod jetty;
mod moves;
mod port;
mod sides;

pub(super) use jetty::jetty;
use moves::{MOVES, Stop};
use port::Port;

use super::tenth::tenth_point;
use super::{Terminal, Way};
use crate::read::geom::Pt;

/// draw.io's bends between the two ends, and the side it takes at each. `jetties` are how far out each end's leg runs at the least, `allowed` the sides each may use, as bits of
/// [`port_sides`](super::super::port_sides), 0 for any. A shape of no width or no height gives no bend.
pub(super) fn bends([source, target]: &[Terminal; 2], jetties: [f64; 2], allowed: [u8; 2]) -> (Vec<Pt>, [Way; 2]) {
    let ports = [Port::of(source), Port::of(target)];
    let [from, to] = &ports;
    let sides = sides::choose(&ports, allowed);
    if from.is_flat() || to.is_flat() {
        return (Vec::new(), sides);
    }
    let drawn = walk(&ports, jetties, sides, quarter(from, to));
    (kept(&drawn, sides), sides)
}

/// The side the router takes at each of two ends that may use any side.
pub(super) fn free_sides([source, target]: &[Terminal; 2]) -> [Way; 2] {
    sides::choose(&[Port::of(source), Port::of(target)], [0, 0])
}

/// The quarter the target's middle lies in, seen from the source's: 0 up and to the left, then clockwise.
fn quarter(from: &Port, to: &Port) -> usize {
    let (a, b) = (from.bounds.centre(), to.bounds.centre());
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    if dx < 0.0 {
        if dy < 0.0 { 2 } else { 1 }
    } else if dy <= 0.0 {
        if dx == 0.0 { 2 } else { 3 }
    } else {
        0
    }
}

/// The places the pen turns at, and where it stands at the end.
fn walk(ports: &[Port; 2], jetties: [f64; 2], [out, into]: [Way; 2], quarters: usize) -> Vec<Pt> {
    let [from, to] = ports;
    let [own, far] = jetties;
    // The pattern of the two sides, read turned back by the quarter the target lies in.
    let (row, column) = (out.turned(4 - quarters), into.turned(4 - quarters));
    let pattern = MOVES.get(row.index()).and_then(|by| by.get(column.index())).copied().unwrap_or_default();
    let mut points = vec![from.leave(out, own)];
    let mut level = out.is_level();
    for &(turned, stop) in pattern {
        let way = turned.turned(quarters);
        let Some(&pen) = points.last() else { break };
        if way.is_level() != level {
            points.push(pen);
        }
        let Some(at) = points.last_mut() else { break };
        match stop {
            Stop::Gap => move_by(at, way, gap(ports, way, own + far) / 2.0),
            Stop::Source => advance(at, way, from.jetty_line(way, own)),
            Stop::Target => advance(at, way, to.jetty_line(way, far)),
            Stop::Middle => advance(at, way, to.middle(way.is_level())),
        }
        // A move that changed nothing along its axis makes no turn.
        let [.., before, now] = points.as_slice() else {
            level = way.is_level();
            continue;
        };
        if along(*before, way.is_level()) == along(*now, way.is_level()) {
            points.pop();
        } else {
            level = way.is_level();
        }
    }
    points
}

/// The free way from the source's box to the target's toward `way`, less both jetties, and 0 when that is less.
fn gap([from, to]: &[Port; 2], way: Way, jetties: f64) -> f64 {
    let (a, b) = (from.bounds, to.bounds);
    let free = match way {
        Way::Left => a.x - b.right(),
        Way::Up => a.y - b.bottom(),
        Way::Right => b.x - a.right(),
        Way::Down => b.y - a.bottom(),
    };
    (free - jetties).max(0.0)
}

fn along(p: Pt, level: bool) -> f64 {
    if level { p.x } else { p.y }
}

fn move_by(at: &mut Pt, way: Way, length: f64) {
    if way.is_level() {
        at.x += way.sign() * length;
    } else {
        at.y += way.sign() * length;
    }
}

/// Moves `at` toward `way` up to the line at `limit`, when that lies ahead.
fn advance(at: &mut Pt, way: Way, limit: f64) {
    let ahead = (limit - along(*at, way.is_level())) * way.sign();
    if ahead > 0.0 {
        move_by(at, way, ahead);
    }
}

/// The bends of the places `drawn`: an even number for two sides of one axis and an odd one else, the last place left out to make it so; each to a tenth, and two at one place
/// one.
fn kept(drawn: &[Pt], [out, into]: [Way; 2]) -> Vec<Pt> {
    let odd = out.is_level() != into.is_level();
    let count = if (drawn.len() % 2 == 1) == odd { drawn.len() } else { drawn.len().saturating_sub(1) };
    let mut bends: Vec<Pt> = drawn.iter().take(count).copied().map(tenth_point).collect();
    bends.dedup_by(|a, b| a.x == b.x && a.y == b.y);
    bends
}
