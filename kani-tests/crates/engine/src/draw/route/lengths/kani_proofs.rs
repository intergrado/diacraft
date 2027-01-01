//! Kani harnesses of how far from an end the middle leg of a line stands: [`Lengths::turn`], [`Lengths::has_room`],
//! [`Lengths::has_room_halved`], [`Lengths::share_between`], [`Lengths::halved`], [`Lengths::between_points`], [`Lengths::changed_over`]
//! and [`Lengths::no_less_than`].
//!
//! The halving has a bound of [`MAX_HALVES`] rounds. Two kinds of harness go round it:
//! - **any line on one page:** the page's lengths are plain numbers, so each round is one comparison, and all 64 rounds are walked for a line of any length, no number too;
//! - **any page:** the space between shapes and the Connector to shape are any numbers up to an inch on paper, and a line is no shorter than a sixteenth of an inch, for which four halves are enough.
//!
//! **Not proved here:** a line shorter than a sixteenth on a page other than those named, and a page whose cells are no lengths. The unit tests go over every page in sixteenths at three scales, with
//! lines down to a billionth of a unit, and over pages and lines of hostile numbers.

use super::{LEAST_LEG, LEAST_STEP, Lengths, MAX_HALVES, ON_EDGE};
use crate::draw::route::Dir;

/// A line of any length on a page of `$per_inch` drawing units to an inch on paper, `$avenue` between its shapes, `$node` for its Connector to shape and `$least` for its least step: the turn is half of
/// the space between shapes, or the least step where that is more, halved from none to 64 times, whatever the length is, no number too. For a line of a billionth of a unit or longer it is above 0 and shorter than the line.
macro_rules! a_line_of_any_length_turns_inside_itself {
    ($name:ident, $per_inch:expr, $avenue:expr, $node:expr, $least:expr) => {
        #[kani::proof]
        #[kani::unwind(66)]
        fn $name() {
            let (per_inch, avenue, node, least): (f64, f64, f64, f64) = ($per_inch, $avenue, $node, $least);
            let page = Lengths::of_turns(per_inch, (avenue, avenue), (node, node)).no_less_than(least * per_inch);
            let length = any_length();
            let turn = page.turn(any_way(), length);
            let halved = (avenue / 2.0).max(least * per_inch).to_bits() - turn.to_bits();
            assert!(halved % HALF == 0 && halved / HALF <= MAX_HALVES as u64);
            if length >= 1.0e-9 {
                assert!(turn > 0.0 && turn < length);
            }
            kani::cover!(halved == 0, "a line with room for the whole turn");
            kani::cover!((halved / HALF >= 20) & (length >= 1.0e-9), "a line for which the turn is halved many times");
            kani::cover!(length.is_nan(), "a length that is no number");
        }
    };
}

a_line_of_any_length_turns_inside_itself!(a_line_of_any_length_on_a_blank_page_turns_inside_itself, 1.0, 0.375, 0.125, 0.0);
a_line_of_any_length_turns_inside_itself!(a_line_of_any_length_on_a_flowchart_page_turns_inside_itself, 1.0, 0.5, 0.125, LEAST_STEP);
a_line_of_any_length_turns_inside_itself!(a_line_of_any_length_on_a_plan_of_a_quarter_inch_to_the_foot_turns_inside_itself, 48.0, 18.0, 6.0, 0.0);
a_line_of_any_length_turns_inside_itself!(a_line_of_any_length_on_a_map_of_a_million_to_one_turns_inside_itself, 1.0e6, 1.0e6, 1.0e6, 0.0);

a_line_of_any_length_turns_inside_itself!(
    a_line_of_any_length_between_near_shapes_on_a_page_with_a_color_scheme_turns_inside_itself,
    1.0,
    0.2,
    0.05,
    LEAST_STEP
);

a_line_of_any_length_turns_inside_itself!(
    a_line_of_any_length_between_near_shapes_on_a_plan_with_a_color_scheme_turns_inside_itself,
    48.0,
    4.8,
    2.4,
    LEAST_STEP
);

/// A line of a sixteenth of an inch or longer on any page whose space between shapes and Connector to shape are at most an inch, with a color scheme or none: the turn is above 0, shorter than the line, and
/// at most half of the space between shapes of the axis that the line leaves along, or the least step where the page has a scheme and that is more. Four halves are enough, or the loop would go past the harness's bound.
macro_rules! a_line_turns_inside_itself_on_any_page {
    ($name:ident, $way:expr, $axis:tt) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (avenue, node): ((f64, f64), (f64, f64)) = (kani::any(), kani::any());
            kani::assume(avenue.0 >= 1.0e-300 && avenue.0 <= 1.0 && avenue.1 >= 1.0e-300 && avenue.1 <= 1.0);
            kani::assume(node.0 >= 0.0 && node.0 <= 1.0 && node.1 >= 0.0 && node.1 <= 1.0);
            let length: f64 = kani::any();
            kani::assume(length >= 0.0625 && length.is_finite());
            let least = if kani::any() { LEAST_STEP } else { 0.0 };
            let turn = Lengths::of_turns(1.0, avenue, node).no_less_than(least).turn($way, length);
            assert!(turn > 0.0 && turn < length);
            assert!(turn <= (avenue.$axis / 2.0).max(least));
            kani::cover!((turn == avenue.$axis / 2.0) & (least > 0.0), "the whole turn on a page with a scheme");
            kani::cover!((turn == LEAST_STEP) & (avenue.$axis < 0.3), "the least step");
            kani::cover!(turn < avenue.$axis / 16.0, "a turn halved four times");
        }
    };
}

a_line_turns_inside_itself_on_any_page!(a_level_line_turns_inside_itself_on_any_page, Dir::Right, 0);
a_line_turns_inside_itself_on_any_page!(an_upright_line_turns_inside_itself_on_any_page, Dir::Down, 1);

/// The part of its lengths that a line keeps whose leg stands between two boxes, on a page of `$per_inch` drawing units to an inch, `$avenue` between its shapes and `$least` for its least step: the whole, halved
/// from none to 64 times, so never nothing and never more than the whole, whatever the room is, no number too. The standoff is then halved until it fits twice into the room, a millionth aside, and no more often
/// than that. So between two boxes with more room than an edge is wide the leg stands nearer the one than the other is.
macro_rules! a_leg_between_two_boxes_stands_between_them {
    ($name:ident, $per_inch:expr, $avenue:expr, $least:expr) => {
        #[kani::proof]
        #[kani::unwind(66)]
        fn $name() {
            let (per_inch, avenue, least): (f64, f64, f64) = ($per_inch, $avenue, $least);
            let page = Lengths::of_turns(per_inch, (avenue, avenue), (0.0, 0.0)).no_less_than(least * per_inch);
            let room: f64 = kani::any();
            let halved = 1.0_f64.to_bits() - page.share_between(any_way(), room).to_bits();
            assert!(halved % HALF == 0 && halved / HALF <= MAX_HALVES as u64);
            // The standoff times the share, told by its exponent.
            let off = |halved: u64| f64::from_bits((avenue / 2.0).max(least * per_inch).to_bits() - halved);
            let fits = |off: f64| off + off <= room + ON_EDGE;
            assert!(fits(off(halved)) || halved / HALF == MAX_HALVES as u64);
            assert!(halved == 0 || !fits(off(halved - HALF)));
            assert!(!(room > ON_EDGE) || off(halved) < room);
            kani::cover!(halved == 0, "a room for the whole of it");
            kani::cover!((halved / HALF >= 10) & (room > ON_EDGE), "a narrow room");
            kani::cover!(room.is_nan(), "a room that is no number");
        }
    };
}

a_leg_between_two_boxes_stands_between_them!(a_leg_between_two_boxes_on_a_blank_page_stands_between_them, 1.0, 0.375, 0.0);
a_leg_between_two_boxes_stands_between_them!(a_leg_between_two_boxes_on_a_page_with_a_color_scheme_stands_between_them, 1.0, 0.2, LEAST_STEP);
a_leg_between_two_boxes_stands_between_them!(a_leg_between_two_boxes_on_a_plan_of_a_quarter_inch_to_the_foot_stands_between_them, 48.0, 18.0, 0.0);

/// One step of the exponent of an `f64`: a number is halved by taking it from the bits.
const HALF: u64 = 1 << 52;

fn any_way() -> Dir {
    match kani::any::<u8>() % 4 {
        0 => Dir::Right,
        1 => Dir::Up,
        2 => Dir::Left,
        _ => Dir::Down,
    }
}

/// `way` in a frame whose x is the page's y.
fn over(way: Dir) -> Dir {
    match way {
        Dir::Right => Dir::Up,
        Dir::Up => Dir::Right,
        Dir::Left => Dir::Down,
        Dir::Down => Dir::Left,
    }
}

/// The length of a line: any number that is not below 0, infinity and no number too.
fn any_length() -> f64 {
    let length: f64 = kani::any();
    kani::assume(!(length < 0.0));
    length
}

/// Lengths of any numbers at all.
fn any_lengths() -> Lengths {
    Lengths { standoff: kani::any(), node: kani::any(), jog: kani::any(), clearance: kani::any(), bend: kani::any() }
}

/// A line with room for the whole turn takes the whole of it, on a page of any lengths, for a line of any length and way. The first look ends the halving: the harness has no room for a second round.
#[kani::proof]
#[kani::unwind(2)]
fn a_line_with_room_takes_the_whole_turn() {
    let (page, way) = (any_lengths(), any_way());
    let length: f64 = kani::any();
    kani::assume(page.standoff(way).is_finite() && page.node_of(way).is_finite() && length.is_finite());
    kani::assume(page.has_room(way, length));
    assert!(page.turn(way, length).to_bits() == page.standoff(way).to_bits());
    kani::cover!(length < 4.0 * ON_EDGE, "a line shorter than an edge is wide");
    kani::cover!(length > 1.0, "a longer one");
}

/// In a frame whose x is the page's y every way has the lengths of the way it was, and changed over twice they are the lengths they were, to the last bit, numbers or not. `turn` and `has_room` read
/// a page by nothing else.
#[kani::proof]
fn lengths_changed_over_are_those_of_the_other_axis() {
    let (page, way) = (any_lengths(), any_way());
    let lying = page.changed_over();
    let same = |a: f64, b: f64| a.to_bits() == b.to_bits();
    assert!(same(lying.standoff(over(way)), page.standoff(way)) && same(lying.node_of(over(way)), page.node_of(way)));
    let back = lying.changed_over();
    assert!(same(back.standoff.0, page.standoff.0) && same(back.standoff.1, page.standoff.1));
    assert!(same(back.node.0, page.node.0) && same(back.node.1, page.node.1));
    assert!(same(back.jog.0, page.jog.0) && same(back.jog.1, page.jog.1));
    assert!(same(back.clearance, page.clearance) && same(back.bend, page.bend));
}

/// `page` with the least step of a page of `per_inch` units to an inch: no length of a line that turns is below it, or below two thirds of it for what the line asks for past its turn. A length that is
/// enough stays as it was, and so do the clearance and the price of a bend. It is the same in a frame whose x is the page's y.
fn raised(page: Lengths, per_inch: f64) -> Lengths {
    let (step, leg) = (LEAST_STEP * per_inch, LEAST_LEG * per_inch);
    let found = page.no_less_than(step);
    let hair = 1.0e-12 * per_inch;
    let is_raised = |found: f64, was: f64, least: f64| found >= was && found >= least - hair && (found == was || found <= least + hair);
    assert!(is_raised(found.standoff.0, page.standoff.0, step) && is_raised(found.standoff.1, page.standoff.1, step));
    assert!(is_raised(found.node.0, page.node.0, leg) && is_raised(found.node.1, page.node.1, leg));
    assert!(is_raised(found.jog.0, page.jog.0, step) && is_raised(found.jog.1, page.jog.1, step));
    let same = |a: f64, b: f64| a.to_bits() == b.to_bits();
    assert!(same(found.clearance, page.clearance) && same(found.bend, page.bend));
    let lying = page.changed_over().no_less_than(step).changed_over();
    assert!(lying.standoff == found.standoff && lying.node == found.node && lying.jog == found.jog);
    found
}

/// The least step of a page raises the lengths that are below it, and no other ([`raised`]): on a page at one to one, on a plan at 1 to 48 and on a map of a million to one, whose lengths are any numbers from 0 on.
/// On a page with no least step nothing changes.
#[kani::proof]
fn a_least_step_raises_the_lengths_that_are_below_it_and_no_other() {
    let page = any_lengths();
    kani::assume(page.standoff.0 >= 0.0 && page.standoff.1 >= 0.0 && page.node.0 >= 0.0 && page.node.1 >= 0.0);
    kani::assume(page.jog.0 >= 0.0 && page.jog.1 >= 0.0);
    let none = raised(page, 0.0);
    assert!(none.standoff == page.standoff && none.node == page.node && none.jog == page.jog);
    let (plan, _) = (raised(page, 48.0), raised(page, 1.0e6));
    let found = raised(page, 1.0);
    kani::cover!((found.standoff.0 > page.standoff.0) & (found.standoff.1 == page.standoff.1), "raised across the page alone");
    kani::cover!((found.node.0 > page.node.0) & (found.standoff.0 == page.standoff.0), "what the line asks for past its turn alone");
    kani::cover!((plan.jog.1 > page.jog.1) & (found.jog.1 == page.jog.1), "a length that is enough at one to one and not on a plan");
}

/// A line of any length that leaves to the right in such a frame turns as one that leaves upward on the page.
#[kani::proof]
#[kani::unwind(66)]
fn a_line_in_a_frame_on_its_side_turns_as_on_the_page() {
    let page = Lengths::of_turns(1.0, (0.375, 1.0), (0.125, 0.25));
    let length = any_length();
    let (lying, upright) = (page.changed_over().turn(Dir::Right, length), page.turn(Dir::Up, length));
    assert!(lying.to_bits() == upright.to_bits());
    kani::cover!(lying == 0.5, "the whole turn");
}

/// A line of four edges or longer has room for its turn halved twice at the most exactly where the turn it gets is halved no more often, on a blank page with wider spaces up and down, for a line of any length and
/// way, no number too.
#[kani::proof]
#[kani::unwind(66)]
fn a_line_has_room_for_a_turn_halved_twice_exactly_where_it_is_halved_no_more_often() {
    let page = Lengths::of_turns(1.0, (0.375, 1.0), (0.125, 0.25));
    let (length, way) = (any_length(), any_way());
    kani::assume(!(length < 4.0 * ON_EDGE));
    let halved = page.standoff(way).to_bits() - page.turn(way, length).to_bits();
    assert!(page.has_room_halved(way, length) == (halved <= 2 * HALF));
    kani::cover!(halved == 2 * HALF, "a turn halved twice");
    kani::cover!(halved == 3 * HALF, "a turn halved three times");
}

/// Halved six times, as a line round two shapes halves its lengths at the most, every distance is a sixty-fourth of what it was: a length of nothing stays nothing, and one of 1e-300 or more never gets there. None is
/// below nothing, and each is a number. The price of a bend stays. For lengths of any finite numbers from 0 on.
#[kani::proof]
fn lengths_halved_six_times_are_a_sixty_fourth_of_themselves() {
    let page = any_lengths();
    let is_length = |v: f64| v == 0.0 || (v >= 1.0e-300 && v.is_finite());
    kani::assume(is_length(page.standoff.0) && is_length(page.standoff.1) && is_length(page.node.0) && is_length(page.node.1));
    kani::assume(is_length(page.jog.0) && is_length(page.jog.1) && is_length(page.clearance));
    let short = page.halved().halved().halved().halved().halved().halved();
    let is_part = |short: f64, whole: f64| if whole == 0.0 { short == 0.0 } else { short.to_bits() == whole.to_bits() - 6 * HALF };
    assert!(is_part(short.standoff.0, page.standoff.0) && is_part(short.standoff.1, page.standoff.1));
    assert!(is_part(short.node.0, page.node.0) && is_part(short.node.1, page.node.1));
    assert!(is_part(short.jog.0, page.jog.0) && is_part(short.jog.1, page.jog.1) && is_part(short.clearance, page.clearance));
    assert!(short.bend.to_bits() == page.bend.to_bits());
    kani::cover!((page.standoff.0 == 0.0) & (page.standoff.1 > 1.0e300), "a length of nothing and a very long one");
}

/// A bend of a way round two shapes between their connection points costs less than any other bend, and more than nothing. The distances stay as they are. For a price of any number from 1e-300 to 1e300.
#[kani::proof]
fn between_points_a_bend_costs_less_and_no_distance_changes() {
    let page = any_lengths();
    kani::assume(page.bend >= 1.0e-300 && page.bend <= 1.0e300);
    let found = page.between_points();
    assert!(found.bend > 0.0 && found.bend < page.bend);
    let same = |a: f64, b: f64| a.to_bits() == b.to_bits();
    assert!(same(found.standoff.0, page.standoff.0) && same(found.standoff.1, page.standoff.1));
    assert!(same(found.node.0, page.node.0) && same(found.node.1, page.node.1));
    assert!(same(found.jog.0, page.jog.0) && same(found.jog.1, page.jog.1) && same(found.clearance, page.clearance));
}
