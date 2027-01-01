//! Kani proofs of the room of a read's trees ([`Trees::items`], [`weight`] and [`nodes_within`]).

use super::*;

/// Stands in for [`weight`]: the number itself. So the trees of a proof weigh any three numbers of 64 bits, and those that [`weight`] gives are among them.
#[expect(dead_code, reason = "only `kani::stub` names it")]
fn any_weight(nodes: u64) -> u64 {
    nodes
}

/// **The room for one tree more, with all that is held, never passes the limit**, for every limit that is one, whatever the drawing and the trees weigh and wherever the tree is put. No sum goes round.
#[kani::proof]
#[kani::stub(super::weight, any_weight)]
fn one_tree_more_never_passes_what_a_read_may_hold() {
    let (most, drawing, nodes): (u64, u64, u64) = kani::any();
    let trees = Trees { document_file: kani::any(), part: kani::any(), data: kani::any(), most_data: kani::any() };
    // The tree that is parsed takes the place of the one before it, which has been let go of.
    let (before, after) = match kani::any_where(|place: &u8| *place < 3) {
        0 => (Trees { document_file: 0, ..trees }, Trees { document_file: nodes, ..trees }),
        1 => (Trees { part: 0, ..trees }, Trees { part: nodes, ..trees }),
        _ => (Trees { data: 0, ..trees }, Trees { data: nodes, ..trees }),
    };
    // Its reason: a read that may hold any number weighs no tree ([`Reader::trees_held`]).
    kani::assume(most < u64::MAX);
    let held = drawing.saturating_add(before.items());
    // Its reason: each charge of the drawing and each tree before was held to the limit ([`Reader::may_hold`]).
    kani::assume(held <= most);
    // Its reason: a tree has no more nodes than [`nodes_within`] gives for what is left, and so weighs no more ([`a_tree_weighs_what_its_nodes_take_and_the_room_is_the_most_that_fits`]).
    kani::assume(weight(nodes) <= most - held);
    // All three trees are counted, each whole: a count that is too low would stay within any limit.
    let whole: u128 = u128::from(weight(after.document_file)) + u128::from(weight(after.part)) + u128::from(weight(after.data));
    assert!(u128::from(after.items()) == whole);
    assert!(u128::from(drawing) + whole <= u128::from(most));
    kani::cover!((nodes > 0) & (weight(nodes) == most - held) & (held > 0), "the largest tree that there is room for");
    kani::cover!((most == held) & (nodes == 0), "no room is left");
}

/// [`weight`] and [`nodes_within`] for every number below 2^28, which is a tree of 56 GB: a tree weighs what its nodes take, rounded up, and one node more than there is room for weighs more than what is left.
#[kani::proof]
fn a_tree_weighs_what_its_nodes_take_and_the_room_is_the_most_that_fits() {
    let any = || u64::from(kani::any_where(|number: &u32| *number < 1 << 28));
    let (nodes, left) = (any(), any());
    let (items, bytes) = (weight(nodes), nodes * TREE_ALONE_BYTES);
    assert!((items * ITEM_BYTES as u64 >= bytes) & (items * (ITEM_BYTES as u64) < bytes + ITEM_BYTES as u64));
    assert!((nodes <= nodes_within(left)) == (items <= left));
    kani::cover!((items == left) & (nodes > 1), "a tree that fills the room");
    kani::cover!(items == left + 1, "a tree of one item too many");
}
