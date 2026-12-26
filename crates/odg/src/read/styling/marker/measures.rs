//! What R50 measures of a marker's outline. Depth runs along the box's height from the side at the line's end (0) to the far side (1); the outer
//! outline is the subpath of the largest area.

use super::outline::Point;

/// The lines across the box that the shares are counted on.
const LINES: u32 = 128;

/// The shortest run that counts as inside the outline, as a share of the depth.
const SHORTEST: f64 = 1e-9;

/// The six measures of an outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Measures {
    /// `r`: the box's height over its width.
    pub ratio: f64,
    /// Whether the middle line is inside the outer outline somewhere in the first eighth of the depth.
    pub starts_inside: bool,
    /// The same for the last eighth.
    pub ends_inside: bool,
    /// `a`: the depth at which the middle line, followed back from where it enters the outer outline, first leaves it; 1 when it does not.
    pub apex: f64,
    /// `F`: the share of the box inside the outer outline.
    pub share: f64,
    /// `M`: the mean depth of that part.
    pub mean_depth: f64,
    /// The part filled by the even-odd rule is under three quarters of `F`.
    pub hollow: bool,
}

/// The common box of the subpaths.
struct Boxed {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Boxed {
    fn place(&self, p: Point) -> Point {
        ((p.0 - self.left) / self.width, (p.1 - self.top) / self.height)
    }
}

/// The measures of `paths`, or `None` for an empty box or an outline with no area.
pub(super) fn of(paths: &[Vec<Point>]) -> Option<Measures> {
    let boxed = boxed(paths)?;
    let mut polygons: Vec<Vec<Point>> = Vec::with_capacity(paths.len());
    for path in paths {
        polygons.push(path.iter().map(|p| boxed.place(*p)).collect());
    }
    let outer = polygons.iter().max_by(|a, b| area(a).total_cmp(&area(b))).filter(|p| area(p) > 0.0)?;
    let runs = middle(outer);
    let inside = |low: f64, high: f64| runs.iter().any(|(a, b)| b.min(high) - a.max(low) > SHORTEST);
    let (share, mean_depth) = filled(std::slice::from_ref(outer))?;
    let (all, _) = filled(&polygons)?;
    Some(Measures {
        ratio: boxed.height / boxed.width,
        starts_inside: inside(0.0, 0.125),
        ends_inside: inside(0.875, 1.0),
        apex: runs.first().map_or(1.0, |run| run.1.min(1.0)),
        share,
        mean_depth,
        hollow: all < 0.75 * share,
    })
}

fn boxed(paths: &[Vec<Point>]) -> Option<Boxed> {
    let mut points = paths.iter().flatten();
    let first = points.next()?;
    let (mut left, mut top, mut right, mut bottom) = (first.0, first.1, first.0, first.1);
    for p in points {
        (left, top, right, bottom) = (left.min(p.0), top.min(p.1), right.max(p.0), bottom.max(p.1));
    }
    let (width, height) = (right - left, bottom - top);
    (width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0).then_some(Boxed { left, top, width, height })
}

/// The sides of a closed polygon, from each point to the next and from the last to the first.
fn sides(polygon: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    polygon.iter().copied().zip(polygon.iter().copied().cycle().skip(1))
}

/// The area a polygon encloses.
fn area(polygon: &[Point]) -> f64 {
    sides(polygon).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>().abs() / 2.0
}

/// Where a line of `across` cuts the sides of the polygons, `pick` giving each point's coordinate across the line and along it: the places along
/// it, in order. A point on the line counts once for a side that goes on past it, so a closed outline always gives an even number.
fn cuts(polygons: &[Vec<Point>], across: f64, pick: impl Fn(Point) -> (f64, f64)) -> Vec<f64> {
    let mut found = Vec::new();
    for (a, b) in polygons.iter().flat_map(|p| sides(p)) {
        let ((u0, v0), (u1, v1)) = (pick(a), pick(b));
        if (u0 <= across) != (u1 <= across) {
            found.push(v0 + (across - u0) / (u1 - u0) * (v1 - v0));
        }
    }
    found.sort_by(f64::total_cmp);
    found
}

/// The runs of the middle line, down the depth, that are inside the outer outline, joined where they touch.
fn middle(outer: &[Point]) -> Vec<(f64, f64)> {
    let found = cuts(std::slice::from_ref(&outer.to_vec()), 0.5, |p| p);
    let mut runs: Vec<(f64, f64)> = Vec::new();
    for &[low, high] in found.as_chunks::<2>().0 {
        if high - low <= SHORTEST {
            continue;
        }
        match runs.last_mut() {
            Some(last) if low - last.1 <= SHORTEST => last.1 = high,
            _ => runs.push((low, high)),
        }
    }
    runs
}

/// The share of the box inside `polygons` by the even-odd rule, and the mean depth of that part.
fn filled(polygons: &[Vec<Point>]) -> Option<(f64, f64)> {
    let (mut length, mut weighted) = (0.0, 0.0);
    for line in 0..LINES {
        let depth = (f64::from(line) + 0.5) / f64::from(LINES);
        let found = cuts(polygons, depth, |(x, y)| (y, x));
        let here: f64 = found.as_chunks::<2>().0.iter().map(|&[a, b]| b - a).sum();
        length += here;
        weighted += here * depth;
    }
    (length > 0.0 && length.is_finite()).then(|| (length / f64::from(LINES), weighted / length))
}
