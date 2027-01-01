//! The arithmetic of the phases of a structure along its lanes: where each one lies after an edit, how far it moved with what stands in it, and where the lanes end.
//! A structure that runs from right to left is seen in a mirror here, so the phases always run up from `start`.

use super::EPS;

/// How far a phase goes along the lanes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw::container) struct Span {
    pub near: f64,
    pub far: f64,
}

/// What an edit changes of the phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw::container) enum Change {
    /// Nothing of their own: every line between two phases stays where it is.
    Keep,
    /// Their order: each keeps its width, one after the other.
    Order,
    /// The size of this one: its span is the one it was given, and the other spans are as they were before.
    Sized(usize),
}

/// Where the phases lie after an edit.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::draw::container) struct Placed {
    /// Each phase's span: no gap from the start to `end`.
    pub spans: Vec<Span>,
    /// How far each phase moved along the lanes with what stands in it.
    pub shifts: Vec<f64>,
    /// Where the last phase ends, and so the lanes.
    pub end: f64,
}

/// Where the phases with the spans `old` lie after `change`, from `start` to the end of the lanes, which is `end` before the edit. No phase that the edit makes thinner is thinner than `least`; one
/// that was thinner already is not widened.
///
/// * [`Change::Keep`]: the line between two neighbours is the far edge of the first, so a gap goes to the phase after it, and one at the end to the phase before it. The last one ends at `end`; where it
///   would be thinner than `least`, the lanes get longer. Nothing moves.
/// * [`Change::Sized`]: one phase changes its width and all behind it move along with theirs. Dragged by its near edge alone, a phase gives the change to the one before it. Of the first phase the far
///   edge alone counts: where it begins is the lanes'.
/// * [`Change::Order`], and any edges that do not rise or are no numbers: each phase keeps its width, packed from `start`, and the last takes what the lanes have left.
pub(in crate::draw::container) fn place(old: &[Span], (start, end): (f64, f64), change: Change, least: f64) -> Placed {
    let placed = match change {
        Change::Keep => keep(old, (start, end), least),
        Change::Sized(n) => size(old, &stood(old, (start, end), change), n, least),
        Change::Order => None,
    };
    let mut placed = placed.unwrap_or_else(|| pack(old, (start, end), least));
    if change == Change::Keep {
        placed.shifts.iter_mut().for_each(|by| *by = 0.0);
    }
    placed
}

/// The spans the phases had before the edit that gave them the spans `old`: a phase that was sized ([`Change::Sized`]) reached from the line before it to the line behind it, and the lines are its
/// neighbours' edges, or the lanes' `start` and `end`. What stood in a phase before the edit is found in these.
pub(in crate::draw::container) fn stood(old: &[Span], (start, end): (f64, f64), change: Change) -> Vec<Span> {
    let Change::Sized(sized) = change else { return old.to_vec() };
    let mut near = start;
    let mut out = Vec::with_capacity(old.len());
    for (n, span) in old.iter().enumerate() {
        let far = match old.get(n + 1) {
            None => end,
            Some(next) if n == sized => next.near,
            Some(_) => span.far,
        };
        out.push(Span { near, far });
        near = far;
    }
    out
}

/// The phase that holds the place `middle` along the lanes: on a line the later one, before the first phase none, and behind the last one the last. A place that the arithmetic of a pin and a
/// width puts a hair before a line is on it.
pub(in crate::draw::container) fn phase_at(spans: &[Span], middle: f64) -> Option<usize> {
    let mut found: Option<(usize, f64)> = None;
    for (n, span) in spans.iter().enumerate() {
        if span.near - middle <= EPS && found.is_none_or(|(_, near)| near <= span.near) {
            found = Some((n, span.near));
        }
    }
    found.map(|(n, _)| n)
}

/// [`Change::Keep`]; `None` for lines that do not rise from `start`.
fn keep(old: &[Span], (start, end): (f64, f64), least: f64) -> Option<Placed> {
    let (last, others) = old.split_last()?;
    let mut spans = Vec::with_capacity(old.len());
    let mut near = start;
    for span in others {
        spans.push(Span { near, far: rising(near, span.far)? });
        near = span.far;
    }
    let floor = last_floor(last, least);
    let end = if end - near < floor { near + floor } else { end };
    spans.push(Span { near, far: rising(near, end)? });
    Some(Placed { shifts: vec![0.0; spans.len()], spans, end })
}

/// [`Change::Sized`] of the phase `n`, whose span in `old` is the one it was given; `before` are the spans of [`stood`]. `None` for lines that do not rise.
fn size(old: &[Span], before: &[Span], n: usize, least: f64) -> Option<Placed> {
    let (given, was) = (old.get(n)?, before.get(n)?);
    if !before.iter().all(|span| rising(span.near, span.far).is_some()) || !(given.near.is_finite() && given.far.is_finite()) {
        return None;
    }
    let by_near_edge = n > 0 && differs(given.near, was.near) && !differs(given.far, was.far);
    // The phase that changes its width, and the width asked for.
    let (sized, asked) = if by_near_edge {
        let first = n.checked_sub(1)?;
        (first, given.near - before.get(first)?.near)
    } else {
        (n, given.far - if n == 0 { was.near } else { given.near })
    };
    let had = before.get(sized)?;
    let had = had.far - had.near;
    let width = asked.max(least.min(had));
    let by = if differs(width, had) { width - had } else { 0.0 };
    let mut spans = Vec::with_capacity(before.len());
    let mut shifts = Vec::with_capacity(before.len());
    for (at, span) in before.iter().enumerate() {
        let shift = if at > sized { by } else { 0.0 };
        let stretch = if at >= sized { by } else { 0.0 };
        spans.push(Span { near: span.near + shift, far: span.far + stretch });
        shifts.push(shift);
    }
    let end = spans.last()?.far;
    Some(Placed { spans, shifts, end })
}

/// [`Change::Order`]: each phase as wide as it is (`least` for one with no width), one after the other from `start`; the last ends at `end`, or `least` after it begins where that is farther.
fn pack(old: &[Span], (start, end): (f64, f64), least: f64) -> Placed {
    let floor = old.last().map_or(least, |span| last_floor(span, least));
    let mut spans = Vec::with_capacity(old.len());
    let mut shifts = Vec::with_capacity(old.len());
    let mut at = start;
    for span in old {
        let width = span.far - span.near;
        let far = at + if width.is_finite() && width > 0.0 { width } else { least };
        let moved = at - span.near;
        spans.push(Span { near: at, far });
        shifts.push(if moved.is_finite() && differs(at, span.near) { moved } else { 0.0 });
        at = far;
    }
    let mut end = end;
    if let Some(last) = spans.last_mut() {
        end = if end - last.near < floor { last.near + floor } else { end };
        last.far = end;
    }
    Placed { spans, shifts, end }
}

/// The least the last phase may be: `least`, or the width it had when that was thinner.
fn last_floor(span: &Span, least: f64) -> f64 {
    let width = span.far - span.near;
    least.min(if width.is_finite() && width > 0.0 { width } else { least })
}

/// The edge `far` when it lies behind `near`; `None` for one that does not, and for one that is no number.
fn rising(near: f64, far: f64) -> Option<f64> {
    (far > near && far.is_finite()).then_some(far)
}

/// Whether two places along the lanes are not the same.
fn differs(a: f64, b: f64) -> bool {
    (a - b).abs() > EPS
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/container/lists/phase_spans/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/container/lists/phase_spans/kani_proofs.rs"]
mod kani_proofs;
