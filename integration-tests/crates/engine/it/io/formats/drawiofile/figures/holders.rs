//! A shape draw.io draws itself in front of its members and on a connector, saved.

use diacraft_doc::Document;
use serde_json::json;

use super::round_trip::own_geometry;
use crate::io::formats::drawiofile::drawio_library::{file_of, named, opened, saved, text, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, key_of, reopen, style_of};
use crate::run;

const FOLDER: &str = "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1;html=1;whiteSpace=wrap;";

/// The three cells of V118, the front cell with the keys `front`.
fn fronted(front: &str) -> Vec<u8> {
    file_of(&format!(
        concat!(
            "<mxCell id=\"g\" value=\"\" style=\"group;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"200\" height=\"100\" as=\"geometry\"/></mxCell>",
            "<mxCell id=\"k\" value=\"\" style=\"fillColor=#ffffff;\" vertex=\"1\" parent=\"g\"><mxGeometry width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>",
            "<mxCell id=\"g_front\" value=\"Pack\" style=\"{}\" vertex=\"1\" connectable=\"0\" parent=\"g\"><mxGeometry width=\"200\" height=\"100\" as=\"geometry\"/></mxCell>"
        ),
        front
    ))
}

/// The front cell holds the folder's name, its keys and its label's own margins, and the group's cell is a plain group.
#[track_caller]
fn on_the_front(xml: &str, group: &str, direction: Option<&str>, what: &str) {
    let front = format!("{group}_front");
    for (key, value) in [("shape", "folder"), ("tabWidth", "70"), ("tabHeight", "30"), ("tabPosition", "left"), ("boundedLbl", "1")] {
        assert_eq!(key_of(xml, &front, key).as_deref(), Some(value), "{what}: {}", style_of(xml, &front));
    }
    assert_eq!(key_of(xml, &front, "direction").as_deref(), direction, "{what}: {}", style_of(xml, &front));
    for side in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
        assert_eq!(key_of(xml, &front, side).as_deref(), Some("2"), "{what}: {side}: {}", style_of(xml, &front));
    }
    let own = style_of(xml, group);
    assert!(own.starts_with("group;") && !own.contains("shape=") && !own.contains("tabWidth") && !own.contains("direction"), "{what}: {own}");
}

#[test]
fn v118_a_figure_in_front_of_its_members_goes_back_on_the_front_cell() {
    for (more, direction) in [("", None), ("direction=west;", Some("west"))] {
        let first = reopen(&String::from_utf8(fronted(&format!("{FOLDER}{more}"))).unwrap());
        let mut doc: Document = first.clone();
        for round in 1..=3 {
            let what = format!("{more} round {round}");
            let group = named(&doc)[0].clone();
            assert_eq!((group.children.len(), text(&group).as_str()), (1, "Pack"), "{what}");
            assert_eq!(user(&group, "drawio_direction").as_deref(), direction, "{what}");
            let xml = saved(&doc);
            on_the_front(&xml, &format!("s{}", group.id), direction, &what);
            doc = reopen(&xml);
            assert_eq!(own_geometry(&named(&doc)[0]), own_geometry(&named(&first)[0]), "{what}: the same outline");
        }
    }
}

#[test]
fn v118_a_group_drawn_behind_its_members_has_the_name_on_its_own_cell() {
    let (mut s, _dir, _) = opened("pack.drawio", &fronted(FOLDER));
    let doc = s.document().unwrap();
    let (id, page) = (named(doc)[0].id, doc.first_foreground_page().unwrap().id);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "DisplayMode", "formula": "1"}));
    let xml = saved(s.document().unwrap());
    assert!(!xml.contains("_front"), "two cells: {xml}");
    let own = format!("s{id}");
    assert_eq!(key_of(&xml, &own, "shape").as_deref(), Some("folder"), "{}", style_of(&xml, &own));
    assert_eq!(key_of(&xml, &own, "tabWidth").as_deref(), Some("70"));
}

/// A message to a lifeline whose outline goes to a front cell is fixed: the lifeline's own cell is a plain group there.
#[test]
fn a_message_on_a_lifeline_with_a_front_cell_is_fixed_at_its_place() {
    let cells = concat!(
        "<mxCell id=\"g\" value=\"\" style=\"shape=umlLifeline;perimeter=lifelinePerimeter;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"200\" width=\"100\" height=\"300\" as=\"geometry\"/></mxCell>",
        "<mxCell id=\"k\" value=\"\" style=\"fillColor=#ffffff;\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"45\" y=\"100\" width=\"10\" height=\"60\" as=\"geometry\"/></mxCell>",
        "<mxCell id=\"e\" value=\"\" style=\"\" edge=\"1\" parent=\"1\" source=\"g\"><mxGeometry relative=\"1\" as=\"geometry\"><Array as=\"points\"><mxPoint x=\"300\" y=\"450\"/></Array><mxPoint x=\"400\" y=\"450\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    );
    let (mut s, _dir, _) = opened("lifeline.drawio", &file_of(cells));
    let doc = s.document().unwrap();
    let (id, page) = (named(doc)[0].id, doc.first_foreground_page().unwrap().id);
    let connector =
        |doc: &Document| format!("s{}", doc.first_foreground_page().unwrap().shapes.iter().find(|s| s.sheet.cell("BeginX").is_some()).unwrap().id);
    let xml = saved(doc);
    assert_eq!(key_of(&xml, &connector(doc), "exitX"), None, "behind its member it floats: {}", style_of(&xml, &connector(doc)));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "DisplayMode", "formula": "2"}));
    let doc = s.document().unwrap();
    let xml = saved(doc);
    assert!(xml.contains("_front"), "{xml}");
    assert_eq!(key_of(&xml, &connector(doc), "exitX").as_deref(), Some("0.5"), "{}", style_of(&xml, &connector(doc)));
}

/// The connector of V119 with its figure of `style`.
fn on_connector(style: &str) -> Vec<u8> {
    file_of(&format!(
        concat!(
            "<mxCell id=\"e\" value=\"\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/>",
            "<mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>",
            "<mxCell id=\"f\" value=\"!\" style=\"{}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry width=\"60\" height=\"30\" relative=\"1\" as=\"geometry\">",
            "<mxPoint x=\"-30\" y=\"-15\" as=\"offset\"/></mxGeometry></mxCell>"
        ),
        style
    ))
}

#[test]
fn v119_a_figure_on_a_connector_goes_back_on_it_by_its_name() {
    let style = "shape=callout;perimeter=calloutPerimeter;size=10;fillColor=#ffff00;html=1;whiteSpace=wrap;";
    let mut doc = reopen(&String::from_utf8(on_connector(style)).unwrap());
    for round in 1..=3 {
        let xml = saved(&doc);
        let id = format!("s{}", named(&doc)[0].id);
        let element = cell(&xml, &id);
        assert!(element.contains("parent=\"s1\"") && element.contains("relative=\"1\""), "round {round}: a child of the connector: {element}");
        assert!(element.contains("width=\"60\"") && element.contains("height=\"30\""), "round {round}: {element}");
        for (key, value) in [("shape", "callout"), ("size", "10"), ("perimeter", "calloutPerimeter"), ("spacingBottom", "2")] {
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "round {round}: {}", style_of(&xml, &id));
        }
        assert!(!style_of(&xml, &id).contains("edgeLabel") && !style_of(&xml, &id).contains("stencil("), "round {round}: {}", style_of(&xml, &id));
        doc = reopen(&xml);
    }
    // The actor stays a stand-in there, and goes back by its name.
    let doc = reopen(&String::from_utf8(on_connector("shape=umlActor;html=1;")).unwrap());
    let xml = saved(&doc);
    assert_eq!(key_of(&xml, &format!("s{}", named(&doc)[0].id), "shape").as_deref(), Some("umlActor"));
}
