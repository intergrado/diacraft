//! A line without the stretches of it that lie in an area.

use crate::edit::geom::{P, bounds_of, inside_polygon, overlaps};

/// The shortest stretch that is one, as a share of the piece of the line it is on.
const LEAST: f64 = 1.0e-9;

/// The parts of `line` that lie outside the closed polygon `area`, in order: the line itself where it does not reach the area.
pub(super) fn outside(line: &[P], area: &[P]) -> Vec<Vec<P>> {
    let Some(around) = bounds_of(area) else { return vec![line.to_vec()] };
    let mut parts: Vec<Vec<P>> = Vec::new();
    let mut part: Vec<P> = Vec::new();
    for (a, b) in line.iter().zip(line.iter().skip(1)) {
        let at = |share: f64| (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
        let mut cuts = vec![0.0, 1.0];
        if bounds_of([a, b]).is_some_and(|own| overlaps(own, around)) {
            let sides = area.iter().zip(area.iter().cycle().skip(1));
            cuts.extend(sides.filter_map(|(c, d)| meeting(*a, *b, *c, *d)));
            cuts.sort_by(f64::total_cmp);
        }
        for (from, to) in cuts.iter().zip(cuts.iter().skip(1)).filter(|(from, to)| *to - *from > LEAST) {
            if inside_polygon(area, at((from + to) / 2.0)) {
                parts.extend(Some(std::mem::take(&mut part)).filter(|part| !part.is_empty()));
                continue;
            }
            if part.is_empty() {
                part.push(if *from == 0.0 { *a } else { at(*from) });
            }
            part.push(if *to == 1.0 { *b } else { at(*to) });
        }
    }
    parts.extend(Some(part).filter(|part| !part.is_empty()));
    parts
}

/// The place on the piece from `a` to `b`, as a share of it, where the piece from `c` to `d` crosses it; `None` for two that do not cross or run side by side.
fn meeting(a: P, b: P, c: P, d: P) -> Option<f64> {
    let (along, other, apart) = ((b.0 - a.0, b.1 - a.1), (d.0 - c.0, d.1 - c.1), (c.0 - a.0, c.1 - a.1));
    let turn = along.0 * other.1 - along.1 * other.0;
    if turn == 0.0 {
        return None;
    }
    let share = (apart.0 * other.1 - apart.1 * other.0) / turn;
    let on_other = (apart.0 * along.1 - apart.1 * along.0) / turn;
    ((0.0..=1.0).contains(&share) && (0.0..=1.0).contains(&on_other)).then_some(share)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/outside/tests.rs"]
mod tests;
