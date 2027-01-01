use super::*;

const BANDS: [Band; 4] =
    [Band { middle: 0.5, after: 1.5 }, Band { middle: 2.5, after: 3.5 }, Band { middle: 4.5, after: 5.5 }, Band { middle: 6.5, after: 7.5 }];

#[test]
fn a_lane_changes_its_line_between_two_layers() {
    let lane = lane([(2.0, 1), (3.0, 2)].into_iter(), Some(1), &BANDS);
    assert_eq!(lane.corners, [(2.0, 1.5), (2.0, 3.5), (3.0, 3.5), (3.0, 5.5)]);
    assert_eq!(lane.label, Some((3.0, 4.5)), "the second stand-in, on the line of its layer");
}

#[test]
fn stand_ins_on_one_line_are_one_run() {
    let lane = lane([(2.0, 1), (2.0, 2)].into_iter(), None, &BANDS);
    assert_eq!(lane, Lane { corners: vec![(2.0, 1.5), (2.0, 5.5)], label: None });
}

#[test]
fn a_connector_with_no_stand_in_has_no_lane() {
    assert_eq!(lane(std::iter::empty(), Some(0), &BANDS), Lane::default());
}

#[test]
fn each_connector_between_two_shapes_is_a_line_with_its_own_room_and_lane() {
    let edges = [(1, 0), (0, 1), (2, 2), (0, 1)];
    let lines = lines(&edges);
    assert_eq!(lines, [1, 3, 0], "by the shapes they join, those of the same two as given, and none for a shape joined to itself");
    assert_eq!(rooms(&[1.0, f64::NAN, 9.0, -3.0], &lines), [0.0, 0.0, 1.0], "a room is that of its own connector");
    let one = |p: P| Lane { corners: vec![p], label: None };
    let lanes = vec![one((1.0, 2.0)), one((3.0, 4.0)), one((5.0, 6.0))];
    assert_eq!(as_given(edges.len(), &lines, lanes), [one((5.0, 6.0)), one((1.0, 2.0)), Lane::default(), one((3.0, 4.0))]);
}
