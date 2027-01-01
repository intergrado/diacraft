//! A Windows metafile in the files DiaCraft writes (`docs/commands/file.md`): a VSDX file holds it without the record of 22 bytes that a `.wmf` file begins with, and says its size in
//! attributes. An `.odg` holds the whole `.wmf` file. The drawing in the session keeps the picture that a person put in. Each metafile is one that DiaCraft writes itself.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The record of a `.wmf` file begins so, and the metafile after it.
const RECORD: [u8; 4] = [0xD7, 0xCD, 0xC6, 0x9A];
const METAFILE: [u8; 4] = [1, 0, 9, 0];

/// A `.wmf` and a `.wmz` of a rectangle of 3 by 1 inches in `dir`, and the bytes of the first.
fn made(dir: &Dir) -> Vec<u8> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "shape.resize", json!({"id": id, "x": 2.0, "y": 3.0, "width": 3.0, "height": 1.0}));
    run(&mut s, "shape.format", json!({"ids": [id], "fill": "#4080C0"}));
    for name in ["box.wmf", "box.wmz"] {
        run(&mut s, "file.export", json!({"path": dir.path(name), "scope": "content"}));
    }
    let bytes = dir.read("box.wmf");
    assert!(bytes.starts_with(&RECORD) && bytes[22..].starts_with(&METAFILE), "a file with the record");
    bytes
}

/// A drawing with the picture of the file `name` of `dir` on its page.
fn with_picture(dir: &Dir, name: &str) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let id = id_of(&run(&mut s, "insert.picture", json!({"path": dir.path(name)})));
    (s, id)
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
}

fn read_vsdx(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the file reads").0
}

/// What the first picture of the first page shows.
fn shown(d: &Document) -> Arc<ForeignData> {
    let page = d.first_foreground_page().expect("a page");
    page.shapes.iter().find_map(|shape| shape.foreign.clone()).expect("a picture")
}

fn bytes_of(foreign: &ForeignData) -> &[u8] {
    &foreign.picture.as_ref().expect("a picture").bytes
}

/// The picture of the page, as an SVG.
fn drawn(d: &Document) -> String {
    let svg = diacraft_svg::export_page(&mut diacraft_render::Renderer::new(), d, 1, &diacraft_svg::SvgOptions::default()).expect("the SVG");
    String::from_utf8(svg.bytes).expect("an SVG is text")
}

/// The media parts of the package `bytes`, each with its bytes.
fn media(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("a package");
    let names: Vec<String> = package.parts().filter(|name| name.contains("/media/")).map(str::to_owned).collect();
    names.into_iter().map(|name| (name.clone(), package.part(&name).expect("the part").to_vec())).collect()
}

/// Checks that `foreign` is `whole` as a VSDX file holds it, 3 by 1 inches and the width of the line.
fn is_in_the_form_of_the_file(foreign: &ForeignData, whole: &[u8]) {
    assert_eq!(bytes_of(foreign), &whole[22..], "the metafile alone");
    assert_eq!((foreign.attr("ForeignType"), foreign.attr("MappingMode")), (Some("EnhMetaFile"), Some("8")));
    let extents = ["ExtentX", "ExtentY"].map(|name| foreign.attr(name).and_then(|value| value.parse::<u32>().ok()).expect("a size"));
    assert!(extents[0].abs_diff(7_620) < 100 && extents[1].abs_diff(2_540) < 100, "{extents:?} hundredths of a millimetre");
}

#[test]
fn a_vsdx_file_holds_the_metafile_without_its_record_and_says_its_size() {
    let dir = Dir::new();
    let whole = made(&dir);
    for name in ["box.wmf", "box.wmz"] {
        let (mut s, _) = with_picture(&dir, name);
        save_as(&mut s, &dir, "picture.vsdx");
        assert_eq!(bytes_of(&shown(doc(&s))), whole, "{name}: the drawing keeps the picture");
        assert_eq!(shown(doc(&s)).attr("ExtentX"), None);
        let file = dir.read("picture.vsdx");
        let parts = media(&file);
        assert_eq!(parts.len(), 1);
        assert!(parts[0].0.ends_with(".emf") && parts[0].1.starts_with(&METAFILE), "{name}: {}", parts[0].0);
        is_in_the_form_of_the_file(&shown(&read_vsdx(&file)), &whole);
        let again = opened(&dir.path("picture.vsdx"));
        assert_eq!(drawn(doc(&again)), drawn(doc(&s)), "{name}: the same picture");
    }
}

#[test]
fn a_save_after_an_edit_goes_on_with_the_form_of_the_file() {
    let dir = Dir::new();
    let whole = made(&dir);
    let (mut s, id) = with_picture(&dir, "box.wmf");
    save_as(&mut s, &dir, "picture.vsdx");
    let first = dir.read("picture.vsdx");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("picture.vsdx") == first, "a save with no edit writes the same bytes");
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    is_in_the_form_of_the_file(&shown(&read_vsdx(&dir.read("picture.vsdx"))), &whole);
    assert_eq!(media(&dir.read("picture.vsdx")).len(), 1);
    assert_eq!(bytes_of(&shown(doc(&s))), whole);
}

/// A file of an older DiaCraft holds the record: a save with no edit writes the file's own bytes, and one after an edit of the page mends it.
#[test]
fn an_older_file_is_mended_when_its_page_is_edited() {
    let dir = Dir::new();
    let whole = made(&dir);
    let (s, id) = with_picture(&dir, "box.wmf");
    let older = diacraft_vsdx::write(doc(&s), None).expect("the drawing is written");
    assert_eq!(bytes_of(&shown(&read_vsdx(&older))), whole);
    let mut s = opened(&dir.write("older.vsdx", &older));
    run(&mut s, "file.save", json!({}));
    assert!(media(&dir.read("older.vsdx")) == media(&older), "no edit");
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    is_in_the_form_of_the_file(&shown(&read_vsdx(&dir.read("older.vsdx"))), &whole);
    assert_eq!(bytes_of(&shown(doc(&s))), whole, "the drawing keeps its own");
}

#[test]
fn an_odg_gets_the_record_back() {
    let dir = Dir::new();
    let whole = made(&dir);
    let (mut s, id) = with_picture(&dir, "box.wmf");
    save_as(&mut s, &dir, "picture.vsdx");
    let mut s_again = opened(&dir.path("picture.vsdx"));
    assert_eq!(bytes_of(&shown(doc(&s_again))), &whole[22..]);
    save_as(&mut s_again, &dir, "picture.odg");
    let entry = |name: &str| {
        let package = diacraft_odg::Package::read(&dir.read(name), &diacraft_odg::Limits::default()).expect("a package");
        let entry = package.parts().find(|entry| entry.ends_with(".wmf")).expect("a .wmf entry").to_owned();
        package.part(&entry).expect("the entry").to_vec()
    };
    assert_eq!(entry("picture.odg"), whole, "the .wmf file as it was, checksum and all");
    let first = dir.read("picture.odg");
    run(&mut s_again, "file.save", json!({}));
    assert!(dir.read("picture.odg") == first, "a save with no edit writes the same bytes");
    run(&mut s_again, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s_again, "file.save", json!({}));
    assert_eq!(entry("picture.odg"), whole, "after an edit");
    // And back: a drawing of the .odg saved as a VSDX file goes on in the window as it was.
    let mut s = opened(&dir.path("picture.odg"));
    save_as(&mut s, &dir, "back.vsdx");
    is_in_the_form_of_the_file(&shown(&read_vsdx(&dir.read("back.vsdx"))), &whole);
    assert_eq!(bytes_of(&shown(doc(&s))), whole);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    is_in_the_form_of_the_file(&shown(&read_vsdx(&dir.read("back.vsdx"))), &whole);
}

/// Every shape that shows one metafile shows one copy of it, in the file and in the drawing, whatever size each says.
#[test]
fn a_metafile_that_many_shapes_show_is_held_once() {
    let dir = Dir::new();
    let whole = made(&dir);
    let (mut s, id) = with_picture(&dir, "box.wmf");
    for _ in 0..4 {
        run(&mut s, "shape.duplicate", json!({"ids": [id]}));
    }
    save_as(&mut s, &dir, "pictures.vsdx");
    let all = |d: &Document| -> Vec<Arc<ForeignData>> {
        d.first_foreground_page().expect("a page").shapes.iter().filter_map(|shape| shape.foreign.clone()).collect()
    };
    let is_one = |shown: &[Arc<ForeignData>]| {
        let bytes: Vec<&Arc<[u8]>> = shown.iter().map(|foreign| &foreign.picture.as_ref().expect("a picture").bytes).collect();
        shown.len() == 5 && bytes.iter().all(|other| Arc::ptr_eq(other, bytes[0]))
    };
    let kept = all(doc(&s));
    assert!(is_one(&kept) && kept.iter().all(|foreign| bytes_of(foreign) == whole), "the drawing keeps the one it had");
    // Each shape of the file says a size of its own.
    let mut read = read_vsdx(&dir.read("pictures.vsdx"));
    let page = Arc::make_mut(read.pages.get_mut(0).expect("a page"));
    for n in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(n).expect("a shape"));
        let foreign = Arc::make_mut(shape.foreign.as_mut().expect("a picture"));
        let sized = foreign.attrs.iter().map(|(name, value)| (name, if name == "ExtentX" { (7_000 + n).to_string() } else { value.to_owned() }));
        foreign.attrs = diacraft_doc::RawAttrs::from_pairs(sized.collect::<Vec<_>>());
    }
    let mut s = opened(&dir.write("sizes.vsdx", &diacraft_vsdx::write(&read, None).expect("the drawing is written")));
    save_as(&mut s, &dir, "pictures.odg");
    let package = diacraft_odg::Package::read(&dir.read("pictures.odg"), &diacraft_odg::Limits::default()).expect("a package");
    let entries: Vec<&str> = package.parts().filter(|entry| entry.ends_with(".wmf")).collect();
    assert_eq!(entries.len(), 1, "{entries:?}");
}

#[test]
fn a_picture_of_a_master_and_one_of_a_diacraft_file_have_the_form_too() {
    let dir = Dir::new();
    let whole = made(&dir);
    let (mut s, id) = with_picture(&dir, "box.wmf");
    run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [id]}));
    save_as(&mut s, &dir, "picture.diacraft");
    let mut s = opened(&dir.path("picture.diacraft"));
    assert_eq!(bytes_of(&shown(doc(&s))), whole, "a .diacraft file is written as before");
    save_as(&mut s, &dir, "picture.vsdx");
    let file = read_vsdx(&dir.read("picture.vsdx"));
    let of_masters: Vec<&Arc<Shape>> = file.masters.iter().flat_map(|master| master.shapes.iter()).filter(|shape| shape.foreign.is_some()).collect();
    assert_eq!(of_masters.len(), 1);
    is_in_the_form_of_the_file(of_masters[0].foreign.as_ref().expect("the picture"), &whole);
    is_in_the_form_of_the_file(&shown(&file), &whole);
}

/// Two metafiles that differ are two pictures to the check of a save.
#[test]
fn the_check_after_the_save_takes_the_two_forms_as_one_picture() {
    let dir = Dir::new();
    made(&dir);
    let (mut s, _) = with_picture(&dir, "box.wmf");
    let answer = run(&mut s, "file.save_as", json!({"path": dir.path("picture.vsdx")}));
    assert_eq!((&answer["checked"]["done"], &answer["checked"]["classes"]), (&json!(true), &json!([])), "{answer}");
    let mut s = opened(&dir.path("picture.vsdx"));
    let answer = run(&mut s, "file.save_as", json!({"path": dir.path("picture.odg")}));
    assert_eq!((&answer["checked"]["done"], &answer["checked"]["classes"]), (&json!(true), &json!([])), "{answer}");
}
