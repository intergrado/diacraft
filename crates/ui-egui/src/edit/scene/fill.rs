//! Which paths of one `Geometry` section the page fills, as a click inside them meets them.

use diacraft_geom::is_closed;
use kurbo::Point;

use super::Fill;
use crate::edit::geom::P;

/// What the fill makes of each path of a section (`paths`, the runs of the section with the vertices each read from constructors): `filled` is whether the page fills the section at all.
/// **Every path the page fills is met inside, closed or not**: the page closes it by a straight piece. Where a run does not come back to where it began, the runs joined are met too,
/// as the page fills them as one.
pub(super) fn fills_of(paths: &[(Vec<P>, usize)], filled: bool) -> Vec<Fill> {
    let mut fills: Vec<Fill> = paths.iter().map(|(path, _)| if filled && path.len() >= 3 { Fill::Inside } else { Fill::Open }).collect();
    let open = paths.iter().any(|(path, _)| path.len() >= 2 && !closed(path));
    if filled
        && paths.len() > 1
        && open
        && let Some(first) = fills.first_mut()
    {
        *first = Fill::Joined(paths.len());
    }
    fills
}

/// Whether a path comes back to where it began.
pub(super) fn closed(path: &[P]) -> bool {
    matches!((path.first(), path.last()), (Some(a), Some(b)) if is_closed(Point::new(a.0, a.1), Point::new(b.0, b.1)))
}
