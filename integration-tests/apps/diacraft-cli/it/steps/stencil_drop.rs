//! `run` opens a stencil file and drops a master that shows a picture, and the drawing it saves holds the picture.

use diacraft_doc::Document;
use diacraft_testkit::package::{DIR, MasterSpec, OD, Pkg, VsdxBuilder, shape_with};
use serde_json::json;

use crate::{TempDir, cli, json_lines, s, text};

/// The content type of a stencil.
const CT_STENCIL: &str = "application/vnd.ms-visio.stencil.main+xml"; // brand-ok: a content type the format defines

/// A PNG of one red pixel.
fn dot() -> Vec<u8> {
    diacraft_render::export::encode_png(1, 1, &[200, 30, 30, 255], None).unwrap()
}

/// A stencil whose master `Photo` shows the picture `png`.
fn stencil(png: &[u8]) -> Vec<u8> {
    let cells: String = [
        ("PinX", "0.5"),
        ("PinY", "0.5"),
        ("Width", "1"),
        ("Height", "1"),
        ("LocPinX", "0.5"),
        ("LocPinY", "0.5"),
        ("ImgWidth", "1"),
        ("ImgHeight", "1"),
    ]
    .iter()
    .map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#))
    .collect();
    let picture = format!(r#"{cells}<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#);
    let master =
        MasterSpec::new(1, "Photo").shapes(&shape_with(5, r#" Type="Foreign""#, &picture)).rel("rId1", &format!("{OD}image"), "../media/a.png");
    VsdxBuilder::new().document_type(CT_STENCIL).master(master).with(Pkg::new().part(&format!("{DIR}/media/a.png"), "image/png", png)).build()
}

/// The bytes of the pictures the first shapes of the masters show.
fn pictures(doc: &Document) -> Vec<Vec<u8>> {
    doc.masters.iter().filter_map(|m| Some(m.shapes.get(0)?.foreign.as_ref()?.picture.as_ref()?.bytes.to_vec())).collect()
}

#[test]
fn run_drops_a_master_with_a_picture_from_a_stencil_file_and_saves_it() {
    let dir = TempDir::new("stencil-drop");
    let png = dot();
    let open = json!({"path": s(&dir.write("photos.vssx", &stencil(&png)))}).to_string();
    let drop = json!({"stencil": "file-1", "master": "Photo", "page": 1, "x": 3.0, "y": 3.0}).to_string();
    let target = dir.path("drawing.vsdx");
    let save = json!({"path": s(&target)}).to_string();
    let args = [
        "run",
        "--cmd",
        "file.new",
        "--params",
        "{}",
        "--cmd",
        "stencil.open",
        "--params",
        &open,
        "--cmd",
        "shape.drop",
        "--params",
        &drop,
        "--cmd",
        "file.save_as",
        "--params",
        &save,
    ];
    let out = cli(&args, None);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let lines = json_lines(&out.stdout);
    assert_eq!(lines[2]["result"]["master_added"], true, "{}", lines[2]);
    let (doc, _) = diacraft_vsdx::read(&std::fs::read(&target).unwrap(), &diacraft_vsdx::Limits::default()).unwrap();
    assert_eq!(pictures(&doc), [png]);
}
