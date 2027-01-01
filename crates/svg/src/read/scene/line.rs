//! A line as the walk finds it: its ink, width, cap and pattern.

use diacraft_render::line_pattern_lengths;
use kurbo::Rect;

use crate::read::scene::Ink;

/// Two sums of distances this close are a tie, which the lower number wins.
const TIE: f64 = 1.0e-9;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub ink: Ink,
    /// The width in pixels.
    pub width: f64,
    /// The widest the line paints under the element's map, in pixels: its width times the larger singular value of the map's linear part.
    pub widest: f64,
    /// The shape cell `LineCap`: 0 round, 1 flat, 2 projecting.
    pub cap: u8,
    /// The shape cell `LinePattern`: 1 solid, 2 to 23 a pattern of the program's own.
    pub pattern: u8,
    /// The box of the tips of the SVG's mitred corners, which reach past half the width, in viewport pixels. The shapes made do not use it;
    /// a clip path has to hold it.
    pub corners: Option<Rect>,
}

impl Line {
    /// The `LinePattern` of the program's own that is nearest to `dashes` (a mark, a gap, a mark...) on a line `width` wide whose
    /// `LineCap` is `cap`: 1 for no dashes, else 2 to 23.
    ///
    /// The program's lists are in line widths for a round or a projecting cap, so the marks and gaps under a flat one (`cap` 1) are
    /// taken back to that form: each mark a width shorter, each gap a width longer. Each list of as many entries is compared, begun at
    /// any of its marks, by the sum of `|ln((a + 1) / (b + 1))|` over the entries.
    pub fn nearest_pattern(dashes: &[f64], width: f64, cap: u8) -> u8 {
        if dashes.is_empty() {
            return 1;
        }
        if width.is_nan() || width <= 0.0 {
            return 2;
        }
        let drawn = in_widths(dashes, width, cap);
        let list = shortest(&drawn);
        let nearest = (2..=23u8)
            .filter_map(|number| Some((number, line_pattern_lengths(i64::from(number))?)))
            .filter(|(_, own)| own.len() == list.len())
            .map(|(number, own)| (number, distance(list, own)))
            .fold(None, |best: Option<(u8, f64)>, (number, far)| match best {
                Some((_, least)) if far >= least - TIE => best,
                _ => Some((number, far)),
            });
        nearest.map_or_else(|| by_marks(list), |(number, _)| number)
    }
}

/// The marks and gaps in line widths, an odd list written twice, and a flat cap's form taken back to a round cap's.
fn in_widths(dashes: &[f64], width: f64, cap: u8) -> Vec<f64> {
    let mut list: Vec<f64> = dashes.iter().map(|d| d / width).collect();
    if !list.len().is_multiple_of(2) {
        list.extend_from_within(..);
    }
    if cap == 1 {
        for [mark, gap] in list.as_chunks_mut::<2>().0 {
            *mark = (*mark - 1.0).max(0.0);
            *gap += 1.0;
        }
    }
    list
}

/// The shortest run of marks and gaps that `list` repeats: a list written twice is the same line.
fn shortest(list: &[f64]) -> &[f64] {
    let repeats = |period: usize| list.iter().zip(list.iter().skip(period)).all(|(a, b)| (a - b).abs() < TIE);
    let period = [2, 4, 6].into_iter().find(|p| list.len() > *p && list.len().is_multiple_of(*p) && repeats(*p));
    period.and_then(|p| list.get(..p)).unwrap_or(list)
}

/// How far `list` is from the program's `own` of as many entries, `own` begun at whichever of its marks is nearest.
fn distance(list: &[f64], own: &[f64]) -> f64 {
    (0..own.len())
        .step_by(2)
        .map(|from| list.iter().zip(own.iter().cycle().skip(from)).map(|(a, b)| ((a + 1.0) / (b + 1.0)).ln().abs()).sum::<f64>())
        .fold(f64::INFINITY, f64::min)
}

/// The pattern of a list that is longer than any of the program's: dashes, dots or both, by what its marks are.
fn by_marks(list: &[f64]) -> u8 {
    let short = |d: &f64| *d <= 1.5;
    let marks = || list.iter().step_by(2);
    match (marks().any(short), marks().any(|d| !short(d))) {
        (true, true) => 4,
        (true, false) => 3,
        _ => 2,
    }
}
