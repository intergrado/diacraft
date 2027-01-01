//! Messages between lifelines, moved and saved: each keeps its height when a lifeline moves, and an end that the waypoint beside it puts on the stem
//! again is written floating. Places are page px, y down.

use diacraft_doc::{Document, Shape};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, number, opened, saved, shapes};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::run;

const LIFELINE: &str = "shape=umlLifeline;perimeter=lifelinePerimeter;portConstraint=eastwest;html=1;";

/// The ten keys of the two fixed ends.
const FIXED: [&str; 4] = ["exitX", "exitY", "entryX", "entryY"];

/// A connector from `a` to `b` with `keys` through `waypoints`.
fn message(id: &str, keys: &str, waypoints: &[(f64, f64)]) -> String {
    let points: String = waypoints.iter().map(|(x, y)| format!("<mxPoint x=\"{x}\" y=\"{y}\"/>")).collect();
    let points = if points.is_empty() { points } else { format!("<Array as=\"points\">{points}</Array>") };
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{keys}\" edge=\"1\" parent=\"1\" source=\"a\" target=\"b\"><mxGeometry relative=\"1\" as=\"geometry\">{points}</mxGeometry></mxCell>"
    )
}

/// The page of V114: the lifelines `a` at (100, 200) and `b` at `b_at`, 100 by 300 px each with the keys `more`, and `messages`.
fn page(more: &str, b_at: (f64, f64), messages: &str) -> Vec<u8> {
    let lifeline = |id: &str, (x, y): (f64, f64)| lab(id, &format!("{LIFELINE}{more}"), "", x, y, 100.0, 300.0);
    file_of(&format!("{}{}{messages}", lifeline("a", (100.0, 200.0)), lifeline("b", b_at)))
}

fn opened_text(bytes: Vec<u8>) -> Document {
    reopen(&String::from_utf8(bytes).unwrap())
}

/// The ends of each connector of the page, begin and end, in px, and the rows they are glued to.
fn ends(doc: &Document) -> Vec<[(f64, f64); 2]> {
    let height = doc.first_foreground_page().and_then(|p| p.sheet.cell("PageHeight")?.value.as_ref()?.number()).expect("a page height");
    let at = |s: &Shape, x: &str, y: &str| (number(s, x) * 100.0, (height - number(s, y)) * 100.0);
    let connectors = shapes(doc).into_iter().filter(|s| s.sheet.cell("BeginX").is_some());
    connectors.map(|s| [at(&s, "BeginX", "BeginY"), at(&s, "EndX", "EndY")]).collect()
}

/// The `ToPart` of each `Connect` row of the page.
fn glue(doc: &Document) -> Vec<u32> {
    doc.first_foreground_page().expect("a page").connects.iter().filter_map(|c| c.to_part).collect()
}

#[track_caller]
fn at(got: [(f64, f64); 2], want: [(f64, f64); 2], what: &str) {
    for (got, want) in got.iter().zip(want) {
        assert!((got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5, "{what}: {got:?} is not {want:?}");
    }
}

#[test]
fn v114_messages_keep_their_heights_when_a_lifeline_moves() {
    let messages = [message("e", "", &[(300.0, 300.0)]), message("f", "", &[(300.0, 420.0)])].concat();
    let (mut s, _dir, _) = opened("messages.drawio", &page("", (400.0, 200.0), &messages));
    let before = ends(s.document().unwrap());
    at(before[0], [(150.0, 300.0), (450.0, 300.0)], "the first");
    at(before[1], [(150.0, 420.0), (450.0, 420.0)], "the second");
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 1.0, "dy": 0.0}));
    let after = ends(s.document().unwrap());
    at(after[0], [(150.0, 300.0), (550.0, 300.0)], "the first, moved");
    at(after[1], [(150.0, 420.0), (550.0, 420.0)], "the second, moved");
    // Saved after the move and opened again, they are where they were.
    let back = reopen(&saved(s.document().unwrap()));
    at(ends(&back)[0], after[0], "the first, saved");
    at(ends(&back)[1], after[1], "the second, saved");
}

#[test]
fn v114_an_end_beside_its_waypoint_is_written_floating_three_times_over() {
    let turned = [
        lab("a", &format!("{LIFELINE}direction=south;"), "", 100.0, 200.0, 300.0, 100.0),
        lab("b", LIFELINE, "", 400.0, 200.0, 100.0, 300.0),
        message("e", "", &[(200.0, 400.0)]),
    ];
    // Each page, its two ends, and the values of the keys of its fixed ends. draw.io turns a fixed end of the turned lifeline with it, so its shares are those before the turn.
    for (what, bytes, want, fixed) in [
        ("a waypoint", page("", (400.0, 200.0), &message("e", "", &[(300.0, 300.0)])), [(150.0, 300.0), (450.0, 300.0)], [None; 4]),
        ("one third down", page("", (400.0, 200.0), &message("e", "", &[(300.0, 333.0)])), [(150.0, 333.0), (450.0, 333.0)], [None; 4]),
        ("above the stem", page("", (400.0, 200.0), &message("e", "", &[(300.0, 220.0)])), [(150.0, 240.0), (450.0, 240.0)], [None; 4]),
        ("below it", page("", (400.0, 200.0), &message("e", "", &[(300.0, 600.0)])), [(150.0, 500.0), (450.0, 500.0)], [None; 4]),
        (
            "a second head",
            page("lifelineMirror=1;", (400.0, 200.0), &message("e", "", &[(300.0, 480.0)])),
            [(150.0, 460.0), (450.0, 460.0)],
            [None; 4],
        ),
        (
            "a right-angle one with a waypoint",
            page("", (400.0, 200.0), &message("e", "edgeStyle=orthogonalEdgeStyle;", &[(300.0, 333.0)])),
            [(150.0, 333.0), (450.0, 350.0)],
            [None; 4],
        ),
        (
            "a right-angle one with two",
            page("", (400.0, 200.0), &message("e", "edgeStyle=orthogonalEdgeStyle;", &[(250.0, 333.0), (350.0, 333.0)])),
            [(150.0, 333.0), (450.0, 333.0)],
            [None; 4],
        ),
        (
            "no waypoint",
            page("", (400.0, 200.0), &message("e", "", &[])),
            [(150.0, 350.0), (450.0, 350.0)],
            [Some("0.5"), Some("0.5"), Some("0.5"), Some("0.5")],
        ),
        (
            "a fixed begin",
            page("", (400.0, 200.0), &message("e", "exitX=1;exitY=0.25;", &[(300.0, 300.0)])),
            [(150.0, 275.0), (450.0, 300.0)],
            [Some("0.5"), Some("0.25"), None, None],
        ),
        ("a turned lifeline", file_of(&turned.concat()), [(200.0, 250.0), (450.0, 400.0)], [Some("0.5"), Some("0.6667"), None, None]),
    ] {
        let mut doc = opened_text(bytes);
        let first = (ends(&doc)[0], glue(&doc), shapes(&doc).last().map(|s| crate::io::formats::drawiofile::drawio_open::route_of(s).len()));
        at(first.0, want, what);
        assert!(first.1.iter().all(|part| *part >= 100), "{what}: point glue: {:?}", first.1);
        for round in 1..=3 {
            let id = format!("s{}", shapes(&doc).last().expect("a connector").id);
            let xml = saved(&doc);
            for (key, value) in FIXED.into_iter().zip(fixed) {
                assert_eq!(key_of(&xml, &id, key).as_deref(), value, "{what} round {round}: {key}: {}", style_of(&xml, &id));
            }
            for (key, held) in [("exitPerimeter", fixed[0].is_some()), ("entryPerimeter", fixed[2].is_some())] {
                assert_eq!(key_of(&xml, &id, key).as_deref(), held.then_some("0"), "{what} round {round}: {key}");
            }
            doc = reopen(&xml);
            at(ends(&doc)[0], want, &format!("{what} round {round}"));
            assert_eq!(glue(&doc), first.1, "{what} round {round}: the same glue");
            let corners = shapes(&doc).last().map(|s| crate::io::formats::drawiofile::drawio_open::route_of(s).len());
            assert_eq!(corners, first.2, "{what} round {round}: no corner more on the route");
        }
    }
}

/// A lifeline that has an end on its stem and no perimeter of its own, or one that is a stencil now, holds the end at its place.
#[test]
fn an_end_on_a_lifeline_that_goes_back_as_a_stencil_is_fixed() {
    let (mut s, _dir, _) = opened("messages.drawio", &page("", (400.0, 200.0), &message("e", "", &[(300.0, 300.0)])));
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    // The head of `b` is made wider than its box.
    run(&mut s, "sheet.set_cell", json!({"id": 2, "page": page, "cell": "Geometry1.X2", "formula": "Width*1.1"}));
    let xml = saved(s.document().unwrap());
    assert!(style_of(&xml, "s2").contains("shape=stencil("), "{}", style_of(&xml, "s2"));
    assert_eq!((key_of(&xml, "s3", "exitX"), key_of(&xml, "s3", "entryX").as_deref()), (None, Some("0.5")), "{}", style_of(&xml, "s3"));
}

/// Each leg at a stem is level: the engine makes the route of a right-angle message with no waypoint. The first save writes its ends fixed, with the bends of the route. A file that
/// DiaCraft wrote keeps which ends are fixed while nobody changes the route (M-OUT-BACK), so each save after it writes the same keys, and the ends lie where they were.
#[test]
fn v114_a_right_angle_message_with_no_waypoint_leaves_and_meets_the_stems_level() {
    let mut bytes = page("", (400.0, 260.0), &message("e", "edgeStyle=orthogonalEdgeStyle;", &[]));
    for round in 0..=3 {
        let (s, _dir, _) = opened("message.drawio", &bytes);
        let doc = s.document().unwrap();
        at(ends(doc)[0], [(150.0, 350.0), (450.0, 410.0)], &format!("round {round}"));
        assert!(glue(doc).iter().all(|part| *part >= 100), "round {round}: point glue: {:?}", glue(doc));
        let route = crate::io::formats::drawiofile::drawio_open::route_of(shapes(doc).last().expect("a connector"));
        assert_eq!(route.len(), 4, "round {round}: out, across and in: {route:?}");
        assert!((route[0].1 - route[1].1).abs() < 1e-6, "round {round}: the first leg is level: {route:?}");
        assert!((route[2].1 - route[3].1).abs() < 1e-6, "round {round}: the last leg is level: {route:?}");
        assert!(route[0].0 < route[1].0 && route[2].0 < route[3].0, "round {round}: to the right, and from the left: {route:?}");
        let xml = saved(doc);
        let id = format!("s{}", shapes(doc).last().expect("a connector").id);
        for key in FIXED {
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some("0.5"), "round {round}: {key}: {}", style_of(&xml, &id));
        }
        bytes = xml.into_bytes();
    }
}
