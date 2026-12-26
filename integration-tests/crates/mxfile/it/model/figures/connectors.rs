//! Where the ends of a connector lie on the shapes draw.io draws itself: on the perimeter their style names, and a loop's on the part of the box that is drawn there.

use crate::model::edge_vectors::{edge, floating_begin, glue_of, near, only_connector, route};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// A cloud's perimeter is the one its style names, as in draw.io: `cloudPerimeter` (the cloud of draw.io's palette) the outline it paints, the `ellipse` that older files begin their
/// style with an ellipse, and none the box.
#[test]
fn m_edge_r2_a_floating_end_on_a_cloud_lies_on_the_perimeter_its_style_names() {
    let at = |style: &str, w: f64, h: f64, to: (f64, f64), want: (f64, f64), what: &str| near(floating_begin(style, w, h, to), want, what);
    // Straight east, the outline's right bump meets the middle line at 0.875 of the width, where its fourth curve ends.
    at("ellipse;shape=cloud;perimeter=cloudPerimeter", 100.0, 100.0, (450.0, 250.0), (287.5, 250.0), "the painted outline, east");
    // Straight north, it crosses the sixth curve at 0.1075 of the height (the curve's own point, at t = 0.2963), its flattening within half a px.
    let north = floating_begin("shape=cloud;perimeter=cloudPerimeter", 100.0, 100.0, (250.0, 0.0));
    assert!((north.0 - 250.0).abs() < 1e-6 && (north.1 - 210.75).abs() < 0.5, "the painted outline, north: {north:?}");
    let half = 50.0 * std::f64::consts::FRAC_1_SQRT_2;
    at("ellipse;shape=cloud", 100.0, 100.0, (350.0, 350.0), (250.0 + half, 250.0 + half), "an older cloud ends on its ellipse");
    at("shape=cloud", 100.0, 50.0, (450.0, 225.0), (300.0, 225.0), "a cloud with no perimeter ends on its box");
}

/// draw.io gives its arrows, its curly bracket, its module, its folder, its cube and its frame no perimeter of their own: a floating end stops on the box, not on the head, the shaft, the
/// bracket's line, the body, the tab or a cut corner.
#[test]
fn m_edge_r2_a_floating_end_on_an_arrow_a_curly_bracket_a_module_a_folder_a_cube_or_a_frame_lies_on_its_box() {
    for name in ["singleArrow", "doubleArrow", "curlyBracket", "module", "folder", "cube", "umlFrame"] {
        near(floating_begin(&format!("shape={name}"), 100.0, 60.0, (250.0, 0.0)), (250.0, 200.0), &format!("{name}, north: the top of the box"));
        near(floating_begin(&format!("shape={name}"), 100.0, 60.0, (500.0, 230.0)), (300.0, 230.0), &format!("{name}, east: the right side"));
    }
}

/// A callout's `calloutPerimeter` is its body, without the tail: a floating end stops on it, aimed from its middle. With no perimeter of its own it is the box, as in draw.io.
#[test]
fn m_edge_r2_a_floating_end_on_a_callout_lies_on_its_body_when_its_perimeter_says_so() {
    // 100 by 80 px at (200, 200), 30 of them the tail's: the body is 50 high, with its middle at (250, 225).
    let at = |style: &str, to: (f64, f64), want: (f64, f64), what: &str| {
        near(floating_begin(&format!("shape=callout;{style}"), 100.0, 80.0, to), want, what);
    };
    let body = "perimeter=calloutPerimeter";
    at(body, (250.0, 500.0), (250.0, 250.0), "south: the bottom of the body");
    at(body, (500.0, 225.0), (300.0, 225.0), "east");
    at(body, (350.0, 325.0), (275.0, 250.0), "on the diagonal of the body");
    at("perimeter=calloutPerimeter;size=50", (250.0, 500.0), (250.0, 230.0), "a longer tail");
    at("perimeter=calloutPerimeter;flipV=1", (250.0, 0.0), (250.0, 230.0), "mirrored, the tail is at the top");
    at("perimeter=calloutPerimeter;direction=south", (0.0, 240.0), (230.0, 240.0), "turned south, at the left");
    at("", (250.0, 500.0), (250.0, 280.0), "no perimeter of its own: the box");
}

/// A lifeline's `lifelinePerimeter` is its stem: a floating end lies on it at its own height, held between the head and the foot. With no perimeter of its own it is the box.
#[test]
fn m_edge_r2_a_floating_end_on_a_lifeline_lies_on_its_stem_when_its_perimeter_says_so() {
    // 100 by 300 px at (200, 200), with a head 40 px high: the stem runs from (250, 240) to (250, 500).
    let at = |style: &str, to: (f64, f64), want: (f64, f64), what: &str| {
        near(floating_begin(&format!("shape=umlLifeline;{style}"), 100.0, 300.0, to), want, what);
    };
    let stem = "perimeter=lifelinePerimeter";
    at(stem, (500.0, 300.0), (250.0, 300.0), "a message to the east leaves level");
    at(stem, (0.0, 410.5), (250.0, 410.5), "and one to the west");
    at(stem, (500.0, 100.0), (250.0, 240.0), "above the head, from the top of the stem");
    at(stem, (500.0, 900.0), (250.0, 500.0), "below the foot, from its end");
    at("perimeter=lifelinePerimeter;size=100", (500.0, 100.0), (250.0, 300.0), "a higher head");
    at("perimeter=lifelinePerimeter;lifelineMirror=1", (500.0, 900.0), (250.0, 460.0), "off the mirrored foot");
    at("perimeter=lifelinePerimeter;participant=umlActor", (500.0, 100.0), (250.0, 240.0), "under an actor");
    at("perimeter=lifelinePerimeter;flipV=1", (500.0, 900.0), (250.0, 460.0), "mirrored, the head is at the bottom");
    at("perimeter=lifelinePerimeter;direction=south", (230.0, 0.0), (230.0, 350.0), "turned south, the stem lies level");
    at("perimeter=lifelinePerimeter;size=900", (500.0, 100.0), (250.0, 500.0), "a head as high as the box");
    at("", (500.0, 350.0), (300.0, 350.0), "no perimeter of its own: the box");
}

/// A loop on a lifeline or on a callout whose perimeter is a part of its box starts and ends on that part, which is all that is drawn there.
#[test]
fn m_edge_r3_a_loop_starts_and_ends_on_the_stem_of_a_lifeline_and_on_the_body_of_a_callout() {
    let loop_of = |style: &str, w: f64, h: f64| {
        let read = read_cells(&format!("{}{}", vtx("a", "1", style, 200.0, 200.0, w, h), edge("e", "", "a", "a", "")));
        assert_eq!(glue_of(&read, only_connector(&read).id).len(), 2, "{style}: both ends glued");
        route(&only_connector(&read))
    };
    // The stem runs from (250, 240) to (250, 500), and the loop's ends are at a quarter of the box from its middle.
    let stem = loop_of("shape=umlLifeline;perimeter=lifelinePerimeter", 100.0, 300.0);
    near(stem[0], (250.0, 275.0), "from the stem");
    near(*stem.last().unwrap(), (250.0, 425.0), "back to the stem");
    // A head past the upper quarter: the loop starts where the stem does.
    let low = loop_of("shape=umlLifeline;perimeter=lifelinePerimeter;size=150", 100.0, 300.0);
    near(low[0], (250.0, 350.0), "from the top of the stem");
    // Where both ends would be one point of the stem, the loop is the box's: a stem that lies level, and one of no length.
    for style in ["direction=south", "size=300"] {
        let level = loop_of(&format!("shape=umlLifeline;perimeter=lifelinePerimeter;{style}"), 100.0, 300.0);
        near(level[0], (300.0, 275.0), style);
        near(*level.last().unwrap(), (300.0, 425.0), style);
    }
    // The box itself turned a quarter: its right side is 300 px from its left, and 100 px high.
    let turned = loop_of("shape=umlLifeline;perimeter=lifelinePerimeter;rotation=90", 100.0, 300.0);
    near(turned[0], (400.0, 325.0), "turned");
    near(*turned.last().unwrap(), (400.0, 375.0), "turned");
    // The body is 120 by 50 px, over a tail of 30.
    let body = loop_of("shape=callout;perimeter=calloutPerimeter", 120.0, 80.0);
    near(body[0], (320.0, 212.5), "from the right side of the body");
    near(*body.last().unwrap(), (320.0, 237.5), "and back to it");
    // With no perimeter of its own it is the box.
    near(loop_of("shape=umlLifeline", 100.0, 300.0)[0], (300.0, 275.0), "the box");
}
