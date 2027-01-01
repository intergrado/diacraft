//! A draw.io entity-relation connector opens with draw.io's route between its ends, two level stubs and the line that joins them, whatever waypoints the file has, but one of no
//! edge style (`noEdgeStyle=1`), which keeps them (vector V101). Places are the file's own, in px with y down.

use crate::io::formats::drawiofile::connector_routes::drawio_elbow_save::{page, parts, turns_at};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, reopen, save};

const ENTITY: &str = "edgeStyle=entityRelationEdgeStyle;";

/// The page with `waypoints` opens with the route `want`, which is the route of the page without them.
#[track_caller]
fn routed(keys: &str, waypoints: &[(f64, f64)], a_at: Option<(f64, f64)>, want: &[(f64, f64)]) {
    let style = format!("{ENTITY}{keys}");
    turns_at(&reopen(&page(&style, waypoints, a_at, "")), want, "with waypoints");
    turns_at(&reopen(&page(&style, &[], a_at, "")), want, "without them");
}

#[test]
fn v101_fixed_ends_are_joined_as_without_the_waypoint() {
    let keys = "exitX=1;exitY=0.25;entryX=0;entryY=0.75;";
    routed(keys, &[(270.0, 20.0)], Some((100.0, 60.0)), &[(180.0, 70.0), (210.0, 70.0), (330.0, 260.0), (360.0, 260.0)]);
}

#[test]
fn v101_free_ends_are_joined_as_without_the_waypoint() {
    routed("", &[(270.0, 20.0)], None, &[(140.0, 80.0), (170.0, 80.0), (370.0, 250.0), (400.0, 250.0)]);
}

#[test]
fn v101_stubs_that_pass_each_other_are_joined_as_without_the_waypoint() {
    let keys = "exitX=1;exitY=0.5;entryX=0;entryY=0.5;";
    let route = [(380.0, 80.0), (350.0, 80.0), (350.0, 165.0), (390.0, 165.0), (390.0, 250.0), (360.0, 250.0)];
    routed(keys, &[(500.0, 20.0)], Some((300.0, 60.0)), &route);
}

/// The `mxPoint` places of the cell `id` of `xml`.
fn points_of(xml: &str, id: &str) -> Vec<(f64, f64)> {
    let number = |point: &str, key: &str| {
        point.split_once(&format!(" {key}=\"")).and_then(|(_, rest)| rest.split_once('"')).and_then(|(n, _)| n.parse::<f64>().ok())
    };
    cell(xml, id).split("<mxPoint").skip(1).filter_map(|point| Some((number(point, "x")?, number(point, "y")?))).collect()
}

/// A connector of no edge style keeps the waypoint of its entity-relation keys when it is opened and saved.
#[test]
fn a_connector_of_no_edge_style_keeps_its_waypoint_in_the_saved_file() {
    let opened = reopen(&page(&format!("{ENTITY}noEdgeStyle=1;"), &[(480.0, 150.0)], Some((100.0, 60.0)), ""));
    let (text, _) = save(&opened);
    let id = format!("s{}", parts(&opened).0.id);
    let points = points_of(&text, &id);
    assert!(points.iter().any(|p| (p.0 - 480.0).abs() < 0.5 && (p.1 - 150.0).abs() < 0.5), "no waypoint at (480, 150): {points:?} in {text}");
}
