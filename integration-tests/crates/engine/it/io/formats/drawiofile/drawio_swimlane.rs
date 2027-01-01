//! A swimlane whose body colour is its header colour fills its header and body, the
//! header is drawn in that colour rather than as a hole in a filled whole box, and what the swimlane holds is drawn over both.

use diacraft_engine::Session;
use diacraft_render::{Renderer, View};
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

const LANE_FILL: [u8; 3] = [0xda, 0xe8, 0xfc];
const HELD_FILL: [u8; 3] = [0xf8, 0xce, 0xcc];
const PAPER: [u8; 3] = [0xff, 0xff, 0xff];

fn vertex(id: &str, parent: &str, label: &str, style: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{label}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// The colours of the page of a swimlane of `style`, `size` px, labelled `label` and optionally holding a cell, at each of `points` in px of the file.
fn colours(style: &str, (w, h): (f64, f64), label: &str, held: Option<&str>, points: &[(usize, usize)]) -> Vec<[u8; 3]> {
    let lane = vertex("l", "1", label, style, (0.0, 0.0, w, h));
    let child = held.map(|style| vertex("k", "l", "", style, (50.0, 60.0, 100.0, 40.0))).unwrap_or_default();
    let bytes = mxfile(&[plain_page("Page-1", &format!("{lane}{child}"))]);
    let dir = Dir::new();
    let path = dir.write("swimlane.drawio", bytes.as_bytes());
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": path}));
    let doc = session.document().expect("a document");
    let page = doc.first_foreground_page().expect("a page").id;
    let view = View::fit_page(doc, page, 100.0).expect("a view");
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let out = renderer.render(doc, page, &view);
    let at = |&(x, y): &(usize, usize)| {
        assert!(x < view.width as usize && y < view.height as usize, "the pixel is on the page");
        let at = (y * view.width as usize + x) * 4;
        [out.rgba_premul[at], out.rgba_premul[at + 1], out.rgba_premul[at + 2]]
    };
    points.iter().map(at).collect()
}

/// The colours of the page of a swimlane of `style` that holds a cell, at each of `points` in px of the file.
fn drawn(style: &str, points: &[(usize, usize)]) -> Vec<[u8; 3]> {
    colours(style, (200.0, 150.0), "Lane", Some("fillColor=#f8cecc;"), points)
}

#[test]
fn v75_a_swimlane_whose_body_colour_matches_its_header_draws_both_in_that_colour_and_what_it_holds_over_them() {
    let same = "swimlane;startSize=30;html=1;whiteSpace=wrap;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    // The header, the body and the cell it holds.
    assert_eq!(drawn(same, &[(190, 15), (20, 100), (100, 80)]), [LANE_FILL, LANE_FILL, HELD_FILL]);
    assert_eq!(
        drawn(&format!("{same}horizontal=0;"), &[(15, 140), (180, 140), (100, 80)]),
        [LANE_FILL, LANE_FILL, HELD_FILL],
        "with the header at the left"
    );
    let other = "swimlane;startSize=30;html=1;whiteSpace=wrap;fillColor=#dae8fc;swimlaneFillColor=#ffffff;";
    assert_eq!(drawn(other, &[(190, 15), (20, 100), (100, 80)]), [LANE_FILL, PAPER, HELD_FILL], "a body of another colour is not filled");
}

#[test]
fn a_rounded_swimlane_rounds_the_boxes_corners_and_not_its_header_as_a_pill() {
    let blue = [0x1b, 0xa1, 0xe2];
    let style = "swimlane;rounded=1;arcSize=20;startSize=40;fillColor=#1ba1e2;swimlaneFillColor=#d5e8d4;strokeColor=#000000;strokeWidth=2;html=1;";
    let points = [(4, 4), (216, 4), (4, 196), (100, 100), (12, 12), (3, 37), (217, 37), (110, 20)];
    assert_eq!(
        colours(style, (220.0, 200.0), "", None, &points),
        [PAPER, PAPER, PAPER, PAPER, blue, blue, blue, blue],
        "the header of a lane of 40 px has corners of 24 px and reaches its square lower corners"
    );
    let body = "swimlane;rounded=1;startSize=30;arcSize=30;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    let points = [(4, 4), (10, 10), (4, 28), (4, 33), (100, 100), (4, 146), (196, 146)];
    assert_eq!(
        colours(body, (200.0, 150.0), "", None, &points),
        [PAPER, LANE_FILL, LANE_FILL, LANE_FILL, LANE_FILL, PAPER, PAPER],
        "the header and the body each round their two corners of the box"
    );
}
