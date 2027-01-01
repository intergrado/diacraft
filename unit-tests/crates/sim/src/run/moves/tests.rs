use super::Moves;
use crate::{FlowId, Ticks};

fn flows(moves: &Moves) -> Vec<u32> {
    moves.all().iter().map(|step| step.flow.0).collect()
}

#[test]
fn the_newest_moves_are_kept_and_none_without_a_wish() {
    let mut moves = Moves::default();
    moves.add(Ticks::ZERO, FlowId(9));
    moves.rest();
    assert_eq!(flows(&moves), Vec::<u32>::new());
    moves.keep(3);
    for flow in 0..5 {
        moves.add(Ticks::ZERO, FlowId(flow));
    }
    moves.rest();
    assert_eq!(flows(&moves), [2, 3, 4]);
    moves.keep(2);
    assert_eq!(flows(&moves), [3, 4]);
    moves.clear();
    assert_eq!(flows(&moves), Vec::<u32>::new());
}
