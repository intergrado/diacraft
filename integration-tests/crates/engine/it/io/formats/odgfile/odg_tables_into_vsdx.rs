//! **The group of a table of an `.odg` is written to a `.vsdx` with `SelectMode` 1**, so that in the program that opens the file a second click takes a cell. A group whose `SelectMode` a
//! person chose keeps it. The saves after it keep the number, and a file that holds 0 keeps its bytes for all that was not edited.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use serde_json::json;

use super::odg_tables_opening::{cell, drawing, frame, open, shape_named};
use crate::io::formats::vsdxfile::open_paths::{assert_bytes, assert_parts};
use crate::run;
use crate::support::native_common::PINNED;
use crate::support::odg_build::{Dir, open_bytes_in};

/// A table `T` of one cell beside the rectangle `A`.
fn bytes() -> Vec<u8> {
    drawing(&frame(1, 4, &[("r1", cell(1))], 10))
}

fn read(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the written file opens").0
}

/// The number that `SelectMode` of the group `T` holds in `doc`.
fn select_mode(doc: &Document) -> f64 {
    let page = doc.pages.get(0).expect("a page");
    let group = page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).map(|shape| Shape::clone(shape)).expect("the table");
    group.sheet.cell("SelectMode").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).expect("SelectMode")
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

fn save(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save", json!({}));
    dir.read(name)
}

fn set(s: &mut Session, name: &str, cell: &str, formula: &str) {
    let id = shape_named(s, name).id;
    run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
}

/// `bytes` packed again with `SelectMode` `number` on the table in place of 1: 0 is a file as an earlier DiaCraft wrote it, and another is one that another program chose.
fn with_select_mode(bytes: &[u8], number: u32) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).expect("a package");
    let mut zip = PackageWriter::new(package.content_types_bytes()).expect("a package");
    let mut taken = 0;
    for name in package.parts() {
        let mut part = package.part(name).expect("a part").to_vec();
        if name.contains("/pages/page") {
            let mut text = String::from_utf8(part).expect("XML");
            for quote in ['"', '\''] {
                let cell = |held: u32| format!("<Cell N={quote}SelectMode{quote} V={quote}{held}{quote}/>");
                taken += text.matches(&cell(1)).count();
                text = text.replace(&cell(1), &cell(number));
            }
            part = text.into_bytes();
        }
        zip.add_with(name, &part, Some(false)).expect("a part");
    }
    assert_eq!(taken, 1, "the file had the cell");
    zip.finish().expect("a package")
}

#[test]
fn the_group_of_a_table_is_written_so_that_a_cell_can_be_taken() {
    let dir = Dir::new();
    let mut s = open(&dir, &bytes());
    assert_eq!(select_mode(&read(&save_as(&mut s, &dir, "a.vsdx"))), 1.0);
}

/// DiaCraft refuses the cell on a table of an `.odg`, so the other number is put into the file.
#[test]
fn a_number_that_another_program_chose_stays() {
    let dir = Dir::new();
    let mut made = open(&dir, &bytes());
    let chosen = with_select_mode(&save_as(&mut made, &dir, "a.vsdx"), 2);
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &chosen);
    set(&mut s, "A", "LineWeight", "3 pt");
    assert_eq!(select_mode(&read(&save(&mut s, &again, "a.vsdx"))), 2.0, "saved into the file");
    assert_eq!(select_mode(&read(&save_as(&mut s, &again, "b.vsdx"))), 2.0, "saved as another file");
}

#[test]
fn the_saves_after_the_first_keep_the_number_and_a_save_with_no_edit_gives_the_same_bytes() {
    let dir = Dir::new();
    let mut s = open(&dir, &bytes());
    s.pin_clock(Some(PINNED));
    let first = save_as(&mut s, &dir, "a.vsdx");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &first, "a save with no edit");
    set(&mut s, "T", "PinX", "3 in");
    assert_eq!(select_mode(&read(&save(&mut s, &dir, "a.vsdx"))), 1.0);
    run(&mut s, "edit.undo", json!({}));
    let undone = save(&mut s, &dir, "a.vsdx");
    assert_eq!(select_mode(&read(&undone)), 1.0);
    assert_bytes(&undone, &first, "the bytes of the first save");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &undone, "a save after that one");
    let again = Dir::new();
    let mut opened = open_bytes_in(&again, "a.vsdx", &undone);
    assert_bytes(&save(&mut opened, &again, "a.vsdx"), &undone, "opened again and saved");
}

#[test]
fn a_file_that_holds_0_keeps_it() {
    let dir = Dir::new();
    let mut made = open(&dir, &bytes());
    let older = with_select_mode(&save_as(&mut made, &dir, "a.vsdx"), 0);
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &older);
    assert_parts(&save(&mut s, &again, "a.vsdx"), &older, "a save with no edit");
    set(&mut s, "A", "LineWeight", "3 pt");
    assert_eq!(select_mode(&read(&save(&mut s, &again, "a.vsdx"))), 0.0);
}
