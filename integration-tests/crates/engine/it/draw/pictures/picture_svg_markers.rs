//! An SVG with arrowheads (`marker`) in every way in that draws one: a paste, and a picture inside a `.drawio`, a `.vsdx` or an `.odg`.

use diacraft_engine::external::{self, Content, Kind, Read};
use serde_json::{Value, json};

use crate::draw::pictures::picture_svg_webp::{drawing, odg_entries, opened, picture_cell, picture_file, vsdx_parts};
use crate::io::disk::vsdx_master_pictures::{RED, drawn, shows};
use crate::run;
use crate::support::native_common::Dir;

/// A black line with a red head: the red is the mark's alone.
const ARROW: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\">\
<marker id=\"m\" markerWidth=\"10\" markerHeight=\"8\" refX=\"9\" refY=\"4\" orient=\"auto\"><path d=\"M0 0L10 4L0 8Z\" fill=\"#c81e1e\"/></marker>\
<path d=\"M10 50H190\" fill=\"none\" stroke=\"black\" stroke-width=\"4\" marker-end=\"url(#m)\"/></svg>";

/// The stand-ins of the saved file named `suffix` show the red of the head.
fn stand_in_shows_red(parts: &std::collections::BTreeMap<String, Vec<u8>>, what: &str) {
    let pngs: Vec<&Vec<u8>> = parts.iter().filter(|(name, _)| name.ends_with(".png")).map(|(_, bytes)| bytes).collect();
    assert!(pngs.iter().any(|png| shows(png, RED)), "{what}: a stand-in shows the head, of {} PNG parts", pngs.len());
}

fn saved(s: &mut diacraft_engine::Session, dir: &Dir, name: &str) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path(name) }))
}

#[test]
fn an_svg_with_arrowheads_is_pasted_as_shapes() {
    let Ok(Read::Content(read)) = external::read(Kind::Svg, ARROW) else { panic!("{:?}", external::read(Kind::Svg, ARROW)) };
    assert!(matches!(&read.content, Content::Shapes(fragment) if !fragment.is_empty()), "{:?}", read.content);
}

#[test]
fn a_drawio_picture_with_arrowheads_is_shown_and_saved_with_a_stand_in_that_shows_them() {
    let (mut s, dir) = drawing(&picture_cell("v", 100.0, "svg+xml", ARROW));
    assert!(shows(&drawn(&mut s, &dir, "page.png"), RED), "the head is drawn");
    let odg = saved(&mut s, &dir, "art.odg");
    assert_eq!(odg["warnings"], json!([]), "{odg}");
    stand_in_shows_red(&odg_entries(&dir.read("art.odg")), "the .odg");
    assert!(shows(&drawn(&mut opened(&dir, "art.odg"), &dir, "odg.png"), RED), "the .odg opens with its head");
    let vsdx = saved(&mut s, &dir, "art.vsdx");
    assert!(vsdx["checked"]["classes"].as_array().is_some_and(Vec::is_empty), "{vsdx}");
    stand_in_shows_red(&vsdx_parts(&dir.read("art.vsdx")), "the .vsdx");
}

#[test]
fn a_vsdx_picture_with_arrowheads_is_shown() {
    let dir = Dir::new();
    let path = dir.write("art.vsdx", &picture_file(ARROW));
    let mut s = diacraft_engine::Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    assert!(shows(&drawn(&mut s, &dir, "page.png"), RED), "the head is drawn");
}
