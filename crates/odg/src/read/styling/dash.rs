//! The pattern of a line that is drawn with a dash, and the one that stands in for a dash of another program: the dash's marks and gap as LibreOffice
//! draws them, and the row of the table of patterns that is seen most like them. The work does not grow with the counts of the marks.

use super::props::PATTERNS;
use super::styles::{Dash, Run};

/// The least mark or gap drawn, in inches (0.027 cm), and what a percentage is a share of on a line of no weight.
const LEAST: f64 = 0.027 / 2.54;

/// The weight DiaCraft draws a line of no weight with, in inches (0.25 pt).
const HAIRLINE: f64 = 0.25 / 72.0;

/// The least gap, in weights.
const LEAST_GAP: f64 = 0.1;

/// Two marks are one kind when the shorter is this share of the longer, and short dots when it is under the second.
const ONE_KIND_FROM: f64 = 0.65;
const DOTS_UNDER: f64 = 0.3;

/// The most marks a pattern of the table has.
const MOST_MARKS: u32 = 3;

/// Two rows are as good as each other within this.
const TIE: f64 = 0.001;

/// One kind of mark.
const ONE_KIND: &[Row] = &[(2, 8.0, 4.0), (3, 1.0, 4.0), (9, 4.0, 2.0), (10, 1.0, 2.0), (16, 16.0, 8.0), (17, 1.0, 8.0), (23, 2.0, 1.0)];

/// Dots and dashes: as many dots as dashes, more, fewer.
const DOTS_AS_MANY: &[Row] = &[(4, 8.0, 4.0), (11, 4.0, 2.0), (18, 16.0, 8.0)];
const DOTS_MORE: &[Row] = &[(5, 8.0, 4.0), (12, 4.0, 2.0), (19, 16.0, 8.0)];
const DOTS_FEWER: &[Row] = &[(6, 8.0, 4.0), (13, 4.0, 2.0), (20, 16.0, 8.0)];

/// Two dashes: no more short than long, more short.
const DASHES_NOT_MORE: &[Row] = &[(7, 20.0, 4.0), (14, 10.0, 2.0), (21, 40.0, 8.0)];
const DASHES_MORE: &[Row] = &[(8, 20.0, 4.0), (15, 10.0, 2.0), (22, 40.0, 8.0)];

/// What a reader makes of a line with `draw:stroke="dash"`. A writer asks it, too, of a line that it writes with a dash that is not DiaCraft's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DashRead {
    /// The `LinePattern`.
    pub pattern: u8,
    /// The pattern only stands in for the dash.
    pub stands_in: bool,
    /// How many marks and gaps the dash was asked for.
    pub runs: usize,
}

/// A row: the pattern, the longer mark and the gap as seen, in weights.
type Row = (u8, f64, f64);

/// The two kinds of mark of a dash, each its length in inches and its count.
type Marks = [Option<(f64, u32)>; 2];

impl DashRead {
    /// The runs of `dash` (`None`: the stroke names no dash, or one the file has not), in weights of a line of `weight` inches, matched to the table within 0.01 weight, after the flat cap's form is
    /// taken back to the table's (with `LineCap` 1, each mark one weight longer and each gap one shorter). `capped`: the line has a round or a square cap.
    pub(crate) fn of(dash: Option<&Dash>, weight: f64, capped: bool) -> DashRead {
        // A dash of more marks than any pattern holds makes no runs.
        let runs = dash.and_then(|d| runs(d, weight));
        // By DiaCraft's name first: a dash named for pattern n whose runs are the table's for n, in the form its name
        // says (flat or not), is pattern n, whatever cap the style that shows it holds.
        let by_name = dash.and_then(|d| d.own).zip(runs.as_ref()).and_then(|((n, flat), runs)| matches_pattern(n, runs, flat).then_some(n));
        // Otherwise by the runs, in the form the style's cap gives.
        let found = by_name.or_else(|| {
            let runs = runs.as_ref()?;
            PATTERNS.iter().find(|(n, _)| matches_pattern(*n, runs, !capped)).map(|(n, _)| *n)
        });
        // Another program's dash is drawn with the row seen most like it.
        let pattern = found.unwrap_or_else(|| stand_in(dash, weight, capped).unwrap_or(2));
        DashRead { pattern, stands_in: found.is_none(), runs: runs.as_ref().map_or(0, Vec::len) }
    }
}

/// Whether `runs` (marks then gaps, in weights) are pattern `n`'s, within 0.01 weight, after a flat cap's form is taken back to the table's
/// when `flat` (with `LineCap` 1, each mark one weight longer and each gap one shorter).
fn matches_pattern(n: u8, runs: &[f64], flat: bool) -> bool {
    let Some((_, table)) = PATTERNS.iter().find(|(p, _)| *p == n) else { return false };
    let back = |i: usize, run: f64| {
        if !flat {
            run
        } else if i.is_multiple_of(2) {
            run - 1.0
        } else {
            run + 1.0
        }
    };
    table.len() == runs.len() && table.iter().zip(runs).enumerate().all(|(i, (t, v))| (t - back(i, *v)).abs() <= 0.01)
}

/// A dash's runs, mark then gap, in weights, or `None` when any count, length or the gap cannot be read or a length in inches is over a weight of 0.
/// Under one of DiaCraft's names a mark with no length is 0, as a dash LibreOffice saved from a file that said `0%` has none.
fn runs(dash: &Dash, weight: f64) -> Option<Vec<f64>> {
    let in_weights = |run: Run| match run {
        Run::Percent(p) => Some(p / 100.0),
        Run::Inches(i) => (weight > 0.0).then_some(i / weight),
    };
    let gap = in_weights(dash.distance?)?;
    let dots1 = dash.dots1.unwrap_or(0);
    let dots2 = dash.dots2.unwrap_or(0);
    if dots1.saturating_add(dots2) > MOST_MARKS || dots1.saturating_add(dots2) == 0 {
        return None;
    }
    let length = |of: Option<Run>| of.or_else(|| dash.own.map(|_| Run::Percent(0.0)));
    let mut out = Vec::new();
    if dots1 > 0 {
        let mark = in_weights(length(dash.dots1_length)?)?;
        for _ in 0..dots1 {
            out.extend([mark, gap]);
        }
    }
    if dots2 > 0 {
        let mark = in_weights(length(dash.dots2_length)?)?;
        for _ in 0..dots2 {
            out.extend([mark, gap]);
        }
    }
    Some(out)
}

/// The pattern that stands in for `dash` (`None`: the stroke names no dash, or one the file has not) on a line of `weight` inches, with a
/// round or square cap when `capped`; `None` where the lengths say nothing.
fn stand_in(dash: Option<&Dash>, weight: f64, capped: bool) -> Option<u8> {
    let drawn = if weight > 0.0 { weight } else { HAIRLINE };
    // A round or a square cap adds a weight to each mark and takes one off each gap, in weights as drawn.
    let cap = if capped { 1.0 } else { 0.0 };
    let (kinds, gap) = match dash {
        Some(dash) => lengths(dash, weight)?,
        None => ([Some((LEAST, 1)), None], LEAST),
    };
    let gap = (gap / drawn - cap).max(LEAST_GAP);
    let [first, second] = kinds.map(|kind| kind.map(|(mark, n)| (mark / drawn + cap, n)));
    let (rows, mark) = match (first, second) {
        (Some(a), Some(b)) => two(a, b),
        (Some((mark, _)), None) | (None, Some((mark, _))) => (ONE_KIND, mark),
        (None, None) => return None,
    };
    nearest(rows, mark, gap)
}

/// The rows and the longer mark of two kinds, each its length and its count.
fn two((a, na): (f64, u32), (b, nb): (f64, u32)) -> (&'static [Row], f64) {
    let (long, long_count, short, short_count) = if a >= b { (a, na, b, nb) } else { (b, nb, a, na) };
    if short >= ONE_KIND_FROM * long {
        return (ONE_KIND, f64::midpoint(long, short));
    }
    let rows = match (short < DOTS_UNDER * long, short_count.cmp(&long_count)) {
        (true, std::cmp::Ordering::Equal) => DOTS_AS_MANY,
        (true, std::cmp::Ordering::Greater) => DOTS_MORE,
        (true, std::cmp::Ordering::Less) => DOTS_FEWER,
        (false, std::cmp::Ordering::Greater) => DASHES_MORE,
        (false, _) => DASHES_NOT_MORE,
    };
    (rows, long)
}

/// The kinds of mark, each its length in inches and its count, and the gap in inches, as R51 draws them; `None` when neither kind is given.
fn lengths(dash: &Dash, weight: f64) -> Option<(Marks, f64)> {
    let unit = if weight > 0.0 { weight } else { LEAST };
    // A percentage is rounded to a whole per cent. A length in centimetres under the least is drawn at the least.
    let inches = |run: Run| match run {
        Run::Percent(p) => p.round() / 100.0 * unit,
        Run::Inches(i) => i.max(LEAST),
    };
    let mark = |run: Option<Run>| match run {
        Some(Run::Percent(p)) if p.round() > 0.0 => inches(Run::Percent(p)),
        Some(Run::Inches(i)) if i > 0.0 => inches(Run::Inches(i)),
        // No length, and a length of nothing, is one weight.
        _ => unit,
    };
    // A count of 0 beside a length is 1.
    let kind = |count: Option<u32>, run: Option<Run>| match (count.unwrap_or(0), run) {
        (0, None) => None,
        (0, Some(_)) => Some((mark(run), 1)),
        (n, _) => Some((mark(run), n)),
    };
    let kinds = [kind(dash.dots1, dash.dots1_length), kind(dash.dots2, dash.dots2_length)];
    // No distance is a fifth of the weight.
    let gap = dash.distance.map_or(0.2 * unit, inches);
    kinds.iter().any(Option::is_some).then_some((kinds, gap))
}

/// The row seen most like a mark of `mark` and a gap of `gap`: the lowest number of those within [`TIE`] of the best.
fn nearest(rows: &[Row], mark: f64, gap: f64) -> Option<u8> {
    let off = |&(_, m, g): &Row| (m / mark).ln().abs() + (g / gap).ln().abs();
    let best = rows.iter().map(off).filter(|d| d.is_finite()).reduce(f64::min)?;
    rows.iter().find(|row| off(row) <= best + TIE).map(|row| row.0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/styling/dash/tests.rs"]
mod tests;
