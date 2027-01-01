use super::*;
use crate::draw::route_scene::LegsState;

const LEVEL: [(f64, f64); 2] = [(0.0, 4.0), (8.0, 4.0)];

fn connector(ours: bool, setting: Reroute, style: PathStyle, legs: &[(f64, f64)]) -> ConnectorFacts {
    let points: Vec<Point> = legs.iter().map(|&(x, y)| Point::new(x, y)).collect();
    ConnectorFacts {
        id: 9,
        ours,
        wired: true,
        rows: points.len(),
        state: LegsState::Read,
        setting,
        style,
        glue: [Some(1), Some(2)],
        legs: points.windows(2).map(|w| (w[0], w[1])).collect(),
    }
}

fn obstacle(x0: f64, y0: f64, x1: f64, y1: f64) -> Obstacle {
    Obstacle { id: 5, rect: Rect { x0, y0, x1, y1 }, pass_level: false, pass_upright: false }
}

#[test]
fn a_connector_goes_round_what_lands_on_it_when_it_is_ours_right_angle_or_curved_and_set_freely_or_as_needed() {
    for (ours, setting, style, want) in [
        (true, Reroute::Freely, PathStyle::RightAngle, true),
        (true, Reroute::AsNeeded, PathStyle::Curved, true),
        (true, Reroute::OnCrossover, PathStyle::RightAngle, false),
        (true, Reroute::Never, PathStyle::RightAngle, false),
        (true, Reroute::Freely, PathStyle::Straight, false),
        (true, Reroute::Freely, PathStyle::CentreToCentre, false),
        (false, Reroute::Freely, PathStyle::RightAngle, false),
    ] {
        assert_eq!(goes_round(&connector(ours, setting, style, &LEVEL)), want, "{ours} {setting:?} {style:?}");
    }
}

#[test]
fn a_shape_lands_on_a_leg_its_box_did_not_meet_before_and_never_on_one_that_holds_an_end() {
    let k = connector(true, Reroute::Freely, PathStyle::RightAngle, &LEVEL);
    let now = obstacle(3.0, 3.5, 5.0, 4.5);
    assert!(lands(&k, &now, None), "it was no obstacle before");
    assert!(lands(&k, &now, Some(&obstacle(3.0, 6.5, 5.0, 7.5))), "it was clear of the leg before");
    assert!(!lands(&k, &now, Some(&obstacle(2.9, 3.5, 4.9, 4.5))), "it met the leg before");
    assert!(!lands(&k, &obstacle(3.0, 4.5, 5.0, 5.5), None), "a box that only touches the leg");
    assert!(!lands(&k, &obstacle(-1.0, 3.0, 1.0, 5.0), None), "a box that holds the begin");
    let through = Obstacle { pass_level: true, ..now };
    assert!(!lands(&k, &through, None), "a box a level leg passes through");
}

/// A new drawing with the commands `steps` run on it.
fn session_with(steps: &[(&str, serde_json::Value)]) -> crate::Session {
    let mut s = crate::Session::new();
    for (command, params) in std::iter::once(&("file.new", serde_json::json!({}))).chain(steps) {
        s.execute(command, params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    }
    s
}

/// The ends of the connectors a shape lands on are placed in one pass of the page: four times the connectors read about four times the shapes and the glue rows.
#[test]
fn a_shape_that_lands_on_many_connectors_reads_the_page_a_number_of_times_that_does_not_grow_with_them() {
    use serde_json::json;
    let reads = |n: u32| {
        let height = 0.3 * f64::from(n);
        // The tall box stands on the page's lower edge: a shape drawn past an edge makes the page grow, which moves what is drawn so far and nothing drawn after it.
        let mut steps = vec![("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[20, 0], [22, height + 1.0]]}))];
        for k in 0..n {
            let y = 0.3 * f64::from(k);
            // Two boxes of the stencil, which hold the points: each is dropped where nothing is (the page has grown past x = 15) and sized to its place.
            for (id, left) in [(3 * k + 2, 0.0), (3 * k + 3, 10.0)] {
                steps.push(("shape.drop", json!({"page": 1, "master": "rectangle", "x": 15, "y": 5})));
                steps.push(("shape.resize", json!({"page": 1, "id": id, "x": left, "y": y, "width": 1.0, "height": 0.2})));
            }
            steps.push(("connector.add", json!({"from": {"id": 3 * k + 2, "point": 1}, "to": {"id": 3 * k + 3, "point": 3}})));
        }
        // A connector glued to the tall box makes it an obstacle.
        steps.push(("connector.add", json!({"from": {"id": 1}, "to": {"x": 30, "y": -5}})));
        let mut s = session_with(&steps);
        diacraft_doc::work::reset();
        crate::tally::draw::reset();
        s.execute("shape.move", &json!({"ids": [1], "dx": -15, "dy": 0})).unwrap();
        let read = diacraft_doc::work::finds_visited() + diacraft_doc::work::list_reads();
        let passes = crate::tally::draw::end_placing_passes();
        // The box landed on every connector, and each goes round it: one of them it cuts, which ends at the box.
        let bent = (0..n).filter(|k| corners(&mut s, 3 * k + 4).len() > 2).count();
        assert!(bent + 1 >= n as usize, "the box landed on {bent} of {n} connectors");
        (read, passes)
    };
    let ((small, few), (large, many)) = (reads(24), reads(96));
    assert_eq!(many, few, "passes of the page that place ends, for 96 connectors and for 24");
    assert!(small >= 24, "the counts read {small} for 24 connectors: nothing was counted");
    assert!(large <= small * 6, "4 times the connectors read {large} shapes and rows against {small}: more than linear");
}

/// The corners of the path of connector `id`, as a person sees it.
fn corners(s: &mut crate::Session, id: u32) -> Vec<(f64, f64)> {
    let told = s.execute("connector.path", &serde_json::json!({"id": id})).unwrap();
    let points = told["points"].as_array().unwrap();
    points.iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect()
}

/// Item 2: a connector straightens when the shape it went round is deleted, whether that shape was gone round for its own setting or for a connector glued to it.
#[test]
fn a_connector_straightens_when_the_connected_shape_it_went_round_is_deleted() {
    use serde_json::json;
    let mut s = session_with(&[
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 5], [1.8, 5.6]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[7, 5], [7.8, 5.6]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4, 5], [4.8, 5.6]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4, 1], [4.8, 1.6]]})),
        ("connector.add", json!({"from": {"id": 3}, "to": {"id": 4}})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
    ]);
    let round = corners(&mut s, 6);
    assert!(round.len() > 2, "the connector goes round the shape in the middle: {round:?}");
    s.execute("shape.delete", &json!({"page": 1, "ids": [3]})).unwrap();
    let path = corners(&mut s, 6);
    assert_eq!(path.len(), 2, "nothing is in the way of the connector: {path:?}");
}

/// A shape lands on a connector that the shape's own connector crossed. The line jump goes with the crossing, and the connector goes round the shape all the same.
#[test]
fn a_connector_that_loses_its_line_jump_goes_round_the_shape_that_lands_on_it() {
    use serde_json::json;
    let mut s = session_with(&[
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 5], [1.8, 5.6]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[7, 5], [7.8, 5.6]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4, 8], [4.8, 8.6]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4, 1], [4.8, 1.6]]})),
        ("connector.add", json!({"from": {"id": 3}, "to": {"id": 4}})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ("shape.move", json!({"ids": [3], "dx": 0, "dy": -2.8})),
    ]);
    let path = corners(&mut s, 6);
    let through = path.windows(2).any(|leg| {
        let ((ax, ay), (bx, by)) = (leg[0], leg[1]);
        ax.min(bx) < 4.8 && ax.max(bx) > 4.0 && ay.min(by) < 5.8 && ay.max(by) > 5.2
    });
    assert!(!through, "the connector runs through the shape at (4, 5.2) to (4.8, 5.8): {path:?}");
}

/// On a tree's page: of 40 lines of one slanted leg, a wall that lands on one asks for that one, and a wall beside them, in the box of a leg, asks for none.
#[test]
fn a_shape_that_lands_on_one_slanted_leg_of_many_routes_that_line_alone() {
    use serde_json::json;
    let mut steps = vec![("page.set_routing", json!({"style": "tree", "direction": "top_to_bottom", "split": false}))];
    let boxed = |x: f64, y: f64| ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + 0.4, y + 0.3]]}));
    // Eight to a row: the line of number k goes from the foot of the box at (x, y + 1) to the top of the one at (x + 0.8, y).
    let place = |k: u32| (1.2 * f64::from(k % 8), 1.5 * f64::from(k / 8));
    for k in 0..40 {
        let (x, y) = place(k);
        steps.extend([boxed(x, y + 1.0), boxed(x + 0.6, y), ("connector.add", json!({"from": {"id": 3 * k + 1}, "to": {"id": 3 * k + 2}}))]);
    }
    let wall = 121;
    steps.push(("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0, 7.9], [0.1, 8.0]]})));
    steps.push(("shape.set_behavior", json!({"ids": [wall], "placement": "route_around"})));
    let mut s = session_with(&steps);
    let line = 3 * 19 + 3;
    let slant = corners(&mut s, line);
    assert_eq!(slant.len(), 2, "one slanted leg: {slant:?}");
    let ((x0, y0), (x1, y1)) = (slant[0], slant[1]);
    // The middle of the leg, and a place in its box a quarter of the way along and three quarters of the way down.
    for (at, tried) in [((0.75 * x0 + 0.25 * x1, 0.25 * y0 + 0.75 * y1), 0), ((0.5 * (x0 + x1), 0.5 * (y0 + y1)), 1)] {
        crate::tally::draw::reset();
        s.execute("shape.place", &json!({"ids": [wall], "x": at.0, "y": at.1})).unwrap();
        assert_eq!(crate::tally::draw::connectors_attempted(), tried, "the lines routed for a wall at {at:?}");
    }
    assert!(corners(&mut s, line).len() > 2, "the line goes round the wall");
}
