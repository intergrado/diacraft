//! The words of a connector's label stand where they stood after a save as `.drawio`: past the end of the line, outside a corner of its route, on an arrow of an Excalidraw drawing,
//! and under a box that they are wider than.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, move_shapes, text_block_place};
use serde_json::{Value as Json, json};

use diacraft_testkit::scenejson::{encoded, rect};

use crate::io::formats::drawiofile::drawio_library::{blocks_of, cell_id, file_of, lab, number};
use crate::io::formats::drawiofile::drawio_save_labels::{connector, doc_of, file_on, formula, open, saying, vtx};
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell, key_of, reopen, save, style_of};
use crate::io::formats::drawiofile::save::label_turned::outline_on_page;
use crate::run;
use crate::support::native_common::Dir;

/// A connector's line by `way` from `from` to `to` in px of the file, with the text "A" at the share `x` of -1 to 1 along it, moved by `offset` px.
fn line_with_text(from: (f64, f64), way: &[(f64, f64)], to: (f64, f64), x: f64, offset: (f64, f64)) -> Vec<u8> {
    let points: String = way.iter().map(|p| format!("<mxPoint x=\"{}\" y=\"{}\"/>", p.0, p.1)).collect();
    let array = if way.is_empty() { String::new() } else { format!("<Array as=\"points\">{points}</Array>") };
    file_on(&format!(
        "<mxCell id=\"e\" value=\"A\" style=\"edgeStyle=none;\" edge=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" relative=\"1\" as=\"geometry\"><mxPoint x=\"{}\" y=\"{}\" as=\"sourcePoint\"/><mxPoint x=\"{}\" y=\"{}\" as=\"targetPoint\"/>{array}<mxPoint x=\"{}\" y=\"{}\" as=\"offset\"/></mxGeometry></mxCell>",
        from.0, from.1, to.0, to.1, offset.0, offset.1
    ))
}

/// The centre of the text of shape `id` on the first page, in inches.
fn pin(doc: &Document, id: u32) -> (f64, f64) {
    text_block_place(doc, doc.pages.get(0).expect("a page").id, id).expect("a text block").pin
}

#[track_caller]
fn near(actual: (f64, f64), expected: (f64, f64), within: f64, what: &str) {
    assert!((actual.0 - expected.0).abs() <= within && (actual.1 - expected.1).abs() <= within, "{what}: expected {expected:?}, got {actual:?}");
}

/// The `mxGeometry` of the cell `id` and all in it.
fn geometry<'a>(xml: &'a str, id: &str) -> &'a str {
    let element = cell(xml, id);
    let from = &element[element.find("<mxGeometry").expect("a geometry")..];
    from.find("</mxGeometry>").map_or(from, |at| &from[..at])
}

/// The `offset` of the cell `id` in px, a coordinate that is not written being 0.
fn offset_of(xml: &str, id: &str) -> (f64, f64) {
    let geometry = geometry(xml, id);
    let point = geometry.split("<mxPoint ").skip(1).map(|piece| format!("<mxPoint {piece}")).find(|p| p.contains("as=\"offset\""));
    let at = |name: &str| point.as_ref().and_then(|p| attr(p, name)).map_or(0.0, |v| v.parse::<f64>().expect("a number"));
    (at("x"), at("y"))
}

/// The side is 0 and the whole way goes into the offset where the point of the line nearest to the text is an end or a corner that the text does not stand square to. The
/// cases: 0.4 in past the end, level and slanted; up and past the end; before the begin; outside a corner.
#[test]
fn a_connectors_text_past_an_end_or_outside_a_corner_stays_there_through_saves_and_reopens() {
    type Case = ((f64, f64), &'static [(f64, f64)], (f64, f64), f64, (f64, f64), (f64, f64));
    let cases: [Case; 5] = [
        ((100.0, 100.0), &[], (200.0, 100.0), 1.0, (40.0, 0.0), (240.0, 100.0)),
        ((100.0, 100.0), &[], (400.0, 500.0), 1.0, (24.0, 32.0), (424.0, 532.0)),
        ((100.0, 100.0), &[], (200.0, 100.0), 1.0, (30.0, -10.0), (230.0, 90.0)),
        ((100.0, 100.0), &[], (400.0, 100.0), -1.0, (-30.0, -20.0), (70.0, 80.0)),
        ((100.0, 100.0), &[(300.0, 100.0)], (300.0, 300.0), 0.0, (20.0, -20.0), (320.0, 80.0)),
    ];
    for (from, way, to, x, offset, at) in cases {
        let (session, _dir) = open(&line_with_text(from, way, to, x, offset));
        let mut doc = doc_of(&session).clone();
        let first = pin(&doc, connector(&doc).id);
        near(first, (at.0 / 100.0, 11.0 - at.1 / 100.0), 0.01, "the file's place");
        for round in 1..=3 {
            let (xml, _) = save(&doc);
            let id = format!("s{}", connector(&doc).id);
            let what = format!("{at:?}, round {round}: {}", geometry(&xml, &id));
            let side = attr(geometry(&xml, &id), "y");
            assert!(matches!(side.as_deref(), None | Some("0")), "no side: {what}");
            near(offset_of(&xml, &id), offset, 0.011, &what);
            doc = reopen(&xml);
            near(pin(&doc, connector(&doc).id), first, 0.01, &what);
        }
    }
}

/// An arrow of an Excalidraw drawing from `at`, through `points` from there, with the text "on it" whose middle is at `text`, all in px of the scene. `share` is the arrow's
/// `labelPosition` of the text, where it keeps one.
fn drawn_arrow(at: (f64, f64), points: &[(f64, f64)], text: (f64, f64), share: Option<f64>) -> Vec<u8> {
    let mut label = rect("text", text.0 - 12.0, text.1 - 12.0, 24.0, 24.0);
    label["type"] = json!("text");
    label["text"] = json!("on it");
    label["containerId"] = json!("owner");
    if let Some(share) = share {
        label["labelPosition"] = json!(share);
    }
    let span = |of: fn(&(f64, f64)) -> f64| {
        let all: Vec<f64> = points.iter().map(of).collect();
        all.iter().copied().fold(f64::MIN, f64::max) - all.iter().copied().fold(f64::MAX, f64::min)
    };
    let mut arrow = rect("owner", at.0, at.1, span(|p| p.0), span(|p| p.1));
    arrow["type"] = json!("arrow");
    let through: Vec<Json> = points.iter().map(|p| json!([p.0, p.1])).collect();
    arrow["points"] = json!(through);
    encoded(&[label, arrow])
}

/// The drawing an Excalidraw file makes when it is opened.
fn opened_scene(bytes: &[u8]) -> (Session, Dir) {
    let dir = Dir::new();
    let mut session = Session::isolated();
    let path = dir.write("arrow.excalidraw", bytes);
    run(&mut session, "file.open", json!({ "path": path }));
    (session, dir)
}

/// The text of an arrow that an Excalidraw file ties to it goes into the file as a label cell of the arrow's edge, comes back where it stood, and follows its arrow. Beside a text of the
/// arrow's own it comes back tied, three times over; alone, the reader takes it as the arrow's text, at the same place. The arrows: level with the text past its end, slanted
/// back and up with the text past its end, and a corner with the text beside each of its legs, not at the share that the arrow keeps for it.
#[test]
fn the_text_of_an_excalidraw_arrow_is_a_label_of_its_edge_and_comes_back_tied() {
    type Case = ((f64, f64), &'static [(f64, f64)], (f64, f64), Option<f64>);
    let cases: [Case; 4] = [
        ((100.0, 100.0), &[(0.0, 0.0), (96.0, 0.0)], (244.0, 100.0), None),
        ((300.0, 300.0), &[(0.0, 0.0), (-96.0, -96.0)], (180.0, 180.0), None),
        ((100.0, 100.0), &[(0.0, 0.0), (96.0, 0.0), (96.0, 96.0)], (124.0, 80.0), Some(0.25)),
        ((100.0, 100.0), &[(0.0, 0.0), (96.0, 0.0), (96.0, 96.0)], (220.0, 130.0), Some(0.75)),
    ];
    for (at, points, text, share) in cases {
        let what = format!("{points:?} {text:?}");
        let (mut session, _dir) = opened_scene(&drawn_arrow(at, points, text, share));
        let doc = doc_of(&session);
        let was = pin(doc, saying(doc, "on it").id);
        let alone = reopen(&save(doc).0);
        near(pin(&alone, saying(&alone, "on it").id), was, 0.01, &format!("{what}: alone"));
        let arrow = connector(doc).id;
        run(&mut session, "shape.set_text", json!({"id": arrow, "text": "own"}));
        let mut doc = doc_of(&session).clone();
        for round in 1..=3 {
            let (xml, _) = save(&doc);
            let name = format!("s{}", saying(&doc, "on it").id);
            let edge = format!("s{}", connector(&doc).id);
            assert_eq!(attr(cell(&xml, &name), "parent"), Some(edge), "{what}, round {round}: {xml}");
            assert_eq!(attr(cell(&xml, &name), "connectable").as_deref(), Some("0"), "{what}, round {round}: {xml}");
            assert!(style_of(&xml, &name).starts_with("edgeLabel;"), "{what}, round {round}: {}", style_of(&xml, &name));
            doc = reopen(&xml);
            let tied = saying(&doc, "on it");
            assert!(formula(&tied, "PinX").contains("POINTALONGPATH(Sheet."), "{what}, round {round}: {}", formula(&tied, "PinX"));
            near(pin(&doc, tied.id), was, 0.01, &format!("{what}, round {round}"));
        }
        // It follows its arrow when that moves.
        let page = doc.pages.get(0).expect("a page").id;
        let arrow = connector(&doc).id;
        move_shapes(&mut doc, page, &[arrow], 1.0, -0.5).expect("a move");
        near(pin(&doc, saying(&doc, "on it").id), (was.0 + 1.0, was.1 - 0.5), 0.02, &format!("{what}: moved"));
    }
}

/// A label below a box that is wider than the box and does not wrap, under an event and under a Kubernetes icon (the names draw.io's palettes make), stays under it through the saves.
#[test]
fn a_label_below_an_event_or_an_icon_that_is_wider_stays_below_it_through_saves_and_reopens() {
    for (style, text) in [
        ("shape=mxgraph.bpmn.event;outline=catching;symbol=timer;", "A label wider than its event"),
        ("shape=mxgraph.kubernetes.icon2;prIcon=pod;", "A label wider than its icon"),
    ] {
        let style = format!("{style}verticalLabelPosition=bottom;verticalAlign=top;html=1;");
        let file = String::from_utf8(file_of(&lab("p", &style, text, 100.0, 100.0, 50.0, 50.0))).expect("UTF-8");
        let mut doc = reopen(&file);
        let first = blocks_of(&doc);
        assert_eq!(first.len(), 1, "{style}");
        for round in 1..=3 {
            let (xml, _) = save(&doc);
            let id = cell_id(&doc, 0);
            let saved = style_of(&xml, &id);
            assert_eq!(key_of(&xml, &id, "verticalLabelPosition").as_deref(), Some("bottom"), "round {round}: {saved}");
            assert_eq!(key_of(&xml, &id, "verticalAlign").as_deref(), Some("top"), "round {round}: {saved}");
            assert_eq!(key_of(&xml, &id, "whiteSpace").as_deref(), Some("nowrap"), "round {round}: {saved}");
            doc = reopen(&xml);
            assert_eq!(blocks_of(&doc), first, "round {round}: the label is under the box as the first open put it");
        }
    }
}

/// A connector fixed to the top of a notched arrow, which is a line in DiaCraft whose drawn edge lies inside the box: after the open it ends on the arrow, and the label of a straight
/// one stands at its middle.
#[test]
fn a_connector_fixed_to_the_top_of_a_notched_arrow_ends_on_it_with_its_label_in_place() {
    let arrow = "<mxCell id=\"a\" value=\"\" style=\"shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=15;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"300\" y=\"200\" width=\"200\" height=\"100\" as=\"geometry\"/></mxCell>";
    for curved in ["curved=1;", ""] {
        let link = format!(
            "<mxCell id=\"c\" value=\"L\" style=\"edgeStyle=none;{curved}exitX=1;exitY=0.5;entryX=0.5;entryY=0;\" edge=\"1\" parent=\"1\" source=\"p\" target=\"a\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
        );
        let (session, _dir) = open(&file_on(&[vtx("p", "1", 100.0, 50.0), arrow.to_owned(), link].concat()));
        let doc = doc_of(&session);
        let page = doc.pages.get(0).expect("a page").id;
        let link = saying(doc, "L");
        let glue = doc
            .page(page)
            .expect("the page")
            .connects
            .iter()
            .find(|c| c.from_sheet == link.id && c.from_cell.as_deref().is_some_and(|cell| cell.starts_with("End")))
            .expect("the end is glued");
        let index = glue.to_part.expect("a point") - 100;
        let at = connection_points(doc, page, glue.to_sheet).into_iter().find(|p| p.index == index).expect("the point");
        assert!((at.x - 4.0).abs() < 0.01 && at.y > 8.0 && at.y < 9.01, "the point is on the arrow's top: {} {}", at.x, at.y);
        let end = (number(&link, "EndX"), number(&link, "EndY"));
        near(end, (at.x, at.y), 0.01, curved);
        assert!(
            outline_on_page(doc, link.id).iter().any(|p| (p.0 - end.0).abs() <= 0.015 && (p.1 - end.1).abs() <= 0.015),
            "{curved}: drawn to its end {end:?}: {:?}",
            outline_on_page(doc, link.id)
        );
        if curved.is_empty() {
            near(pin(doc, link.id), ((2.0 + end.0) / 2.0, (10.25 + end.1) / 2.0), 0.01, "the label at the middle");
        }
    }
}
