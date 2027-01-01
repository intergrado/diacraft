//! The dimensions of both dimensioning stencils on a page in US units through a file (S-R13, SV7): their sizes, their figures, their words and the page
//! default are the same when the drawing is opened again, and Set As Page Default goes on from there.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::stencil::builtin_stencil;
use serde_json::json;

use super::dimension_sets::words;
use super::drawing::Drawing;
use super::drop_sizes::{self, Page};
use super::reader::Reader;
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// The masters that the two stencils list, Architectural's own first.
fn masters() -> Vec<&'static str> {
    let stencils = ["dimensioning-architectural", "dimensioning-engineering"];
    let listed: BTreeSet<&str> = stencils.iter().flat_map(|id| builtin_stencil(id).unwrap().listed().map(|master| master.id)).collect();
    listed.into_iter().collect()
}

fn page_id(doc: &Document) -> u32 {
    doc.pages.get(0).unwrap().id
}

/// A dimension as a person sees it: its width and height in inches, its figure and its words.
fn seen(doc: &Document, at: usize) -> (f64, f64, Drawing, Vec<String>) {
    let shape = ShapeRef::top(Owner::Page(page_id(doc)), u32::try_from(at).unwrap());
    let reader = Reader::new(doc, std::slice::from_ref(&shape));
    let number = |name: &str| reader.worked.number_at(&reader.res, &SheetRef::Shape(shape.clone()), &CellAddr::direct(name)).unwrap();
    (number("Width"), number("Height"), reader.drawing(), words(doc, at))
}

/// The page default: the places of the precision, the unit and the units display.
fn page_default(doc: &Document) -> [Option<f64>; 3] {
    let sheet = &doc.page(page_id(doc)).unwrap().sheet;
    ["LPrec", "LUnits", "ShowUnits"].map(|row| match sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(row), "Value")) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number),
        _ => None,
    })
}

#[test]
fn the_us_dimensions_and_the_page_default_are_the_same_in_each_format() {
    let masters = masters();
    assert_eq!(masters.len(), 37, "26 of Engineering and 11 of Architectural's own");
    let mut s = drop_sizes::blank(Page::Us);
    let page = page_id(s.document().unwrap());
    for master in &masters {
        run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 5.5}));
    }
    let see = |doc: &Document| -> Vec<_> { (0..masters.len()).map(|at| seen(doc, at)).collect() };
    let (made, default) = (see(s.document().unwrap()), page_default(s.document().unwrap()));
    assert_eq!(default, [2.0, 1.0, 1.0].map(Some), "Architectural's came first");
    let dir = Dir::new();
    for name in ["forms.vsdx", "forms.odg", "forms.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        assert_eq!(check_session(&back), Ok(()), "{name}");
        assert_eq!(page_default(back.document().unwrap()), default, "{name}");
        let again = see(back.document().unwrap());
        for (master, (was, is)) in masters.iter().zip(made.iter().zip(&again)) {
            assert!(
                (was.0 - is.0).abs() < 1.0e-6 && (was.1 - is.1).abs() < 1.0e-6,
                "{name}: {master} is {} by {}, not {} by {}",
                is.0,
                is.1,
                was.0,
                was.1
            );
            assert!(was.2.alike(&is.2), "{name}: {master} is drawn otherwise");
            assert_eq!(was.3, is.3, "{name}: {master}");
        }
        // The page default goes on: one Horizontal gives all of them its precision and its unit.
        let page = page_id(back.document().unwrap());
        let at = masters.iter().position(|master| *master == "dimensioning-engineering.horizontal").unwrap();
        let id = back.document().unwrap().pages.get(0).unwrap().shapes.get(at).unwrap().id;
        let rows =
            json!([{"row": "Precision", "value": "0.0"}, {"row": "Units", "value": "Centimeters"}, {"row": "UnitsDisplay", "value": "Show Units"}]);
        run(&mut back, "shapedata.set", json!({"id": id, "page": page, "values": rows}));
        run(&mut back, "shape.run_action", json!({"id": id, "page": page, "row": "SetAsPageDefault"}));
        assert_eq!(page_default(back.document().unwrap()), [1.0, 7.0, 1.0].map(Some), "{name}");
        let other = masters.iter().position(|master| *master == "dimensioning-architectural.horizontal").unwrap();
        assert_eq!(words(back.document().unwrap(), other), ["2.5cm."], "{name}: Architectural's follows");
    }
}
