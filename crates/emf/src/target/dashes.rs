//! The dashes of a line, as the writer lays them out: whether a line is dashed, the figures it is dashed along, and their dashes.

use kurbo::{BezPath, Cap, PathEl, Rect, Stroke};

use crate::target::reach::{self, Reach, Run};

/// The shortest dash period the writer dashes a line by, in twips: a pattern shorter than this is drawn solid.
const MIN_DASH_PERIOD: f64 = 0.01;

/// The shortest mark of a dash, and dot of a solid line, under a round or square cap, in twips. A dot (nearly no length) is written this long, so
/// that its ends round to two points (a dash of at least √2 twips does, whatever its angle) and every program draws its cap: a path of one point
/// may draw nothing.
pub(crate) const MIN_DOT: f64 = 2.0;

/// The most of a mitre limit a line's reach past the picture is measured by: a longer mitre is no more of a line than this.
const MOST_MITRE_REACH: f64 = 10.0;

/// How a line's dashes are drawn.
pub(crate) enum Dashing {
    Solid,
    /// Dashed by the writer: the pattern (an even number of entries) and its offset, in twips, and, for a line cut to the picture, the runs
    /// of it that are dashed.
    Dashed(Vec<f64>, f64, Option<Vec<Run>>),
}

/// How a line's dashes go: the pattern and its offset in twips of `scale` to an inch, or solid. A pattern with an entry that is not
/// a number or is negative, whose sum is not positive, or whose offset is not a number, is solid.
pub(crate) fn dashing(stroke: &Stroke, scale: f64) -> Dashing {
    let pattern = &stroke.dash_pattern;
    if pattern.is_empty() {
        return Dashing::Solid;
    }
    let sum: f64 = pattern.iter().sum();
    if pattern.iter().any(|d| !d.is_finite() || *d < 0.0) || !(sum.is_finite() && sum * scale >= MIN_DASH_PERIOD) {
        return Dashing::Solid;
    }
    let offset = stroke.dash_offset * scale;
    if !offset.is_finite() {
        return Dashing::Solid;
    }
    // An odd pattern is written twice over, as SVG repeats it, so that its marks and gaps pair up.
    let mut twips: Vec<f64> = pattern.iter().map(|d| d * scale).collect();
    if twips.len() % 2 == 1 {
        twips.extend_from_within(..);
    }
    Dashing::Dashed(twips, offset, None)
}

/// `dashing` for the line `twips` of a picture `width` by `height` twips: a line of more dashes than it could show is cut to what lies in the
/// picture, and is solid when the picture itself holds too many ([`reach::reach`]).
pub(crate) fn within_picture(twips: &BezPath, stroke: &Stroke, scale: f64, [width, height]: [f64; 2], dashing: Dashing) -> Dashing {
    let Dashing::Dashed(pattern, offset, None) = dashing else {
        return dashing;
    };
    // How far past its path a line reaches: the width, more for a mitre.
    let mitre = if stroke.miter_limit.is_finite() { stroke.miter_limit.clamp(1.0, MOST_MITRE_REACH) } else { MOST_MITRE_REACH };
    let margin = (stroke.width * scale).max(1.0) * mitre + MIN_DOT + 1.0;
    let view = Rect::new(-margin, -margin, width + margin, height + margin);
    match reach::reach(twips.elements(), &visible_dots(&pattern, stroke.start_cap), offset, view) {
        Reach::Whole => Dashing::Dashed(pattern, offset, None),
        Reach::Runs(runs) => Dashing::Dashed(pattern, offset, Some(runs)),
        Reach::Solid => Dashing::Solid,
    }
}

/// The figures of `els` to dash, each with the offset its pattern starts at: all of them from `offset`, or the runs a long line was cut to.
pub(crate) fn runs<'a>(els: &'a [PathEl], offset: f64, cut: Option<&'a [Run]>) -> Vec<(&'a [PathEl], f64)> {
    match cut {
        Some(cut) => cut.iter().map(|r| (r.figure.as_slice(), r.offset)).collect(),
        None => figures(els).map(|f| (f, offset)).collect(),
    }
}

/// `runs` dashed by `pattern` (SVG's meaning of the offset: the pattern starts again at each figure), as open figures in the order they lie
/// along each figure, or `None` past `limit` elements. kurbo holds a figure's first dash back to its end (to join it with a dash through the
/// close): on a figure that does not join it, the dash is put back first.
pub(crate) fn dash(runs: &[(&[PathEl], f64)], pattern: &[f64], limit: usize) -> Option<BezPath> {
    let mut out: Vec<PathEl> = Vec::new();
    for &(figure, offset) in runs {
        let start = match figure.first() {
            Some(PathEl::MoveTo(p)) => Some(*p),
            _ => None,
        };
        let room = limit.saturating_sub(out.len()).saturating_add(1);
        let mut dashed: Vec<PathEl> = kurbo::dash(figure.iter().copied(), offset, pattern).inspect(|_| crate::work::dash_step()).take(room).collect();
        // What comes before the first start has nowhere to begin: it is left out.
        let lead = dashed.iter().position(|e| matches!(e, PathEl::MoveTo(_))).unwrap_or(dashed.len());
        dashed.drain(..lead);
        let last = dashed.iter().rposition(|e| matches!(e, PathEl::MoveTo(_)));
        if let (Some(k), Some(start)) = (last, start)
            && k > 0
            && dashed.get(k) == Some(&PathEl::MoveTo(start))
        {
            let n = dashed.len() - k;
            dashed.rotate_right(n);
        }
        out.extend(dashed);
        if out.len() > limit {
            return None;
        }
    }
    Some(BezPath::from_vec(out))
}

/// The figures of a path's elements: each from a start to the element before the next start (the first from the path's first element).
pub(crate) fn figures(els: &[PathEl]) -> impl Iterator<Item = &[PathEl]> {
    els.chunk_by(|_, b| !matches!(b, PathEl::MoveTo(_)))
}

/// Hands `each` the dashes kurbo makes of `figure` (twips) by `pattern` from `offset` (SVG's meaning: the pattern starts again at the figure's
/// start), each a start and the segments after it, in the order kurbo gives them, until `each` answers false. What comes before the first
/// start has nowhere to begin, and a start with no segment after it draws nothing: both are left out. `run` holds one dash at a time.
pub(crate) fn each_dash(figure: &[PathEl], pattern: &[f64], offset: f64, run: &mut Vec<PathEl>, each: &mut impl FnMut(&[PathEl]) -> bool) {
    run.clear();
    let mut segment = false;
    for el in kurbo::dash(figure.iter().copied(), offset, pattern) {
        crate::work::dash_step();
        if let PathEl::MoveTo(_) = el {
            if segment && !each(run) {
                return;
            }
            run.clear();
            run.push(el);
            segment = false;
        } else if !run.is_empty() {
            run.push(el);
            segment |= !matches!(el, PathEl::ClosePath);
        }
    }
    if segment {
        each(run);
    }
}

/// Hands `each` the dashes of `figure` (twips) in the order they lie along it, until it answers false, one at a time, as the
/// writer's own dashes are written: kurbo gives a figure's first dash last when it does not join it to a dash through the close, so the
/// dashes are made twice, the first time to count them and keep the last, which is handed first when it starts at the figure's start.
pub(crate) fn ordered_dashes(figure: &[PathEl], pattern: &[f64], offset: f64, run: &mut Vec<PathEl>, each: &mut impl FnMut(&[PathEl]) -> bool) {
    let mut count = 0u64;
    let mut last: Vec<PathEl> = Vec::new();
    each_dash(figure, pattern, offset, run, &mut |d| {
        count += 1;
        last.clear();
        last.extend_from_slice(d);
        true
    });
    let start = match figure.first() {
        Some(PathEl::MoveTo(p)) => Some(PathEl::MoveTo(*p)),
        _ => None,
    };
    let held = count > 1 && start.is_some() && last.first() == start.as_ref();
    if held && !each(&last) {
        return;
    }
    let mut k = 0u64;
    each_dash(figure, pattern, offset, run, &mut |d| {
        k += 1;
        if held && k == count { true } else { each(d) }
    });
}

/// The pattern (twips, an even number of entries) a pen's dashes are laid out by: under a round or square cap a mark shorter than
/// [`MIN_DOT`] is made that long, and the gap after it as much shorter (never below 0), so that a dot is drawn by every program. Under a flat
/// cap such a mark draws nothing, in DiaCraft as in the file, and the pattern is kept.
pub(crate) fn visible_dots(pattern: &[f64], cap: Cap) -> Vec<f64> {
    let mut out = pattern.to_vec();
    if cap != Cap::Butt {
        for [mark, gap] in out.as_chunks_mut::<2>().0 {
            if *mark < MIN_DOT {
                *gap = (*gap - (MIN_DOT - *mark)).max(0.0);
                *mark = MIN_DOT;
            }
        }
    }
    out
}
