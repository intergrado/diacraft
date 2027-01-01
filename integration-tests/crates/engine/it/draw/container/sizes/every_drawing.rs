//! Select All and a small move there and back in every template and every sample: each shape has the size and the place it had. A connector may take another way between the shapes, which is the
//! router's, so it is not compared.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::drawings::{Frame, all, frame, is_same};
use crate::draw::shapes::edit::doc;
use crate::{for_a_sweep, run};

/// How far the shapes go, in inches.
const STEP: f64 = 0.01;

/// The shapes of a page that are no line.
fn boxes(d: &Document, page: u32) -> BTreeMap<u32, Frame> {
    let lines: BTreeSet<u32> =
        d.page(page).unwrap().shapes.iter().filter(|shape| shape.sheet.cell("BeginX").is_some()).map(|shape| shape.id).collect();
    all(d, page).into_iter().filter(|id| !lines.contains(id)).map(|id| (id, frame(d, page, id))).collect()
}

/// The shapes of a page that a move of all takes: not one whose own place a GUARD holds, for which the command is refused.
fn movable(d: &Document, page: u32) -> Vec<u32> {
    let resolver = Resolver::new(d);
    let is_guarded = |id: u32| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
        ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"].iter().any(|cell| {
            let found = resolver.resolve(&sheet, &CellAddr::direct(cell)).and_then(|found| found.formula.cell);
            found.and_then(|cell| cell.formula.text()).is_some_and(|text| text.contains("GUARD("))
        })
    };
    all(d, page).into_iter().filter(|id| !is_guarded(*id)).collect()
}

/// Opens the drawing that `params` makes, moves all of each page there and back, and says what is not as it was.
fn changed(params: &Json) -> (usize, Vec<String>) {
    let mut s = Session::isolated();
    run(for_a_sweep(&mut s), "file.new", params.clone());
    let pages: BTreeSet<u32> = doc(&s).pages.iter().map(|page| page.id).collect();
    let (mut seen, mut out) = (0, Vec::new());
    for page in pages {
        let (was, ids) = (boxes(doc(&s), page), movable(doc(&s), page));
        if ids.is_empty() {
            continue;
        }
        run(&mut s, "shape.move", json!({"page": page, "ids": ids, "dx": STEP, "dy": 0.0}));
        let there = boxes(doc(&s), page);
        run(&mut s, "shape.move", json!({"page": page, "ids": ids, "dx": -STEP, "dy": 0.0}));
        let back = boxes(doc(&s), page);
        seen += was.len();
        for (id, (size, middle)) in &was {
            if !is_same(there[id].0, *size) || !is_same(back[id].0, *size) || !is_same(back[id].1, *middle) {
                out.push(format!("{params}: page {page}, shape {id}: {size:?} at {middle:?}, then {:?}, then {:?}", there[id], back[id]));
            }
        }
    }
    (seen, out)
}

/// What a list command names under `key`.
fn listed(command: &str, key: &str) -> Vec<Json> {
    let mut s = Session::isolated();
    run(&mut s, command, json!({}))[key].as_array().unwrap().clone()
}

/// The drawings that a template makes: one for each of its variants, or its own.
fn made_by(template: &Json) -> Vec<Json> {
    let own = json!({"units": "us", "template": template["id"]});
    let Some(variants) = template["variant_choices"].as_array() else { return vec![own] };
    variants.iter().map(|variant| json!({"units": "us", "template": template["id"], "variant": variant["id"]})).collect()
}

/// Checks that nothing changed in `drawings`, and that they hold `at_least` so many shapes: most templates open an empty page.
fn check(drawings: &[Json], at_least: usize) {
    let (mut seen, mut wrong) = (0, Vec::new());
    for params in drawings {
        let (count, found) = changed(params);
        seen += count;
        wrong.extend(found);
    }
    assert_eq!(wrong, Vec::<String>::new());
    assert!(seen >= at_least, "{seen} shapes of {} drawings were moved", drawings.len());
}

#[test]
fn every_shape_of_every_template_comes_back_from_a_move_of_all() {
    let drawings: Vec<Json> = listed("template.list", "templates").iter().flat_map(made_by).collect();
    check(&drawings, 100);
}

#[test]
fn every_shape_of_every_sample_comes_back_from_a_move_of_all() {
    let drawings: Vec<Json> = listed("sample.list", "samples").iter().map(|sample| json!({"units": "us", "sample": sample["id"]})).collect();
    check(&drawings, 50);
}
