use super::*;

fn run(axis: Axis, edge: u32, from: u32, to: u32) -> Run {
    Run { axis, edge, from, to, offset: 0.0 }
}

#[test]
fn a_run_lies_in_the_grid_it_fits() {
    assert!(lies_in(run(Axis::Across, 2, 0, 3), 2, 3));
    assert!(lies_in(run(Axis::Down, 3, 0, 2), 2, 3));
    for off in
        [run(Axis::Across, 3, 0, 1), run(Axis::Across, 0, 0, 4), run(Axis::Across, 0, 1, 1), run(Axis::Down, 4, 0, 1), run(Axis::Down, 0, 0, 3)]
    {
        assert!(!lies_in(off, 2, 3), "{off:?}");
    }
}

#[test]
fn an_end_is_crossed_by_the_thinnest_line_that_reaches_its_point() {
    let runs =
        [(run(Axis::Down, 1, 0, 1), 0.5), (run(Axis::Down, 1, 1, 2), 0.25), (run(Axis::Down, 2, 1, 2), 0.125), (run(Axis::Down, 9, 0, 2), 1.0)];
    let edges = Edges::new(runs, 2, 3);
    assert_eq!(edges.crossing_width(Axis::Across, 0, 1), Some(0.5));
    assert_eq!(edges.crossing_width(Axis::Across, 1, 1), Some(0.25), "both pieces touch row line 1");
    assert_eq!(edges.crossing_width(Axis::Across, 2, 1), Some(0.25));
    assert_eq!(edges.crossing_width(Axis::Across, 0, 2), None);
    assert_eq!(edges.crossing_width(Axis::Across, 0, 9), None);
    assert_eq!(edges.crossing_width(Axis::Down, 1, 0), None);
}

#[test]
fn runs_that_go_on_from_each_other_are_one() {
    let shifted = Run { offset: 0.1, ..run(Axis::Across, 0, 2, 3) };
    let runs = [run(Axis::Across, 0, 1, 2), run(Axis::Down, 0, 0, 1), shifted, run(Axis::Across, 0, 0, 1), run(Axis::Across, 1, 2, 3)];
    assert_eq!(joined(&runs), vec![run(Axis::Across, 0, 0, 2), shifted, run(Axis::Across, 1, 2, 3), run(Axis::Down, 0, 0, 1)]);
}
