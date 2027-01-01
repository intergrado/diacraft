//! A curved connector is saved so that it follows its shapes in draw.io, with `orthogonalEdgeStyle` and both ends floating, where draw.io then draws the curve it has
//! (S-R58). Every other curved connector is saved with `edgeStyle=none`. Places are the file's own, in px
//! with y down: the shape `k` is at (360, 230), 80 by 40 px.

use diacraft_doc::Document;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::json;

use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::io::formats::drawiofile::connector_routes::drawio_curved_ends_save::{path_of, written_waypoints};
use crate::io::formats::drawiofile::connector_routes::drawio_elbow_save::{page, parts};
use crate::io::formats::drawiofile::drawio_edge_glue::{doc, edge, ids_in_order, opened, vtx};
use crate::io::formats::drawiofile::drawio_open::route_of;
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell, reopen, save, style_of};
use crate::{blank_session, run};

const CURVED: &str = "edgeStyle=orthogonalEdgeStyle;curved=1;rounded=0;";

const RIGHT_ANGLE: &str = "edgeStyle=orthogonalEdgeStyle;rounded=0;";

/// The keys of a connector's route and ends, up to its line, when it follows its shapes.
const FOLLOWS: &str = "edgeStyle=orthogonalEdgeStyle;curved=1;rounded=0;startArrow=none;endArrow=classic;endSize=6;";

/// The same when it is written as its points, with no key for an end.
const POINTS: &str = "edgeStyle=none;curved=1;rounded=0;startArrow=none;endArrow=classic;endSize=6;";

/// The keys of the saved connector `id` up to those of its line: the edge style, the rounding, the arrowheads and the ends.
fn route_keys(text: &str, id: &str) -> String {
    let style = style_of(text, id);
    style[..style.find("strokeColor=").expect("the keys of the line")].to_owned()
}

/// The page opened, saved: the drawing, the saved text and the cell ids of the connector and of `k`.
fn saved(xml: &str) -> (Document, String, String, String) {
    let opened = reopen(xml);
    let (text, _) = save(&opened);
    let (connector, k) = parts(&opened);
    (opened, text, format!("s{}", connector.id), format!("s{}", k.id))
}

/// The parts of the shapes that the ends of the page's only connector are glued to: 3 for a whole shape.
fn glued_parts(doc: &Document) -> Vec<Option<u32>> {
    doc.first_foreground_page().expect("a page").connects.iter().map(|c| c.to_part).collect()
}

/// The connector of the page is saved to follow its shapes, with `bends` waypoints, and opens with the same curve, glued to the whole of both shapes.
#[track_caller]
fn follows(what: &str, xml: &str, bends: usize) {
    let (opened, text, id, k) = saved(xml);
    assert_eq!(route_keys(&text, &id), FOLLOWS, "{what}: {text}");
    assert_eq!(written_waypoints(&text, &id, &k).len(), bends, "{what}: {text}");
    let back = reopen(&text);
    assert_eq!(path_of(&back), path_of(&opened), "{what}: {text}");
    assert_eq!(glued_parts(&back), [Some(3), Some(3)], "{what}: {text}");
    // A second save writes a curve through waypoints, and it is the same curve again.
    assert_eq!(path_of(&reopen(&save(&back).0)), path_of(&opened), "{what}, saved twice");
}

#[test]
fn a_curve_that_draw_io_draws_again_is_saved_with_both_ends_floating_and_opens_with_the_same_corners() {
    follows("one bend", &page(CURVED, &[], Some((100.0, 60.0)), ""), 1);
    follows("two bends, side to side", &page(CURVED, &[], Some((100.0, 200.0)), ""), 2);
    follows("two bends, top to bottom", &page(CURVED, &[], Some((330.0, 60.0)), ""), 2);
    follows("no bend", &page(CURVED, &[], Some((100.0, 230.0)), ""), 0);
    follows("an elbow connector", &page("edgeStyle=elbowEdgeStyle;elbow=vertical;curved=1;rounded=0;", &[], Some((100.0, 60.0)), ""), 2);
}

#[test]
fn a_curve_to_a_turned_a_round_or_a_diamond_shape_is_saved_with_both_ends_floating_too() {
    for k in ["rotation=90;", "rotation=30;", "ellipse;", "rhombus;"] {
        follows(k, &page(CURVED, &[], Some((100.0, 60.0)), k), 1);
    }
}

#[test]
fn a_curve_with_a_waypoint_of_its_own_is_saved_as_its_points() {
    let (opened, text, id, k) = saved(&page(CURVED, &[(270.0, 80.0), (270.0, 250.0)], Some((100.0, 60.0)), ""));
    assert_eq!(route_keys(&text, &id), POINTS, "{text}");
    let written: Vec<(f64, f64)> = written_waypoints(&text, &id, &k).iter().map(|p| (p.0.round(), p.1.round())).collect();
    assert_eq!(written, [(270.0, 80.0), (270.0, 250.0)], "{text}");
    assert_eq!(path_of(&reopen(&text)), path_of(&opened), "{text}");
}

#[test]
fn a_curve_glued_to_a_point_is_saved_as_its_points_with_that_end_at_its_place() {
    let exit = "exitX=1;exitY=0.5;exitDx=0;exitDy=0;";
    let (opened, text, id, _) = saved(&page(&format!("{CURVED}{exit}"), &[], Some((100.0, 60.0)), ""));
    assert_eq!(route_keys(&text, &id), format!("{POINTS}{exit}exitPerimeter=0;"), "{text}");
    assert_eq!(path_of(&reopen(&text)), path_of(&opened), "{text}");
}

#[test]
fn a_curve_that_draw_io_would_draw_another_way_is_saved_as_its_points() {
    // One leg beside the centres of both shapes: draw.io would put each end in line with its shape's centre.
    let (opened, text, id, _) = saved(&page("edgeStyle=elbowEdgeStyle;curved=1;rounded=0;", &[], Some((380.0, 60.0)), ""));
    let ends = "exitX=0.375;exitY=1;exitDx=0;exitDy=0;exitPerimeter=0;entryX=0.625;entryY=0;entryDx=0;entryDy=0;entryPerimeter=0;";
    assert_eq!(route_keys(&text, &id), format!("{POINTS}{ends}"), "{text}");
    assert_eq!(path_of(&reopen(&text)), path_of(&opened), "{text}");
    // The end is on the slanted side of the shape, and draw.io would put it on the shape's box.
    let (_, text, id, _) = saved(&page(CURVED, &[], Some((100.0, 200.0)), "shape=parallelogram;perimeter=parallelogramPerimeter;"));
    assert_eq!(route_keys(&text, &id), POINTS, "{text}");
}

/// The saved text with the shape `id` moved by (`dx`, `dy`) px, as draw.io moves it: its own place changes and nothing else.
fn moved(text: &str, id: &str, (dx, dy): (f64, f64)) -> String {
    let element = cell(text, id);
    let geometry = &element[element.find("<mxGeometry").expect("a geometry")..];
    let mut now = geometry.to_owned();
    for (name, by) in [("x", dx), ("y", dy)] {
        let was = attr(geometry, name).expect("a place");
        let place = was.parse::<f64>().expect("a number") + by;
        now = now.replacen(&format!(" {name}=\"{was}\""), &format!(" {name}=\"{place}\""), 1);
    }
    text.replacen(geometry, &now, 1)
}

#[test]
fn a_saved_curve_keeps_its_right_angles_when_a_shape_is_moved_in_the_file() {
    for (what, a_at) in [("one bend", (100.0, 60.0)), ("two bends", (100.0, 200.0))] {
        let (opened, text, _, k) = saved(&page(CURVED, &[], Some(a_at), ""));
        let shapes = &opened.first_foreground_page().expect("a page").shapes;
        let a = shapes.iter().filter(|s| !s.sheet.cells.contains_key("BeginX")).nth(1).map(|s| format!("s{}", s.id)).expect("the shape a");
        for id in [&k, &a] {
            for by in [(40.0, 0.0), (-40.0, 0.0), (0.0, 40.0), (0.0, -40.0)] {
                // The corners that the curve is drawn from are those of the same connector with `curved=0`.
                let back = reopen(&moved(&text, id, by).replace("curved=1;", "curved=0;"));
                let route = route_of(&parts(&back).0);
                let square = route.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-6 || (leg[0].1 - leg[1].1).abs() < 1.0e-6);
                assert!(square, "{what}, {id} moved by {by:?}: {route:?}");
            }
        }
    }
}

#[test]
fn a_curve_inside_a_group_is_saved_with_both_ends_floating() {
    let member = |id: &str, x: f64, y: f64| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>"
        )
    };
    // The group stands in the lower left corner of the page of 850 by 1100 px. Its members' places are the page's there, and the connector takes the route it has outside a group.
    let group = "<mxCell id=\"g\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"0\" y=\"840\" width=\"400\" height=\"260\" as=\"geometry\"/></mxCell>";
    let inside = edge("e", CURVED, "a", "k", "").replace("parent=\"1\"", "parent=\"g\"");
    let xml = mxfile(&[plain_page("Page-1", &format!("{group}{}{}{inside}", member("k", 310.0, 190.0), member("a", 50.0, 20.0)))]);
    let (text, _) = save(&reopen(&xml));
    let start = text[..text.find("edge=\"1\"").expect("an edge")].rfind("<mxCell").expect("its cell");
    let id = attr(&text[start..], "id").expect("its id");
    assert_eq!(route_keys(&text, &id), FOLLOWS, "{text}");
}

#[test]
fn a_connector_of_two_whole_shapes_that_is_made_curved_is_saved_with_both_ends_floating() {
    let (mut s, _dir) = opened(&format!("{}{}{}", vtx("a", 100.0, 60.0), vtx("k", 360.0, 230.0), edge("e", RIGHT_ANGLE, "a", "k", "")));
    let c = *ids_in_order(doc(&s)).last().expect("the connector");
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    assert_eq!(glued_parts(doc(&s)), [Some(3), Some(3)], "glued to the whole of both shapes");
    let (text, _) = save(doc(&s));
    assert_eq!(route_keys(&text, &format!("s{c}")), FOLLOWS, "{text}");
}

#[test]
fn a_curve_drawn_between_two_connection_points_is_saved_as_its_points() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 8.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 5.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    let (text, _) = save(doc(&s));
    let keys = route_keys(&text, &format!("s{c}"));
    assert!(keys.starts_with("edgeStyle=none;curved=1;"), "{text}");
    assert!(keys.contains("exitX=1;exitY=0.5;") && keys.contains("entryX=0;entryY=0.5;"), "{text}");
}
