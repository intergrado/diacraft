//! **A layer of a drawing from another format is written whole**: a `Layer` row with no `Color` is colour 0 to the program that opens the file (black lines and words, white fills), and one with
//! no `Snap` or `Glue` takes no part in either. Each row is written with the seven cells, and a cell it has stays as it is. The saves after it keep them, and a file that lacks them keeps its
//! bytes for all that was not edited.

use diacraft_doc::{Document, Row};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use serde_json::json;

use crate::io::formats::vsdxfile::open_paths::{assert_bytes, assert_parts};
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, open_bytes_in, package, rect};

/// The cells that every `Layer` row is written with.
const WHOLE: [(&str, &str); 7] = [("Color", "255"), ("Snap", "1"), ("Glue", "1"), ("Active", "0"), ("Status", "0"), ("Visible", "1"), ("Print", "1")];

/// A box on a layer of the drawing's own.
fn odg() -> Vec<u8> {
    let drawing = Drawing::new().page(&rect("A", (1.0, 1.0, 4.0, 2.0), "hello").replace("draw:layer=\"layout\"", "draw:layer=\"Notes\""));
    let styles = drawing.styles_xml().replacen("</draw:layer-set>", "<draw:layer draw:name=\"Notes\"/></draw:layer-set>", 1);
    let parts = [("content.xml", drawing.content_xml()), ("styles.xml", styles), ("meta.xml", drawing.meta_xml())];
    package(DRAWING, parts.into_iter().map(|(name, part)| (name.to_owned(), part.into_bytes())).collect())
}

/// The default layer and a hidden one called `Notes`, with a box on each.
fn drawio() -> Vec<u8> {
    let cell = |id: &str, parent: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"100\" y=\"{y}\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>"
        )
    };
    let cells = format!("<mxCell id=\"n\" value=\"Notes\" parent=\"0\" visible=\"0\"/>{}{}", cell("a", "1", 100), cell("b", "n", 300));
    format!(
        "<mxfile host=\"app.diagrams.net\"><diagram name=\"Page-1\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
    .into_bytes()
}

fn read(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the written file opens").0
}

fn value(row: &Row, name: &str) -> Option<String> {
    row.cells.get(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
}

/// The rows of the layers of the first page.
fn rows(doc: &Document) -> Vec<Row> {
    let sheet = &doc.pages.get(0).expect("a page").sheet;
    sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Layer")
        .flat_map(|section| section.rows.iter().map(|row| Row::clone(row)))
        .collect()
}

/// The row of the layer called `name`.
fn row(doc: &Document, name: &str) -> Row {
    rows(doc).into_iter().find(|row| value(row, "Name").as_deref() == Some(name)).unwrap_or_else(|| panic!("no layer {name}: {:?}", rows(doc)))
}

#[track_caller]
fn assert_whole(row: &Row) {
    for (name, wanted) in WHOLE {
        let held = value(row, name);
        // (Whether a layer is shown and printed is the drawing's to say: the cell is there.)
        if matches!(name, "Visible" | "Print") {
            assert!(held.is_some(), "{name} of {:?}", value(row, "Name"));
        } else {
            assert_eq!(held.as_deref(), Some(wanted), "{name} of {:?}", value(row, "Name"));
        }
    }
}

#[track_caller]
fn assert_all_whole(doc: &Document) {
    let rows = rows(doc);
    assert!(!rows.is_empty(), "the drawing has layers");
    rows.iter().for_each(assert_whole);
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

fn save(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save", json!({}));
    dir.read(name)
}

/// `bytes` packed again with none of the seven cells in its layer rows, which is a file as an earlier DiaCraft wrote it.
fn without_the_cells(bytes: &[u8]) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).expect("a package");
    let mut zip = PackageWriter::new(package.content_types_bytes()).expect("a package");
    let mut taken = 0;
    for name in package.parts() {
        let mut part = package.part(name).expect("a part").to_vec();
        if name.ends_with("/pages.xml") {
            let mut text = String::from_utf8(part).expect("XML");
            for (cell, held) in WHOLE {
                for spelled in [format!("<Cell N=\"{cell}\" V=\"{held}\"/>"), format!("<Cell N='{cell}' V='{held}'/>")] {
                    taken += text.matches(&spelled).count();
                    text = text.replace(&spelled, "");
                }
            }
            part = text.into_bytes();
        }
        zip.add_with(name, &part, Some(false)).expect("a part");
    }
    assert!(taken >= WHOLE.len(), "the file had the cells");
    zip.finish().expect("a package")
}

#[test]
fn every_layer_of_an_odg_is_written_with_the_whole_cells() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &odg());
    assert_all_whole(&read(&save_as(&mut s, &dir, "a.vsdx")));
}

#[test]
fn every_layer_of_a_drawio_drawing_is_written_with_the_whole_cells_and_keeps_what_it_says() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.drawio", &drawio());
    let file = read(&save_as(&mut s, &dir, "a.vsdx"));
    assert_all_whole(&file);
    assert_eq!(value(&row(&file, "Notes"), "Visible").as_deref(), Some("0"));
}

#[test]
fn the_saves_after_the_first_keep_the_cells_and_a_save_with_no_edit_gives_the_same_bytes() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.drawio", &drawio());
    // A file holds the time of the save that wrote it: the clock stands still, so that two saves of the same drawing can be compared.
    s.pin_clock(Some(crate::support::native_common::PINNED));
    let first = save_as(&mut s, &dir, "a.vsdx");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &first, "a save with no edit");
    run(&mut s, "layer.set", json!({ "layer": "Notes", "lock": true }));
    assert_all_whole(&read(&save(&mut s, &dir, "a.vsdx")));
    run(&mut s, "layer.set", json!({ "layer": "Notes", "name": "Remarks", "visible": true }));
    assert_all_whole(&read(&save(&mut s, &dir, "a.vsdx")));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let undone = save(&mut s, &dir, "a.vsdx");
    assert_all_whole(&read(&undone));
    assert_bytes(&undone, &first, "the bytes of the first save");
    assert_bytes(&save(&mut s, &dir, "a.vsdx"), &undone, "a save after that one");
    let again = Dir::new();
    let mut opened = open_bytes_in(&again, "a.vsdx", &undone);
    assert_bytes(&save(&mut opened, &again, "a.vsdx"), &undone, "opened again and saved");
}

#[test]
fn a_cell_that_a_person_chose_stays_and_a_new_layer_is_whole() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.drawio", &drawio());
    save_as(&mut s, &dir, "a.vsdx");
    run(&mut s, "layer.set", json!({ "layer": "Notes", "snap": false, "color": "#00ff00" }));
    run(&mut s, "layer.add", json!({ "name": "More" }));
    let file = read(&save(&mut s, &dir, "a.vsdx"));
    assert_eq!(value(&row(&file, "Notes"), "Snap").as_deref(), Some("0"));
    assert_ne!(value(&row(&file, "Notes"), "Color").as_deref(), Some("255"));
    assert_whole(&row(&file, "More"));
}

#[test]
fn a_file_without_the_cells_keeps_its_bytes_and_a_layer_that_is_new_to_it_is_whole() {
    let dir = Dir::new();
    let mut made = open_bytes_in(&dir, "a.drawio", &drawio());
    let older = without_the_cells(&save_as(&mut made, &dir, "a.vsdx"));
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &older);
    assert_parts(&save(&mut s, &again, "a.vsdx"), &older, "a save with no edit");
    run(&mut s, "layer.add", json!({ "name": "More" }));
    let file = read(&save(&mut s, &again, "a.vsdx"));
    assert_whole(&row(&file, "More"));
    assert_eq!(value(&row(&file, "Notes"), "Color"), None, "a row that was not edited stays as the file held it");
}

/// The part `name` of the package `bytes`.
fn part(bytes: &[u8], name: &str) -> Vec<u8> {
    Package::read(bytes, &Limits::default()).expect("a package").part(name).expect("the part").to_vec()
}

#[test]
fn a_layer_of_a_file_that_does_not_say_it_is_shown_and_printed_says_so_once_it_is_edited() {
    let dir = Dir::new();
    let mut made = open_bytes_in(&dir, "a.drawio", &drawio());
    let older = without_the_cells(&save_as(&mut made, &dir, "a.vsdx"));
    let again = Dir::new();
    let mut s = open_bytes_in(&again, "a.vsdx", &older);
    let shape = s.document().expect("a drawing").pages.get(0).expect("a page").shapes.get(0).expect("a shape").id;
    run(&mut s, "shape.move", json!({ "ids": [shape], "dx": 1.0, "dy": 0.0 }));
    let moved = save(&mut s, &again, "a.vsdx");
    assert_eq!(part(&moved, "/visio/pages/pages.xml"), part(&older, "/visio/pages/pages.xml"), "an edit of a shape leaves the rows as they were");
    let name = rows(&read(&moved)).iter().filter_map(|row| value(row, "Name")).find(|name| name != "Notes").expect("the default layer");
    run(&mut s, "layer.set", json!({ "layer": name, "name": "Mindle" }));
    let renamed = row(&read(&save(&mut s, &again, "a.vsdx")), "Mindle");
    assert_eq!((value(&renamed, "Visible").as_deref(), value(&renamed, "Print").as_deref()), (Some("1"), Some("1")));
}
