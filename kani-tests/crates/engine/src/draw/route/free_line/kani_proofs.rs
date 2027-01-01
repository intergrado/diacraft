//! Kani harnesses of the right-angle line between two free places ([`FreeLine`]).
//!
//! The corners of a line are the coordinates of its ends and one sum, so what they are is proved for any two places within a million units of the origin. The limits of the rule are proved for a line in
//! 1024ths of an inch, in which 0.625 in is a whole number and the least leg, two thirds of 0.176 in, lies between two of them: which side a limit itself falls on is a unit test's.

use super::{Dir, FreeLine, P, ways};

/// The line between any two places and the one tried in its place begin at the begin and end at the end, each leg level or upright to the last bit and across the one before it, so that none runs back.
/// There are two places with nothing to try, four, or three: then the two lines go round the two corners of the box between the places, neither of which is an end. For a page of any lengths.
macro_rules! a_line_joins_its_ends_by_square_legs {
    ($name:ident, $right:expr, $down:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let page = FreeLine { right: $right, down: $down, longest: any_lengths(), step: any_lengths(), nearly: any_lengths().0 };
            let (b, e) = (any_place(), any_place());
            let (first, other) = page.route(b, e);
            assert!(first[0] == b && first[first.len() - 1] == e);
            let Some(other) = other else {
                assert!(first.len() == 2);
                return;
            };
            assert!(other[0] == b && other[other.len() - 1] == e && other.len() == first.len());
            assert!(is_square(&first) && is_square(&other));
            if first.len() == 3 {
                let corners = [(e.0, b.1), (b.0, e.1)];
                assert!((first[1] == corners[0] && other[1] == corners[1]) || (first[1] == corners[1] && other[1] == corners[0]));
                assert!(corners[0] != b && corners[0] != e && corners[1] != b && corners[1] != e);
            }
            kani::cover!(first.len() == 4, "a line that steps");
            kani::cover!(first.len() == 3, "a line with one bend");
        }
    };
}

a_line_joins_its_ends_by_square_legs!(a_line_on_the_page_joins_its_ends_by_square_legs, Dir::Right, Dir::Down);
a_line_joins_its_ends_by_square_legs!(a_line_in_a_frame_on_its_side_joins_its_ends_by_square_legs, Dir::Up, Dir::Right);

/// A long level line steps down by half of the space between shapes and a long upright one to the right, by the page's own ways whichever way the frame lies, and the one tried in its place goes the other
/// way by the same. For ends in sixteenths within 8 of the origin.
macro_rules! a_long_line_steps_by_the_ways_of_the_page {
    ($name:ident, $right:expr, $down:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (right, down): (Dir, Dir) = ($right, $down);
            let (x, y, to): (i8, i8, i8) = (kani::any(), kani::any(), kani::any());
            let units = |v: i8| f64::from(v) / 16.0;
            let is_level: bool = kani::any();
            let b = (units(x), units(y));
            let is_along_x = is_level == right.horizontal();
            let e = if is_along_x { (units(to), b.1) } else { (b.0, units(to)) };
            let length = (i32::from(to) - i32::from(if is_along_x { x } else { y })).abs();
            let (first, other) = page(kani::any(), right, down).route(b, e);
            assert!((first.len() == 4) == (length > 10) && other.is_some() == (length > 10));
            let Some(other) = other else { return };
            let v = if is_level { down.vector() } else { right.vector() };
            let beside = |p: P, by: f64| (p.0 + v.0 * by, p.1 + v.1 * by);
            assert!(first[1] == beside(b, 0.1875) && first[2] == beside(e, 0.1875));
            assert!(other[1] == beside(b, -0.1875) && other[2] == beside(e, -0.1875));
            kani::cover!(is_level, "a level line");
            kani::cover!(!is_level, "an upright one");
        }
    };
}

a_long_line_steps_by_the_ways_of_the_page!(a_long_line_on_the_page_steps_down_or_to_the_right, Dir::Right, Dir::Down);
a_long_line_steps_by_the_ways_of_the_page!(a_long_line_in_a_group_turned_to_the_left_steps_down_or_to_the_right, Dir::Down, Dir::Left);
a_long_line_steps_by_the_ways_of_the_page!(a_long_line_in_a_group_turned_to_the_right_steps_down_or_to_the_right, Dir::Up, Dir::Right);
a_long_line_steps_by_the_ways_of_the_page!(a_long_line_in_a_group_turned_about_steps_down_or_to_the_right, Dir::Left, Dir::Up);
a_long_line_steps_by_the_ways_of_the_page!(a_long_line_in_a_flipped_group_steps_down_or_to_the_right, Dir::Left, Dir::Down);

/// A page with 0.25 in for its shapes and 0.375 in between them, with a color scheme or none, in a frame with the page's ways `right` and `down`.
fn page(has_scheme: bool, right: Dir, down: Dir) -> FreeLine {
    FreeLine::new(1.0, ((0.25, 0.25), (0.375, 0.375)), has_scheme, [right, down])
}

fn any_place() -> P {
    let at: P = (kani::any(), kani::any());
    kani::assume(at.0 >= -1.0e6 && at.0 <= 1.0e6 && at.1 >= -1.0e6 && at.1 <= 1.0e6);
    at
}

/// Two lengths of a page, above nothing and up to a million units.
fn any_lengths() -> P {
    let lengths: P = (kani::any(), kani::any());
    kani::assume(lengths.0 > 0.0 && lengths.0 <= 1.0e6 && lengths.1 > 0.0 && lengths.1 <= 1.0e6);
    lengths
}

/// Whether each leg of `points` is level or upright to the last bit, and across the one before it.
fn is_square(points: &[P]) -> bool {
    let is_level = |i: usize| points[i].1 == points[i + 1].1;
    let is_upright = |i: usize| points[i].0 == points[i + 1].0;
    match points.len() {
        3 => (is_level(0) && is_upright(1)) || (is_upright(0) && is_level(1)),
        4 => (is_level(0) && is_upright(1) && is_level(2)) || (is_upright(0) && is_level(1) && is_upright(2)),
        _ => false,
    }
}

/// Which leg of a line with one bend comes first. On a page with a color scheme it is the shorter one where the line is long and less than two thirds of 0.176 in off a level or an upright one. In every
/// other case it is the one across the page where the line is long across and not up and down, and else the other. So on a page without a scheme a long line that is nearly level or upright has its long leg first.
/// For ends in 1024ths of an inch, up to 32 in apart.
#[kani::proof]
#[kani::unwind(6)]
fn the_leg_that_comes_first_goes_by_how_long_the_line_is_each_way() {
    let (x, y): (i16, i16) = (kani::any(), kani::any());
    kani::assume(x != 0 && y != 0);
    let units = |v: i16| f64::from(v) / 1024.0;
    let b = (2.0, 3.0);
    let (level, upright) = (i32::from(x).abs(), i32::from(y).abs());
    let has_scheme: bool = kani::any();
    let (first, _) = page(has_scheme, Dir::Right, Dir::Down).route(b, (b.0 + units(x), b.1 + units(y)));
    let (is_wide, is_tall) = (level > 640, upright > 640);
    let is_nearly = (level <= 120 && is_tall) || (upright <= 120 && is_wide);
    let is_level_first = if is_nearly && has_scheme { level < upright } else { is_wide && !is_tall };
    assert!(first.len() == 3 && (first[1].1 == b.1) == is_level_first);
    assert!(!is_nearly || (is_level_first == (level < upright)) == has_scheme);
    kani::cover!(is_nearly & has_scheme & is_level_first, "nearly upright, the short leg first");
    kani::cover!(is_nearly & has_scheme & !is_level_first, "nearly level, the short leg first");
    kani::cover!(is_nearly & !has_scheme & is_level_first, "nearly level, the long leg first");
    kani::cover!(is_nearly & !has_scheme & !is_level_first, "nearly upright, the long leg first");
    kani::cover!(is_wide & is_tall, "long both ways");
    kani::cover!(!is_wide & !is_tall, "short both ways");
}

/// The step is half of the space between shapes. On a page with a color scheme it is no shorter than 0.176 in on paper. On one without it is that half, however small, and no line is nearly level or
/// upright there. On both a line is long past the page's shape size and that space together. For a page whose lengths and whose units to an inch are sixteenths up to 16.
#[kani::proof]
fn the_lengths_of_a_line_are_those_of_its_page() {
    let numbers: [u8; 5] = [kani::any(), kani::any(), kani::any(), kani::any(), kani::any()];
    kani::assume(numbers[0] > 0 && numbers[1] > 0 && numbers[2] > 0 && numbers[3] > 0 && numbers[4] > 0);
    let units = |i: usize| f64::from(numbers[i]) / 16.0;
    let (per_inch, size, between): (f64, P, P) = (units(0), (units(1), units(2)), (units(3), units(4)));
    let has_scheme: bool = kani::any();
    let line = FreeLine::new(per_inch, (size, between), has_scheme, [Dir::Right, Dir::Down]);
    let least = if has_scheme { 0.176 * per_inch } else { 0.0 };
    assert!(has_scheme || (line.step == (between.0 / 2.0, between.1 / 2.0) && line.nearly == 0.0));
    assert!(!has_scheme || (line.nearly > 0.0 && line.nearly < least));
    assert!(line.step.0 >= least && line.step.1 >= least);
    assert!(line.step.0 == least || line.step.0 == between.0 / 2.0);
    assert!(line.step.1 == least || line.step.1 == between.1 / 2.0);
    assert!(line.step.0 >= between.0 / 2.0 && line.step.1 >= between.1 / 2.0);
    let sixteenths = |i: usize| f64::from(u16::from(numbers[i]) + u16::from(numbers[i + 2])) / 16.0;
    assert!(line.longest == (sixteenths(1), sixteenths(2)));
    kani::cover!(line.step.0 > least, "a step of half the space");
    kani::cover!(line.step.1 > between.1 / 2.0, "the least step");
    kani::cover!(!has_scheme & (between.0 < 0.352 * per_inch), "a step under the least one, on a page without a scheme");
}

/// The page's right and its down are square to each other in every frame, the way down is the nearest of the frame's four, and the way to the right points to the page's right: for a frame turned by any
/// angle, flipped or not. The two sides of the turn are any two numbers in 128ths, both on the one axis at an eighth of a turn too.
#[kani::proof]
fn the_two_ways_of_a_page_are_square_to_each_other_in_every_frame() {
    let (cos, sin): (i8, i8) = (kani::any(), kani::any());
    kani::assume(cos != 0 || sin != 0);
    let units = |v: i8| f64::from(v) / 128.0;
    let is_flipped: bool = kani::any();
    let flip = if is_flipped { -1.0 } else { 1.0 };
    let (right, down) = ((flip * units(cos), units(sin)), (flip * units(sin), -units(cos)));
    let [to_right, to_down] = ways(right, down);
    assert!(to_right.horizontal() != to_down.horizontal());
    assert!(Some(to_down) == Dir::from_vector(down.0, down.1));
    let along = |way: Dir, v: P| match way {
        Dir::Right => v.0,
        Dir::Left => -v.0,
        Dir::Up => v.1,
        Dir::Down => -v.1,
    };
    assert!(along(to_right, right) > 0.0 && along(to_down, down) > 0.0);
    kani::cover!(cos == sin, "an eighth of a turn");
    kani::cover!(cos == 0, "a quarter of a turn");
}
