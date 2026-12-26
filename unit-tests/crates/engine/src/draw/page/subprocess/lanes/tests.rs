//! Unit tests of how much Create from Selection copies.

use super::{MAX_FLOWCHARTS, check_size};
use crate::draw::container::{Flowchart, MAX_LIST_MEMBERS};

/// A flowchart with this many lanes and phases.
fn of(lanes: usize, phases: usize) -> Flowchart {
    Flowchart { frame: Some(1), lane_list: 2, lanes: vec![4; lanes], phase_list: Some(3), phases: vec![5; phases] }
}

#[test]
fn spp_r55_sixteen_flowcharts_of_512_lanes_and_phases_are_the_most() {
    let most = MAX_LIST_MEMBERS;
    assert_eq!((MAX_FLOWCHARTS, most), (16, 512));
    assert!(check_size(&of(most, most), MAX_FLOWCHARTS - 1).is_ok());
    let words = |chart: Flowchart, found: usize| check_size(&chart, found).unwrap_err().message;
    assert!(words(of(1, 1), MAX_FLOWCHARTS).contains("more than 16 cross-functional flowcharts"));
    for chart in [of(most + 1, 0), of(1, most + 1)] {
        assert!(words(chart, 0).contains("more than 512 lanes or phases"));
    }
}
