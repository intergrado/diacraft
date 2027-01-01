//! A path cut at places on it: Trim's pieces of it, each in the path's own direction and in order from its start.

use super::MERGE;
use super::runs::Run;
use super::touch::Track;
use super::trim::Cut;

/// The pieces of the path `run`, the one at `path` among the paths (`track` is its places), cut at `places`. An open path with no place inside it comes back whole. A closed one that is cut anywhere is cut at its
/// start too, so the piece before its first cut and the piece after its last are two. A closed path no place lies on stays whole and closed.
pub(super) fn pieces(path: usize, run: &Run, track: &Track, places: Vec<f64>) -> Vec<Cut> {
    let (count, closed) = (track.count(), track.closed());
    let mut at_start = false;
    let mut inside = Vec::with_capacity(places.len());
    for place in places {
        let place = if closed { place.rem_euclid(count) } else { place };
        if track.short(0.0, place, MERGE) || track.short(place, count, MERGE) {
            at_start = true;
        } else {
            inside.push(place);
        }
    }
    inside.sort_by(f64::total_cmp);
    inside.dedup_by(|next, kept| track.short(*kept, *next, MERGE));
    // A closed path cut at its start alone is one open piece from the start round to it.
    if inside.is_empty() {
        return vec![Cut { path, from: 0.0, to: count, run: run.clone(), whole: closed && !at_start }];
    }
    let ends: Vec<f64> = std::iter::once(0.0).chain(inside).chain(std::iter::once(count)).collect();
    let cut = |pair: &[f64]| match pair {
        [from, to] => Some(Cut { path, from: *from, to: *to, run: track.stretch(*from, *to), whole: false }),
        _ => None,
    };
    ends.windows(2).filter_map(cut).filter(|one| one.run.has_extent()).collect()
}
