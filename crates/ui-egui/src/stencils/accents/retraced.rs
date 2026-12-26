//! The outline of a path that runs over a stretch of itself: the bridges that join the parts of a filled ring, and a rule walked out and back.

use std::collections::HashMap;

use crate::edit::geom::P;

/// The number of parts of a figure's unit that two places must be apart to be two.
const APART: f64 = 1.0e6;

/// A stretch between two places, whichever way it is walked.
type Stretch = [(i64, i64); 2];

/// The pieces `path` is drawn as where it runs over a stretch of itself; `None` where it does not, and is drawn as it is. **A fill (`filled`) shows nothing along a stretch it walks an even number
/// of times**, for it has the same on both sides of it, so its outline leaves such a stretch out: a row of dashes made into one ring by bridges is a row of dashes. One walked an odd number of times is an edge of it. **A line shows such a stretch once**: a rule walked out and back is a rule, and not one
/// that turns on its end.
pub(super) fn pieces(path: &[P], filled: bool) -> Option<Vec<Vec<P>>> {
    let place = |p: &P| ((p.0 * APART).round() as i64, (p.1 * APART).round() as i64);
    let stretch = |a: &P, b: &P| -> Stretch { if place(a) <= place(b) { [place(a), place(b)] } else { [place(b), place(a)] } };
    let steps = || path.iter().zip(path.iter().skip(1)).filter(|(a, b)| place(a) != place(b));
    let mut walked: HashMap<Stretch, usize> = HashMap::new();
    for (a, b) in steps() {
        let times = walked.entry(stretch(a, b)).or_default();
        *times = times.saturating_add(1);
    }
    walked.retain(|_, times| *times > 1);
    if walked.is_empty() {
        return None;
    }
    let mut pieces: Vec<Vec<P>> = Vec::new();
    let mut piece: Vec<P> = Vec::new();
    for (a, b) in steps() {
        let kept = walked.get_mut(&stretch(a, b)).is_none_or(|times| shows(times, filled));
        if kept {
            if piece.is_empty() {
                piece.push(*a);
            }
            piece.push(*b);
        } else if !piece.is_empty() {
            pieces.push(std::mem::take(&mut piece));
        }
    }
    // A ring that is whole where it begins is one piece over that place.
    let closes = path.first().zip(path.last()).is_some_and(|(a, b)| place(a) == place(b));
    match pieces.first_mut().filter(|first| closes && !piece.is_empty() && first.first().zip(path.first()).is_some_and(|(a, b)| place(a) == place(b)))
    {
        Some(first) => {
            piece.extend(first.iter().skip(1).copied());
            *first = piece;
        }
        None if !piece.is_empty() => pieces.push(piece),
        None => {}
    }
    Some(pieces)
}

/// Whether a walk along a stretch that the path walks more than once is drawn: the first one alone, of a line always and of a fill where the walks are an odd number. `times` is how often the path
/// walks the stretch, and 0 after the first walk.
fn shows(times: &mut usize, filled: bool) -> bool {
    let times = std::mem::take(times);
    if filled { times % 2 == 1 } else { times > 0 }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/retraced/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/stencils/accents/retraced/kani_proofs.rs"]
mod kani_proofs;
