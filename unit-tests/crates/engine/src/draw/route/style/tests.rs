use super::*;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::fixtures::stencil_box_steps;

/// The table: the code, and the style and direction it says.
const TABLE: [(u8, &str, Option<&str>); 22] = [
    (1, "right_angle", None),
    (2, "straight", None),
    (3, "org_chart", Some("top_to_bottom")),
    (4, "org_chart", Some("left_to_right")),
    (5, "flowchart", Some("top_to_bottom")),
    (6, "flowchart", Some("left_to_right")),
    (7, "tree", Some("top_to_bottom")),
    (8, "tree", Some("left_to_right")),
    (9, "network", None),
    (10, "org_chart", Some("bottom_to_top")),
    (11, "org_chart", Some("right_to_left")),
    (12, "flowchart", Some("bottom_to_top")),
    (13, "flowchart", Some("right_to_left")),
    (14, "tree", Some("bottom_to_top")),
    (15, "tree", Some("right_to_left")),
    (16, "centre_to_centre", None),
    (17, "simple", Some("top_to_bottom")),
    (18, "simple", Some("left_to_right")),
    (19, "simple", Some("bottom_to_top")),
    (20, "simple", Some("right_to_left")),
    (21, "simple", Some("level_first")),
    (22, "simple", Some("upright_first")),
];

#[test]
fn each_code_of_route_r1_is_its_style_and_direction_and_goes_back_to_its_code() {
    for (code, family, direction) in TABLE {
        let style = route_style_of(f64::from(code));
        assert_eq!((style.code(), style.family(), style.direction()), (code, family, direction), "{code}");
        // The words choose it again, from any style the call was turned from.
        for now in [RouteStyle::RightAngle, RouteStyle::Tree(Flow::RightToLeft), RouteStyle::SimpleLevelFirst] {
            assert_eq!(RouteStyle::choose(Some(family), direction, now), Ok(style), "{code} from {now:?}");
        }
    }
    assert_eq!(route_style_of(0.0), RouteStyle::RightAngle, "0 is the default, right angle");
    // A number that is no code, between two or outside 0 to 22, or no number, is right angle.
    for odd in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 22.5, 23.0, 255.0, 1.0e300, -1.0e300, 2.5, 20.5] {
        assert_eq!(route_style_of(odd), RouteStyle::RightAngle, "{odd}");
    }
    // The nearest code is the one a cell with a rounding in it says, as every cell of this kind is read.
    assert_eq!(route_style_of(5.4), RouteStyle::Flowchart(Flow::TopToBottom));
    assert_eq!(route_style_of(4.6), RouteStyle::Flowchart(Flow::TopToBottom));
    assert_eq!(route_style_of(-0.4), RouteStyle::RightAngle);
}

#[test]
fn the_codes_ending_a_flow_lean_the_way_it_runs_and_no_other_leans() {
    let flows = [(Flow::TopToBottom, Dir::Down), (Flow::LeftToRight, Dir::Right), (Flow::BottomToTop, Dir::Up), (Flow::RightToLeft, Dir::Left)];
    for (flow, way) in flows {
        for style in [RouteStyle::OrgChart(flow), RouteStyle::Flowchart(flow), RouteStyle::Tree(flow), RouteStyle::Simple(flow)] {
            assert_eq!(lean_of(style), Some(way), "{style:?}");
        }
    }
    // The codes 1, 2, 9, 16, 21 and 22 lean no way, and no number does that is not a code: 3 to 8, 10 to 15 and 17 to 20 are the 16 that do.
    let leaning: Vec<u8> = (0..=30).filter(|n| lean_of(route_style_of(f64::from(*n))).is_some()).collect();
    assert_eq!(leaning, [3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20]);
}

#[test]
fn a_right_angle_and_a_curved_connector_lean_by_their_own_style_or_the_pages_and_no_other_does() {
    // The page's `RouteStyle` and `LineRouteExt`, the connector's `ShapeRouteStyle` and `ConLineRouteExt`, and what is drawn and leaned.
    let cases = [
        (("5", "0"), ("0", "0"), (PathStyle::RightAngle, Some(Dir::Down))),
        (("5", "0"), ("12", "0"), (PathStyle::RightAngle, Some(Dir::Up))),
        (("5", "0"), ("1", "0"), (PathStyle::RightAngle, None)),
        (("0", "0"), ("6", "1"), (PathStyle::RightAngle, Some(Dir::Right))),
        (("5", "2"), ("0", "0"), (PathStyle::Curved, Some(Dir::Down))),
        (("5", "2"), ("0", "1"), (PathStyle::RightAngle, Some(Dir::Down))),
        (("5", "0"), ("2", "0"), (PathStyle::Straight, None)),
        (("5", "0"), ("16", "0"), (PathStyle::CentreToCentre, None)),
    ];
    for ((style, appearance), (own, own_appearance), want) in cases {
        let page = PageBuilder::new()
            .cell("RouteStyle", style)
            .cell("LineRouteExt", appearance)
            .shape(ShapeBuilder::new(1).cell("ShapeRouteStyle", own).cell("ConLineRouteExt", own_appearance));
        let doc = DocBuilder::new().page(1, page).build();
        let reader = Reader::new(&doc);
        let sheet = SheetRef::Shape(reader.find(1, 1).unwrap());
        assert_eq!(path_style_and_lean(&reader, 1, &sheet), want, "page {style} {appearance}, connector {own} {own_appearance}");
    }
}

#[test]
fn the_style_a_connector_draws_is_read_as_it_was_before_the_table() {
    // `style_of` takes 16 and 2 from the table now: every number reads as it read when it compared them itself.
    let before = |style: f64, appearance: f64| {
        if is(style, 16.0) {
            PathStyle::CentreToCentre
        } else if is(style, 2.0) {
            PathStyle::Straight
        } else if is(appearance, 2.0) {
            PathStyle::Curved
        } else {
            PathStyle::RightAngle
        }
    };
    let numbers = [
        -1.0,
        -0.4,
        0.0,
        0.4,
        0.5,
        0.6,
        1.0,
        1.5,
        1.6,
        2.0,
        2.4,
        2.5,
        2.6,
        3.0,
        5.0,
        15.4,
        15.5,
        15.6,
        16.0,
        16.4,
        16.5,
        22.0,
        99.0,
        f64::NAN,
        f64::INFINITY,
    ];
    for style in numbers {
        for appearance in numbers {
            assert_eq!(style_of(style, appearance), before(style, appearance), "{style} {appearance}");
        }
    }
}

#[test]
fn the_words_of_a_style_are_read_in_any_case_and_a_direction_goes_with_the_style_that_takes_it() {
    let now = RouteStyle::Flowchart(Flow::LeftToRight);
    // A direction alone turns the style it has.
    assert_eq!(RouteStyle::choose(None, Some("Bottom-To-Top"), now), Ok(RouteStyle::Flowchart(Flow::BottomToTop)));
    assert_eq!(RouteStyle::choose(None, Some("level_first"), RouteStyle::Simple(Flow::TopToBottom)), Ok(RouteStyle::SimpleLevelFirst));
    // A style alone flows from the top to the bottom, even where it is the style it has.
    assert_eq!(RouteStyle::choose(Some("flowchart"), None, now), Ok(RouteStyle::Flowchart(Flow::TopToBottom)));
    assert_eq!(RouteStyle::choose(Some(" Organization Chart "), None, now), Ok(RouteStyle::OrgChart(Flow::TopToBottom)));
    assert_eq!(RouteStyle::choose(Some("Center to Center"), None, now), Ok(RouteStyle::CentreToCentre));
    assert_eq!(RouteStyle::choose(Some("simple"), Some("upright_first"), now), Ok(RouteStyle::SimpleUprightFirst));
    // What the style does not take is refused in words, and the words name it.
    for (style, direction, now, words) in [
        (Some("right_angle"), Some("top_to_bottom"), now, "the style `right_angle` takes no direction"),
        (Some("network"), Some("left_to_right"), now, "the style `network` takes no direction"),
        (None, Some("left_to_right"), RouteStyle::Straight, "the style it has now, `straight`, takes no direction"),
        (Some("tree"), Some("level_first"), now, "`level_first` is a direction of the simple style only"),
        (
            Some("zigzag"),
            None,
            now,
            "`style` must be right_angle, straight, org_chart, flowchart, tree, network, centre_to_centre or simple, not `zigzag`",
        ),
        (Some("tree"), Some("sideways"), now, "not `sideways`"),
    ] {
        let said = RouteStyle::choose(style, direction, now).unwrap_err();
        assert!(said.contains(words), "{style:?} {direction:?}: {said}");
    }
}

/// The page's least distance from a connector to a shape is the least length of the leg out of a glued end. On a page with a drawing scale it is that length on paper, so
/// a connector that leaves two boxes by the same side does not run along their sides.
#[test]
fn a_new_route_leaves_a_shape_by_the_least_distance_of_the_page_whatever_its_scale() {
    use serde_json::json;
    for template in ["basic_diagram", "floor_plan"] {
        let mut s = crate::Session::new();
        let start = [
            ("file.new", json!({"template": template, "units": "us"})),
            ("page.set_routing", json!({"connector_to_shape": {"x": 0.125, "y": 0.125}})),
        ];
        let steps = [
            &start[..],
            &stencil_box_steps(1, [[1.0, 1.0], [2.0, 2.0]]),
            &stencil_box_steps(2, [[1.0, 4.0], [2.0, 5.0]]),
            &[("connector.add", json!({"from": {"id": 1, "point": 1}, "to": {"id": 2, "point": 1}}))],
        ];
        for (command, params) in steps.concat() {
            s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
        }
        let path = s.execute("connector.path", &json!({"id": 3})).unwrap();
        let points: Vec<[f64; 2]> = serde_json::from_value(path["points"].clone()).unwrap();
        let [[from, _], [out, _], ..] = points[..] else { panic!("{template}: a path of two points or more, not {points:?}") };
        assert!(out - from > 0.125 - 1e-6, "{template}: the first leg is {:.4} in long on paper", out - from);
    }
}
