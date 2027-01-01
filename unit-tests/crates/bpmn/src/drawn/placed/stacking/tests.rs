use super::{MAX_PAIRS, Stacked, containers_first};
use crate::raw::Bounds;

fn boxed(x: f64, y: f64, width: f64, height: f64) -> Stacked {
    Stacked { bounds: Some(Bounds { x, y, width, height }), ..Stacked::default() }
}

fn open_call(x: f64, y: f64, width: f64, height: f64) -> Stacked {
    Stacked { is_open_call: true, ..boxed(x, y, width, height) }
}

#[test]
fn an_open_call_comes_before_what_lies_in_it_and_nothing_else_moves() {
    let outside = boxed(200.0, 0.0, 10.0, 10.0);
    let shapes = [boxed(10.0, 10.0, 20.0, 20.0), outside, boxed(40.0, 10.0, 20.0, 20.0), open_call(0.0, 0.0, 100.0, 50.0)];
    assert_eq!(containers_first(&shapes).0, [3, 0, 1, 2]);
}

#[test]
fn a_shape_may_stick_out_by_one_unit_and_no_more() {
    let shapes = [boxed(-1.0, -1.0, 102.0, 52.0), open_call(0.0, 0.0, 100.0, 50.0)];
    assert_eq!(containers_first(&shapes).0, [1, 0]);
    let shapes = [boxed(-1.5, 0.0, 10.0, 10.0), open_call(0.0, 0.0, 100.0, 50.0)];
    assert_eq!(containers_first(&shapes).0, [0, 1]);
}

#[test]
fn a_call_in_a_call_comes_after_the_outer_one_and_before_its_own_content() {
    let shapes = [boxed(20.0, 20.0, 10.0, 10.0), open_call(10.0, 10.0, 50.0, 30.0), open_call(0.0, 0.0, 100.0, 60.0)];
    assert_eq!(containers_first(&shapes).0, [2, 1, 0]);
}

#[test]
fn a_call_in_a_sub_process_comes_after_it_and_before_its_own_content() {
    let sub = boxed(0.0, 0.0, 200.0, 100.0);
    let call = Stacked { holder: Some(2), ..open_call(10.0, 10.0, 100.0, 60.0) };
    let shapes = [boxed(20.0, 20.0, 10.0, 10.0), call, sub];
    assert_eq!(containers_first(&shapes).0, [2, 1, 0]);
}

#[test]
fn a_sub_process_comes_before_what_it_holds_wherever_that_is_drawn() {
    let held = Stacked { holder: Some(1), ..boxed(500.0, 500.0, 10.0, 10.0) };
    let shapes = [held, boxed(0.0, 0.0, 100.0, 60.0)];
    assert_eq!(containers_first(&shapes).0, [1, 0]);
}

#[test]
fn a_shape_without_a_box_stays_where_it_is() {
    let shapes = [Stacked::default(), open_call(0.0, 0.0, 100.0, 50.0), boxed(10.0, 10.0, 10.0, 10.0)];
    assert_eq!(containers_first(&shapes).0, [0, 1, 2]);
}

#[test]
fn calls_side_by_side_cost_a_few_pairs_each() {
    let mut shapes = Vec::new();
    for place in 0..10_000 {
        let left = f64::from(place) * 200.0;
        shapes.push(boxed(left + 10.0, 10.0, 20.0, 20.0));
        shapes.push(open_call(left, 0.0, 100.0, 50.0));
    }
    let (order, pairs) = containers_first(&shapes);
    assert!(pairs <= 3 * shapes.len(), "{pairs} pairs for {} shapes", shapes.len());
    assert!(order.chunks(2).enumerate().all(|(pair, places)| places == [2 * pair + 1, 2 * pair]));
}

#[test]
fn the_work_is_bounded_when_every_call_holds_every_shape() {
    let shapes = vec![open_call(0.0, 0.0, 100.0, 50.0); 20_000];
    let (mut order, pairs) = containers_first(&shapes);
    assert_eq!(pairs, MAX_PAIRS);
    order.sort_unstable();
    assert_eq!(order, (0..shapes.len()).collect::<Vec<_>>());
}
