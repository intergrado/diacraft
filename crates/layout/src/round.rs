//! Radial and circular layouts: shapes on rings, or on one circle.
//!
//! The room a shape needs on a ring is the circle its box fits in (the diagonal of the box), with the space between shapes added. Two shapes on a ring, next to each
//! other or not, keep the centres of their circles apart by at least the sum of their radii and the space, so no two boxes overlap.
//!
//! Shapes that stand where one of these layouts set them are read in their order round the middle, and any others by their places on the page. So a diagram laid out twice comes out the same.

use std::f64::consts::{PI, TAU};

use crate::forest::{Forest, forest, preorder};
use crate::frame::Item;
use crate::model::{Error, MAX_SIZE, Work};

/// The least room a shape takes on a ring: a shape of no size (and no space) still has a place of its own, so the angles are all more than 0.
const LEAST: f64 = 1.0e-6;

/// How far, in radians, a shape may be from the angle a layout gives it and still stand there.
const STANDS: f64 = 1.0e-6;

/// The shapes on one circle: their order round it, the angle of each, and the least radius that keeps neighbours apart.
struct Circle {
    order: Vec<u32>,
    angle: Vec<f64>,
    radius: f64,
}

fn reach(i: &Item) -> f64 {
    i.cs.hypot(i.ms)
}

/// A radial tree: the root at the middle, its children on the first ring, theirs on the next. Each shape has the arc of its ring that its subtree needs, so a large
/// branch has a wide one. A diagram with several roots has them on the first ring. → the middle of each shape, `(across, along)` in the frame of a flow down the page
/// (`y` down), about the point `(0, 0)`.
pub(crate) fn radial(items: &[Item], edges: &[(u32, u32)], gap: f64, work: &mut Work) -> Result<Vec<(f64, f64)>, Error> {
    work.charge(items.len() as u64 * 8 + edges.len() as u64)?;
    let read = forest(items, edges);
    let (f, angle) = standing_on_rings(items, edges, &read.roots, gap).unwrap_or_else(|| {
        let angle = ring_angles(&read, items, gap);
        (read, angle)
    });
    let order = preorder(&f);
    let ring = usize::from(f.roots.len() > 1);
    let radius = ring_radii(&f, items, &order, &angle, gap, ring, work)?;
    let places: Vec<(f64, f64)> = (0..items.len())
        .map(|v| {
            let r = radius.get(f.depth[v] as usize + ring).copied().unwrap_or(0.0);
            (r * angle[v].cos(), -r * angle[v].sin())
        })
        .collect();
    if places.iter().any(|p| !(p.0.is_finite() && p.1.is_finite() && p.0.abs() <= MAX_SIZE * 1.0e3 && p.1.abs() <= MAX_SIZE * 1.0e3)) {
        return Err(Error::TooLarge("the rings would be too large to place: lay out part of the diagram".to_owned()));
    }
    Ok(places)
}

/// The tree of shapes that stand on rings as [`radial`] sets them, each parent's children in their order round the middle, and the angle of each shape. `roots` are the shapes that no other
/// one leads to: the one at the middle, or the several on the first ring. `None` for shapes that stand another way.
fn standing_on_rings(items: &[Item], edges: &[(u32, u32)], roots: &[u32], gap: f64) -> Option<(Forest, Vec<f64>)> {
    let at_roots: Vec<(f64, f64)> = roots.iter().filter_map(|&r| items.get(r as usize)).map(|i| (i.c0, i.m0)).collect();
    let middle = middle_of_circle(&at_roots)?;
    let now: Vec<f64> = items.iter().map(|i| angle_about(middle, i)).collect();
    let f = forest_round(items, edges, &now);
    let angle = ring_angles(&f, items, gap);
    let at_middle = |v: usize| roots.len() == 1 && f.depth[v] == 0;
    (0..items.len()).all(|v| at_middle(v) || is_same_angle(now[v], angle[v])).then_some((f, angle))
}

/// The angle of `item` about `middle` as the layouts here count it, from 0 up to a whole turn: 0 across to the right, a quarter turn up the page.
fn angle_about(middle: (f64, f64), item: &Item) -> f64 {
    (middle.1 - item.m0).atan2(item.c0 - middle.0).rem_euclid(TAU)
}

fn is_same_angle(a: f64, b: f64) -> bool {
    let apart = (a - b).rem_euclid(TAU);
    apart.min(TAU - apart) <= STANDS
}

/// The tree of the shapes with the roots, and the children of each shape, in the order of `turn`.
fn forest_round(items: &[Item], edges: &[(u32, u32)], turn: &[f64]) -> Forest {
    let round: Vec<Item> = items.iter().zip(turn).map(|(item, &at)| Item { c0: at, m0: at, ..*item }).collect();
    forest(&round, edges)
}

/// The middle of the circle that `points` are on: the point itself for one, the middle between two, and for more the middle of the circle through three of them that are far apart. `None`
/// for no point, and for points in a line.
fn middle_of_circle(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let &a = points.first()?;
    match points {
        [_] => return Some(a),
        [_, b] => return Some(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)),
        _ => {}
    }
    let from_a = |p: &(f64, f64)| (p.0 - a.0, p.1 - a.1);
    let square = |p: (f64, f64)| p.0 * p.0 + p.1 * p.1;
    let b = points.iter().map(from_a).max_by(|p, q| square(*p).total_cmp(&square(*q)))?;
    let cross = |p: (f64, f64)| b.0 * p.1 - b.1 * p.0;
    let c = points.iter().map(from_a).max_by(|p, q| cross(*p).abs().total_cmp(&cross(*q).abs()))?;
    let twice = 2.0 * cross(c);
    let middle = (a.0 + (c.1 * square(b) - b.1 * square(c)) / twice, a.1 + (b.0 * square(c) - c.0 * square(b)) / twice);
    (middle.0.is_finite() && middle.1.is_finite()).then_some(middle)
}

/// The angle of the middle of the arc each shape of a radial tree has.
fn ring_angles(f: &Forest, items: &[Item], gap: f64) -> Vec<f64> {
    mid_angles(f, &arc_needs(f, items, gap), f.roots.len() > 1)
}

/// The room each shape's subtree needs round a ring: a leaf's own, a parent's the sum of its children's.
fn arc_needs(f: &Forest, items: &[Item], gap: f64) -> Vec<f64> {
    let mut need: Vec<f64> = items.iter().map(|i| (reach(i) + gap).max(LEAST)).collect();
    for &v in f.order.iter().rev() {
        let kids = f.kids.row(v as usize);
        if !kids.is_empty() {
            need[v as usize] = kids.iter().map(|&k| need[k as usize]).sum::<f64>().max(LEAST);
        }
    }
    need
}

/// The angle of the middle of each shape's arc: the whole circle is shared among the roots (or is the one root's), and each shape's arc among its children, each by
/// what its subtree needs.
fn mid_angles(f: &Forest, need: &[f64], virtual_root: bool) -> Vec<f64> {
    let mut lo = vec![0.0_f64; need.len()];
    let mut hi = vec![TAU; need.len()];
    if virtual_root {
        let total: f64 = f.roots.iter().map(|&r| need[r as usize]).sum();
        let mut at = 0.0;
        for &r in &f.roots {
            let span = TAU * need[r as usize] / total;
            (lo[r as usize], hi[r as usize]) = (at, at + span);
            at += span;
        }
    }
    for &v in &f.order {
        let kids = f.kids.row(v as usize);
        let total: f64 = kids.iter().map(|&k| need[k as usize]).sum();
        let (mut at, whole) = (lo[v as usize], hi[v as usize] - lo[v as usize]);
        for &k in kids {
            let span = whole * need[k as usize] / total;
            (lo[k as usize], hi[k as usize]) = (at, at + span);
            at += span;
        }
    }
    (0..need.len()).map(|v| (lo[v] + hi[v]) / 2.0).collect()
}

/// The radius of each ring (ring 0 is the root's, at the middle): at least far enough from the ring before for the shapes of both not to meet, and far enough for
/// the shapes on the ring itself, in the order of their angles, not to meet.
fn ring_radii(f: &Forest, items: &[Item], order: &[u32], angle: &[f64], gap: f64, first: usize, work: &mut Work) -> Result<Vec<f64>, Error> {
    let rings = f.depth.iter().max().map_or(0, |&d| d as usize + 1) + first;
    let mut thick = vec![0.0_f64; rings];
    let mut members: Vec<Vec<u32>> = vec![Vec::new(); rings];
    for &v in order {
        let d = f.depth[v as usize] as usize + first;
        thick[d] = thick[d].max(reach(&items[v as usize]));
        members[d].push(v);
    }
    let mut radius = vec![0.0_f64; rings];
    for d in 1..rings {
        let clear = radius[d - 1] + thick[d - 1] / 2.0 + thick[d] / 2.0 + gap;
        radius[d] = clear.max(neighbours_need(&members[d], items, angle, gap));
        radius[d] = across_need(&members[d], items, angle, gap, radius[d], work)?;
    }
    Ok(radius)
}

/// The least radius at which the neighbours on one ring, in the order of their angles, keep their circles apart: two at angles `a` apart have centres
/// `2 r sin(a / 2)` apart, which must be the sum of their radii and the space.
fn neighbours_need(ring: &[u32], items: &[Item], angle: &[f64], gap: f64) -> f64 {
    let mut least = 0.0_f64;
    if ring.len() < 2 {
        return least;
    }
    for (i, &v) in ring.iter().enumerate() {
        let w = ring[(i + 1) % ring.len()];
        let mut apart = angle[w as usize] - angle[v as usize];
        if i + 1 == ring.len() {
            apart += TAU;
        }
        let room = (reach(&items[v as usize]) + reach(&items[w as usize])) / 2.0 + gap;
        let s = (apart / 2.0).sin().abs();
        if room > 0.0 && s > 1.0e-12 {
            least = least.max(room / (2.0 * s));
        }
    }
    least
}

/// The least radius, `least` or more, at which no two shapes of a ring meet, `angle` being where each shape stands, rising round the ring. `least` already keeps the neighbours apart that
/// stand at most half a turn from each other; two that stand further apart are nearer the other way round, and are looked at there as any two shapes are. From each shape the walk goes both
/// ways, to the shapes no larger than it, and ends where the ring is as wide as the largest of them needs, so a ring of shapes of one size takes two looks a shape.
fn across_need(ring: &[u32], items: &[Item], angle: &[f64], gap: f64, least: f64, work: &mut Work) -> Result<f64, Error> {
    let n = ring.len();
    let mut least = least;
    // Two shapes are neighbours both ways round.
    if n < 3 {
        return Ok(least);
    }
    for (i, &v) in ring.iter().enumerate() {
        let own = reach(&items[v as usize]);
        for back in [false, true] {
            for step in 2..n {
                work.charge(1)?;
                let w = ring[if back { (i + n - step) % n } else { (i + step) % n }];
                let way = angle[w as usize] - angle[v as usize];
                let apart = (if back { -way } else { way }).rem_euclid(TAU);
                // The other half of the ring is the other way's.
                if apart > PI + 1.0e-9 {
                    break;
                }
                let s = (apart / 2.0).sin();
                if 2.0 * least * s >= own + gap {
                    break;
                }
                let other = reach(&items[w as usize]);
                if other <= own && s > 1.0e-12 {
                    least = least.max(((own + other) / 2.0 + gap) / (2.0 * s));
                }
            }
        }
    }
    Ok(least)
}

/// A circle: every shape on one, in the order a walk down the forest meets them, so shapes joined are near each other. → as [`radial`].
pub(crate) fn circular(items: &[Item], edges: &[(u32, u32)], gap: f64, work: &mut Work) -> Result<Vec<(f64, f64)>, Error> {
    work.charge(items.len() as u64 * 8 + edges.len() as u64)?;
    if items.len() < 2 {
        return Ok(vec![(0.0, 0.0); items.len()]);
    }
    let circle = standing_on_a_circle(items, edges, gap).or_else(|| on_circle(preorder(&forest(items, edges)), items, gap));
    let Some(Circle { order, angle: turned, radius: r }) = circle else { return Ok(vec![(0.0, 0.0); items.len()]) };
    let rising: Vec<f64> = turned.iter().map(|&at| -at).collect();
    let r = across_need(&order, items, &rising, gap, r, work)?;
    let mut places = vec![(0.0_f64, 0.0_f64); items.len()];
    for &v in &order {
        let at = turned[v as usize];
        places[v as usize] = (r * at.cos(), -r * at.sin());
    }
    if places.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err(Error::TooLarge("the circle would be too large to place: lay out part of the diagram".to_owned()));
    }
    Ok(places)
}

/// The shapes round one circle in the order `order`, the first at the top and the rest clockwise. `None` for shapes that need no room.
fn on_circle(order: Vec<u32>, items: &[Item], gap: f64) -> Option<Circle> {
    let n = order.len();
    let room: Vec<f64> = (0..n).map(|i| (reach(&items[order[i] as usize]) + reach(&items[order[(i + 1) % n] as usize])) / 2.0 + gap).collect();
    let radius = circle_radius(&room);
    if radius <= 0.0 {
        return None;
    }
    let angles: Vec<f64> = room.iter().map(|&k| 2.0 * (k / (2.0 * radius)).clamp(0.0, 1.0).asin()).collect();
    #[expect(clippy::cast_precision_loss, reason = "a layout holds at most MAX_NODES shapes")]
    let slack = (TAU - angles.iter().sum::<f64>()).max(0.0) / n as f64;
    let mut angle = vec![0.0_f64; items.len()];
    let mut at = PI / 2.0;
    for (i, &v) in order.iter().enumerate() {
        angle[v as usize] = at;
        at -= angles[i] + slack;
    }
    Some(Circle { order, angle, radius })
}

/// The circle of shapes that stand on one as [`circular`] sets them, in their order round it. `None` for shapes that stand another way.
fn standing_on_a_circle(items: &[Item], edges: &[(u32, u32)], gap: f64) -> Option<Circle> {
    let places: Vec<(f64, f64)> = items.iter().map(|i| (i.c0, i.m0)).collect();
    let middle = middle_of_circle(&places)?;
    let now: Vec<f64> = items.iter().map(|i| angle_about(middle, i)).collect();
    // Clockwise from the top, where the first shape is: a hair before the top is the top.
    let turn: Vec<f64> = now.iter().map(|&at| (PI / 2.0 - at).rem_euclid(TAU)).map(|t| if TAU - t <= STANDS { 0.0 } else { t }).collect();
    let circle = on_circle(preorder(&forest_round(items, edges, &turn)), items, gap)?;
    now.iter().zip(&circle.angle).all(|(&now, &set)| is_same_angle(now, set)).then_some(circle)
}

/// The radius of the smallest circle that holds the shapes in a ring, shape `i` and shape `i + 1` keeping `room[i]` between their middles: the angles
/// `2 asin(room / 2r)` between neighbours must add up to no more than a turn. They fall as the radius grows, so the radius is found by halving.
fn circle_radius(room: &[f64]) -> f64 {
    let widest = room.iter().fold(0.0_f64, |m, &k| m.max(k));
    let turn = |r: f64| -> f64 { room.iter().map(|&k| 2.0 * (k / (2.0 * r)).clamp(0.0, 1.0).asin()).sum::<f64>() };
    let mut lo = widest / 2.0;
    if lo <= 0.0 || turn(lo) <= TAU {
        return lo.max(0.0);
    }
    let mut hi = room.iter().sum::<f64>().max(lo * 2.0);
    for _ in 0..80 {
        let mid = (lo + hi) / 2.0;
        if turn(mid) <= TAU {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}
