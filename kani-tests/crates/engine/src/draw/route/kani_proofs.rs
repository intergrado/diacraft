//! Kani harnesses of where the middle leg of a Z crosses: [`crossing`], the place of the leg between the two ends, and [`z_across`], the four points. Each harness says its law.

use super::{Dir, P, Turn, ZlegEnd, crossing, z_across};

/// The crossing lies between the two ends for a turn of any distance out of one of them, one that is no number or not above 0 too. The ends and the distance are any numbers of single precision, of any
/// size and any way apart: with those of double precision the solver has no answer. The law is the same there, since a turn is less than the way and a sum is rounded to the nearest number, which the
/// other end is one of. A unit test goes over ends of every size and turns a hair shorter than the way.
macro_rules! the_crossing_lies_between_the_ends {
    ($name:ident, $near:expr) => {
        #[kani::proof]
        fn $name() {
            let (from, to, distance): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
            kani::assume(from.is_finite() && to.is_finite());
            let (from, to, distance) = (f64::from(from), f64::from(to), f64::from(distance));
            let at = crossing(from, to, Some(Turn { distance, near: $near }));
            assert!(at >= from.min(to) && at <= from.max(to));
            kani::cover!(at != (from + to) / 2.0, "a turn that moves the leg");
        }
    };
}

the_crossing_lies_between_the_ends!(the_crossing_near_the_begin_lies_between_the_ends, ZlegEnd::Begin);
the_crossing_lies_between_the_ends!(the_crossing_near_the_end_lies_between_the_ends, ZlegEnd::End);

/// A turn whose distance is not above 0, is no number or is no less than the way between the ends gives half way, `(from + to) / 2.0` bit for bit. For ends and distances of single precision, of any size.
/// With no turn that is so for any ends (`half_way_lies_between_any_two_finite_ends`).
macro_rules! a_turn_that_does_not_fit_gives_half_way {
    ($name:ident, $near:expr) => {
        #[kani::proof]
        fn $name() {
            let (from, to, distance): (f32, f32, f32) = (kani::any(), kani::any(), kani::any());
            kani::assume(from.is_finite() && to.is_finite());
            let (from, to, distance) = (f64::from(from), f64::from(to), f64::from(distance));
            kani::assume(!(distance > 0.0 && (to - from).abs() > distance));
            assert!(crossing(from, to, Some(Turn { distance, near: $near })).to_bits() == ((from + to) / 2.0).to_bits());
            kani::cover!(distance.is_nan(), "a turn of no number");
            kani::cover!(distance > 0.0, "a turn no shorter than the way");
        }
    };
}

a_turn_that_does_not_fit_gives_half_way!(a_turn_near_the_begin_that_does_not_fit_gives_half_way, ZlegEnd::Begin);
a_turn_that_does_not_fit_gives_half_way!(a_turn_near_the_end_that_does_not_fit_gives_half_way, ZlegEnd::End);

/// The leg stands between the two ends and on neither, whatever the turn is. For ends within 128 units of the origin and turns, all in whole 2^-20 of a unit, a little less than a millionth: there every
/// sum is exact. For other numbers a turn that leaves less of the way than the last digit of an end may round to the other end; the turn that a line takes leaves a millionth, or a quarter of the way.
macro_rules! the_crossing_stands_on_neither_end {
    ($name:ident, $near:expr) => {
        #[kani::proof]
        #[kani::solver(kissat)]
        fn $name() {
            let most: i32 = 1 << 27;
            let (from, to, turn): (i32, i32, i32) = (kani::any(), kani::any(), kani::any());
            kani::assume(from >= -most && from <= most && to >= -most && to <= most && from != to && turn >= 1 && turn <= 2 * most);
            let units = |v: i32| f64::from(v) / 1_048_576.0;
            let (from, to) = (units(from), units(to));
            let at = crossing(from, to, Some(Turn { distance: units(turn), near: $near }));
            assert!(at > from.min(to) && at < from.max(to));
        }
    };
}

the_crossing_stands_on_neither_end!(the_crossing_near_the_begin_stands_on_neither_end, ZlegEnd::Begin);
the_crossing_stands_on_neither_end!(the_crossing_near_the_end_stands_on_neither_end, ZlegEnd::End);

/// Where the way between the ends is longer than the turn, the leg stands the turn out of the end it names, toward the other, and else half way. For ends and turns in sixteenths.
macro_rules! the_crossing_stands_a_turn_from_its_end {
    ($name:ident, $near:expr, $sign:expr) => {
        #[kani::proof]
        fn $name() {
            let (from, to, turn): (i8, i8, u8) = (kani::any(), kani::any(), kani::any());
            kani::assume(turn > 0);
            let at = crossing(f64::from(from) / 16.0, f64::from(to) / 16.0, Some(Turn { distance: f64::from(turn) / 16.0, near: $near }));
            let (from, to, turn) = (i32::from(from), i32::from(to), i32::from(turn));
            let sign: i32 = $sign;
            let near_end = if sign > 0 { from } else { to };
            let toward = if to > from { sign } else { -sign };
            let is_whole = (to - from).abs() > turn;
            let twice = if is_whole { 2 * (near_end + toward * turn) } else { from + to };
            assert!(at == f64::from(twice) / 32.0);
            kani::cover!(is_whole & (to < from), "a line that runs back");
            kani::cover!(!is_whole, "half way");
        }
    };
}

the_crossing_stands_a_turn_from_its_end!(the_crossing_stands_a_turn_from_the_begin, ZlegEnd::Begin, 1);
the_crossing_stands_a_turn_from_its_end!(the_crossing_stands_a_turn_from_the_end, ZlegEnd::End, -1);

/// The four points of a Z between any two finite places, the leg across at any place: it begins at the begin and ends at the end, and its legs are level, upright and level for a line that leaves
/// level, and the other way for one that leaves upright, to the last bit.
macro_rules! a_z_is_made_of_level_and_upright_legs {
    ($name:ident, $way:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (b, e, at): (P, P, f64) = (kani::any(), kani::any(), kani::any());
            kani::assume(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite() && at.is_finite());
            let way: Dir = $way;
            let points = z_across(b, way, e, at);
            assert!(points.len() == 4);
            assert!(points[0] == b && points[3] == e);
            let is_level = |i: usize| points[i].1 == points[i + 1].1;
            let is_upright = |i: usize| points[i].0 == points[i + 1].0;
            if way.horizontal() {
                assert!(is_level(0) && is_upright(1) && is_level(2) && points[1].0 == at);
            } else {
                assert!(is_upright(0) && is_level(1) && is_upright(2) && points[1].1 == at);
            }
        }
    };
}

a_z_is_made_of_level_and_upright_legs!(a_z_that_leaves_level_is_made_of_level_and_upright_legs, Dir::Left);
a_z_is_made_of_level_and_upright_legs!(a_z_that_leaves_upright_is_made_of_level_and_upright_legs, Dir::Up);

/// Half way lies between any two finite ends. Two ends that add up to more than the largest number are crossed with each end halved first, never at an infinity.
#[kani::proof]
fn half_way_lies_between_any_two_finite_ends() {
    let (from, to): (f64, f64) = (kani::any(), kani::any());
    kani::assume(from.is_finite() && to.is_finite());
    let at = crossing(from, to, None);
    assert!(at >= from.min(to) && at <= from.max(to));
    kani::cover!(!(from + to).is_finite(), "two ends whose sum is past the largest number");
    kani::cover!((from < 0.0) & (to > 0.0) & !(to - from).is_finite(), "two ends whose way is past it");
}

/// A turn that fits moves the leg its distance out of the end it names: between 0 and 10, a turn of 1 crosses 1 out of that end. The covers show that a turn
/// near the begin is picked, and moves the leg, for some ends and distance.
#[kani::proof]
fn a_turn_that_fits_moves_the_leg_out_of_the_end_it_names() {
    let near = if kani::any() { ZlegEnd::Begin } else { ZlegEnd::End };
    let (from, to): (f64, f64) = if kani::any() { (0.0, 10.0) } else { (10.0, 0.0) };
    let turn = Some(Turn { distance: 1.0, near });
    assert!(turn.is_some_and(|t| t.near == near));
    let out_of = if near == ZlegEnd::Begin { from } else { to };
    assert!((crossing(from, to, turn) - out_of).abs() == 1.0);
    kani::cover!(near == ZlegEnd::Begin, "a turn near the begin");
    kani::cover!(near == ZlegEnd::End, "a turn near the end");
    let (a, b, d): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(a.is_finite() && b.is_finite() && d.is_finite());
    let at = crossing(a, b, Some(Turn { distance: d, near: ZlegEnd::Begin }));
    kani::cover!(at.is_finite() & (at != (a + b) / 2.0), "any ends, and a turn near the begin that moves the leg");
}

/// A line drawn the other way has its leg at the same place: near its begin where the first is near its end. For ends and turns in sixteenths, the turns that are none among them.
#[kani::proof]
fn the_crossing_is_the_same_for_a_line_drawn_the_other_way() {
    let (a, b, turn): (i8, i8, i8) = (kani::any(), kani::any(), kani::any());
    let units = |v: i8| f64::from(v) / 16.0;
    let (from, to, distance) = (units(a), units(b), units(turn));
    let there = crossing(from, to, Some(Turn { distance, near: ZlegEnd::Begin }));
    assert!(there == crossing(to, from, Some(Turn { distance, near: ZlegEnd::End })));
    kani::cover!((there != from) & (there != to) & (turn > 0) & (a > b), "a leg between the ends");
}
