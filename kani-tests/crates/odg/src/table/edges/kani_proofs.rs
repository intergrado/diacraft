//! Kani proofs of the lines that cross at a grid point ([`Edges::crossing_width`]) and of the runs that lie in a grid ([`lies_in`]).

use super::*;

/// The runs of one grid line under proof: one that ends at the point, one that begins there and one that goes over it, or the two strokes of a double line beside a third.
const RUNS: usize = 3;

/// The tracks of the axis that the runs go along.
const TRACKS: u8 = 4;

/// Any run of one line with the width of its line: whole numbers of up to 255, which `f64` compares as they are.
fn any_run() -> (u32, u32, f64) {
    let (from, to): (u8, u8) = kani::any();
    // Its reason: [`Edges::new`] takes only runs that lie in the grid.
    kani::assume((from < to) & (to <= TRACKS));
    (from.into(), to.into(), f64::from(kani::any::<u8>()))
}

/// [`Edges::crossing_width`] for **every** three runs of a grid line, in both axes and at every grid point: the width of the thinnest of those that touch the point, and none where nothing does.
#[kani::proof]
#[kani::unwind(5)]
fn the_thinnest_of_the_lines_that_touch_a_point_is_given() {
    let runs: [(u32, u32, f64); RUNS] = std::array::from_fn(|_| any_run());
    // Its reason: [`Edges::new`] sorts them by it.
    kani::assume(((runs[0].0, runs[0].1) <= (runs[1].0, runs[1].1)) & ((runs[1].0, runs[1].1) <= (runs[2].0, runs[2].1)));
    let (is_across, edge): (bool, u8) = kani::any();
    kani::assume(edge <= TRACKS);
    let (held, none) = (vec![Vec::from(runs)], Vec::new());
    let (axis, edges) = if is_across { (Axis::Across, Edges { across: none, down: held }) } else { (Axis::Down, Edges { across: held, down: none }) };
    let given = edges.crossing_width(axis, edge.into(), 0);
    let mut thinnest: Option<f64> = None;
    let mut touching = 0u8;
    for (from, to, width) in runs {
        if (from <= u32::from(edge)) & (u32::from(edge) <= to) {
            touching += 1;
            thinnest = Some(thinnest.map_or(width, |least| if width < least { width } else { least }));
        }
    }
    assert!(given == thinnest);
    assert!(edges.crossing_width(axis, edge.into(), 1).is_none());
    kani::cover!(touching == 3, "three lines at the point");
    kani::cover!((touching == 1) & (runs[0].1 < u32::from(edge)), "a run that ends before the point");
    kani::cover!(touching == 0, "nothing crosses there");
    std::mem::forget(edges);
}

/// [`lies_in`] for **every** run and grid of 32 bits: its line is one of the grid's, and it covers a track at least and none past the last.
#[kani::proof]
fn a_run_lies_in_a_grid_just_when_its_line_and_its_tracks_are_of_it() {
    let axis = if kani::any() { Axis::Across } else { Axis::Down };
    let run = Run { axis, edge: kani::any(), from: kani::any(), to: kani::any(), offset: 0.0 };
    let (rows, columns): (u32, u32) = kani::any();
    let is_across = axis == Axis::Across;
    let (lines, tracks) = (if is_across { rows } else { columns }, if is_across { columns } else { rows });
    let track: u32 = kani::any();
    let is_covered = (run.from <= track) & (track < run.to);
    let lies = lies_in(run, rows, columns);
    assert!(!lies | ((run.edge <= lines) & (run.from < run.to) & (!is_covered | (track < tracks))));
    assert!(lies | (run.edge > lines) | (run.from >= run.to) | (run.to > tracks));
    kani::cover!(lies & (run.edge == lines) & is_covered, "a run along the last line");
    kani::cover!(!lies & (run.edge <= lines) & (run.to > tracks), "a run past the last track");
    kani::cover!(!lies & (run.edge <= lines) & (run.from == run.to) & (run.to <= tracks), "a run beside no track");
}
