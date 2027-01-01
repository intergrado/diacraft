use super::*;

/// The bounds and the space between shapes on a page of 1:1, in inches.
const TURN: f64 = 1.0625;
const END: f64 = 1.55;
const AVENUE: f64 = 0.375;

/// The first shape of the readings spans 1.25 to 3.25 along the leg and the last starts at 9.25; the leg runs between them, with no turn.
const LINE: Along = Along { own: (0.0, 0.0), leg: (3.25, 9.25), turns: (false, false), shapes: (Some((1.25, 3.25)), Some((9.25, 11.25))) };

/// What the choice says for a shape 1.5 long whose box starts at `from` on `leg`.
fn choose(leg: Along, from: f64) -> Option<f64> {
    along_choice(&Along { own: (from, from + 1.5), ..leg }, TURN, END, AVENUE)
}

fn close(got: Option<f64>, want: f64) -> bool {
    got.is_some_and(|got| (got - want).abs() < 1e-9)
}

#[test]
fn a_shape_within_the_bound_of_the_first_shape_is_set_the_avenue_from_it() {
    // A gap of 0.107 becomes 0.375: away from the first shape. A gap of 1.25 becomes 0.375: toward it. An overlap is cleared.
    assert!(close(choose(LINE, 3.357), 0.268));
    assert!(close(choose(LINE, 4.5), -0.875));
    assert!(close(choose(LINE, 2.0), 1.625));
    assert!(close(choose(LINE, 4.75), -1.125), "a gap of 1.5, its own length");
}

#[test]
fn a_shape_within_the_bound_of_the_last_shape_is_set_the_avenue_from_it() {
    // Its box ends 1.0 short of the last shape's: 0.625 further on; 0.2 short of it: 0.175 back.
    assert!(close(choose(LINE, 6.75), 0.625));
    assert!(close(choose(LINE, 7.55), -0.175));
}

#[test]
fn a_shape_beyond_the_bound_of_both_end_shapes_stays() {
    assert_eq!(choose(LINE, 5.49), None, "2.24 from the first and 2.26 from the last");
    assert_eq!(choose(LINE, 4.85), None, "1.6 from the first");
    assert_eq!(choose(LINE, 3.25 + END), None, "a gap of the bound is not under it");
}

#[test]
fn a_shape_already_at_the_avenue_from_a_shape_stays() {
    assert_eq!(choose(LINE, 3.625), None);
    assert_eq!(choose(LINE, 3.625 + 1.0e-12), None, "to the last bits of a float");
}

#[test]
fn of_two_near_end_shapes_the_nearer_counts_and_at_one_distance_the_begins() {
    let short = Along { leg: (3.25, 6.0), shapes: (Some((1.25, 3.25)), Some((6.0, 8.0))), ..LINE };
    assert!(close(choose(short, 3.4), 0.225), "0.15 from the first, 1.1 from the last");
    assert!(close(choose(short, 4.45), -0.325), "0.05 from the last");
    assert!(close(choose(short, 3.875), -0.25), "0.625 from both: the first");
}

#[test]
fn a_move_that_reaches_the_other_shape_or_the_end_of_the_leg_is_not_made() {
    // With 1.75 between the shapes, 0.375 from either end carries a shape 1.5 long past the other.
    let tight = Along { leg: (3.25, 5.0), shapes: (Some((1.25, 3.25)), Some((5.0, 7.0))), ..LINE };
    for from in [3.35, 3.4, 3.375] {
        assert_eq!(choose(tight, from), None, "{from}");
    }
    // The leg's own end stops it where no shape is glued there.
    let ending = Along { leg: (3.25, 5.0), shapes: (Some((1.25, 3.25)), None), ..LINE };
    assert_eq!(choose(ending, 3.357), None);
    let ending = Along { leg: (3.25, 5.125 + 1.0e-3), ..ending };
    assert!(choose(ending, 3.357).is_some(), "just short of it");
    let starting = Along { leg: (8.0, 9.25), shapes: (None, Some((9.25, 11.25))), ..LINE };
    assert_eq!(choose(starting, 7.55), None, "0.375 from the last shape would start before the leg");
}

#[test]
fn a_shape_within_the_bound_of_a_turn_goes_onto_it() {
    let last = Along { own: (0.0, 0.0), leg: (2.25, 5.5), turns: (true, false), shapes: (None, Some((5.5, 7.5))) };
    // Its middle 1.0 past the turn goes back onto it; 1.0625 past it stays.
    assert!(close(choose(last, 2.5), -1.0));
    assert!(close(choose(last, 2.25 - 1.75), 1.0), "before the turn too");
    assert_eq!(choose(Along { shapes: (None, None), ..last }, 2.25 + TURN - 0.75), None);
    // Near the turn and the last shape both, the turn comes first.
    let short = Along { leg: (2.25, 4.5), shapes: (None, Some((4.5, 6.5))), ..last };
    assert!(close(choose(short, 2.5), -1.0));
    // An end of the connector is no turn.
    let first = Along { turns: (false, true), shapes: (None, None), ..last };
    assert_eq!(choose(first, 2.0), None);
}

#[test]
fn of_two_turns_the_nearer_counts_and_at_one_distance_the_one_nearer_the_begin() {
    let middle = Along { own: (0.0, 0.0), leg: (2.0, 4.0), turns: (true, true), shapes: (None, None) };
    assert!(close(choose(middle, 2.3), 0.95), "its middle at 3.05 is nearer the second");
    assert!(close(choose(middle, 2.2), -0.95), "its middle at 2.95 is nearer the first");
    assert!(close(choose(middle, 2.25), -1.0), "its middle at 3.0, as near both, goes to the first");
}

#[test]
fn a_turn_needs_no_space_between_shapes() {
    let turn = Along { own: (2.5, 4.0), leg: (2.25, 5.5), turns: (true, false), shapes: (None, Some((5.5, 7.5))) };
    assert!(close(along_choice(&turn, TURN, END, f64::NAN), -1.0));
}

#[test]
fn a_space_that_is_not_a_length_or_a_place_that_is_not_a_number_moves_nothing() {
    for avenue in [0.0, -0.375, f64::NAN, f64::INFINITY] {
        assert_eq!(along_choice(&Along { own: (3.357, 4.857), ..LINE }, TURN, END, avenue), None, "{avenue}");
    }
    assert_eq!(along_choice(&Along { own: (f64::NAN, 4.857), ..LINE }, TURN, END, AVENUE), None);
    let unread = Along { shapes: (Some((1.25, f64::NAN)), None), ..LINE };
    assert_eq!(choose(unread, 3.357), None, "only the far side of the first shape's span is read");
    assert_eq!(choose(Along { leg: (3.25, f64::NAN), shapes: (Some((1.25, 3.25)), None), ..LINE }, 3.357), None);
}

#[test]
fn the_leg_is_the_nearest_one_level_or_upright_and_its_corners_are_turns_or_the_connectors_ends() {
    let straight = leg_of(&[(0.0, 1.0), (4.0, 1.0)], (2.0, 1.5)).unwrap();
    assert_eq!((straight.from, straight.to), ((0.0, 1.0), (4.0, 1.0)));
    assert_eq!((straight.from_turn, straight.to_turn, straight.ends), (false, false, ((0.0, 1.0), (4.0, 1.0))));
    // Points on one straight run, and repeats, are no corners; the way of the leg is the way the path runs.
    let back = leg_of(&[(4.0, 1.0), (3.0, 1.0), (3.0, 1.0), (0.0, 1.0)], (2.0, 1.0)).unwrap();
    assert_eq!((back.from, back.to, back.from_turn, back.to_turn), ((4.0, 1.0), (0.0, 1.0), false, false));
    let bent = [(0.0, 0.0), (0.0, 3.0), (4.0, 3.0), (4.0, 6.0)];
    let first = leg_of(&bent, (0.1, 1.0)).unwrap();
    assert_eq!((first.from, first.to, first.from_turn, first.to_turn), ((0.0, 0.0), (0.0, 3.0), false, true));
    let middle = leg_of(&bent, (2.0, 3.1)).unwrap();
    assert_eq!((middle.from, middle.to, middle.from_turn, middle.to_turn), ((0.0, 3.0), (4.0, 3.0), true, true));
    let last = leg_of(&bent, (4.0, 5.0)).unwrap();
    assert_eq!((last.from_turn, last.to_turn, last.ends), (true, false, ((0.0, 0.0), (4.0, 6.0))));
    // A shape as near two legs takes the one nearer the begin.
    let corner = leg_of(&bent, (0.0, 3.0)).unwrap();
    assert_eq!(corner.to, (0.0, 3.0));
    // A path that doubles back turns where it does.
    let folded = leg_of(&[(0.0, 0.0), (6.0, 0.0), (4.0, 0.0)], (5.0, 0.0)).unwrap();
    assert_eq!((folded.to, folded.to_turn), ((6.0, 0.0), true));
}

#[test]
fn a_slanted_leg_and_a_path_with_no_length_give_no_leg() {
    assert_eq!(leg_of(&[(0.0, 0.0), (3.0, 2.0)], (1.0, 1.0)), None);
    assert_eq!(leg_of(&[(0.0, 0.0), (0.0, 3.0), (4.0, 5.0)], (2.0, 4.0)), None, "the slanted leg is the nearest");
    assert_eq!(leg_of(&[(1.0, 1.0), (1.0, 1.0)], (1.0, 1.0)), None);
    assert_eq!(leg_of(&[(1.0, 1.0)], (1.0, 1.0)), None);
    assert_eq!(leg_of(&[], (1.0, 1.0)), None);
}

#[test]
fn the_span_of_points_along_a_step_is_their_least_and_greatest_place() {
    let box_ = [(1.0, 2.0), (4.0, 2.0), (4.0, 5.0), (1.0, 5.0)];
    assert_eq!(span(&box_, (1.0, 0.0)), Some((1.0, 4.0)));
    assert_eq!(span(&box_, (-1.0, 0.0)), Some((-4.0, -1.0)), "against the leg the places run the other way");
    assert_eq!(span(&box_, (0.0, 1.0)), Some((2.0, 5.0)));
    assert_eq!(span(&[], (1.0, 0.0)), None);
    assert_eq!(span(&[(f64::NAN, 0.0), (1.0, 0.0)], (1.0, 0.0)), None);
}
