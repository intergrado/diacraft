//! A curve with one arrowhead, drawn here and saved into a drawing file: the file says the marker at the end another program draws there, and the drawing opens again with it on the same end of the
//! curve.

use diacraft_doc::Document;
use serde_json::json;

use crate::draw::pen::draw_tools::{near_p, num0, on_page};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::content_of;
use crate::{blank_session, run};

/// The first and the last point of the outline of the one shape of the page, and the arrows of its begin and its end.
fn ends(d: &Document) -> ((f64, f64), (f64, f64), f64, f64) {
    let id = d.pages.get(0).unwrap().shapes.iter().next().expect("a shape").id;
    let path = on_page(d, id);
    (path[0], *path.last().expect("points"), num0(d, id, "BeginArrow"), num0(d, id, "EndArrow"))
}

/// An arc from (5, 2) to (8, 4) with the arrowhead `arrow` on `cell`, saved as a drawing file and opened again.
fn trip(cell: &str) {
    let mut s = blank_session();
    let arc = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[5.0, 2.0], [8.0, 4.0]]})));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": arc, "cell": cell, "formula": "4"}));
    let drawn = ends(doc(&s));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("arc.odg") }));
    let content = content_of(&dir.read("arc.odg"));
    // A path runs as its points run, so the marker of the end that has one is the file's marker of that end.
    let (marker, other) = if cell == "BeginArrow" { ("draw:marker-start=", "draw:marker-end=") } else { ("draw:marker-end=", "draw:marker-start=") };
    assert!(content.contains("<draw:path"), "{content}");
    assert!(content.contains(marker) && !content.contains(other), "{content}");
    let back = opened(&dir.path("arc.odg"));
    let again = ends(doc(&back));
    assert!(near_p(again.0, drawn.0) && near_p(again.1, drawn.1), "{again:?} is not {drawn:?}");
    assert_eq!((again.2, again.3), (drawn.2, drawn.3));
}

#[test]
fn an_arc_keeps_the_arrowhead_of_its_beginning_through_a_drawing_file() {
    trip("BeginArrow");
}

#[test]
fn an_arc_keeps_the_arrowhead_of_its_end_through_a_drawing_file() {
    trip("EndArrow");
}
