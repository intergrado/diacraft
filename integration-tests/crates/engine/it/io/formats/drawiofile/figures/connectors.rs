//! The ends of connectors on the shapes draw.io draws itself, through a save and a second open.

use diacraft_doc::Document;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, link, number, saved, shapes};
use crate::io::formats::drawiofile::drawio_save_shapes::reopen;

/// A connector that stops on the painted outline of a cloud, on the ellipse of an older one, on the body of a callout or on the stem of a lifeline stops there again after a save and a reopen: the save says
/// the perimeter beside the name.
#[test]
fn a_connector_stops_where_it_did_on_an_outline_draw_io_draws_itself_after_a_save() {
    for style in [
        "ellipse;shape=cloud;whiteSpace=wrap;html=1;perimeter=cloudPerimeter;",
        "ellipse;shape=cloud;whiteSpace=wrap;html=1;",
        "shape=callout;whiteSpace=wrap;html=1;perimeter=calloutPerimeter;",
        "shape=umlLifeline;whiteSpace=wrap;html=1;perimeter=lifelinePerimeter;size=20;",
    ] {
        let cells =
            [lab("a", style, "", 100.0, 100.0, 120.0, 80.0), lab("b", "", "", 300.0, 400.0, 80.0, 40.0), link("e", "html=1;", "a", "b")].concat();
        let begin = |doc: &Document| {
            let connector = shapes(doc).into_iter().find(|s| s.sheet.cells.get("BeginX").is_some()).expect("a connector");
            (number(&connector, "BeginX"), number(&connector, "BeginY"))
        };
        let first = reopen(&String::from_utf8(file_of(&cells)).unwrap());
        let again = reopen(&saved(&first));
        let (before, after) = (begin(&first), begin(&again));
        assert!((before.0 - after.0).abs() < 1e-3 && (before.1 - after.1).abs() < 1e-3, "{style}: {before:?}, then {after:?}");
    }
}
