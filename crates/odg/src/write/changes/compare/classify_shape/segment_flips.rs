//! The flips of a line or a connector, which its markup does not say.

use super::super::Pair;
use crate::write::elements::own;

/// The flips of a line or a connector ride in DiaCraft's data.
pub(in crate::write::changes::compare) fn line_flips(pair: &Pair<'_>, one_d: bool, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // **The flips of a line or a connector are not written** (its ends say where it is): a change of them rides in DiaCraft's data, which the reader gives back (the bullet on flips, item 4).
    if one_d { with_segment_flips(&b.sheet, &d.sheet, delta) } else { delta }
}

/// What DiaCraft's data has to say of a change of a line's or a connector's `FlipX` and `FlipY`, added to the change `delta`.
fn with_segment_flips(was: &diacraft_doc::Sheet, now: &diacraft_doc::Sheet, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let changed: Vec<&str> = ["FlipX", "FlipY"].into_iter().filter(|name| own::cell_number(was, name) != own::cell_number(now, name)).collect();
    if changed.is_empty() {
        return delta;
    }
    let mut delta = delta.unwrap_or_default();
    for name in changed {
        let cell = diacraft_doc::CellName::new(name);
        own::carry(&mut delta, &cell, now.cells.get(&cell));
    }
    Some(delta)
}
