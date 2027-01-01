//! A `.drawio` file that DiaCraft wrote, opened and saved again with no edit: the drawing has the same cells, and the file the same numbers (M-OUT-BACK).
//! Every file here is made by hand, and most of its places are no whole px, which the cells hold in other digits than the file.

use diacraft_doc::{Cell, Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::across::drawio_label_ends_in_a_trip::texts;
use crate::io::formats::drawiofile::drawio_open::route_of;
use crate::io::formats::drawiofile::drawio_save_labels::{all_shapes, connector, doc_of};
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, reopen, save};
use crate::run;
use crate::support::native_common::Dir;

/// What a file of another program says of the program that wrote it.
const OTHER_HOST: &str = "host=\"app.diagrams.net\""; // brand-ok: the host a diagram file names, as the files say it

const RIGHT_ANGLE: &str = "edgeStyle=orthogonalEdgeStyle;rounded=0;";

/// An end fixed at a share that is no hundredth of a px of the shape it is on.
const FIXED: &str = "exitX=0.3333;exitY=1;exitDx=0;exitDy=0;";

/// A shape of each kind a flowchart has, connectors of each kind between them, a label cell, a text and a group.
const FLOWCHART: &str = concat!(
    r##"<mxCell id="a" value="Start" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#dae8fc;strokeColor=#6c8ebf;" vertex="1" parent="1"><mxGeometry x="100" y="80" width="120" height="60" as="geometry"/></mxCell>"##,
    r#"<mxCell id="b" value="Ok?" style="rhombus;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="110" y="200" width="100" height="80" as="geometry"/></mxCell>"#,
    r#"<mxCell id="c" value="Done" style="ellipse;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="330" y="210" width="100" height="60" as="geometry"/></mxCell>"#,
    r#"<mxCell id="d" value="Decide" style="shape=mxgraph.flowchart.decision;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="330" y="330" width="100" height="80" as="geometry"/></mxCell>"#,
    r#"<mxCell id="h" value="Hex" style="shape=hexagon;perimeter=hexagonPerimeter2;whiteSpace=wrap;html=1;fixedSize=1;" vertex="1" parent="1"><mxGeometry x="100" y="330" width="120" height="80" as="geometry"/></mxCell>"#,
    r#"<mxCell id="cy" value="DB" style="shape=cylinder3;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;size=15;" vertex="1" parent="1"><mxGeometry x="500" y="80" width="60" height="80" as="geometry"/></mxCell>"#,
    r#"<mxCell id="e1" value="" style="edgeStyle=orthogonalEdgeStyle;rounded=0;html=1;" edge="1" parent="1" source="a" target="b"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
    r#"<mxCell id="e2" value="yes" style="edgeStyle=orthogonalEdgeStyle;rounded=0;html=1;" edge="1" parent="1" source="b" target="c"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
    r#"<mxCell id="e3" value="" style="endArrow=classic;html=1;" edge="1" parent="1" source="c" target="d"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
    r#"<mxCell id="e3l" value="label on e3" style="edgeLabel;html=1;align=center;verticalAlign=middle;resizable=0;points=[];" vertex="1" connectable="0" parent="e3"><mxGeometry x="-0.3" y="1" relative="1" as="geometry"><mxPoint x="10" y="-5" as="offset"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="e4" value="no" style="edgeStyle=orthogonalEdgeStyle;rounded=0;html=1;" edge="1" parent="1" source="b" target="h"><mxGeometry relative="1" as="geometry"><Array as="points"><mxPoint x="60" y="240"/><mxPoint x="60" y="370"/></Array></mxGeometry></mxCell>"#,
    r#"<mxCell id="t" value="Some text here" style="text;html=1;strokeColor=none;fillColor=none;align=left;verticalAlign=top;whiteSpace=wrap;" vertex="1" parent="1"><mxGeometry x="500" y="200" width="140" height="40" as="geometry"/></mxCell>"#,
    r#"<mxCell id="g" value="" style="group" vertex="1" connectable="0" parent="1"><mxGeometry x="500" y="300" width="160" height="60" as="geometry"/></mxCell>"#,
    r#"<mxCell id="g1" value="G1" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="g"><mxGeometry width="70" height="60" as="geometry"/></mxCell>"#,
    r#"<mxCell id="g2" value="G2" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="g"><mxGeometry x="90" width="70" height="60" as="geometry"/></mxCell>"#,
);

/// Lifelines with their messages, a group with connectors in it, one of them with a turned label, and connectors on a connector.
const SEQUENCE: &str = concat!(
    r#"<mxCell id="L1" value="A" style="shape=umlLifeline;perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;container=1;collapsible=0;recursiveResize=0;outlineConnect=0;" vertex="1" parent="1"><mxGeometry x="100" y="40" width="100" height="300" as="geometry"/></mxCell>"#,
    r#"<mxCell id="L2" value="B" style="shape=umlLifeline;perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;container=1;collapsible=0;recursiveResize=0;outlineConnect=0;" vertex="1" parent="1"><mxGeometry x="330" y="40" width="100" height="300" as="geometry"/></mxCell>"#,
    r#"<mxCell id="m1" value="hello()" style="html=1;verticalAlign=bottom;endArrow=block;curved=0;rounded=0;" edge="1" parent="1"><mxGeometry width="80" relative="1" as="geometry"><mxPoint x="150" y="130" as="sourcePoint"/><mxPoint x="380" y="130" as="targetPoint"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="m2" value="ret" style="html=1;verticalAlign=bottom;endArrow=open;dashed=1;endSize=8;curved=0;rounded=0;" edge="1" parent="1" source="L2" target="L1"><mxGeometry relative="1" as="geometry"><mxPoint x="379.5" y="200" as="sourcePoint"/><mxPoint x="149.5" y="200" as="targetPoint"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="m3" value="go" style="html=1;verticalAlign=bottom;endArrow=block;curved=0;rounded=0;entryX=0.497;entryY=0.633;entryDx=0;entryDy=0;entryPerimeter=0;" edge="1" parent="1" target="L2"><mxGeometry relative="1" as="geometry"><mxPoint x="157" y="231" as="sourcePoint"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="G" value="" style="group" vertex="1" connectable="0" parent="1"><mxGeometry x="500" y="100" width="260" height="140" as="geometry"/></mxCell>"#,
    r#"<mxCell id="ga" value="x" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="G"><mxGeometry width="80" height="50" as="geometry"/></mxCell>"#,
    r#"<mxCell id="gb" value="y" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="G"><mxGeometry x="180" y="90" width="80" height="50" as="geometry"/></mxCell>"#,
    r#"<mxCell id="ge" value="inside" style="edgeStyle=orthogonalEdgeStyle;rounded=0;html=1;" edge="1" parent="G" source="ga" target="gb"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
    r#"<mxCell id="ge2" value="" style="endArrow=classic;html=1;" edge="1" parent="G" source="ga"><mxGeometry relative="1" as="geometry"><mxPoint x="230" y="20" as="targetPoint"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="ge2l" value="tilted" style="edgeLabel;html=1;align=center;verticalAlign=middle;resizable=0;points=[];rotation=20;" vertex="1" connectable="0" parent="ge2"><mxGeometry x="0.2" y="-3" relative="1" as="geometry"><mxPoint x="4" y="-7" as="offset"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="x1" value="" style="endArrow=classic;html=1;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="100" y="420" as="sourcePoint"/><mxPoint x="400" y="420" as="targetPoint"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="x2" value="branch" style="endArrow=classic;html=1;labelBackgroundColor=none;" edge="1" parent="1" source="x1"><mxGeometry relative="1" as="geometry"><mxPoint x="260" y="520" as="targetPoint"/></mxGeometry></mxCell>"#,
    r#"<mxCell id="x3" value="" style="endArrow=classic;html=1;exitX=0.3;exitY=0;exitDx=0;exitDy=0;" edge="1" parent="1" source="x1"><mxGeometry relative="1" as="geometry"><mxPoint x="200" y="500" as="targetPoint"/></mxGeometry></mxCell>"#,
    r##"<mxCell id="x4" value="slant" style="endArrow=classic;html=1;rotation=30;labelBackgroundColor=#ffff00;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="500" y="420" as="sourcePoint"/><mxPoint x="640" y="530" as="targetPoint"/></mxGeometry></mxCell>"##,
);

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

fn file(cells: &str) -> String {
    format!(
        "<mxfile host=\"test\"><diagram id=\"d\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

/// A shape at `place`, `size`, in px of the cell `parent`.
fn vtx(id: &str, parent: &str, keys: &str, place: (f64, f64), size: (f64, f64)) -> String {
    let ((x, y), (w, h)) = (place, size);
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{keys}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// A connector `id` with `keys`, whose ends are the attributes `ends`, whose text is `value` at the attributes `at` of its geometry, and which holds `inside`.
fn edge(id: &str, parent: &str, keys: &str, ends: &str, (value, at): (&str, &str), inside: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{keys}\" edge=\"1\" parent=\"{parent}\" {ends}><mxGeometry {at} relative=\"1\" as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

fn way(points: &[(f64, f64)]) -> String {
    let points: String = points.iter().map(|(x, y)| format!("<mxPoint x=\"{x}\" y=\"{y}\"/>")).collect();
    format!("<Array as=\"points\">{points}</Array>")
}

/// Two shapes `p` and `q`, turned by the keys `turns`, and what is `drawn` between them.
fn two_shapes(turns: [&str; 2], drawn: &str) -> String {
    file(&format!("{}{}{drawn}", vtx("p", "1", turns[0], (100.0, 100.0), (97.0, 50.0)), vtx("q", "1", turns[1], (500.0, 300.0), (100.0, 50.0))))
}

/// The connector `e` with `keys` from `p` to `q` through `points`.
fn between(keys: &str, points: &[(f64, f64)]) -> String {
    let inside = if points.is_empty() { String::new() } else { way(points) };
    edge("e", "1", keys, "source=\"p\" target=\"q\"", ("", ""), &inside)
}

/// The connector `f` with `keys` from the connector `e` to a place of its own.
fn on_e(keys: &str) -> String {
    edge("f", "1", keys, "source=\"e\"", ("", ""), "<mxPoint x=\"420\" y=\"600\" as=\"targetPoint\"/>")
}

/// A file for each kind of end that a connector has, each with a word for it.
fn ends() -> Vec<(&'static str, String)> {
    let points = [(300.0, 130.5), (300.0, 317.3)];
    let below = [(132.33, 260.0), (300.0, 260.0), (300.0, 325.0)];
    let fixed = format!("{RIGHT_ANGLE}{FIXED}");
    let turned = ["rotation=30;", "rotation=17.5;"];
    let member = |id: &str, at: (f64, f64), size: (f64, f64)| vtx(id, "g", "", at, size);
    let in_a_group = [
        vtx("g", "1", "group;", (60.5, 80.25), (400.0, 300.0)),
        member("p", (0.0, 0.0), (97.0, 50.0)),
        member("q", (300.0, 250.0), (100.0, 50.0)),
        edge("e", "g", &fixed, "source=\"p\" target=\"q\"", ("", ""), &way(&[(32.33, 160.0), (200.0, 160.0), (200.0, 275.0)])),
    ]
    .concat();
    vec![
        ("fixed", two_shapes(["", ""], &between(&fixed, &below))),
        ("floating", two_shapes(["", ""], &between(RIGHT_ANGLE, &points))),
        ("floating, routed by DiaCraft", two_shapes(["", ""], &between(RIGHT_ANGLE, &[]))),
        ("floating, straight", two_shapes(["", ""], &between("", &[]))),
        (
            "fixed on a connector",
            two_shapes(["", ""], &format!("{}{}", between(RIGHT_ANGLE, &points), on_e("exitX=0.3;exitY=0.4;exitDx=0;exitDy=0;"))),
        ),
        (
            "fixed on a routed connector",
            two_shapes(["", ""], &format!("{}{}", between(RIGHT_ANGLE, &[]), on_e("exitX=0.3;exitY=0.4;exitDx=0;exitDy=0;"))),
        ),
        ("floating on a connector", two_shapes(["", ""], &format!("{}{}", between(RIGHT_ANGLE, &[]), on_e(RIGHT_ANGLE)))),
        ("in a group", file(&in_a_group)),
        ("fixed on a turned shape", two_shapes(turned, &between("edgeStyle=orthogonalEdgeStyle;exitX=0.25;exitY=1;exitDx=0;exitDy=0;", &below))),
        ("floating on turned shapes", two_shapes(turned, &between(RIGHT_ANGLE, &[]))),
        ("curved", two_shapes(["", ""], &between("edgeStyle=orthogonalEdgeStyle;curved=1;", &[]))),
        ("curved, through points", two_shapes(["", ""], &between("curved=1;", &points))),
    ]
}

/// The file with a straight connector from `p` to `q` whose own text `own` is at `x`, `y` and the offset (4, -7).
fn labelled(keys: &str) -> String {
    let offset = "<mxPoint x=\"4\" y=\"-7\" as=\"offset\"/>";
    two_shapes(["", ""], &edge("e", "1", keys, "source=\"p\" target=\"q\"", ("own", "x=\"0.2\" y=\"-3\""), offset))
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading them

/// Every cell of the shape and of what is in it, each with its place, its formula, its value and its unit.
fn cells_into(shape: &Shape, at: &str, out: &mut Vec<(String, String)>) {
    let at = format!("{at}/{}", shape.id);
    let told = |cell: &Cell| {
        let value = cell.value.as_ref().map(|value| value.text().to_owned());
        format!("{:?} {value:?} {:?}", cell.formula.text(), cell.unit)
    };
    out.extend(shape.sheet.cells.iter().map(|(name, cell)| (format!("{at} {}", name.as_str()), told(cell))));
    for section in &shape.sheet.sections {
        for (n, row) in section.rows.iter().enumerate() {
            let row_at = format!("{at} {}{:?} row {n} {:?}", section.name.as_str(), section.ix, row.name);
            out.extend(row.cells.iter().map(|(name, cell)| (format!("{row_at} {}", name.as_str()), told(cell))));
        }
    }
    for child in shape.children.iter() {
        cells_into(child, &at, out);
    }
}

/// Every cell of the drawing's shapes, and every glued end.
fn cells_of(doc: &Document) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for page in doc.pages.iter() {
        for shape in page.shapes.iter() {
            cells_into(shape, &page.name, &mut out);
        }
        out.extend(
            page.connects
                .iter()
                .map(|c| (format!("{} glue of {} {:?}", page.name, c.from_sheet, c.from_cell), format!("{} {:?}", c.to_sheet, c.to_cell))),
        );
    }
    out.sort();
    out
}

/// The cells of one drawing that the other does not have as they are.
fn not_in(cells: &[(String, String)], other: &[(String, String)]) -> Vec<(String, String)> {
    cells.iter().filter(|cell| other.binary_search(cell).is_err()).cloned().collect()
}

/// The `mxGeometry` element of each connector and of each label cell of one, in the order of the file.
fn lines_of(xml: &str) -> Vec<&str> {
    xml.split("<mxCell ")
        .filter(|cell| cell.contains(" edge=\"1\"") || cell.contains("edgeLabel;"))
        .filter_map(|cell| {
            let from = cell.find("<mxGeometry")?;
            let to = cell.find("</mxCell>")?;
            cell.get(from..to)
        })
        .collect()
}

/// Whether two places of the page are within a tenth of a px of each other.
fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 0.001 && (a.1 - b.1).abs() < 0.001
}

/// The points of `route` less each one that is where the one before it is: a leg that is not level by a file's rounding has two in one place.
fn corners(mut route: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    route.dedup_by(|b, a| near(*a, *b));
    route
}

/// The place of the text of the connector on the page.
fn text_at(doc: &Document) -> (f64, f64) {
    let page = doc.pages.get(0).unwrap().id;
    diacraft_engine::draw::text_block_place(doc, page, connector(doc).id).expect("the block").pin
}

/// The file that DiaCraft makes of `foreign`, opened as a person opens it.
fn own_file(foreign: &str) -> (Session, Dir, String) {
    let (xml, _) = save(&reopen(foreign));
    let dir = Dir::new();
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({ "path": dir.write("own.drawio", xml.as_bytes()) }));
    (session, dir, xml)
}

/// Saves, opens, saves and opens the drawing of `foreign`: the last two have the same cells, the connectors and labels of the first two files the same numbers, and the third file the bytes
/// of the second.
#[track_caller]
fn holds_its_numbers(what: &str, foreign: &str) {
    let (first, _) = save(&reopen(foreign));
    let opened = reopen(&first);
    let (second, _) = save(&opened);
    assert_eq!(lines_of(&second), lines_of(&first), "{what}: the numbers of the first save");
    let again = reopen(&second);
    let (was, is) = (cells_of(&opened), cells_of(&again));
    assert_eq!((not_in(&was, &is), not_in(&is, &was)), (vec![], vec![]), "{what}: the cells of an open and of the open after a save");
    assert_eq!(texts(&again), texts(&opened), "{what}");
    let (third, _) = save(&again);
    assert_eq!(third, second, "{what}: the bytes of the third save");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the tests

#[test]
fn a_flowchart_and_a_sequence_keep_their_cells_and_numbers_when_they_are_saved_again() {
    holds_its_numbers("a flowchart", &file(FLOWCHART));
    holds_its_numbers("a sequence", &file(SEQUENCE));
}

#[test]
fn a_connector_with_ends_of_each_kind_keeps_its_cells_and_numbers_when_it_is_saved_again() {
    for (what, foreign) in ends() {
        holds_its_numbers(what, &foreign);
    }
}

#[test]
fn a_route_from_a_share_of_a_shape_gains_no_waypoint_at_any_save() {
    let (_, foreign) = ends().swap_remove(0);
    let mut xml = foreign;
    for round in 1..=3 {
        (xml, _) = save(&reopen(&xml));
        assert_eq!(lines_of(&xml).concat().matches("<mxPoint x=\"132.33\" y=\"260\"/>").count(), 1, "save {round}: {xml}");
        assert_eq!(lines_of(&xml).concat().matches("<mxPoint ").count(), 5, "save {round}, the two ends and the three waypoints: {xml}");
    }
}

#[test]
fn a_label_that_nobody_moved_is_saved_at_the_place_its_file_gave_it() {
    for keys in ["", RIGHT_ANGLE, "rounded=1;", "curved=1;edgeStyle=orthogonalEdgeStyle;"] {
        let mut xml = labelled(keys);
        for round in 1..=3 {
            (xml, _) = save(&reopen(&xml));
            let geometry = lines_of(&xml).concat();
            assert_eq!((attr(&geometry, "x").as_deref(), attr(&geometry, "y").as_deref()), (Some("0.2"), Some("-3")), "{keys} {round}: {geometry}");
            assert!(geometry.contains("<mxPoint x=\"4\" y=\"-7\" as=\"offset\"/>"), "{keys} {round}: {geometry}");
        }
    }
}

#[test]
fn a_label_moved_by_hand_keeps_its_new_place_through_two_saves() {
    let (mut session, dir, before) = own_file(&labelled(""));
    let id = connector(doc_of(&session)).id;
    let was = text_at(doc_of(&session));
    run(&mut session, "text.block_move", json!({ "id": id, "dx": 0.37, "dy": 0.21 }));
    let put = text_at(doc_of(&session));
    assert!((put.0 - was.0 - 0.37).abs() < 1e-6 && (put.1 - was.1 - 0.21).abs() < 1e-6, "{was:?} {put:?}");
    run(&mut session, "file.save_as", json!({ "path": dir.path("moved.drawio") }));
    let moved = String::from_utf8(dir.read("moved.drawio")).unwrap();
    assert_ne!(lines_of(&moved), lines_of(&before), "the label is somewhere else");
    let again = reopen(&moved);
    let back = text_at(&again);
    // The way along the route is a whole px and the rest is in hundredths of one.
    assert!((back.0 - put.0).abs() < 0.011 && (back.1 - put.1).abs() < 0.011, "{put:?} {back:?}");
    holds_its_numbers("the moved label", &moved);
}

#[test]
fn a_label_that_a_cell_moves_is_saved_where_it_stands() {
    let (mut session, dir, _) = own_file(&labelled(""));
    let id = connector(doc_of(&session)).id;
    let was = text_at(doc_of(&session));
    run(&mut session, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "TxtPinX", "formula": "1 in" }));
    let put = text_at(doc_of(&session));
    assert!((put.0 - was.0).hypot(put.1 - was.1) > 0.1, "{was:?} {put:?}");
    run(&mut session, "file.save_as", json!({ "path": dir.path("moved.drawio") }));
    let back = text_at(&reopen(&String::from_utf8(dir.read("moved.drawio")).unwrap()));
    assert!((back.0 - put.0).abs() < 0.011 && (back.1 - put.1).abs() < 0.011, "{put:?} {back:?}");
}

#[test]
fn a_connector_that_an_edit_moves_is_saved_where_it_is_and_an_undo_brings_its_numbers_back() {
    let (mut session, dir, _) = own_file(&ends().swap_remove(0).1);
    let saved = |session: &mut Session, name: &str| {
        run(session, "file.save_as", json!({ "path": dir.path(name) }));
        String::from_utf8(dir.read(name)).unwrap()
    };
    let before = saved(&mut session, "before.drawio");
    let target = all_shapes(doc_of(&session)).iter().filter(|shape| !shape.sheet.cells.contains_key("BeginX")).map(|shape| shape.id).max().unwrap();
    run(&mut session, "shape.move", json!({ "ids": [target], "dx": 0.5, "dy": 0.25 }));
    let route = corners(route_of(&connector(doc_of(&session))));
    let moved = saved(&mut session, "moved.drawio");
    assert_ne!(lines_of(&moved), lines_of(&before), "the route follows the shape");
    let back = corners(route_of(&connector(&reopen(&moved))));
    assert!(route.len() == back.len() && route.iter().zip(&back).all(|(a, b)| near(*a, *b)), "{route:?} {back:?}");
    run(&mut session, "edit.undo", json!({}));
    assert_eq!(lines_of(&saved(&mut session, "undone.drawio")), lines_of(&before));
}

#[test]
fn a_connector_in_a_group_that_moves_keeps_its_numbers_in_it() {
    let (_, foreign) = ends().into_iter().find(|(what, _)| *what == "in a group").unwrap();
    let (mut session, dir, before) = own_file(&foreign);
    let group = doc_of(&session).pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut session, "shape.move", json!({ "ids": [group], "dx": 0.333, "dy": 0.123 }));
    run(&mut session, "file.save_as", json!({ "path": dir.path("moved.drawio") }));
    let moved = String::from_utf8(dir.read("moved.drawio")).unwrap();
    assert_eq!(lines_of(&moved), lines_of(&before), "its places are measured from the group");
}

#[test]
fn a_label_with_no_background_has_none_after_a_route_and_after_two_saves() {
    let text = |keys: &str| two_shapes(["", ""], &edge("e", "1", keys, "source=\"p\" target=\"q\"", ("own", ""), ""));
    let ground = |doc: &Document| connector(doc).sheet.cell("TextBkgnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    for (keys, cell, written) in [
        (format!("{RIGHT_ANGLE}labelBackgroundColor=none;"), "0", "labelBackgroundColor=none;"),
        (RIGHT_ANGLE.to_owned(), "#FFFFFF", "labelBackgroundColor=#FFFFFF;"),
        (format!("{RIGHT_ANGLE}labelBackgroundColor=#FFFF00;"), "#FFFF00", "labelBackgroundColor=#FFFF00;"),
    ] {
        let mut xml = text(&keys);
        for round in 1..=3 {
            let opened = reopen(&xml);
            assert_eq!(ground(&opened).as_deref(), Some(cell), "{keys} open {round}");
            (xml, _) = save(&opened);
            assert!(xml.split("<mxCell ").any(|cell| cell.contains(" edge=\"1\"") && cell.contains(written)), "{keys} save {round}: {xml}");
        }
        // A route made again gives the label its place and no ground.
        let (mut session, _dir, _) = own_file(&text(&keys));
        run(&mut session, "shape.move", json!({ "ids": [2], "dx": 1.0, "dy": 0.5 }));
        assert_eq!(ground(doc_of(&session)).as_deref(), Some(cell), "{keys} after a move");
    }
}

#[test]
fn a_curve_that_follows_its_shapes_in_draw_io_follows_them_after_the_second_save_too() {
    let (first, _) = save(&reopen(&two_shapes(["", ""], &between("edgeStyle=orthogonalEdgeStyle;curved=1;rounded=0;", &[]))));
    let (second, _) = save(&reopen(&first));
    for xml in [&first, &second] {
        assert!(xml.contains("edgeStyle=orthogonalEdgeStyle;curved=1;") && !xml.contains("exitX="), "{xml}");
    }
}

#[test]
fn only_a_file_that_diacraft_wrote_gives_its_connectors_their_numbers() {
    let (_, foreign) = ends().swap_remove(0);
    assert!(reopen(&foreign).file_lines.is_empty(), "a file of another program");
    let (own, _) = save(&reopen(&foreign));
    assert!(!reopen(&own).file_lines.is_empty());
    // Another program gives its own host to a file it saves, and what it does to the route is its own.
    assert!(reopen(&own.replace("host=\"DiaCraft\"", OTHER_HOST)).file_lines.is_empty());
    // A style that no save of DiaCraft writes is read by another rule than the one it would be written with.
    assert!(reopen(&own.replace("edgeStyle=orthogonalEdgeStyle;", "edgeStyle=elbowEdgeStyle;")).file_lines.is_empty());
}
