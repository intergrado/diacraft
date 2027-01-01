use super::*;

/// A routing of reached pages inside another, to [`MAX_REACH_DEPTH`] deep, and no deeper: the next is refused, and one that ends makes room for the next.
#[test]
fn the_routings_of_reached_pages_one_inside_another_are_bounded() {
    let mut held: Vec<ReachDepth> = Vec::new();
    for _ in 0..MAX_REACH_DEPTH {
        held.push(ReachDepth::enter().expect("room"));
    }
    assert!(ReachDepth::enter().is_none(), "one more than the most is refused");
    held.pop();
    let again = ReachDepth::enter();
    assert!(again.is_some(), "a routing that ended leaves room");
    drop(again);
    held.clear();
    assert_eq!(REACH_DEPTH.with(std::cell::Cell::get), 0, "every routing that ended has given its place back");
}
