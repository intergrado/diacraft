//! **Right-angle lines with a free end, or with two**: the vectors, on a blank page and on a flowchart's. A free end stands as a box of no size
//! at its place.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::flow_turns::{assert_none, drawing, joined, off, point};
use super::turns::{A, BOTTOM, LEFT, RIGHT, SIZE, TOP, blank, boxed, flowchart, flowing};
use crate::run;
use End::{Free, On, Whole};

/// An end of a line: point of the box, the whole of the box, or a free place.
#[derive(Clone, Copy)]
enum End {
    On(u32),
    Whole,
    Free(P),
}

type P = (f64, f64);

/// What is wrong with the line from `from` to `to` on a page routed by `routing`, beside a box `size` wide and tall with its middle at `at`, that is to run along `want`.
fn on_page(name: &str, routing: Value, (at, size): (P, P), ends: [End; 2], want: &[P]) -> Option<String> {
    let mut s = drawing(routing);
    let id = boxed(&mut s, at, size);
    by_the_box(name, &mut s, id, ends, want)
}

/// [`on_page`] on the drawing `s`, whose box is `id`.
fn by_the_box(name: &str, s: &mut Session, id: u32, [from, to]: [End; 2], want: &[P]) -> Option<String> {
    let [first, last] = [from, to].map(|end| match end {
        On(index) => point(id, index),
        Whole => json!({"id": id}),
        Free((x, y)) => json!({"x": x, "y": y}),
    });
    let what = format!("{name}, from {first} to {last}");
    let line = joined(s, first, last);
    off(&what, s, line, want)
}

/// [`on_page`] on a blank page, where the line is to run along `plain`, and on a flowchart's, where along `flow`.
fn beside(at: P, size: P, ends: [End; 2], plain: Option<&[P]>, flow: Option<&[P]>) -> Vec<Option<String>> {
    let on = |name: &str, routing: Value, want: Option<&[P]>| on_page(name, routing, (at, size), ends, want?);
    vec![on("a blank page", blank(), plain), on("a flowchart", flowchart(), flow)]
}

/// [`beside`] box A.
fn beside_a(ends: [End; 2], plain: &[P], flow: &[P]) -> Vec<Option<String>> {
    beside(A, SIZE, ends, Some(plain), Some(flow))
}

/// [`beside_a`], where a line goes round box A though no end is on it.
fn past_a(ends: [End; 2], plain: &[P], flow: &[P]) -> Vec<Option<String>> {
    let pages = [("a blank page", blank(), plain), ("a flowchart", flowchart(), flow)];
    pages
        .into_iter()
        .map(|(name, routing, want)| {
            let mut s = drawing(routing);
            let id = boxed(&mut s, A, SIZE);
            run(&mut s, "shape.set_behavior", json!({"page": 1, "ids": [id], "placement": "route_around"}));
            by_the_box(name, &mut s, id, ends, want)
        })
        .collect()
}

#[test]
fn from_a_point_to_a_free_place_there_is_one_bend_and_a_flowchart_turns_near_the_point() {
    let mut wrong = beside(
        (2.0, 5.0),
        (1.5, 1.0),
        [On(RIGHT), Free((4.25, 6.0))],
        Some(&[(2.75, 5.0), (4.25, 5.0), (4.25, 6.0)]),
        Some(&[(2.75, 5.0), (3.0, 5.0), (3.0, 6.0), (4.25, 6.0)]),
    );
    let low = ((5.0, 2.0), (1.5, 1.0));
    wrong.extend(beside(
        low.0,
        low.1,
        [On(TOP), Free((5.1, 4.0))],
        Some(&[(5.0, 2.5), (5.0, 4.0), (5.1, 4.0)]),
        Some(&[(5.0, 2.5), (5.0, 2.75), (5.1, 2.75), (5.1, 4.0)]),
    ));
    let bend = [(5.0, 2.5), (5.0, 4.0), (6.0, 4.0)];
    wrong.extend(beside(low.0, low.1, [On(TOP), Free((6.0, 4.0))], Some(&bend), Some(&bend)));
    assert_none(wrong);
}

#[test]
fn from_a_free_place_to_a_point_the_line_goes_across_first_and_then_straight_in() {
    let mut wrong =
        beside_a([Free((2.0, 5.0)), On(LEFT)], &[(2.0, 5.0), (2.0, 6.0), (4.0, 6.0)], &[(2.0, 5.0), (2.25, 5.0), (2.25, 6.0), (4.0, 6.0)]);
    wrong.extend(beside_a(
        [Free((5.5, 8.0)), On(TOP)],
        &[(5.5, 8.0), (4.5, 8.0), (4.5, 6.375)],
        &[(5.5, 8.0), (5.5, 6.625), (4.5, 6.625), (4.5, 6.375)],
    ));
    wrong.extend(beside(A, SIZE, [Free((4.6, 8.0)), On(TOP)], None, Some(&[(4.6, 8.0), (4.6, 7.75), (4.5, 7.75), (4.5, 6.375)])));
    assert_none(wrong);
}

#[test]
fn to_a_free_place_behind_its_point_the_line_goes_round_the_shape() {
    let mut wrong = beside_a(
        [On(RIGHT), Free((3.0, 5.0))],
        &[(5.0, 6.0), (5.1875, 6.0), (5.1875, 5.0), (3.0, 5.0)],
        &[(5.0, 6.0), (5.25, 6.0), (5.25, 5.0), (3.0, 5.0)],
    );
    wrong.extend(beside_a(
        [On(RIGHT), Free((3.0, 6.1))],
        &[(5.0, 6.0), (5.1875, 6.0), (5.1875, 6.5625), (3.0, 6.5625), (3.0, 6.1)],
        &[(5.0, 6.0), (5.25, 6.0), (5.25, 6.625), (3.0, 6.625), (3.0, 6.1)],
    ));
    wrong.extend(beside_a(
        [On(RIGHT), Free((4.5, 4.0))],
        &[(5.0, 6.0), (5.1875, 6.0), (5.1875, 4.0), (4.5, 4.0)],
        &[(5.0, 6.0), (5.25, 6.0), (5.25, 4.25), (4.5, 4.25), (4.5, 4.0)],
    ));
    wrong.extend(beside_a(
        [On(BOTTOM), Free((6.0, 7.5))],
        &[(4.5, 5.625), (4.5, 5.4375), (5.1875, 5.4375), (5.1875, 7.5), (6.0, 7.5)],
        &[(4.5, 5.625), (4.5, 5.375), (5.25, 5.375), (5.25, 7.5), (6.0, 7.5)],
    ));
    wrong.extend(beside_a(
        [On(BOTTOM), Free((3.0, 6.0))],
        &[(4.5, 5.625), (4.5, 5.4375), (3.0, 5.4375), (3.0, 6.0)],
        &[(4.5, 5.625), (4.5, 5.375), (3.0, 5.375), (3.0, 6.0)],
    ));
    // A free begin behind the point of the end is the same line, drawn the other way.
    wrong.extend(beside_a(
        [Free((3.0, 5.0)), On(RIGHT)],
        &[(3.0, 5.0), (5.1875, 5.0), (5.1875, 6.0), (5.0, 6.0)],
        &[(3.0, 5.0), (5.25, 5.0), (5.25, 6.0), (5.0, 6.0)],
    ));
    // Too near under the shape for a last leg of its own, a flowchart's line comes in level too.
    wrong.extend(beside(A, SIZE, [On(RIGHT), Free((4.5, 5.4))], None, Some(&[(5.0, 6.0), (5.25, 6.0), (5.25, 5.4), (4.5, 5.4)])));
    assert_none(wrong);
}

#[test]
fn between_a_whole_shape_and_a_free_place_the_line_leaves_by_the_middle_of_a_side() {
    let mut wrong = beside_a([Whole, Free((7.0, 5.0))], &[(4.5, 5.625), (4.5, 5.0), (7.0, 5.0)], &[(5.0, 6.0), (5.25, 6.0), (5.25, 5.0), (7.0, 5.0)]);
    wrong.extend(beside_a([Whole, Free((7.0, 6.1))], &[(5.0, 6.0), (7.0, 6.0), (7.0, 6.1)], &[(5.0, 6.0), (5.25, 6.0), (5.25, 6.1), (7.0, 6.1)]));
    wrong.extend(beside_a(
        [Whole, Free((4.6, 3.5))],
        &[(4.5, 5.625), (4.5, 3.5), (4.6, 3.5)],
        &[(4.5, 5.625), (4.5, 5.375), (4.6, 5.375), (4.6, 3.5)],
    ));
    wrong.extend(beside_a([Whole, Free((2.0, 6.0))], &[(4.0, 6.0), (2.0, 6.0)], &[(4.0, 6.0), (2.0, 6.0)]));
    wrong.extend(beside_a([Free((7.0, 5.0)), Whole], &[(7.0, 5.0), (7.0, 6.0), (5.0, 6.0)], &[(7.0, 5.0), (6.75, 5.0), (6.75, 6.0), (5.0, 6.0)]));
    assert_none(wrong);
}

#[test]
fn between_two_free_places_the_line_goes_up_or_down_first_and_a_flowchart_along_its_flow() {
    // The box stands far from both lines.
    let far = |ends, plain: &[P], flow: &[P]| beside((8.0, 9.0), SIZE, ends, Some(plain), Some(flow));
    let mut wrong =
        far([Free((3.0, 6.0)), Free((6.0, 5.0))], &[(3.0, 6.0), (3.0, 5.0), (6.0, 5.0)], &[(3.0, 6.0), (3.25, 6.0), (3.25, 5.0), (6.0, 5.0)]);
    wrong.extend(far([Free((3.0, 6.0)), Free((3.1, 3.0))], &[(3.0, 6.0), (3.0, 3.0), (3.1, 3.0)], &[(3.0, 6.0), (3.1, 6.0), (3.1, 3.0)]));
    assert_none(wrong);
}

#[test]
fn a_line_between_two_free_places_takes_its_other_way_past_a_shape_and_goes_round_where_that_is_shut_too() {
    let mut wrong =
        past_a([Free((6.0, 5.0)), Free((3.0, 6.0))], &[(6.0, 5.0), (3.0, 5.0), (3.0, 6.0)], &[(6.0, 5.0), (3.25, 5.0), (3.25, 6.0), (3.0, 6.0)]);
    // Both ways run through the box: under it, and into the free place level.
    wrong.extend(past_a(
        [Free((3.0, 6.0)), Free((6.0, 5.9))],
        &[(3.0, 6.0), (3.0, 5.4375), (5.8125, 5.4375), (5.8125, 5.9), (6.0, 5.9)],
        &[(3.0, 6.0), (3.0, 5.375), (5.75, 5.375), (5.75, 5.9), (6.0, 5.9)],
    ));
    assert_none(wrong);
}

#[test]
fn a_flowchart_that_flows_down_reaches_a_point_level_by_one_bend_and_leaves_one_by_four_points() {
    let down = |ends: [End; 2], want: &[P]| on_page("a flowchart that flows down", flowing("top_to_bottom", 0.5), (A, SIZE), ends, want);
    assert_none([
        down([Free((2.0, 5.0)), On(LEFT)], &[(2.0, 5.0), (2.0, 6.0), (4.0, 6.0)]),
        down([Free((3.5, 5.0)), On(LEFT)], &[(3.5, 5.0), (3.5, 6.0), (4.0, 6.0)]),
        // Within the height of the shape there is no bend at the free place.
        down([Free((2.0, 5.9)), On(LEFT)], &[(2.0, 5.9), (2.25, 5.9), (2.25, 6.0), (4.0, 6.0)]),
        down([On(RIGHT), Free((7.0, 5.0))], &[(5.0, 6.0), (5.25, 6.0), (5.25, 5.0), (7.0, 5.0)]),
        down([Free((5.5, 8.0)), On(TOP)], &[(5.5, 8.0), (5.5, 7.75), (4.5, 7.75), (4.5, 6.375)]),
    ]);
}

#[test]
fn near_its_point_a_line_with_a_free_end_has_one_bend_and_two_free_ends_go_by_both_distances() {
    let mut wrong = beside(A, SIZE, [Free((3.8, 5.0)), On(LEFT)], None, Some(&[(3.8, 5.0), (3.8, 6.0), (4.0, 6.0)]));
    wrong.extend(beside(A, SIZE, [On(RIGHT), Free((5.2, 5.0))], None, Some(&[(5.0, 6.0), (5.2, 6.0), (5.2, 5.0)])));
    let far = (8.0, 9.0);
    wrong.extend(beside(far, SIZE, [Free((2.0, 3.0)), Free((4.0, 2.8))], Some(&[(2.0, 3.0), (4.0, 3.0), (4.0, 2.8)]), None));
    wrong.extend(beside(far, SIZE, [Free((2.0, 3.0)), Free((2.2, 2.9))], Some(&[(2.0, 3.0), (2.0, 2.9), (2.2, 2.9)]), None));
    assert_none(wrong);
}

#[test]
fn an_organization_chart_and_a_simple_style_go_to_a_free_place_along_their_flow() {
    let whole = |style: &str, y: f64| {
        let mut routing = blank();
        routing["style"] = json!(style);
        routing["direction"] = json!("top_to_bottom");
        on_page(style, routing, (A, SIZE), [Whole, Free((6.0, 4.5))], &[(4.5, 5.625), (4.5, y), (6.0, y), (6.0, 4.5)])
    };
    assert_none([whole("org_chart", 4.6875), whole("simple", 5.0625)]);
}
