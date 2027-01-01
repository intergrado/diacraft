//! Kani harnesses of a line of the icon editor (`Picture::line`): it ends, for every two ends, and draws both.
//!
//! A line of `W` points across and `D` down is up to 8,192 steps long, so its loop is proved by one step. After `i` steps across and `j` down the line is `off = Wj - Di` from the point, and
//! `line_step` holds the error `off + W - D`. Twice `off` is no more than the longer of `W` and `D`: so at the start (`i = j = 0`, where the first point is drawn), and after each step, by the first
//! harness, which also shows that the longer way goes one point on every time. By the second and the third no way goes on once it is at its end. So after as many steps as the longer way has points
//! both ways are at their end: with `i = W`, `2W(j - D)` is no more than `W`, which leaves `j = D` alone. There the loop draws the last point and stops.
//!
//! The three take `off` as a number of its own or as one product. One harness with `i` and `j` and both products had no answer in 300 seconds. `Picture::line` holds both ends within 4,096 points of
//! the picture's corner first.

use super::*;

/// The most points a line goes one way: from 4,096 before the corner to 4,096 past it.
const MOST: i32 = 8_192;

/// How many points a line goes one way.
fn any_length() -> i32 {
    let length: i32 = kani::any();
    kani::assume((0 <= length) & (length <= MOST));
    length
}

/// One step of a line `across` and `down` long from a place at `off`: whether it goes across, whether it goes down, and the error after it. No number overflows, also far from the corner.
fn step(across: i32, down: i32, off: i32) -> (bool, bool, i32) {
    let from: (i32, i32) = (kani::any(), kani::any());
    kani::assume((from.0.unsigned_abs() <= 4_096) & (from.1.unsigned_abs() <= 4_096));
    let way = (if kani::any() { 1 } else { -1 }, if kani::any() { 1 } else { -1 });
    let (at, error) = line_step(from, off + across - down, (across, -down), way);
    let on = ((at.0 - from.0) * way.0, (at.1 - from.1) * way.1);
    assert!(((on.0 == 0) | (on.0 == 1)) & ((on.1 == 0) | (on.1 == 1)));
    (on.0 == 1, on.1 == 1, error)
}

/// [`line_step`] for a line of **every** length and direction and **every** distance from it that twice is no more than the longer way: that way goes one point on, and the distance and the error after
/// the step are again such a distance and its error.
#[kani::proof]
fn a_step_goes_on_along_the_longer_way_and_stays_by_the_line() {
    let (across, down, off) = (any_length(), any_length(), kani::any::<i32>());
    let longer = across.max(down);
    kani::assume((longer > 0) & (off.unsigned_abs() <= MOST.unsigned_abs()));
    kani::assume(off.abs() * 2 <= longer);
    let (goes_across, goes_down, error) = step(across, down, off);
    assert!(if across >= down { goes_across } else { goes_down });
    let after = off + if goes_down { across } else { 0 } - if goes_across { down } else { 0 };
    assert!(after.abs() * 2 <= longer);
    assert!(error == after + across - down);
    kani::cover!(goes_across & goes_down & (down < across), "a step aslant");
    kani::cover!(goes_down & !goes_across & (down == MOST), "a step straight down on the longest line");
}

/// The same for a place that is at the end across, `left` points above the end down: the step goes down alone.
#[kani::proof]
fn a_line_at_its_end_across_goes_down_alone() {
    let (across, down, left) = (any_length(), any_length(), any_length());
    kani::assume((0 < left) & (left <= down));
    let off = -across * left;
    kani::assume(off.abs() * 2 <= across.max(down));
    let (goes_across, goes_down, _) = step(across, down, off);
    assert!(goes_down & !goes_across);
    kani::cover!((left == 3) & (across > 100), "three points above the end");
}

/// The same for a place that is at the end down, `left` points before the end across: the step goes across alone.
#[kani::proof]
fn a_line_at_its_end_down_goes_across_alone() {
    let (across, down, left) = (any_length(), any_length(), any_length());
    kani::assume((0 < left) & (left <= across));
    let off = down * left;
    kani::assume(off.abs() * 2 <= across.max(down));
    let (goes_across, goes_down, _) = step(across, down, off);
    assert!(goes_across & !goes_down);
    kani::cover!((left == 3) & (down > 100), "three points before the end");
}
