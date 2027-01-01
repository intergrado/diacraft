//! The direction.

use diacraft_mermaid::Direction;

use super::direction_of;

const FROM: (f64, f64) = (0.0, 0.0);

#[test]
fn the_longer_way_of_the_links_decides() {
    for (to, direction) in [
        ((3.0, -1.0), Direction::LeftToRight),
        ((-3.0, 1.0), Direction::RightToLeft),
        ((1.0, -3.0), Direction::TopToBottom),
        ((1.0, 3.0), Direction::BottomToTop),
        ((2.0, -2.0), Direction::TopToBottom),
        ((0.0, 0.0), Direction::TopToBottom),
    ] {
        assert_eq!(direction_of(&[(FROM, to)], &[]), direction, "{to:?}");
    }
}

/// The ways of all the links are summed, so that one link back does not turn a chart.
#[test]
fn the_ways_of_all_links_are_summed() {
    let links = [(FROM, (2.0, 0.0)), ((2.0, 0.0), (4.0, 0.0)), ((4.0, 0.0), (3.0, 0.0))];
    assert_eq!(direction_of(&links, &[]), Direction::LeftToRight);
}

#[test]
fn without_a_link_the_nodes_spread_across_the_direction() {
    assert_eq!(direction_of(&[], &[FROM, (5.0, 0.5)]), Direction::TopToBottom);
    assert_eq!(direction_of(&[], &[FROM, (0.5, 5.0)]), Direction::LeftToRight);
    assert_eq!(direction_of(&[], &[(1.0, 1.0)]), Direction::TopToBottom);
    assert_eq!(direction_of(&[], &[]), Direction::TopToBottom);
}
