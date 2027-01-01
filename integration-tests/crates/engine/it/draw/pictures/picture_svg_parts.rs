//! **An SVG or a WebP part of another program's VSDX file is shown**: on a page and on a master, declared by an `Override` or by the `Default` of its extension. A save into
//! the file leaves the part as it is; a save from the model writes the PNG with the original as DiaCraft's own data. Every file is built here.

use std::collections::BTreeMap;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, shape_with};
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use serde_json::{Value, json};

use crate::io::disk::vsdx_master_pictures::{drawn, shows};
use crate::support::native_common::Dir;
use crate::{check_session, run};

const RED: [u8; 3] = [255, 0, 0];
/// The fill of the placeholder of a picture that cannot be drawn.
const PLACEHOLDER: [u8; 3] = [232, 232, 232];
/// The page sheet of a US landscape page.
const PAGE: &str = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;

fn image() -> String {
    format!("{OD}image")
}

/// A shape 1 inch square at (`x`, 4) with `ID` `id`, without line or fill, whose attributes are `attrs` and whose picture is what `inner` names.
fn picture_shape(id: u32, x: f64, attrs: &str, inner: &str) -> String {
    let cells = format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="4"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="1" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/><Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="0"/>{inner}"#
    );
    shape_with(id, &format!(r#" Type="Foreign"{attrs}"#), &cells)
}

fn rel_data(rel: &str) -> String {
    format!(r#"<ForeignData ForeignType="Bitmap"><Rel r:id="{rel}"/></ForeignData>"#)
}

/// A drawing whose page shows the SVG `svg`, an instance of a master that shows it too, and a WebP. The page's part is declared by an `Override`, and the master's by the
/// `Default` of its extension.
fn drawing(svg: &[u8]) -> Vec<u8> {
    let parts = Pkg::new()
        .part(&format!("{DIR}/media/page.svg"), "image/svg+xml", svg)
        .default_type("vector", "image/svg+xml")
        .part_without_override(&format!("{DIR}/media/master.vector"), svg)
        .part(&format!("{DIR}/media/page.webp"), "image/webp", webp_2x2());
    let shapes = format!(
        "{}{}{}",
        picture_shape(2, 2.0, "", &rel_data("rId1")),
        picture_shape(3, 4.0, r#" Master="1""#, ""),
        picture_shape(4, 6.0, "", &rel_data("rId2"))
    );
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Shown").shapes(&picture_shape(5, 0.5, "", &rel_data("rId1"))).rel("rId1", &image(), "../media/master.vector"))
        .page(PageSpec::new(1, "P").sheet(PAGE).shapes(&shapes).rel("rId1", &image(), "../media/page.svg").rel(
            "rId2",
            &image(),
            "../media/page.webp",
        ))
        .with(parts)
        .build()
}

fn opened(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write(name, bytes) }));
    s
}

fn reopened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// The bytes of the pictures of the pages and masters, sorted.
fn pictures(doc: &Document) -> Vec<Vec<u8>> {
    let lists = doc.pages.iter().map(|p| &p.shapes).chain(doc.masters.iter().map(|m| &m.shapes));
    let mut out: Vec<Vec<u8>> =
        lists.flat_map(|list| list.iter()).filter_map(|s| s.foreign.as_ref()?.picture.as_ref().map(|m| m.bytes.to_vec())).collect();
    out.sort();
    out
}

fn expected() -> Vec<Vec<u8>> {
    let mut out = vec![SVG_RED.to_vec(), SVG_RED.to_vec(), webp_2x2()];
    out.sort();
    out
}

fn warnings_of(saved: &Value) -> String {
    saved["warnings"].to_string()
}

#[test]
fn an_svg_part_of_another_program_is_shown_and_stays_as_it_is_in_the_file_saved_into() {
    let dir = Dir::new();
    let mut s = opened(&dir, "in.vsdx", &drawing(SVG_RED));
    assert_eq!(pictures(s.document().unwrap()), expected());
    assert!(shows(&drawn(&mut s, &dir, "page.png"), RED), "the SVG is drawn");
    let before = parts(&dir.read("in.vsdx"));
    // A change, so that the save writes the page again.
    run(&mut s, "shape.move", json!({ "ids": [4], "dx": 0.5, "dy": 0.0 }));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &json!([])), "{saved}");
    let after = parts(&dir.read("in.vsdx"));
    for name in ["media/page.svg", "media/master.vector", "media/page.webp"] {
        let name = format!("{DIR}/{name}");
        assert_eq!(after.get(&name), before.get(&name), "{name} is left as it was");
    }
    // The pictures are shown by their own parts, so nothing of DiaCraft's own says what a PNG stands for.
    assert!(after.keys().all(|name| !name.contains("solution")), "{:?}", after.keys().collect::<Vec<_>>());
    let mut back = reopened(&dir, "in.vsdx");
    assert_eq!(pictures(back.document().unwrap()), expected());
    assert!(shows(&drawn(&mut back, &dir, "back.png"), RED));
    assert_eq!(check_session(&back), Ok(()));
}

#[test]
fn a_new_file_written_from_the_model_keeps_the_original_of_the_picture() {
    let dir = Dir::new();
    let mut s = opened(&dir, "in.vsdx", &drawing(SVG_RED));
    run(&mut s, "file.save_as", json!({ "path": dir.path("model.diacraft") }));
    let mut from_model = reopened(&dir, "model.diacraft");
    run(&mut from_model, "file.save_as", json!({ "path": dir.path("new.vsdx") }));
    let written = parts(&dir.read("new.vsdx"));
    assert!(written.values().any(|bytes| bytes.starts_with(&[0x89, b'P', b'N', b'G'])), "a PNG stands for the picture");
    let mut back = reopened(&dir, "new.vsdx");
    assert_eq!(pictures(back.document().unwrap()), expected(), "the originals come back");
    assert!(shows(&drawn(&mut back, &dir, "new.png"), RED));
}

#[test]
fn a_broken_svg_part_shows_a_placeholder_and_a_save_says_so() {
    let dir = Dir::new();
    let broken: &[u8] = br#"<picture xmlns="http://www.w3.org/2000/svg"/>"#;
    let mut s = opened(&dir, "in.vsdx", &drawing(broken));
    assert!(shows(&drawn(&mut s, &dir, "page.png"), PLACEHOLDER), "the placeholder stands for it");
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("out.vsdx") }));
    assert!(
        warnings_of(&saved).contains("could not be drawn for a VSDX file: its SVG stays in the file as it was, and other programs may show it"),
        "{saved}"
    );
}
