//! How close the lines of a figure stand on its tile, and the pen that keeps them apart.

use std::collections::HashSet;

use super::super::Figure;
use super::{Accents, Pen, ROOM};
use crate::edit::geom::P;

/// The share of the lines, each with its gap, that may lie on other lines before the pen is made thin.
const CROWDED: f64 = 0.18;
/// The gap a line needs to be told from the next, in points.
const GAP: f64 = 0.7;
/// The longest the lines of a figure may be together, in points, to be looked at one by one: past it they fill the tile many times over.
const MOST: f64 = 4_000.0;
/// The cells to a point, along each side, of the grid the lines are painted on.
const CELLS: f64 = 4.0;
/// The room round the figure on that grid, in points: a line that runs out of the tile is cut there.
const BORDER: f64 = 1.5;
/// How far apart two places on a line are asked, and how near two lines are that lie on one another, in points.
const STEP: f64 = 0.25;
const NEAR: f64 = 0.35;

/// The pen for `figure`, whose outlines are drawn as `accents` says: a thin one where its lines, drawn with the plain one, would run into one another.
pub(super) fn pen_of(figure: &Figure, accents: &Accents) -> Pen {
    let (lo, (w, h)) = figure.shown();
    let scale = ROOM / w.max(h);
    let on_tile = |path: &Vec<P>| path.iter().map(|p| ((p.0 - lo.0) * scale + BORDER, (p.1 - lo.1) * scale + BORDER)).collect::<Vec<P>>();
    let areas = figure.areas.iter().enumerate().flat_map(|(at, (ring, _))| accents.outline_of_area(at, ring));
    let lines = figure.lines.iter().enumerate().flat_map(|(at, line)| accents.outline_of_line(at, line));
    let lines: Vec<Vec<P>> = areas.chain(lines).map(on_tile).collect();
    if crowding(&lines) > CROWDED { Pen::Thin } else { Pen::Plain }
}

/// How much of `lines` (points on a tile, from its lower left corner), drawn with the plain pen and with a gap beside each, lies on other lines: 0 for lines that stand free, near 1 for a mesh. Lines
/// that lie on one another all the way, as the shared edges of two shapes do, count once.
fn crowding(lines: &[Vec<P>]) -> f64 {
    let whole: f64 = lines.iter().flat_map(|line| pieces(line)).map(|(a, b)| length(a, b)).sum();
    if !whole.is_finite() || whole > MOST {
        return 1.0;
    }
    let apart = length_apart(lines);
    let wide = f64::from(Pen::Plain.width()) + GAP;
    if apart <= 0.0 { 0.0 } else { (1.0 - covered(lines, wide) / (apart * wide)).max(0.0) }
}

/// The straight pieces of a line.
fn pieces(line: &[P]) -> impl Iterator<Item = (P, P)> {
    line.iter().copied().zip(line.iter().copied().skip(1))
}

fn length(a: P, b: P) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The point the share `t` of the way from `a` to `b`.
fn between(a: P, b: P, t: f64) -> P {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// The length of `lines`, the stretches left out where one runs along a line before it.
fn length_apart(lines: &[Vec<P>]) -> f64 {
    let mut taken: HashSet<(i32, i32, u8)> = HashSet::new();
    let mut found = 0.0;
    for line in lines {
        let mut own: HashSet<(i32, i32, u8)> = HashSet::new();
        for (a, b) in pieces(line) {
            let long = length(a, b);
            let steps = (long / STEP).ceil().max(1.0);
            // One of eight ways a line may run, whichever end it is walked from.
            let way = (((b.1 - a.1).atan2(b.0 - a.0) / std::f64::consts::PI).rem_euclid(1.0) * 8.0).round() as u8 % 8;
            for step in 0..steps as u32 {
                let (x, y) = between(a, b, (f64::from(step) + 0.5) / steps);
                if x < 0.0 || y < 0.0 || x.max(y) > ROOM + 2.0 * BORDER {
                    continue;
                }
                let place = ((x / NEAR).floor() as i32, (y / NEAR).floor() as i32, way);
                if !taken.contains(&place) {
                    found += long / steps;
                }
                own.insert(place);
            }
        }
        taken.extend(own);
    }
    found
}

/// The area, in square points, that `lines` cover drawn `wide` points wide.
fn covered(lines: &[Vec<P>], wide: f64) -> f64 {
    let side = ((ROOM + 2.0 * BORDER) * CELLS).ceil() as usize;
    let mut cells = vec![false; side.saturating_mul(side)];
    let reach = wide / 2.0;
    let within = |from: f64, to: f64| {
        let first = ((from - reach) * CELLS).floor().max(0.0) as usize;
        first..(((to + reach) * CELLS).ceil().max(0.0) as usize).min(side)
    };
    for (a, b) in lines.iter().flat_map(|line| pieces(line)) {
        // A long piece is painted in short ones, whose boxes hold little but the line.
        let steps = (length(a, b) / 2.0).ceil().max(1.0);
        for step in 0..steps as u32 {
            let (from, to) = (between(a, b, f64::from(step) / steps), between(a, b, (f64::from(step) + 1.0) / steps));
            for row in within(from.1.min(to.1), from.1.max(to.1)) {
                for column in within(from.0.min(to.0), from.0.max(to.0)) {
                    let middle = ((column as f64 + 0.5) / CELLS, (row as f64 + 0.5) / CELLS);
                    if let Some(cell) = cells.get_mut(row.saturating_mul(side).saturating_add(column)).filter(|cell| !**cell) {
                        *cell = is_near(middle, from, to, reach);
                    }
                }
            }
        }
    }
    cells.iter().filter(|cell| **cell).count() as f64 / (CELLS * CELLS)
}

/// Whether `p` is within `reach` of the piece from `a` to `b`.
fn is_near(p: P, a: P, b: P, reach: f64) -> bool {
    let (along, off) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
    let squared = along.0 * along.0 + along.1 * along.1;
    let t = if squared > 0.0 { ((off.0 * along.0 + off.1 * along.1) / squared).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (off.0 - along.0 * t, off.1 - along.1 * t);
    x * x + y * y <= reach * reach
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/crowd/tests.rs"]
mod tests;
