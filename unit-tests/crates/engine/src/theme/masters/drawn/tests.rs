//! What the comparison of a figure's paths costs: a file may hold a master of ours with any number of them.

use diacraft_geom::GeomRow;

use super::*;

/// How many steps are left, at most, of a command that has spent the rest.
const FEW: usize = 1_000;

/// A command that has fewer than [`FEW`] steps left.
fn nearly_spent() -> WorkLeft {
    let mut left = WorkLeft::new();
    while left.charge(1_000_000).is_some() {}
    while left.charge(FEW).is_some() {}
    left
}

/// A figure of `count` paths, each of the lines through `points`, one beside the other.
fn figure(count: u32, points: &[(f64, f64)]) -> Drawn {
    let mut left = WorkLeft::new();
    let runs = (0..count).flat_map(|k| {
        let right = f64::from(k) * 3.0;
        let rows: Vec<GeomRow> = points
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| if i == 0 { GeomRow::MoveTo { x: x + right, y } } else { GeomRow::LineTo { x: x + right, y } })
            .collect();
        Run::of_rows(&rows, Size::new(1.0, 1.0), Affine::IDENTITY, &mut left).expect("there is work left")
    });
    Drawn { parts: Vec::new(), runs: runs.map(|run| (0, run)).collect() }
}

#[test]
fn plain_strokes_are_not_compared_with_each_other() {
    let strokes = figure(100_000, &[(0.0, 0.0), (1.0, 1.0)]);
    assert_eq!(strokes.runs.len(), 100_000);
    for wide in [false, true] {
        let gaps = strokes.gaps(wide, &mut nearly_spent());
        assert!(gaps.is_some_and(|gaps| gaps.is_empty()), "wide {wide}: they cost less than {FEW} steps");
    }
}

#[test]
fn every_pair_of_paths_with_corners_is_charged_and_a_figure_past_the_steps_is_given_up() {
    let squares = figure(2_000, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]);
    for wide in [false, true] {
        assert!(squares.gaps(wide, &mut nearly_spent()).is_none(), "wide {wide}: 4,000,000 pairs");
    }
    let few = figure(3, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]);
    assert!(few.gaps(false, &mut WorkLeft::new()).is_some_and(|gaps| gaps.is_empty()), "three squares apart");
}
