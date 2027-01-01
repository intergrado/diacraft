use std::f64::consts::PI;

use super::*;

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

#[test]
fn a_block_hung_by_its_edge_comes_back_to_its_place_when_it_hangs_by_the_other_edge_after_a_half_turn() {
    let block = Block { size: (4.0, 1.0), pin: (3.0, 2.0), own_pin: (0.0, 0.25), flips: (false, false) };
    let before = block.middle(block.own_pin, 0.0);
    assert!(near(before, (5.0, 2.25)), "{before:?}");
    assert!(near(block.middle(block.own_pin, PI), (1.0, 1.75)), "the half turn alone puts it on the other side of its pin");
    assert!(near(block.middle((4.0, 0.75), PI), before));
}

#[test]
fn a_block_goes_over_with_a_flip_of_its_shape() {
    let of = |flips| Block { size: (4.0, 1.0), pin: (3.0, 2.0), own_pin: (0.0, 0.25), flips };
    let held = of((false, false));
    for flips in [(true, false), (false, true), (true, true)] {
        let block = of(flips);
        assert!(near(block.middle(block.own_pin, 0.0), held.middle(held.own_pin, 0.0)), "{flips:?}: the block is mirrored with the figure");
    }
}
