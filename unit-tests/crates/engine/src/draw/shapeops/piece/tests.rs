use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn run(start: (f64, f64), segs: Vec<Seg>) -> Run {
    Run { start: p(start.0, start.1), segs }
}

#[test]
fn a_path_of_one_straight_segment_is_a_line_with_its_ends_in_its_direction() {
    let line = run((3.0, 1.0), vec![Seg::Line(p(1.0, 1.0))]);
    assert_eq!(straight(&line), Some((p(3.0, 1.0), p(1.0, 1.0))));
    // A segment of no length draws nothing, so the path is still one segment.
    let with_a_point = run((0.0, 0.0), vec![Seg::Line(p(0.0, 0.000_001)), Seg::Line(p(2.0, 0.0))]);
    assert_eq!(straight(&with_a_point), Some((p(0.0, 0.0), p(2.0, 0.0))));
}

#[test]
fn a_bent_a_curved_and_a_closed_path_are_no_line() {
    let bent = run((0.0, 0.0), vec![Seg::Line(p(1.0, 0.0)), Seg::Line(p(1.0, 1.0))]);
    let in_a_row = run((0.0, 0.0), vec![Seg::Line(p(1.0, 0.0)), Seg::Line(p(2.0, 0.0))]);
    let curve = run((0.0, 0.0), vec![Seg::Cubic(p(0.0, 1.0), p(1.0, 1.0), p(1.0, 0.0))]);
    let arc = run((0.0, 0.0), vec![Seg::Arc { to: p(1.0, 0.0), bow: 0.5 }]);
    let ring = run((0.0, 0.0), vec![Seg::Line(p(1.0, 0.0)), Seg::Line(p(0.0, 0.0))]);
    for (what, path) in
        [("bent", bent), ("two in a row", in_a_row), ("curve", curve), ("arc", arc), ("closed", ring), ("nothing", run((0.0, 0.0), vec![]))]
    {
        assert_eq!(straight(&path), None, "{what}");
    }
}

#[test]
fn with_lines_among_the_shapes_no_name_is_left_that_a_line_lacks() {
    let with_text_block = frame_names(false);
    let without = frame_names(true);
    assert!(with_text_block.contains(&CellName::new("TxtPinX")));
    assert!(!without.contains(&CellName::new("TxtPinX")));
    assert!(without.contains(&CellName::new("Width")));
    let (cells, _) = line_parts(p(0.0, 0.0), CRow::Line(p(1.0, 0.0))).unwrap();
    let held: BTreeSet<CellName> = cells.into_iter().map(|(name, _)| name).collect();
    assert!(without.iter().all(|name| held.contains(name)), "{without:?} and {held:?}");
}

#[test]
fn two_ends_at_one_place_make_no_line() {
    assert!(line_parts(p(1.0, 1.0), CRow::Line(p(1.0, 1.0))).is_none());
}

#[test]
fn a_copy_of_a_straight_path_is_a_line_and_one_of_a_bent_path_keeps_its_box() {
    let frame = Frame { min: p(0.0, 0.0), width: 1.0, height: 1.0 };
    let piece = || Piece::boxed(Vec::new(), frame);
    let straight_path = vec![run((0.0, 0.0), vec![Seg::Line(p(2.0, 0.0))])];
    let copy = vec![run((0.0, 1.0), vec![Seg::Line(p(2.0, 1.0))])];
    assert!(piece().line_of_copy(&straight_path, &copy).has_ends());
    let bent = vec![run((0.0, 0.0), vec![Seg::Line(p(2.0, 0.0)), Seg::Line(p(2.0, 2.0))])];
    assert!(!piece().line_of_copy(&bent, &copy).has_ends());
    assert!(!piece().line_of_copy(&straight_path, &[]).has_ends());
}
