//! VSDX packages written from models without pages: every such package has a pages part, as Save Stencil As writes one.

use std::collections::BTreeMap;
use std::path::Path;

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{CT_PAGES, PageSpec, VIS, VsdxBuilder, cell, shape};
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, open};
use crate::{blank_session, run};

const BUNDLED: [&str; 6] =
    ["crops-field-fibre", "crops-flowers", "crops-fruit", "crops-kitchen-garden", "crops-vegetables", "residential-electrical-clipart"];

fn bundled_bytes(id: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/stencils").join(format!("{id}.diacraft-stencil"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn parts_of(path: &str) -> BTreeMap<String, Vec<u8>> {
    let bytes = std::fs::read(path).unwrap();
    let pkg = Package::read(&bytes, &Limits::default()).unwrap();
    pkg.parts().map(|name| (name.to_owned(), pkg.part(name).unwrap().to_vec())).collect()
}

/// The pages part Save Stencil As writes for a stencil that has no pages: a copy of a bundled stencil opened for editing.
fn save_as_empty_pages(dir: &Dir) -> Vec<u8> {
    let input = dir.write("reference.diacraft-stencil", &bundled_bytes("crops-flowers"));
    let output = dir.path("reference.vssx");
    let mut s = blank_session();
    let id = open(&mut s, &input)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": &id}));
    run(&mut s, "stencil.save_as", json!({"stencil": &id, "path": &output}));
    let parts = parts_of(&output);
    parts
        .get("/visio/pages/pages.xml")
        .cloned()
        .unwrap_or_else(|| panic!("Save Stencil As wrote no pages part: {:?}", parts.keys().collect::<Vec<_>>()))
}

fn assert_pages_part(path: &str, id: &str, expected: &[u8]) {
    let bytes = std::fs::read(path).unwrap();
    let pkg = Package::read(&bytes, &Limits::default()).unwrap();
    let pages =
        pkg.part("/visio/pages/pages.xml").unwrap_or_else(|| panic!("{id}: no /visio/pages/pages.xml in {:?}", pkg.parts().collect::<Vec<_>>()));
    assert_eq!(pages, expected, "{id}: the pages part is the empty one Save Stencil As writes");
    let rels = pkg.rels("/visio/document.xml").unwrap();
    let rows: Vec<_> = rels.of_type(&format!("{VIS}pages")).collect();
    assert_eq!(rows.len(), 1, "{id}: one relationship from the document to the pages part");
    assert_eq!(rows[0].target.as_deref(), Some("/visio/pages/pages.xml"), "{id}");
    assert_eq!(pkg.content_type("/visio/pages/pages.xml"), Some(CT_PAGES), "{id}");
}

/// The masters of a listing, each with only whether it has a picture: a `.vssx` file holds a master's picture as an `.ico`, and these DiaCraft stencils hold a PNG.
fn masters_of(listing: &Value) -> Vec<Value> {
    let mut masters = listing["masters"].as_array().cloned().unwrap_or_default();
    assert!(!masters.is_empty(), "the listing has masters: {listing}");
    for master in &mut masters {
        let pictured = !master["icon"].is_null();
        master["icon"] = json!(pictured);
    }
    masters
}

#[test]
fn each_bundled_stencil_converts_to_vssx_with_a_pages_part() {
    let dir = Dir::new();
    let expected = save_as_empty_pages(&dir);
    for id in BUNDLED {
        let original = bundled_bytes(id);
        let input = dir.write(&format!("{id}.diacraft-stencil"), &original);
        let output = dir.path(&format!("{id}.vssx"));
        let mut s = blank_session();
        run(&mut s, "file.open", json!({"path": &input, "edit_template": true}));
        run(&mut s, "file.save_as", json!({"path": &output}));
        assert_pages_part(&output, id, &expected);
        assert_eq!(std::fs::read(&input).unwrap(), original, "{id}: the input file stays as it was");
        let mut before = blank_session();
        let mut after = blank_session();
        let asset = open(&mut before, &input);
        let converted = open(&mut after, &output);
        assert_eq!(masters_of(&converted), masters_of(&asset), "{id}: the file opens again with the same masters");
    }
}

#[test]
fn a_stencil_with_pages_and_a_drawing_keep_their_vssx_pages_as_before() {
    let dir = Dir::new();
    let drawing = VsdxBuilder::new().page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1")))).build();
    let stencil = VsdxBuilder::new().document_type(CT_STENCIL).page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1")))).build();
    for (name, bytes, extension) in [("drawing", drawing, "vsdx"), ("stencil", stencil, "vssx")] {
        let input = dir.write(&format!("{name}.{extension}"), &bytes);
        let output = dir.path(&format!("{name}.out.{extension}"));
        let mut s = blank_session();
        run(&mut s, "file.open", json!({"path": &input, "edit_template": true}));
        run(&mut s, "file.save_as", json!({"path": &output}));
        let written = std::fs::read(&output).unwrap();
        let pkg = Package::read(&written, &Limits::default()).unwrap();
        let pages = pkg.part("/visio/pages/pages.xml").unwrap_or_else(|| panic!("{name}: no pages part"));
        let root = diacraft_opc::xml::parse(pages).unwrap();
        let rows: Vec<_> = root.elements().collect();
        assert_eq!(rows.len(), 1, "{name}: the page row stays");
        assert_eq!(rows[0].attr("Name"), Some("A"), "{name}");
    }
}

/// The bytes of a zip hold the name of every entry as it is, so a part of a VSDX package shows.
fn holds_a_vsdx_part(bytes: &[u8]) -> bool {
    bytes.windows(6).any(|w| w == b"visio/")
}

/// Saves the file at `path` in its own type twice, each time from a new session, and checks that the second save writes the bytes of the first and no part of a
/// VSDX package.
fn assert_resaves_byte_for_byte(path: &str, params: serde_json::Value) {
    let save = || {
        let mut s = blank_session();
        run(&mut s, "file.open", params.clone());
        run(&mut s, "file.save", json!({}));
        std::fs::read(path).unwrap()
    };
    let first = save();
    assert!(!holds_a_vsdx_part(&first), "{path}: no part of a VSDX package");
    assert_eq!(save(), first, "{path}: the second save writes the same bytes");
}

#[test]
fn a_stencil_and_a_drawing_saved_in_their_own_types_get_no_vsdx_part_and_resave_byte_for_byte() {
    let dir = Dir::new();
    let stencil = dir.write("own.diacraft-stencil", &bundled_bytes("crops-flowers"));
    assert_resaves_byte_for_byte(&stencil, json!({"path": &stencil, "edit_template": true}));

    let drawing = dir.path("own.diacraft");
    run(&mut blank_session(), "file.save_as", json!({"path": &drawing}));
    assert_resaves_byte_for_byte(&drawing, json!({"path": &drawing}));
}
