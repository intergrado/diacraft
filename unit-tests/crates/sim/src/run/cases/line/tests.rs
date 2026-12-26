use std::num::NonZeroU32;

use super::Line;
use crate::NodeId;
use crate::run::slots::Place;

fn place(at: u32) -> Place {
    Place(NonZeroU32::new(at).unwrap())
}

/// The token at the place 9 came first, whatever its place, and leaves from the middle.
#[test]
fn who_came_first_stands_first_in_the_line_of_a_case_at_an_element() {
    let mut line = Line::default();
    for (case, node, number, at) in [(1, 5, 20, 2), (1, 5, 10, 9), (1, 5, 30, 1), (0, 5, 1, 3), (2, 5, 1, 4), (1, 4, 1, 5), (1, 6, 1, 6)] {
        line.add((case, NodeId(node), number, place(at)));
    }
    let there = |line: &Line| line.at(1, NodeId(5)).map(|(number, at)| (number, at.0.get())).collect::<Vec<_>>();
    assert_eq!(there(&line), [(10, 9), (20, 2), (30, 1)]);
    line.remove((1, NodeId(5), 20, place(2)));
    assert_eq!(there(&line), [(10, 9), (30, 1)]);
    assert_eq!(line.at(1, NodeId(7)).count(), 0);
}
