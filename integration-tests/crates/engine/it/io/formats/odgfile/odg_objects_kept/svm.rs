//! What the commands make of a StarView metafile that stands for an object or a picture of an `.odg`: opening is no
//! edit and an `.odg` keeps its bytes, a `.vsdx` shows it by an EMF, a `.drawio` and an `.excalidraw` hold a PNG of it, and Convert to Group
//! makes shapes of it.

use diacraft_engine::Session;
use diacraft_testkit_base::tsv;
use serde_json::{Value, json};

use super::*;
use crate::support::odg_build::part_bytes;

const VECTORS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/metafile/it/svm/vectors.tsv"));

/// The bytes of V1: a rectangle and a few actions, drawn whole.
fn picture() -> Vec<u8> {
    let row = tsv::rows(VECTORS).into_iter().find(|row| row.get("name") == "V1").expect("the vector V1");
    let hex = row.get("bytes");
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

/// The object `O`, whose replacement is `picture`, as LibreOffice writes a chart or a formula.
fn chart(picture: Vec<u8>) -> Vec<u8> {
    package_of(&object_frame("O", &embedded()), &object_parts(picture, "application/x-openoffice-gdimetafile"))
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> (Value, Vec<u8>) {
    let said = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (said, dir.read(name))
}

/// The bytes of the parts of a VSDX file whose names end with `end`.
fn parts_ending(bytes: &[u8], end: &str) -> Vec<Vec<u8>> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.parts().filter(|name| name.ends_with(end)).map(|name| package.part(name).unwrap().to_vec()).collect()
}

#[test]
fn a_starview_picture_is_no_edit_and_an_odg_keeps_its_bytes() {
    let (dir, picture) = (Dir::new(), picture());
    let mut s = open_bytes_in(&dir, "a.odg", &chart(picture.clone()));
    assert_eq!(save(&mut s)["edited"], false, "opening is no edit");
    shift(&mut s, "O", 1.0, 0.0);
    save(&mut s);
    assert_eq!(part_bytes(&dir.read("a.odg"), "ObjectReplacements/Object 1"), Some(picture));
}

#[test]
fn a_vsdx_shows_a_starview_picture_by_an_emf_and_takes_it_back() {
    let (dir, picture) = (Dir::new(), picture());
    let mut s = open_bytes_in(&dir, "a.odg", &chart(picture.clone()));
    let (said, vsdx) = save_as(&mut s, &dir, "b.vsdx");
    let said = said.to_string();
    assert!(said.contains("1 embedded object is a picture in this file"), "{said}");
    let emfs = parts_ending(&vsdx, ".emf");
    assert_eq!(emfs.len(), 1, "one EMF stands for the picture");
    assert_eq!(emfs[0].get(40..44), Some(b" EMF".as_slice()));
    let page = parts_ending(&vsdx, "/pages/page1.xml");
    assert!(String::from_utf8_lossy(&page[0]).contains("EnhMetaFile"), "the shape says it shows a metafile");
    // The file read again gives the picture back, byte for byte.
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("b.vsdx") }));
    let (_, back) = save_as(&mut again, &dir, "c.odg");
    assert!(part_names_holding(&back, &picture), "the .odg holds the picture's own bytes");
}

/// Whether some entry of the `.odg` holds `bytes`.
fn part_names_holding(odg: &[u8], bytes: &[u8]) -> bool {
    crate::support::odg_build::part_names(odg).iter().any(|name| part_bytes(odg, name).as_deref() == Some(bytes))
}

#[test]
fn a_drawio_and_an_excalidraw_file_hold_a_png_of_a_starview_picture() {
    let dir = Dir::new();
    let shapes = picture_frame("P", "Pictures/p.svm", 2.0);
    let odg = package_of(&shapes, &[("Pictures/p.svm", picture(), "image/x-vclgraphic")]);
    let mut s = open_bytes_in(&dir, "a.odg", &odg);
    let (_, drawio) = save_as(&mut s, &dir, "b.drawio");
    assert!(String::from_utf8_lossy(&drawio).contains("data:image/png"), "a PNG in the .drawio");
    let (_, excalidraw) = save_as(&mut s, &dir, "c.excalidraw");
    assert!(String::from_utf8_lossy(&excalidraw).contains("data:image/png"), "a PNG in the .excalidraw");
}

#[test]
fn convert_to_group_makes_shapes_of_a_starview_picture() {
    let dir = Dir::new();
    let odg = package_of(&picture_frame("P", "Pictures/p.svm", 2.0), &[("Pictures/p.svm", picture(), "image/x-vclgraphic")]);
    let mut s = open_bytes_in(&dir, "a.odg", &odg);
    let p = id_of(s.document().unwrap(), 0, "P");
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "shape.convert_to_group", json!({ "ids": [p], "page": page }));
    let members: usize = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.children.len()).sum();
    assert!(members > 0, "the picture became shapes");
}

#[test]
fn a_starview_picture_keeps_its_type_in_the_manifest_through_a_vsdx() {
    let dir = Dir::new();
    let picture = picture();
    let source = package_of(&picture_frame("P", "Pictures/p.svm", 2.0), &[("Pictures/p.svm", picture.clone(), "image/x-svm")]);
    let mut s = open_bytes_in(&dir, "a.odg", &source);
    let (_, vsdx) = save_as(&mut s, &dir, "b.vsdx");
    assert!(!vsdx.is_empty(), "the .vsdx was written");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("b.vsdx") }));
    let (_, back) = save_as(&mut again, &dir, "c.odg");
    let package = diacraft_odg::Package::read(&back, &diacraft_odg::Limits::default()).unwrap();
    let name = package.parts().find(|name| package.part(name) == Some(picture.as_slice())).expect("the .odg holds the picture's own bytes");
    let media = package.manifest().entry(name).and_then(|row| row.media_type.as_deref());
    assert_eq!(media, Some("image/x-svm"), "{name}: the manifest names the StarView picture");
}
