//! **The `Geometry` sections of a sheet are saved in the order of their numbers, and the rows of every section in the order of their `IX`**: each master of each stencil, dropped
//! and saved as a drawing, a template and a stencil, in every shape and member of every part, and opened again with no word of the order. A shape of another program's file whose sections stand out of order
//! is saved as it was where no edit touches it.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::Session;
use diacraft_engine::stencil::{StencilSpec, stencils};
use diacraft_opc::xml::{El, Node, parse};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::json;

use crate::io::formats::odgfile::odg_resized_masters::LEFT_OUT;
use crate::support::odg_build::Dir;
use crate::{for_a_sweep, kept_bytes, run};

macro_rules! sweep_parts {
    ($($part:ident => $k:literal),* $(,)?) => {
        $(
            mod $part {
                #[test]
                fn every_master_is_saved_with_its_sections_and_rows_in_the_order_of_their_numbers() {
                    super::sweep($k);
                }
            }
        )*

        /// The parts there is a test for.
        const TESTED_PARTS: &[usize] = &[$($k),*];
    };
}

/// The file types of a drawing package that the sweep saves.
const VARIANTS: [&str; 3] = ["vsdx", "vstx", "vssx"];

/// The stencils that hold the shapes a drop wrote with their sections out of order: a cell of a later `Geometry` section was worked out and written before the earlier ones were copied into the shape.
const DROPPED_OUT_OF_ORDER: [&str; 3] = ["crime-scene-evidence", "dwv-fittings", "site-accessories-classic"];

/// The start of every part of a drawing package that holds sheets.
const PARTS: &str = concat!("/vis", "io/");

sweep_parts! {
    part_1 => 0,
    part_2 => 1,
    part_3 => 2,
    part_4 => 3,
    part_5 => 4,
    part_6 => 5,
    part_7 => 6,
    part_8 => 7,
    part_9 => 8,
    part_10 => 9,
    part_11 => 10,
    part_12 => 11,
    part_13 => 12,
    part_14 => 13,
    part_15 => 14,
    part_16 => 15,
    part_17 => 16,
    part_18 => 17,
    part_19 => 18,
    part_20 => 19,
}

/// The parts the sweep of the stencils is cut into, each a test of its own that nextest runs side by side: a part holds every stencil whose place in the catalogue leaves its number when divided by this
/// count, so that the parts together hold each stencil once.
const SWEEP_PARTS: usize = 20;

/// The stencils of the part `part` of the sweep.
fn stencils_of(part: usize) -> impl Iterator<Item = &'static StencilSpec> {
    stencils().iter().enumerate().filter(move |(at, _)| at % SWEEP_PARTS == part).map(|(_, stencil)| stencil)
}

/// A new drawing with a drop of every shape of `stencil` on its page, and the master each shape was dropped from by the shape's `ID`.
fn dropped(stencil: &'static StencilSpec) -> (Session, BTreeMap<u32, &'static str>) {
    let mut s = Session::isolated();
    run(for_a_sweep(&mut s), "file.new", json!({}));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let mut masters = BTreeMap::new();
    let shown = stencil.listed().filter(|m| !m.is_hidden() && !LEFT_OUT.iter().any(|(id, _)| *id == m.id));
    for (at, master) in shown.enumerate() {
        let x = 4.0 + 40.0 * at as f64;
        let made = run(&mut s, "shape.drop", json!({ "master": master.id, "stencil": stencil.id, "page": page, "x": x, "y": 4.0 }));
        let id = made["id"].as_u64().unwrap_or_else(|| panic!("{} gives no shape: {made}", master.id));
        masters.insert(u32::try_from(id).unwrap(), master.id);
    }
    (s, masters)
}

/// Whether each number is above the one before it.
fn rises(numbers: &[Option<u32>]) -> bool {
    numbers.iter().zip(numbers.iter().skip(1)).all(|(a, b)| a < b)
}

/// The child elements of `el`.
fn elements(el: &El) -> impl Iterator<Item = &El> {
    el.children.iter().filter_map(|n| if let Node::El(e) = n { Some(e) } else { None })
}

/// The numbers that stand out of order in the sections of `el`: those of its `Geometry` sections, and those of the rows of each section.
fn out_of_order(el: &El) -> Vec<String> {
    let number = |at: &El| at.attr("IX").and_then(|v| v.parse::<u32>().ok());
    let sections: Vec<&El> = elements(el).filter(|e| e.local() == "Section").collect();
    let geometry: Vec<Option<u32>> = sections.iter().filter(|e| e.attr("N") == Some("Geometry")).map(|e| number(e)).collect();
    let mut said = Vec::new();
    if !rises(&geometry) {
        said.push(format!("Geometry sections numbered {geometry:?}"));
    }
    for section in sections {
        let rows: Vec<Option<u32>> = elements(section).filter(|e| e.local() == "Row" && e.attr("IX").is_some()).map(number).collect();
        if !rises(&rows) {
            said.push(format!("{} rows numbered {rows:?}", section.attr("N").unwrap_or("?")));
        }
    }
    said
}

/// What stands out of order in every sheet of the package `bytes`, with the master of the shape that holds it: `masters` names the shapes of the page by `ID`, and a shape of a master's part is named by it.
fn faults_of(bytes: &[u8], masters: &BTreeMap<u32, &str>) -> (BTreeSet<String>, usize) {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let (mut said, mut sheets) = (BTreeSet::new(), 0);
    for name in package.parts().filter(|name| name.starts_with(PARTS) && name.ends_with(".xml")) {
        let root = parse(package.part(name).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut waiting: Vec<(&El, Option<u32>)> = vec![(&root, None)];
        while let Some((el, mut top)) = waiting.pop() {
            if el.local() == "Shape" {
                top = top.or_else(|| el.attr("ID").and_then(|v| v.parse().ok()));
            }
            sheets += usize::from(el.children.iter().any(|n| matches!(n, Node::El(e) if e.local() == "Section")));
            let shape = el.attr("ID").unwrap_or("-");
            for fault in out_of_order(el) {
                let of = match top.and_then(|id| masters.get(&id)).filter(|_| name.contains("/pages/")) {
                    Some(master) => (*master).to_owned(),
                    None => name.to_owned(),
                };
                said.insert(format!("{of}: {name}, shape {shape}: {fault}"));
            }
            waiting.extend(el.children.iter().filter_map(|n| if let Node::El(e) = n { Some((e, top)) } else { None }));
        }
    }
    (said, sheets)
}

/// The words of an open of the file at `path` that say anything of a section or a row.
fn words_of_order(path: &str) -> Vec<String> {
    let mut s = Session::isolated();
    let opened = run(for_a_sweep(&mut s), "file.open", json!({ "path": path }));
    let warnings = opened["file"]["warnings"].as_array().unwrap();
    warnings
        .iter()
        .filter_map(|w| w.as_str())
        .filter(|w| w.contains("Geometry") || w.contains("section") || w.contains("row"))
        .map(str::to_owned)
        .collect()
}

/// Every shape of `stencil`, dropped and saved as each type of `variants`: what stands out of order, and what an open says of it.
fn saved(stencil: &'static StencilSpec, variants: &[&str]) -> BTreeSet<String> {
    let dir = Dir::new();
    let (mut s, masters) = dropped(stencil);
    let mut faults = BTreeSet::new();
    for variant in variants {
        let path = dir.path(&format!("a.{variant}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let (found, sheets) = faults_of(&kept_bytes(&path), &masters);
        assert!(sheets > 0 || masters.is_empty(), "{}: the {variant} holds sheets", stencil.id);
        faults.extend(found.into_iter().map(|fault| format!("{variant}: {fault}")));
        faults.extend(words_of_order(&path).into_iter().map(|word| format!("{variant}: {}: an open says: {word}", stencil.id)));
    }
    faults
}

/// The sweep of the part `part`: every fault of the part is in the words of its failure.
#[track_caller]
fn sweep(part: usize) {
    let faults: BTreeSet<String> = stencils_of(part).flat_map(|stencil| saved(stencil, &VARIANTS)).collect();
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.into_iter().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_parts_of_the_sweep_hold_every_stencil_once() {
    assert_eq!(TESTED_PARTS, (0..SWEEP_PARTS).collect::<Vec<_>>(), "a test for each part of the sweep");
    let held: Vec<&str> = (0..SWEEP_PARTS).flat_map(stencils_of).map(|stencil| stencil.id).collect();
    let shipped: BTreeSet<&str> = stencils().iter().map(|stencil| stencil.id).collect();
    assert_eq!(held.len(), shipped.len(), "no stencil is in two parts");
    assert_eq!(held.into_iter().collect::<BTreeSet<_>>(), shipped, "the parts hold the stencils there are");
}

#[test]
fn a_drop_of_a_shape_whose_later_section_is_written_first_saves_the_geometry_in_order() {
    let mut faults = BTreeSet::new();
    for id in DROPPED_OUT_OF_ORDER {
        let stencil = stencils().iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no stencil {id}"));
        faults.extend(saved(stencil, &["vsdx"]));
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.into_iter().collect::<Vec<_>>().join("\n"));
}

/// The XML of the shape numbered `id` in the part of the first page.
fn shape_of(bytes: &[u8], id: &str) -> String {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let page = String::from_utf8(package.part(concat!("/vis", "io/pages/page1.xml")).unwrap().to_vec()).unwrap();
    let start = page.find(&format!("<Shape ID=\"{id}\"")).unwrap_or_else(|| panic!("no shape {id}: {page}"));
    let rest = &page[start..];
    rest[..rest.find("</Shape>").unwrap()].to_owned()
}

/// A `Geometry` section numbered `ix` with one row.
fn geometry(ix: u32) -> String {
    format!(
        r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="0"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#
    )
}

#[test]
fn a_file_whose_geometry_stands_out_of_order_is_saved_as_it_was_where_no_edit_touches_it() {
    let cell = |name: &str, value: &str| format!(r#"<Cell N="{name}" V="{value}"/>"#);
    let frame: String = [("PinX", "2"), ("PinY", "2"), ("Width", "1"), ("Height", "1")].map(|(n, v)| cell(n, v)).concat();
    let sections: String = [2, 0, 1].map(geometry).concat();
    let shapes = format!(r#"<Shape ID="5" Type="Shape">{frame}{sections}</Shape><Shape ID="6" Type="Shape">{frame}{}</Shape>"#, geometry(0));
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "First").shapes(&shapes)).build();
    let dir = Dir::new();
    let path = dir.path("a.vsdx");
    std::fs::write(&path, &bytes).unwrap();
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({ "path": path }));
    let words = opened["file"]["warnings"].to_string();
    assert!(words.contains("do not number upward"), "the file is the one out of order: {words}");
    let before = shape_of(&bytes, "5");
    run(&mut s, "shape.move", json!({ "ids": [6], "dx": 1.0, "dy": 0.0 }));
    run(&mut s, "file.save", json!({}));
    let saved = std::fs::read(&path).unwrap();
    assert_ne!(shape_of(&saved, "6"), shape_of(&bytes, "6"), "the other shape moved");
    assert_eq!(shape_of(&saved, "5"), before);
}
