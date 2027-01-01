//! The arithmetic of the lines between phases: where they lie for each way a flowchart can run, which handle of a turned phase faces them, and what a Separator held at a place would do.

use diacraft_engine::draw::container::Dir;
use diacraft_engine::draw::container::Heading;
use diacraft_engine::draw::container::swimlane::{PartInfo, StructureInfo};

use super::*;

/// Two lanes one under the next from x 1 to 7, y 5 to 8, and a band of a quarter inch above them.
const LYING: [[f64; 4]; 2] = [[1.0, 6.5, 7.0, 8.0], [1.0, 5.0, 7.0, 6.5]];
/// The phases of [`LYING`] as they run from the left.
const LEFT_FIRST: [[f64; 4]; 2] = [[1.0, 5.0, 4.0, 8.25], [4.0, 5.0, 7.0, 8.25]];
/// The same phases when the flowchart runs from the right.
const RIGHT_FIRST: [[f64; 4]; 2] = [[4.0, 5.0, 7.0, 8.25], [1.0, 5.0, 4.0, 8.25]];

fn part(id: u32, rect: [f64; 4]) -> PartInfo {
    PartInfo { id, size: 0.0, heading: Heading::Top, text: String::new(), rect: Some(rect) }
}

fn chart(dir: Dir, right_to_left: bool, lanes: &[[f64; 4]], phases: &[[f64; 4]]) -> StructureInfo {
    StructureInfo {
        pool: false,
        frame: Some(1),
        lane_list: 2,
        phase_list: Some(3),
        dir,
        right_to_left,
        length: 0.0,
        margin: 0.0,
        rect: union_of(lanes.iter().chain(phases).copied()),
        lanes: lanes.iter().enumerate().map(|(i, r)| part(10 + i as u32, *r)).collect(),
        phases: phases.iter().enumerate().map(|(i, r)| part(20 + i as u32, *r)).collect(),
        style: None,
    }
}

fn line(phase: u32, from: (f64, f64), to: (f64, f64), handle: Handle) -> PhaseLine {
    PhaseLine { phase, from, to, handle }
}

#[test]
fn lanes_that_lie_have_a_line_at_the_right_end_of_each_phase_as_long_as_the_band_is_deep() {
    let lines = lines_of(&chart(Dir::Down, false, &LYING, &LEFT_FIRST));
    assert_eq!(lines, [line(20, (4.0, 8.0), (4.0, 8.25), Handle::East), line(21, (7.0, 8.0), (7.0, 8.25), Handle::East)]);
}

#[test]
fn a_flowchart_from_right_to_left_has_its_lines_at_the_left_end_of_each_phase() {
    let lines = lines_of(&chart(Dir::Down, true, &LYING, &RIGHT_FIRST));
    assert_eq!(lines, [line(20, (4.0, 8.0), (4.0, 8.25), Handle::West), line(21, (1.0, 8.0), (1.0, 8.25), Handle::West)]);
}

#[test]
fn standing_lanes_have_a_line_under_each_phase_in_the_band_beside_them() {
    let lanes = [[2.0, 1.0, 3.25, 6.0], [3.25, 1.0, 4.5, 6.0]];
    let phases = [[1.75, 3.5, 4.5, 6.0], [1.75, 1.0, 4.5, 3.5]];
    let lines = lines_of(&chart(Dir::Across, false, &lanes, &phases));
    assert_eq!(lines, [line(20, (1.75, 3.5), (2.0, 3.5), Handle::South), line(21, (1.75, 1.0), (2.0, 1.0), Handle::South)]);
    // Read from the right, the band is on the other side and the phases still run down the page.
    let beside = [[1.75, 3.5, 4.75, 6.0], [1.75, 1.0, 4.75, 3.5]];
    let lines = lines_of(&chart(Dir::Across, true, &[[1.75, 1.0, 3.25, 6.0], [3.25, 1.0, 4.5, 6.0]], &beside));
    assert_eq!(lines, [line(20, (4.5, 3.5), (4.75, 3.5), Handle::South), line(21, (4.5, 1.0), (4.75, 1.0), Handle::South)]);
}

#[test]
fn a_flowchart_with_no_phases_or_no_band_has_no_line_and_one_phase_has_its_end() {
    assert_eq!(lines_of(&chart(Dir::Down, false, &LYING, &[])), []);
    assert_eq!(lines_of(&chart(Dir::Down, false, &LYING, &[[1.0, 5.0, 7.0, 8.0]])), [], "a phase that does not stand out beside the lanes");
    assert_eq!(lines_of(&chart(Dir::Down, false, &[], &LEFT_FIRST)), [], "no lane to stand beside");
    let one = lines_of(&chart(Dir::Down, false, &LYING, &[[1.0, 5.0, 7.0, 8.25]]));
    assert_eq!(one, [line(20, (7.0, 8.0), (7.0, 8.25), Handle::East)]);
}

#[test]
fn a_turned_or_flipped_phase_is_sized_by_the_handle_of_its_own_that_faces_the_line() {
    let flat = Basis::of_corners(&[(1.0, 1.0), (3.0, 1.0), (3.0, 2.0), (1.0, 2.0)]).unwrap();
    assert_eq!(own_handle(&flat, Handle::East), Handle::East);
    assert_eq!(own_handle(&flat, Handle::South), Handle::South);
    // Flipped left to right: its own East is on the page's left.
    let flipped = Basis::of_corners(&[(3.0, 1.0), (1.0, 1.0), (1.0, 2.0), (3.0, 2.0)]).unwrap();
    assert_eq!(own_handle(&flipped, Handle::East), Handle::West);
    assert_eq!(own_handle(&flipped, Handle::West), Handle::East);
    // A quarter turn counterclockwise: its own East is on the page's top, and its own South on the page's right.
    let turned = Basis::of_corners(&[(2.0, 1.0), (2.0, 3.0), (1.0, 3.0), (1.0, 1.0)]).unwrap();
    assert_eq!(own_handle(&turned, Handle::East), Handle::South);
    assert_eq!(own_handle(&turned, Handle::South), Handle::West);
}

#[test]
fn a_separator_splits_the_phase_under_it_and_is_refused_near_a_line() {
    let lines = PhaseLines { key: None, flowcharts: vec![flowchart_of(&chart(Dir::Down, false, &LYING, &LEFT_FIRST))] };
    assert_eq!(lines.split_at((2.5, 6.0)), SplitGhost::Line((2.5, 5.0), (2.5, 8.25)), "across the lanes and the band");
    assert_eq!(lines.split_at((1.39, 6.0)), SplitGhost::Refused, "too near the start of the phase");
    assert_eq!(lines.split_at((3.61, 6.0)), SplitGhost::Refused, "too near its line");
    assert_eq!(lines.split_at((4.39, 8.1)), SplitGhost::Refused, "too near the line of the phase before");
    assert_eq!(lines.split_at((9.0, 6.0)), SplitGhost::Elsewhere, "beside the flowchart");
    let standing = chart(Dir::Across, false, &[[2.0, 1.0, 4.5, 6.0]], &[[1.75, 3.5, 4.5, 6.0], [1.75, 1.0, 4.5, 3.5]]);
    let lines = PhaseLines { key: None, flowcharts: vec![flowchart_of(&standing)] };
    assert_eq!(lines.split_at((3.0, 2.0)), SplitGhost::Line((1.75, 2.0), (4.5, 2.0)), "across standing lanes");
    assert_eq!(lines.split_at((3.0, 3.3)), SplitGhost::Refused);
    assert!(!lines.over_pool((3.0, 2.0)));
    let pool = StructureInfo { pool: true, ..standing };
    assert!(PhaseLines { key: None, flowcharts: vec![flowchart_of(&pool)] }.over_pool((3.0, 2.0)));
}

#[test]
fn a_first_phase_that_begins_after_the_lanes_titles_is_split_by_how_far_the_point_is_from_the_lanes_edge() {
    // The drop counts the first phase from the lanes' edge, so that the titles count: a point 0.1 in after its start and 0.6 in from the edge splits it.
    let charted = |right_to_left, phases: &[[f64; 4]]| PhaseLines {
        key: None,
        flowcharts: vec![flowchart_of(&chart(Dir::Down, right_to_left, &LYING, phases))],
    };
    let lines = charted(false, &[[1.5, 5.0, 4.0, 8.25], [4.0, 5.0, 7.0, 8.25]]);
    assert_eq!(lines.split_at((1.6, 6.0)), SplitGhost::Line((1.6, 5.0), (1.6, 8.25)));
    let lines = charted(true, &[[4.0, 5.0, 6.5, 8.25], [1.0, 5.0, 4.0, 8.25]]);
    assert_eq!(lines.split_at((6.4, 6.0)), SplitGhost::Line((6.4, 5.0), (6.4, 8.25)), "from the right");
}
