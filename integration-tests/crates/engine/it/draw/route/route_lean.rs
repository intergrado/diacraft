//! A connector whose routing style has a direction, on its way round a shape (item 6): a way that sets out against the flow costs
//! half a paper inch more, where the end lies along the flow. A path that meets no shape stays as it was. And connectors across the lanes of a cross-functional flowchart, which keep off
//! the shapes in them.

use diacraft_engine::Session;
use serde_json::{Value, json};

use self::Side::{Greater, Smaller};
use super::route_around::{box_of, drawn, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::support::stencil_box::stencil_box;
use crate::{blank_session, check_session, run};

/// The styles that have a direction.
const DIRECTIONAL: [&str; 4] = ["org_chart", "flowchart", "tree", "simple"];

/// The page whose two ways past C are as long as each other.
const EVEN: Page = Page { turned: false, shift: 0.0, scale: 1.0 };

/// The side of the shape in the way that a connector passes it on: toward greater numbers (above it, or to its right on a turned page), or toward smaller ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Greater,
    Smaller,
}

/// Three boxes on a page of drawing scale 1 to `scale`, in paper inches: A, 1 wide and 2 tall at (2, 4), B, 1 by 1 at (7, 4), and C, 1 wide and 3 tall at (4.5, 4 and `shift`), set to be
/// gone round. The connector runs from the whole of A to the middle of B's left side. The ways above and below C are as long as each other, or differ by four times the shift.
/// `turned` has x and y change places: A below, B above, and C passed on its right or its left.
#[derive(Clone, Copy, Debug)]
struct Page {
    turned: bool,
    shift: f64,
    scale: f64,
}

type P = (f64, f64);

impl Page {
    fn place(self, (x, y): P) -> P {
        if self.turned { (y, x) } else { (x, y) }
    }

    fn boxed(self, s: &mut Session, middle: P, (width, height): P) -> u32 {
        let corners = [(middle.0 - width / 2.0, middle.1 - height / 2.0), (middle.0 + width / 2.0, middle.1 + height / 2.0)];
        stencil_box(s, corners.map(|corner| <[f64; 2]>::from(self.place(corner))))
    }

    /// The page with its boxes and its settings, `routing` among them: A is shape 1, B shape 2, C shape 3.
    fn drawing(self, routing: &Value) -> Session {
        let mut s = blank_session();
        if self.scale > 1.0 {
            run(&mut s, "page.scale", json!({"paper": 1, "drawing": self.scale, "paper_unit": "in", "drawing_unit": "in"}));
        }
        run(
            &mut s,
            "page.set_routing",
            json!({"split": false, "connector_to_shape": {"x": 0.125, "y": 0.125}, "between_shapes": {"x": 0.375, "y": 0.375}}),
        );
        run(&mut s, "page.set_routing", routing.clone());
        let ids = [((2.0, 4.0), (1.0, 2.0)), ((7.0, 4.0), (1.0, 1.0)), ((4.5, 4.0 + self.shift), (1.0, 3.0))]
            .map(|(at, size)| self.boxed(&mut s, at, size));
        assert_eq!(ids, [1, 2, 3]);
        run(&mut s, "shape.set_behavior", json!({"ids": [3], "placement": "route_around"}));
        s
    }

    /// The end at the middle of B's side that faces A.
    fn to_b(self) -> Value {
        json!({"id": 2, "point": if self.turned { 0 } else { 3 }})
    }

    /// The path of connector `id` as on the page that is not turned.
    fn path(self, s: &mut Session, id: u32) -> Vec<P> {
        path(s, id).into_iter().map(|p| self.place(p)).collect()
    }

    /// The path of a new connector from A to B on the page with `routing`.
    fn way(self, routing: &Value) -> Vec<P> {
        let mut s = self.drawing(routing);
        let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": self.to_b()})));
        assert_eq!(check_session(&s), Ok(()));
        self.path(&mut s, c)
    }

    /// The path round C on `side`: out of A's side there, past C at 0.1875 in, half of the space between shapes, and in to B at that distance before it.
    fn round(self, side: Side) -> [P; 5] {
        let (out, past) = match side {
            Greater => (5.0, 5.6875),
            Smaller => (3.0, 2.3125),
        };
        [(2.0, out), (2.0, past + self.shift), (6.3125, past + self.shift), (6.3125, 4.0), (6.5, 4.0)]
    }
}

/// The path of connector `id`, in inches on paper.
fn path(s: &mut Session, id: u32) -> Vec<P> {
    serde_json::from_value(run(s, "connector.path", json!({"id": id}))["points"].clone()).unwrap()
}

fn assert_path(got: &[P], want: &[P], what: &str) {
    let same = got.len() == want.len() && got.iter().zip(want).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-6 && (p.1 - q.1).abs() < 1.0e-6);
    assert!(same, "{what}: got {got:?}, wanted {want:?}");
}

/// The direction of a flow across the line from A to B, toward greater numbers (`up`) or toward smaller ones, on a page that is `turned` or not.
fn flow(turned: bool, up: bool) -> &'static str {
    match (turned, up) {
        (false, true) => "bottom_to_top",
        (false, false) => "top_to_bottom",
        (true, true) => "left_to_right",
        (true, false) => "right_to_left",
    }
}

#[test]
fn of_two_ways_as_long_the_one_that_sets_out_with_the_flow_is_taken() {
    for style in DIRECTIONAL {
        for (turned, up, side) in [(false, false, Smaller), (false, true, Greater), (true, false, Smaller), (true, true, Greater)] {
            let (page, direction) = (Page { turned, ..EVEN }, flow(turned, up));
            let way = page.way(&json!({"style": style, "direction": direction}));
            assert_path(&way, &page.round(side), &format!("{style} {direction}"));
        }
    }
}

#[test]
fn a_style_with_no_direction_or_one_across_the_way_takes_the_first_of_two_ways_as_long() {
    let straight_on = [
        json!({"style": "right_angle"}),
        json!({"style": "network"}),
        json!({"style": "simple", "direction": "level_first"}),
        json!({"style": "simple", "direction": "upright_first"}),
    ];
    for turned in [false, true] {
        let page = Page { turned, ..EVEN };
        for routing in &straight_on {
            assert_path(&page.way(routing), &page.round(Greater), &format!("{routing}, turned {turned}"));
        }
        // The page flows along the line from A to B: neither way sets out against it.
        let along = json!({"style": "flowchart", "direction": flow(!turned, true)});
        assert_path(&page.way(&along), &page.round(Greater), &format!("{along}, turned {turned}"));
    }
}

#[test]
fn a_way_against_the_flow_is_taken_where_it_is_shorter_by_more_than_half_a_paper_inch() {
    for scale in [1.0, 10.0] {
        for turned in [false, true] {
            // The flow, the shift that makes the way against it the shorter one, the side with the flow and the side against it.
            for (up, toward, with, against) in [(false, -1.0, Smaller, Greater), (true, 1.0, Greater, Smaller)] {
                let routing = json!({"style": "flowchart", "direction": flow(turned, up)});
                for (shift, side, shorter) in [(0.1, with, 0.4), (0.15, against, 0.6)] {
                    let page = Page { turned, shift: shift * toward, scale };
                    assert_path(&page.way(&routing), &page.round(side), &format!("{routing} at 1 to {scale}, shorter against the flow by {shorter}"));
                }
            }
        }
    }
}

#[test]
fn a_free_end_that_may_leave_any_way_prefers_the_flow() {
    // The begin is free beside A's place, a little off B's level, so that B lies along the flow. The ways above and below C are as long as each other but for the shift.
    for (direction, begin, end, toward) in [("top_to_bottom", 4.2, 3.8, -1.0), ("bottom_to_top", 3.8, 4.2, 1.0)] {
        for (shift, with_the_flow) in [(0.0, true), (0.1, true), (0.15, false)] {
            let mut s = blank_session();
            run(&mut s, "page.set_routing", json!({"split": false, "style": "flowchart", "direction": direction}));
            let b = stencil_box(&mut s, [[6.5, end - 0.5], [7.5, end + 0.5]]);
            let middle = 4.0 + shift * toward;
            let c = stencil_box(&mut s, [[4.0, middle - 1.5], [5.0, middle + 1.5]]);
            run(&mut s, "shape.set_behavior", json!({"ids": [c], "placement": "route_around"}));
            let k = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 2.5, "y": begin}, "to": {"id": b, "point": 3}})));
            let way = path(&mut s, k);
            assert!(enters(&way, box_of(doc(&s), c)).is_none(), "{way:?}");
            let is_above = way.iter().any(|p| p.1 > middle + 1.5);
            assert_eq!(is_above == (toward > 0.0), with_the_flow, "{direction}, C moved by {shift}: {way:?}");
        }
    }
}

/// Under a flowchart from top to bottom the first leg to a target below runs down, and the first leg to one on the same level may run sideways.
#[test]
fn the_first_leg_to_a_shape_below_runs_down_and_the_one_to_a_shape_beside_may_run_sideways() {
    let page = |boxes: [[[f64; 2]; 2]; 3], from: Value, to: Value| {
        let mut s = blank_session();
        run(&mut s, "page.set_routing", json!({"split": false, "style": "flowchart", "direction": "top_to_bottom"}));
        let ids = boxes.map(|corners| stencil_box(&mut s, corners));
        assert_eq!(ids, [1, 2, 3]);
        run(&mut s, "shape.set_behavior", json!({"ids": [3], "placement": "route_around"}));
        let k = id_of(&run(&mut s, "connector.add", json!({"from": from, "to": to})));
        path(&mut s, k)
    };
    let (a, b) = (json!({"id": 1}), json!({"id": 2}));
    // A at (2, 4.5) and B at (7, 3.5), with C between them, as far to pass above as below.
    let lower = [[[1.5, 4.0], [2.5, 5.0]], [[6.5, 3.0], [7.5, 4.0]], [[4.0, 2.5], [5.0, 5.5]]];
    assert_path(&page(lower, a.clone(), b.clone()), &[(2.0, 4.0), (2.0, 2.3125), (7.0, 2.3125), (7.0, 3.0)], "a target below, past a shape");
    // B straight below A, and C out of the way.
    let below = [[[1.5, 5.5], [2.5, 6.5]], [[1.5, 2.5], [2.5, 3.5]], [[4.0, 2.5], [5.0, 5.5]]];
    assert_path(&page(below, a.clone(), b.clone()), &[(2.0, 5.5), (2.0, 3.5)], "a target below, nothing in the way");
    // B on A's level, C out of the way and then in it.
    let beside = |c: [[f64; 2]; 2]| [[[1.5, 3.5], [2.5, 4.5]], [[6.5, 3.5], [7.5, 4.5]], c];
    assert_path(&page(beside([[4.0, 0.5], [5.0, 1.5]]), a, b), &[(2.5, 4.0), (6.5, 4.0)], "a target beside, nothing in the way");
    let past = page(beside([[4.0, 3.5], [5.0, 4.5]]), json!({"id": 1, "point": 1}), json!({"id": 2, "point": 3}));
    assert!(
        past.len() == 6 && (past[1].1 - 4.0).abs() < 1.0e-9 && past[1].0 > 2.5,
        "a target beside, past a shape, from a point that faces it: {past:?}"
    );
}

/// A curved connector runs on the side of the shape where its right-angle route does, and a straight and a centre-to-centre one run through the shape.
#[test]
fn a_curved_connector_leans_with_its_right_angle_route_and_a_straight_and_a_centre_to_centre_one_do_not() {
    let mut s = EVEN.drawing(&json!({"style": "flowchart", "direction": "top_to_bottom", "appearance": "curved"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": EVEN.to_b()})));
    let curve = drawn(doc(&s), c);
    assert!(curve.iter().any(|p| p.1 < 2.5) && curve.iter().all(|p| p.1 < 5.0), "the curve runs below C: {curve:?}");
    assert!(enters(&curve, box_of(doc(&s), 3)).is_none(), "the curve keeps off C: {curve:?}");
    for style in ["straight", "centre_to_centre"] {
        let way = EVEN.way(&json!({"style": style}));
        assert_eq!(way.len(), 2, "{style}: one leg through C: {way:?}");
    }
}

/// The style a connector has of its own turns it, whatever the page's is.
#[test]
fn a_connector_leans_by_its_own_style_before_the_pages() {
    let mut s = EVEN.drawing(&json!({"style": "flowchart", "direction": "bottom_to_top"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": EVEN.to_b()})));
    assert_path(&EVEN.path(&mut s, c), &EVEN.round(Greater), "the page's flow");
    run(&mut s, "connector.style", json!({"ids": [c], "style": "flowchart", "direction": "top_to_bottom"}));
    assert_path(&EVEN.path(&mut s, c), &EVEN.round(Smaller), "its own flow");
}

/// The page's own style asks its connectors to route again, and each then leans the new way.
#[test]
fn a_new_direction_of_the_page_turns_its_connectors_to_the_other_side() {
    let mut s = EVEN.drawing(&json!({"style": "flowchart", "direction": "bottom_to_top"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": EVEN.to_b()})));
    run(&mut s, "page.set_routing", json!({"direction": "top_to_bottom"}));
    assert_path(&EVEN.path(&mut s, c), &EVEN.round(Smaller), "from the top to the bottom");
}

/// A hundred connectors from A to B, each with a style of its own, asked one by one in the order of `ids`: their paths in the order they were made.
fn hundred(order: impl Fn(&mut Vec<u32>)) -> Vec<Vec<P>> {
    let styles = [
        json!({"style": "right_angle"}),
        json!({"style": "flowchart", "direction": "top_to_bottom"}),
        json!({"style": "tree", "direction": "bottom_to_top"}),
        json!({"style": "org_chart", "direction": "top_to_bottom"}),
        json!({"style": "simple", "direction": "left_to_right"}),
    ];
    let mut s = Page { shift: -0.1, ..EVEN }.drawing(&json!({"style": "right_angle"}));
    let made: Vec<u32> = (0..100).map(|_| id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": EVEN.to_b()})))).collect();
    let mut ids = made.clone();
    order(&mut ids);
    for id in ids {
        let place = made.iter().position(|of| *of == id).unwrap();
        let mut params = styles[place % styles.len()].clone();
        params["ids"] = json!([id]);
        run(&mut s, "connector.style", params);
    }
    assert_eq!(check_session(&s), Ok(()));
    made.into_iter().map(|id| path(&mut s, id)).collect()
}

/// What one connector leans by is not kept for the next: the page's routing scene is the same for all.
#[test]
fn a_hundred_connectors_take_the_same_ways_in_whatever_order_they_are_asked() {
    let first = hundred(|_| {});
    let page = Page { shift: -0.1, ..EVEN };
    for (n, way) in first.iter().enumerate() {
        // The way above is shorter by 0.4 in: only a flow down turns a connector to the one below.
        let side = if n % 5 == 1 || n % 5 == 3 { Smaller } else { Greater };
        assert_path(way, &page.round(side), &format!("connector {n}"));
    }
    assert_eq!(hundred(|ids| ids.reverse()), first, "asked from the last to the first");
    // Every seventh, round and round: each of the hundred once.
    assert_eq!(hundred(|ids| *ids = (0..ids.len()).map(|n| ids[n * 7 % ids.len()]).collect()), first, "asked in leaps");
}

/// A cross-functional flowchart of `lanes` lanes 1.8 in thick and 6 in long, its first lane's top left corner at (1, 8), on a page that flows `direction`. → the middle of each lane.
fn flowchart(lanes: usize, orientation: &str, direction: &str) -> (Session, Vec<P>) {
    let mut s = blank_session();
    run(
        &mut s,
        "page.set_routing",
        json!({
            "split": false, "style": "flowchart", "direction": direction,
            "connector_to_shape": {"x": 0.125, "y": 0.125}, "between_shapes": {"x": 0.375, "y": 0.375},
        }),
    );
    run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.8, "lanes": lanes, "phases": 1, "orientation": orientation}),
    );
    let info = run(&mut s, "swimlane.info", json!({}));
    let middles: Vec<P> = info["structures"][0]["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|lane| {
            let [x0, y0, x1, y1]: [f64; 4] = serde_json::from_value(lane["rect"].clone()).unwrap();
            ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
        })
        .collect();
    assert_eq!(middles.len(), lanes);
    (s, middles)
}

/// A flowchart's Process with its middle at `at`, `size` wide and tall.
fn process(s: &mut Session, at: P, size: P) -> u32 {
    let id = drop_shape(s, "process", at.0, at.1);
    run(s, "shape.resize", json!({"id": id, "x": at.0 - size.0 / 2.0, "y": at.1 - size.1 / 2.0, "width": size.0, "height": size.1}));
    id
}

/// Joins the whole of each pair of `shapes`, by their places in the list, and holds every leg off the inside of every shape. → the paths.
fn joined(s: &mut Session, shapes: &[u32], pairs: &[(usize, usize)], what: &str) -> Vec<Vec<P>> {
    let mut ways = Vec::new();
    for (from, to) in pairs {
        let k = id_of(&run(s, "connector.add", json!({"from": {"id": shapes[*from]}, "to": {"id": shapes[*to]}})));
        let way = route(doc(s), k);
        for shape in shapes {
            let met = enters(&way, box_of(doc(s), *shape));
            assert!(met.is_none(), "{what}: from {from} to {to}, the leg {met:?} of {way:?} runs through shape {shape}");
        }
        ways.push(way);
    }
    assert_eq!(check_session(s), Ok(()));
    ways
}

#[test]
fn a_connector_between_two_lanes_keeps_off_the_shape_between_its_ends() {
    for direction in ["top_to_bottom", "left_to_right", "bottom_to_top", "right_to_left"] {
        for (dx, dy) in [(0.0, 0.0), (0.3, 0.0), (1.5, 0.0), (1.5, 0.4), (-1.5, -0.4)] {
            let (mut s, lanes) = flowchart(2, "horizontal", direction);
            let (top, bottom) = (lanes[0], lanes[1]);
            let between = ((top.0 + bottom.0) / 2.0, (top.1 + bottom.1) / 2.0 + dy);
            let shapes = [((top.0 - dx, top.1), (1.0, 0.6)), ((bottom.0 + dx, bottom.1), (1.0, 0.6)), (between, (1.2, 0.6))]
                .map(|(at, size)| process(&mut s, at, size));
            let what = format!("{direction}, the ends {dx} to each side and the shape {dy} up");
            joined(&mut s, &shapes, &[(0, 1), (1, 0)], &what);
        }
    }
}

#[test]
fn a_connector_across_the_middle_lane_keeps_off_the_shape_in_it_and_sets_out_with_the_flow() {
    // Upright lanes and a flow down the page: the last shape stands an inch lower than the first, and the one in the middle lane is as far to pass above as below.
    let (mut s, lanes) = flowchart(3, "vertical", "top_to_bottom");
    let places = [((lanes[0].0, 5.5), (1.0, 0.75)), ((lanes[1].0, 5.0), (1.0, 2.0)), ((lanes[2].0, 4.5), (1.0, 0.75))];
    let shapes = places.map(|(at, size)| process(&mut s, at, size));
    let ways = joined(&mut s, &shapes, &[(0, 1), (1, 2), (0, 2)], "upright lanes");
    let (first, last) = (lanes[0].0, lanes[2].0);
    assert_path(&ways[2], &[(first, 5.125), (first, 3.8125), (last, 3.8125), (last, 4.125)], "across upright lanes");
    // Level lanes and a flow to the left: the same, a quarter turned.
    let (mut s, lanes) = flowchart(3, "horizontal", "right_to_left");
    let places = [((4.5, lanes[0].1), (0.75, 1.0)), ((4.0, lanes[1].1), (2.0, 1.0)), ((3.5, lanes[2].1), (0.75, 1.0))];
    let shapes = places.map(|(at, size)| process(&mut s, at, size));
    let ways = joined(&mut s, &shapes, &[(0, 1), (1, 2), (0, 2)], "level lanes");
    let (first, last) = (lanes[0].1, lanes[2].1);
    assert_path(&ways[2], &[(4.125, first), (2.8125, first), (2.8125, last), (3.125, last)], "across level lanes");
}
