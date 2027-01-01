//! Trim's pieces (SHAPEOPS-TRIM): every path cut where it crosses, touches or meets itself or another, and at the ends of the others that lie on it.
//!
//! Nothing is merged: a stretch that two paths run along stays once for each of them, in its own direction, and a closed path cut anywhere is cut at its start too.
//! The library ([`ops::trim_pieces`]) finds where paths cross, and [`touch`] where they touch and do not cross; [`meeting`] takes those places, and the ends of the open
//! paths, to each path, and [`split`] cuts it there. Every cut piece is open with `NoFill` 1, and a closed path nothing cuts stays closed with `NoFill` 0.
//! At most [`MAX_PRODUCED`] shapes are made, refused in words past it; the ends at a place are found by a hash of cells [`MERGE`] wide, each entry looked at
//! charged a step and the command refused past [`STEPS`].

use std::collections::HashMap;

use kurbo::Point;

use super::runs::Run;
use super::touch::Track;
use super::{MAX_PRODUCED, MERGE, cell_of, meeting, ops, snap, split, touch};
use crate::draw::Problem;

/// The most entries of the hash of ends that a Trim looks at: each is a few nanoseconds.
pub(super) const STEPS: u64 = 50_000_000;

/// A piece Trim makes.
#[derive(Debug)]
pub(super) struct Cut {
    /// Which of the paths the piece is cut from, counted from the first.
    pub path: usize,
    /// Where on that path the piece begins and ends: the whole part is the segment, the rest how far along it.
    pub from: f64,
    pub to: f64,
    pub run: Run,
    /// Whether the piece is a closed path that nothing cut: it stays closed, `NoFill` 0. **Every other piece is open, `NoFill` 1.**
    pub whole: bool,
}

/// The ends of pieces, in a hash of cells [`MERGE`] wide: which piece, and where.
pub(super) type Ends = HashMap<(i64, i64), Vec<(usize, Point)>>;

fn too_many() -> Problem {
    Problem::failed(format!(
        "Trim would make more than {MAX_PRODUCED} shapes, and a command makes at most {MAX_PRODUCED}: the paths cross or touch in too many places"
    ))
}

/// The ends of the pieces.
pub(super) fn ends_of(pieces: &[Run]) -> Ends {
    let mut grid = Ends::new();
    for (k, piece) in pieces.iter().enumerate() {
        for p in [piece.start, piece.end()] {
            grid.entry(cell_of(p)).or_default().push((k, p));
        }
    }
    grid
}

/// The cells that hold every end within [`MERGE`] of `at`, and others beside it.
pub(super) fn ends_about(grid: &Ends, at: Point) -> impl Iterator<Item = &[(usize, Point)]> {
    let (cx, cy) = cell_of(at);
    let cells = (-1..=1_i64).flat_map(move |dx| (-1..=1_i64).map(move |dy| (cx.saturating_add(dx), cy.saturating_add(dy))));
    cells.filter_map(move |cell| grid.get(&cell).map(Vec::as_slice))
}

fn charge(steps: &mut u64, n: u64) -> Result<(), Problem> {
    *steps = steps.checked_sub(n).ok_or_else(|| {
        Problem::failed(format!(
            "Trim would take more than {STEPS} steps to find which cut paths meet: too many paths end close together, and the command is refused"
        ))
    })?;
    Ok(())
}

/// Whether some piece other than `k` has an end within [`MERGE`] of `at`: a place where something meets the piece `k`. Every entry looked at is charged to `steps`.
pub(super) fn met_at(grid: &Ends, k: usize, at: Point, steps: &mut u64) -> Result<bool, Problem> {
    for entries in ends_about(grid, at) {
        charge(steps, entries.len() as u64)?;
        if entries.iter().any(|(other, p)| *other != k && p.distance(at) <= MERGE) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The pieces of the paths `runs`, in the order of R35: the paths in the order of `runs`, and each path's pieces from its start, each with whether it is a closed path that
/// nothing cut. Refused in words when the library cannot cut them in its bounds, when it gives nothing for paths that draw something, and when there would be more than
/// [`MAX_PRODUCED`].
pub(super) fn cuts(runs: &mut [Run]) -> Result<Vec<Cut>, Problem> {
    // Each path comes back as a piece at least: more paths than a command makes shapes of are refused before the library is asked, which costs nothing.
    if runs.len() > MAX_PRODUCED {
        return Err(too_many());
    }
    // The end of an open path within the tolerance of another path touches it: it is moved onto it, and the library then finds the touch.
    let mut snap_steps = snap::STEPS;
    snap::snap_ends(runs, &mut snap_steps)?;
    let ends = ends_to_cut_at(runs)?;
    let tracks: Vec<Track> = runs.iter().map(Track::of).collect();
    let places = meeting::places(&tracks, &ends)?;
    let mut made = Vec::new();
    for (path, ((run, track), places)) in runs.iter().zip(&tracks).zip(places).enumerate() {
        made.extend(split::pieces(path, run, track, places));
        if made.len() > MAX_PRODUCED {
            return Err(too_many());
        }
    }
    Ok(made)
}

/// The places the paths are cut at: the ends of the open paths, and of the pieces the library makes of them all, each with whether it counts as it is (an end of a path,
/// or a cut a touch makes) and not only where the paths through it part.
fn ends_to_cut_at(runs: &[Run]) -> Result<Vec<(Point, bool)>, Problem> {
    let (pieces, touched) = library_pieces(runs)?;
    let grid = ends_of(&pieces);
    let mut steps = STEPS;
    let mut ends: Vec<(Point, bool)> = runs.iter().filter(|run| !run.closed()).flat_map(|run| [(run.start, true), (run.end(), true)]).collect();
    for (k, (run, touched)) in pieces.iter().zip(touched).enumerate() {
        // A closed piece that no touch cuts and nothing meets is a path nothing cut: it has no cut at its start.
        let whole = run.closed() && !touched && !met_at(&grid, k, run.start, &mut steps)?;
        if !whole {
            ends.extend([(run.start, touched), (run.end(), touched)]);
        }
    }
    Ok(ends)
}

/// The pieces the library makes of the paths, a stretch two share kept once, each with whether a touch cuts it.
fn library_pieces(runs: &[Run]) -> Result<(Vec<Run>, Vec<bool>), Problem> {
    // A curve drawn again is one path to the library: it cuts two copies where nothing meets them.
    let runs = touch::distinct(runs)?;
    // Where two paths touch and do not cross the library may see no place, one or two: the touches are found from the curves, and cut each path once.
    let tracks: Vec<Track> = runs.iter().map(Track::of).collect();
    let touches = touch::find(&tracks)?;
    let woven = if touches.is_empty() { None } else { touch::cut(&runs, &tracks, &touches)? };
    let (pieces, touched): (Vec<Run>, Vec<bool>) = match woven {
        Some(pieces) => pieces.into_iter().unzip(),
        None => ops::trim_pieces(&runs)?.into_iter().map(|piece| (piece, false)).unzip(),
    };
    if pieces.is_empty() {
        return Err(Problem::failed("the path library found nothing to cut in the shapes' paths"));
    }
    if pieces.len() > MAX_PRODUCED {
        return Err(too_many());
    }
    Ok((pieces, touched))
}
