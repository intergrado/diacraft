//! Fields of boxes that are too small to be told apart on a tile, as the days of a year are.

use super::Figure;
use super::accents::ROOM;
use super::drawing::{Drawing, Slot};
use crate::edit::geom::{P, bounds_of, union};

/// The longer side of a box that is too small, in points on a tile: two lines and the gap between them.
const SMALL: f64 = 2.0;
/// How far apart, in points, two boxes may stand that touch.
const TOUCH: f64 = 0.1;
/// The least boxes that are a field.
const FIELD: usize = 24;

/// Draws each field of small boxes that touch, side by side, as the box round it: a month as its page and not as a block of ink. A field has [`FIELD`] boxes at least. `drawing` is what `figure`
/// is made of; the parts that are drawn no more lose their place in it.
pub(super) fn draw_fields_as_boxes(figure: &mut Figure, drawing: &mut Drawing<'_>) {
    let (_, (w, h)) = figure.shown();
    let point = w.max(h) / ROOM;
    let small = figure.areas.iter().enumerate().filter_map(|(at, (ring, _))| Some((at, small_box(ring, SMALL * point)?)));
    let mut rest: Vec<(usize, (P, P))> = small.collect();
    if rest.len() < FIELD {
        return;
    }
    let mut fields = Vec::new();
    let mut is_gone = vec![false; figure.areas.len()];
    while let Some(first) = rest.pop() {
        let mut field = vec![first];
        let mut asked = 0;
        while let Some((_, own)) = field.get(asked).copied() {
            asked += 1;
            field.extend(rest.extract_if(.., |(_, other)| touch(own, *other, TOUCH * point)));
        }
        if field.len() >= FIELD {
            for (at, _) in &field {
                if let Some(gone) = is_gone.get_mut(*at) {
                    *gone = true;
                }
            }
            fields.extend(field.into_iter().map(|(_, own)| own).reduce(union));
        }
    }
    let mut place = 0_usize;
    let places: Vec<Option<usize>> = is_gone
        .iter()
        .map(|gone| {
            let own = (!gone).then_some(place);
            place += usize::from(!gone);
            own
        })
        .collect();
    let aligned = figure.fill_points.len() == figure.areas.len();
    let mut kept = is_gone.iter();
    figure.areas.retain(|_| kept.next() == Some(&false));
    if aligned {
        let mut kept = is_gone.iter();
        figure.fill_points.retain(|_| kept.next() == Some(&false));
    }
    let added = fields.len();
    figure.areas.extend(fields.into_iter().map(|(lo, hi)| (vec![lo, (hi.0, lo.1), hi, (lo.0, hi.1), lo], vec![[0, 1, 2], [0, 2, 3]])));
    if aligned {
        figure.fill_points.extend(std::iter::repeat_with(Vec::new).take(added));
    }
    for part in &mut drawing.parts {
        if let Slot::Area(at) = part.slot {
            part.slot = places.get(at).copied().flatten().map_or(Slot::Unseen, Slot::Area);
        }
    }
}

/// The box that the closed line `ring` draws, if it is an upright one with no side longer than `most`.
fn small_box(ring: &[P], most: f64) -> Option<(P, P)> {
    let (lo, hi) = bounds_of(ring).filter(|_| ring.len() == 5)?;
    let near = |a: f64, b: f64| (a - b).abs() <= most * 1.0e-3;
    let is_corner = |p: &P| (near(p.0, lo.0) || near(p.0, hi.0)) && (near(p.1, lo.1) || near(p.1, hi.1));
    ((hi.0 - lo.0).max(hi.1 - lo.1) <= most && ring.iter().all(is_corner)).then_some((lo, hi))
}

/// Whether two boxes are no more than `gap` apart.
fn touch(a: (P, P), b: (P, P), gap: f64) -> bool {
    a.0.0 <= b.1.0 + gap && b.0.0 <= a.1.0 + gap && a.0.1 <= b.1.1 + gap && b.0.1 <= a.1.1 + gap
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/small_boxes/tests.rs"]
mod tests;
