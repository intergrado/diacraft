//! A wide arrow in the other formats: a VSDX file, DiaCraft's own and an OpenDocument drawing hold the figure, and a picture draws it.

use serde_json::json;

use diacraft_engine::Session;

use super::{ARROW, assert_follows, between, outline, shape_of};
use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::io::formats::drawiofile::drawio_edge_glue::{connects_of, doc, edge, near, number, opened, vtx};
use crate::io::formats::odgfile::odg_connector_glue::shifted;
use crate::run;
use crate::support::odg_build::content_of;

/// The first start tag of an element called `name` in `content`.
fn tag<'c>(content: &'c str, name: &str) -> &'c str {
    let at = content.find(&format!("<{name} ")).unwrap_or_else(|| panic!("no {name}: {content}"));
    &content[at..at + content[at..].find('>').expect("its end")]
}

/// The drawing of the file `name` in a session of its own.
fn open_again(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

#[test]
fn a_vsdx_file_and_diacrafts_own_hold_the_arrow_and_it_goes_on_following_its_shapes() {
    for kind in ["vsdx", "diacraft", "odg"] {
        let (mut s, dir) = opened(&between(ARROW));
        let want = outline(doc(&s), 3);
        let path = dir.path(&format!("arrow.{kind}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let got = outline(doc(&back), 3);
        assert_eq!(got.len(), want.len(), "{kind}");
        for (got, want) in got.iter().zip(&want) {
            near(*got, *want, 0.01, kind);
        }
        assert_eq!(connects_of(doc(&back), 3).len(), 2, "{kind}: glued at both ends");
        run(&mut back, "shape.move", json!({"ids": [2], "dx": 0.0, "dy": -3.0}));
        assert_follows(doc(&back), 3, 20.0, kind);
    }
}

#[test]
fn a_picture_of_the_arrow_has_its_filled_outline_and_no_line_along_the_route() {
    let (mut s, dir) = opened(&between(ARROW));
    let path = dir.path("arrow.svg");
    run(&mut s, "file.export", json!({ "path": path }));
    let svg = std::fs::read_to_string(&path).expect("the picture");
    assert_eq!(svg.to_lowercase().matches("#ffcc00").count(), 1, "one figure of the arrow's colour: {svg}");
}

#[test]
fn an_opendocument_drawing_draws_the_arrow_as_a_filled_path_and_a_link_as_two_lines() {
    let (mut s, dir) = opened(&between(ARROW));
    run(&mut s, "file.save_as", json!({ "path": dir.path("arrow.odg") }));
    let content = content_of(&dir.read("arrow.odg"));
    let path = tag(&content, "draw:path");
    let data = path.split("svg:d=\"").nth(1).and_then(|rest| rest.split('"').next()).expect("its data");
    assert!(data.starts_with('M') && data.ends_with('Z') && data.matches('L').count() == 10, "one closed figure: {data}");
    assert!(!content.contains("<draw:connector"), "and no line beside it: {content}");
    let (mut s, dir) = opened(&between("shape=link;width=10;"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("link.odg") }));
    let content = content_of(&dir.read("link.odg"));
    let path = tag(&content, "draw:path");
    let data = path.split("svg:d=\"").nth(1).and_then(|rest| rest.split('"').next()).expect("its data");
    assert!(data.matches('M').count() == 2 && !data.contains('Z'), "two open lines: {data}");
    let back = open_again(&dir.path("link.odg"));
    assert_eq!(outline(doc(&back), 3).len(), 4);
    assert_eq!(connects_of(doc(&back), 3).len(), 2, "glued at both ends");
}

#[test]
fn an_arrow_changed_in_an_opened_odg_is_saved_into_it_again() {
    let (mut s, dir) = opened(&between(ARROW));
    let path = dir.path("arrow.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut s = open_again(&path);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.0, "dy": -3.0}));
    run(&mut s, "shape.size", json!({"ids": [3], "height": 0.3}));
    run(&mut s, "file.save", json!({}));
    let mut back = open_again(&path);
    assert_follows(doc(&back), 3, 30.0, "after a second save");
    assert_eq!(connects_of(doc(&back), 3).len(), 2, "glued at both ends");
    // An end that is let go, and the glue taken out of the file with it.
    run(&mut back, "connector.reconnect", json!({"id": 3, "end": "end", "target": {"x": 6.5, "y": 3.0}}));
    run(&mut back, "file.save", json!({}));
    let last = open_again(&path);
    assert_follows(doc(&last), 3, 30.0, "with one end free");
    assert_eq!(connects_of(doc(&last), 3).len(), 1);
}

#[test]
fn an_arrow_in_a_group_that_another_program_moved_is_a_connector_where_the_group_is() {
    let ends = "<mxPoint x=\"100\" y=\"300\" as=\"sourcePoint\"/><mxPoint x=\"400\" y=\"300\" as=\"targetPoint\"/>";
    let cells = format!("{}{}", vtx("a", 100.0, 100.0), edge("e", "shape=flexArrow;rounded=0;endArrow=classic;width=20;", "", "", ends));
    let (mut s, dir) = opened(&cells);
    run(&mut s, "shape.group", json!({"ids": [1, 2]}));
    let path = dir.path("group.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read("group.odg");
    let mut content = content_of(&bytes);
    for name in ["draw:path", "draw:custom-shape"] {
        let start = tag(&content, name).to_owned();
        content = content.replacen(&start, &shifted(&start, &["svg:x"], 1.0), 1);
    }
    let was = open_again(&path);
    let moved = open_again(&dir.write("moved.odg", &with_content(&bytes, &content)));
    let arrow = shape_of(doc(&moved), 2);
    assert!(arrow.sheet.cell("BeginX").is_some(), "a connector still, and not the path alone");
    for name in ["BeginX", "EndX"] {
        assert!((number(doc(&moved), 2, name) - number(doc(&was), 2, name)).abs() < 1e-3, "{name} in the group, which moved as a whole");
    }
    assert!((number(doc(&moved), 2, "Width") - 3.0).abs() < 1e-3);
}
