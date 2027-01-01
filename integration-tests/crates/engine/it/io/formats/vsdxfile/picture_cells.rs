//! **A shape with a picture states `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight` in a written `.vsdx`**: the program that opens the file shows no picture of a shape that states none.
//! An Excalidraw drawing gives none of them, and neither does a drawing of it that was saved as `.diacraft`. The saves after it keep them, and a file that lacks them keeps its bytes for all
//! that was not edited.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use diacraft_testkit::mxfile::base64;
use diacraft_testkit::scenejson::rect;
use diacraft_testkit::scenejson_media::png;
use serde_json::json;

use crate::io::formats::vsdxfile::open_paths::{assert_bytes, assert_parts};
use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in};

/// A picture of 96 by 48 px and a rectangle beside it.
fn scene() -> Vec<u8> {
    let mut image = rect("image", 0., 0., 96., 48.);
    image["type"] = json!("image");
    image["fileId"] = json!("pic");
    let data = format!("data:image/png;base64,{}", base64(&png()));
    let files = json!({ "pic": { "mimeType": "image/png", "dataURL": data } });
    let elements = [image, rect("box", 200., 0., 96., 48.)];
    serde_json::to_vec(&json!({ "type": "excalidraw", "version": 2, "elements": elements, "files": files })).expect("JSON")
}

fn read(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the written file opens").0
}

/// The picture of the first page: its place and its shape.
fn picture(doc: &Document) -> (SheetRef, Shape) {
    let page = doc.pages.get(0).expect("a page");
    let (index, shape) = page.shapes.iter().enumerate().find(|(_, shape)| shape.foreign.is_some()).expect("a picture");
    let at = ShapeRef { owner: Owner::Page(page.id), path: vec![u32::try_from(index).expect("a shape")] };
    (SheetRef::Shape(at), Shape::clone(shape))
}

/// What the cell `name` of the picture holds in effect: its number and its formula.
fn held(doc: &Document, name: &str) -> Option<(f64, Option<String>)> {
    let (at, _) = picture(doc);
    let resolved = Resolver::new(doc);
    let cell = resolved.resolve(&at, &CellAddr::direct(name)).and_then(|held| held.value.cell)?;
    let formula = match &cell.formula {
        diacraft_doc::FormulaSlot::Local(formula) => Some(formula.source.to_string()),
        _ => None,
    };
    Some((cell.value.as_ref()?.number()?, formula))
}

#[track_caller]
fn assert_stated(doc: &Document) {
    let size = |name: &str| held(doc, name).unwrap_or_else(|| panic!("no {name}")).0;
    assert_eq!(held(doc, "ImgOffsetX"), Some((0.0, None)));
    assert_eq!(held(doc, "ImgOffsetY"), Some((0.0, None)));
    for (name, of, formula) in [("ImgWidth", "Width", "Width*1"), ("ImgHeight", "Height", "Height*1")] {
        let (number, said) = held(doc, name).unwrap_or_else(|| panic!("no {name}"));
        assert_eq!(said.as_deref(), Some(formula), "{name}");
        assert!((number - size(of)).abs() < 1e-6, "{name} is {number}, the shape's {of} {}", size(of));
    }
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

fn save(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save", json!({}));
    dir.read(name)
}

fn set_of_picture(s: &mut Session, cell: &str, formula: &str) {
    let (_, shape) = picture(s.document().expect("a drawing"));
    run(s, "sheet.set_cell", json!({ "id": shape.id, "cell": cell, "formula": formula }));
}

/// `bytes` packed again with none of the four cells in its pages, which is a file as an earlier DiaCraft wrote it.
fn without_the_cells(bytes: &[u8]) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).expect("a package");
    let mut zip = PackageWriter::new(package.content_types_bytes()).expect("a package");
    let mut taken = 0;
    for name in package.parts() {
        let mut part = package.part(name).expect("a part").to_vec();
        if name.contains("/pages/page") {
            let mut text = String::from_utf8(part).expect("XML");
            while let Some(at) = text.find("<Cell N=\"Img").or_else(|| text.find("<Cell N='Img")) {
                let end = text[at..].find("/>").expect("an empty element") + at + 2;
                text.replace_range(at..end, "");
                taken += 1;
            }
            part = text.into_bytes();
        }
        zip.add_with(name, &part, Some(false)).expect("a part");
    }
    assert_eq!(taken, 4, "the file had the cells");
    zip.finish().expect("a package")
}

#[test]
fn the_picture_of_an_excalidraw_drawing_is_written_with_the_four_cells() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.excalidraw", &scene());
    assert_stated(&read(&save_as(&mut s, &dir, "a.vsdx")));
}

#[test]
fn a_drawing_saved_as_diacraft_earlier_gets_them_too() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.excalidraw", &scene());
    let native = save_as(&mut s, &dir, "a.diacraft");
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.diacraft", &native);
    assert_stated(&read(&save_as(&mut s, &again, "a.vsdx")));
}

#[test]
fn the_saves_after_the_first_keep_the_cells_and_a_save_with_no_edit_gives_the_same_bytes() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.excalidraw", &scene());
    // A file says when it was saved, so the clock stands still.
    s.pin_clock(Some(1_900_000_000));
    let first = save_as(&mut s, &dir, "a.vsdx");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &first, "a save with no edit");
    set_of_picture(&mut s, "Width", "3 in");
    assert_stated(&read(&save(&mut s, &dir, "a.vsdx")));
    run(&mut s, "edit.undo", json!({}));
    let undone = save(&mut s, &dir, "a.vsdx");
    assert_stated(&read(&undone));
    assert_bytes(&undone, &first, "the bytes of the first save");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &undone, "a save after that one");
    let again = Dir::new();
    let mut opened = open_bytes_in(&again, "a.vsdx", &undone);
    assert_bytes(&save(&mut opened, &again, "a.vsdx"), &undone, "opened again and saved");
}

#[test]
fn a_file_without_the_cells_keeps_its_bytes_for_all_that_was_not_edited() {
    let dir = Dir::new();
    let mut made = open_bytes_in(&dir, "a.excalidraw", &scene());
    let older = without_the_cells(&save_as(&mut made, &dir, "a.vsdx"));
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &older);
    assert_parts(&save(&mut s, &again, "a.vsdx"), &older, "a save with no edit");
    let other =
        s.document().expect("a drawing").pages.get(0).expect("a page").shapes.iter().find(|shape| shape.foreign.is_none()).expect("the box").id;
    run(&mut s, "sheet.set_cell", json!({ "id": other, "cell": "LineWeight", "formula": "3 pt" }));
    let file = read(&save(&mut s, &again, "a.vsdx"));
    assert_eq!(held(&file, "ImgWidth"), None, "a picture that was not edited stays as the file held it");
}
