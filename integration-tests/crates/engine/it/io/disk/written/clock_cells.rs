//! A cell that tells the time holds the time of the save in a VSDX file: in the built-in masters, in the fields of a text and in the cells that a person types. A stored 0 shows as 30 December 1899
//! in a date field of a page that is not open at first. A value that the file holds already stays.

use std::collections::BTreeSet;

use diacraft_doc::{Document, FormulaSlot, ShapeList, ShapeType};
use diacraft_engine::stencil::{MasterSpec, Units, all_masters, ensure_master_in};
use diacraft_testkit::package::{MasterSpec as MasterPart, PageSpec, VsdxBuilder};
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, PINNED, opened, pinned};

macro_rules! parts {
    ($($name:ident: $part:expr,)*) => {
        $(
            #[test]
            fn $name() {
                sweep($part);
            }
        )*
    };
}

/// The number of parts the sweep over the catalogue is split in, so that each test is short.
const PARTS: usize = 8;

/// The time of the pinned clock, as a date cell holds it.
const SAVED: &str = "2030-03-17T17:46:40";

/// The functions that answer with a time.
const CLOCK: [&str; 5] = ["NOW", "DOCCREATION", "DOCLASTEDIT", "DOCLASTSAVE", "DOCLASTPRINT"];

/// A cell of a shape that calls the clock.
#[derive(Clone, Debug, PartialEq)]
struct Told {
    formula: String,
    value: Option<String>,
    unit: Option<String>,
}

fn told(formula: &str, value: Option<&str>, unit: Option<&str>) -> Told {
    Told { formula: formula.to_owned(), value: value.map(str::to_owned), unit: unit.map(str::to_owned) }
}

/// The cells of the shapes of `d` that call the clock, those of the masters first.
fn clock_cells(d: &Document) -> Vec<Told> {
    let lists = d.masters.iter().map(|master| &master.shapes).chain(d.pages.iter().map(|page| &page.shapes));
    lists.flat_map(clock_cells_in).collect()
}

fn clock_cells_in(list: &ShapeList) -> Vec<Told> {
    let mut out = Vec::new();
    for (shape, _) in list.walk() {
        let rows = shape.sheet.sections.iter().flat_map(|section| section.rows.iter().map(|row| &row.cells));
        for cell in std::iter::once(&shape.sheet.cells).chain(rows).flat_map(|cells| cells.values()) {
            if let FormulaSlot::Local(formula) = &cell.formula
                && formula.calls_any(&CLOCK)
            {
                out.push(told(&formula.source, cell.value.as_ref().map(|value| value.text()), cell.unit.as_deref()));
            }
        }
    }
    out
}

fn file_of(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

/// The shapes of the masters of `d`, at every depth, that have no kind and are no deletion marker.
fn unkind_shapes(d: &Document) -> Vec<String> {
    let mut out = Vec::new();
    for master in d.masters.iter() {
        for (shape, _) in master.shapes.walk() {
            if !shape.del && shape.kind == ShapeType::Unspecified {
                out.push(format!("{}:{}", master.id, shape.id));
            }
        }
    }
    out
}

fn sweep(part: usize) {
    let mut clocked: Vec<(&MasterSpec, Units)> = Vec::new();
    let mut checked = 0_usize;
    for spec in all_masters().skip(part).step_by(PARTS) {
        for units in [Units::Us, Units::Metric] {
            let mut d = Document::empty();
            ensure_master_in(&mut d, spec, units).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
            let unkind = unkind_shapes(&d);
            assert!(unkind.is_empty(), "{} in {units:?} holds shapes without a kind: {unkind:?}", spec.id);
            if !clock_cells(&d).is_empty() {
                clocked.push((spec, units));
            }
        }
        checked += 1;
    }
    assert!(checked > 200, "the sweep looked at the masters: {checked}");
    let dir = Dir::new();
    let mut wrong = Vec::new();
    for (spec, units) in clocked {
        let mut s = pinned();
        s.edit("bring a master", |d| {
            ensure_master_in(d, spec, units).unwrap();
            Ok(())
        })
        .unwrap();
        run(&mut s, "file.save_as", json!({ "path": dir.path("master.vsdx") }));
        for cell in clock_cells(&file_of(&dir, "master.vsdx")) {
            if cell.value.as_deref().is_none_or(|value| value == "0") || (cell.formula == "NOW()" && cell != told("NOW()", Some(SAVED), Some("DATE")))
            {
                wrong.push(format!("{} in {units:?}: {cell:?}", spec.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{} masters:\n{}", wrong.len(), wrong.join("\n"));
}

parts! {
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_1: 0,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_2: 1,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_3: 2,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_4: 3,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_5: 4,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_6: 5,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_7: 6,
    every_master_that_tells_the_time_holds_the_time_of_the_save_part_8: 7,
}

#[test]
fn the_date_of_a_chart_title_is_the_time_of_the_save_that_first_wrote_it() {
    for master in ["orgchart.title-date", "orgchart-shaded.title-date"] {
        for units in [Units::Us, Units::Metric] {
            let dir = Dir::new();
            let mut s = pinned();
            s.edit("bring the master", |d| {
                let spec = all_masters().find(|spec| spec.id == master).unwrap();
                ensure_master_in(d, spec, units).unwrap();
                Ok(())
            })
            .unwrap();
            run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0}));
            let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("title.vsdx") }));
            assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{master}: {saved}");
            let first = clock_cells(&file_of(&dir, "title.vsdx"));
            assert!(!first.is_empty(), "{master}: the title has a date");
            assert!(first.iter().all(|cell| *cell == told("NOW()", Some(SAVED), Some("DATE"))), "{master} in {units:?}: {first:?}");

            // A day later a save with no edit writes the same file, and one after an edit keeps the date that the file holds.
            let bytes = dir.read("title.vsdx");
            s.pin_clock(Some(PINNED + 86_400));
            run(&mut s, "file.save", json!({}));
            assert!(dir.read("title.vsdx") == bytes, "{master}: a save with no edit writes the bytes it wrote");
            run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
            run(&mut s, "file.save", json!({}));
            assert_eq!(clock_cells(&file_of(&dir, "title.vsdx")), first, "{master}: the value of the file stays");
        }
    }
}

/// A save is not told which page is on view, and a file says that its first page is.
#[test]
fn a_title_on_each_of_three_pages_holds_the_date() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let first = s.document().unwrap().pages.get(0).unwrap().id;
    // A drop on a US page brings the master of that size: the stencil's master is there twice.
    let second = run(&mut s, "page.add", json!({"name": "Second", "like": first}))["id"].clone();
    run(&mut s, "page.units", json!({"page": second, "units": "IN"}));
    run(&mut s, "page.add", json!({"name": "Third", "like": first}));
    let pages: Vec<u32> = s.document().unwrap().pages.iter().map(|page| page.id).collect();
    for (page, master) in pages.iter().zip(["orgchart.title-date", "orgchart.title-date", "orgchart-shaded.title-date"]) {
        run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 5.0}));
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path("pages.vsdx") }));
    let file = file_of(&dir, "pages.vsdx");
    assert_eq!(file.pages.len(), 3);
    let held = clock_cells(&file);
    assert!(held.iter().all(|cell| cell.value.as_deref() == Some(SAVED)), "a master or a page holds no other value: {held:?}");
    let masters: BTreeSet<u32> = file.pages.iter().flat_map(|page| page.shapes.iter()).filter_map(|shape| shape.master).collect();
    assert_eq!(masters.len(), 3, "two sizes of the one title and the title of another stencil");
    for page in file.pages.iter() {
        let master = page.shapes.iter().find_map(|shape| shape.master).unwrap();
        let dates = clock_cells_in(&file.master(master).unwrap().shapes);
        assert_eq!(dates, [told("NOW()", Some(SAVED), Some("DATE"))], "the title of the page {:?}", page.name);
    }
}

#[test]
fn a_cell_that_a_person_types_holds_what_it_reads_at_the_save() {
    let dir = Dir::new();
    let mut s = pinned();
    let id = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}))["id"].clone();
    run(&mut s, "sheet.add_section", json!({"id": id, "page": 1, "section": "User"}));
    let typed = ["NOW()", "NOW()+1", "YEAR(NOW())", "DOCLASTSAVE()", "DOCLASTEDIT()", "DOCLASTPRINT()"];
    for (name, formula) in ["A", "B", "C", "D", "E", "F"].into_iter().zip(typed) {
        run(&mut s, "sheet.add_row", json!({"id": id, "page": 1, "section": "User", "name": name}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": format!("User.{name}.Value"), "formula": formula}));
    }
    let before = clock_cells(s.document().unwrap());
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("typed.vsdx") }));
    assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{saved}");
    let found = clock_cells(&file_of(&dir, "typed.vsdx"));
    let values: Vec<(&str, Option<&str>)> = found.iter().map(|cell| (cell.formula.as_str(), cell.value.as_deref())).collect();
    let never_printed = before.iter().find(|cell| cell.formula == "DOCLASTPRINT()").unwrap().value.as_deref();
    let expected = [Some(SAVED), Some("2030-03-18T17:46:40"), Some("2030"), Some(SAVED), Some(SAVED), never_printed];
    assert_eq!(values, typed.into_iter().zip(expected).collect::<Vec<_>>());
}

#[test]
fn a_cell_that_the_file_holds_with_no_time_stays_as_the_file_has_it() {
    let field = |value: &str| {
        format!(
            r#"<Section N="Field"><Row IX="0"><Cell N="Value" {value}F="NOW()"/><Cell N="Format" V="{{{{MM}}}}" U="STR"/><Cell N="Type" V="5"/></Row></Section><Text><fld IX="0">old</fld></Text>"#
        )
    };
    let size = r#"<Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#;
    let shapes = format!(
        r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>{size}{}</Shape><Shape ID="2" Type="Shape" Master="1"><Cell N="PinX" V="5"/><Cell N="PinY" V="5"/></Shape>"#,
        field(r#"V="0" "#)
    );
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shapes);
    let master = MasterPart::new(1, "Date").shapes(&format!(r#"<Shape ID="5" Type="Shape">{size}{}</Shape>"#, field("")));
    let dir = Dir::new();
    let path = dir.write("held.vsdx", &VsdxBuilder::new().master(master).page(page).build());
    let held = [told("NOW()", None, None), told("NOW()", Some("0"), None)];
    assert_eq!(clock_cells(&file_of(&dir, "held.vsdx")), held);
    let mut s = opened(&path);
    run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "PinX", "formula": "3 in"}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(clock_cells(&file_of(&dir, "held.vsdx")), held, "no edit touched the dates");
}
