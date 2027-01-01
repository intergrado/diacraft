//! The weld symbols and the tolerance symbols are as large on paper on every page: their master has no scale, and `Width` and `Height` are the size on
//! paper times the page's `DrawingScale` over its `PageScale`. Within the range of eight nothing is written and the formula is worked out on
//! the page; beyond it the drop writes the value times the ratio, so both come to the same size on paper. `page_formula/symbols.tsv` says which
//! masters of the two stencils do so, by the units of the page.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, RawAttrs, Resolver, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::snap::{DropMaster, drop_preview};
use diacraft_engine::stencil::{builtin_stencil, find_master};
use diacraft_testkit_base::tsv;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::id_of;
use crate::draw::shapes::edit_foreign::Dir;
use crate::{check_session, run};

/// Every master of the two stencils on a page of 1:1, and what a drop on a page of another scale keeps.
const SYMBOLS: &str = include_str!("page_formula/symbols.tsv");

/// The stencils of the table.
const STENCILS: [&str; 2] = ["me-gdt", "me-welding-symbols"];

/// The one master that keeps its metric size on a US page, in millimetres: the table has the US one that was read.
const KEEPS_ITS_METRIC_SIZE: (&str, (f64, f64)) = ("me-gdt.diameter", (4.0, 5.0));

/// The scales of a US and of a metric page, in drawing units to one on paper: 1 to 1, one within the range of eight, and beyond it, where every master keeps its size on paper.
const US_SCALES: [f64; 3] = [1.0, 4.0, 48.0];
const METRIC_SCALES: [f64; 3] = [1.0, 5.0, 10.0];

/// The range of eight.
const RANGE: f64 = 8.0;

/// The cells of a block of words.
const WORDS: [&str; 4] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight"];

/// Each master with its size on paper in a US drawing, in inches.
const MASTERS: [(&str, (f64, f64)); 2] = [("me-welding-symbols.fillet", (0.25, 0.25)), ("me-gdt.1-datum-frame", (1.5, 0.25))];

/// A blank US drawing, or the US Part and Assembly Drawing of 1 to 4.
#[derive(Clone, Copy, Debug)]
enum Start {
    Blank,
    Template,
}

/// A row of the table: the master, the units of its page, its size in inches (the length alone for a line) and whether it keeps its size on paper within the range of eight.
struct Symbol {
    master: &'static str,
    units: &'static str,
    size: (f64, Option<f64>),
    on_paper: bool,
}

fn drawing(start: Start) -> (Session, u32) {
    let mut s = Session::isolated();
    let params = match start {
        Start::Blank => json!({"units": "us"}),
        Start::Template => json!({"template": "part_and_assembly_drawing", "units": "us"}),
    };
    run(&mut s, "file.new", params);
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    (s, page)
}

pub(super) fn dropped(s: &mut Session, page: u32, master: &str) -> (ShapeRef, Json) {
    let answer = run(s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 4.0, "snap": false}));
    let at = s.document().unwrap().find_shape(Owner::Page(page), id_of(&answer)).unwrap();
    (at, answer)
}

pub(super) fn value(d: &Document, at: &ShapeRef, name: &str) -> f64 {
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("{name} holds no number"))
}

/// Whether the shape holds no `name` of its own, or one that follows the master's formula.
fn follows_the_master(d: &Document, at: &ShapeRef, name: &str) -> bool {
    d.shape(at).unwrap().sheet.cell(name).is_none_or(|c| matches!(c.formula, FormulaSlot::Inherit))
}

fn assert_size(what: &str, d: &Document, at: &ShapeRef, (width, height): (f64, f64)) {
    let got = (value(d, at, "Width"), value(d, at, "Height"));
    assert!((got.0 - width).abs() <= 1.0e-9 && (got.1 - height).abs() <= 1.0e-9, "{what}: {got:?}, want {:?}", (width, height));
}

#[test]
fn a_weld_symbol_and_a_datum_frame_are_their_size_on_paper_on_a_us_page_without_a_scale() {
    for (master, size) in MASTERS {
        let (mut s, page) = drawing(Start::Blank);
        let (at, _) = dropped(&mut s, page, master);
        assert_size(master, s.document().unwrap(), &at, size);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_weld_symbol_and_a_datum_frame_follow_the_scale_of_the_part_and_assembly_drawing() {
    for (master, (width, height)) in MASTERS {
        let (mut s, page) = drawing(Start::Template);
        let preview = drop_preview(s.document().unwrap(), page, DropMaster::Stock(find_master(master).unwrap()), (4.0, 4.0)).expect("a preview");
        let (at, answer) = dropped(&mut s, page, master);
        let d = s.document().unwrap();
        assert_size(master, d, &at, (4.0 * width, 4.0 * height));
        assert!(follows_the_master(d, &at, "Width") && follows_the_master(d, &at, "Height"), "{master}: nothing is written");
        assert!((answer["width"].as_f64().unwrap() - width).abs() <= 1.0e-9, "{master}: the answer is in paper inches: {answer}");
        assert!((preview.width() - width).abs() <= 1.0e-9 && (preview.height() - height).abs() <= 1.0e-9, "{master}: the outline");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// Beyond the range of eight the drop writes the value times the ratio, as for every master without a scale.
#[test]
fn a_weld_symbol_and_a_datum_frame_are_written_on_a_page_of_1_to_96() {
    for (master, (width, height)) in MASTERS {
        let (mut s, page) = drawing(Start::Blank);
        run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": 96.0}));
        let (at, _) = dropped(&mut s, page, master);
        let d = s.document().unwrap();
        assert_size(master, d, &at, (96.0 * width, 96.0 * height));
        assert!(!follows_the_master(d, &at, "Width") && !follows_the_master(d, &at, "Height"), "{master}: written");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_person_resizes_a_weld_symbol_and_a_datum_frame_to_a_plain_size() {
    for (master, _) in MASTERS {
        let (mut s, page) = drawing(Start::Template);
        let (at, answer) = dropped(&mut s, page, master);
        // `shape.resize` takes inches on paper: on this page of 1 to 4 the cells hold four times as many.
        run(&mut s, "shape.resize", json!({"id": id_of(&answer), "page": page, "x": 4.0, "y": 4.0, "width": 8.0, "height": 2.0}));
        let d = s.document().unwrap();
        assert_size(master, d, &at, (32.0, 8.0));
        for name in ["Width", "Height"] {
            assert!(
                d.shape(&at).unwrap().sheet.cell(name).is_some_and(|c| matches!(c.formula, FormulaSlot::Absent)),
                "{master}: {name} is a plain value"
            );
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_saved_and_reopened_vsdx_keeps_the_formula_of_the_size() {
    for (master, (width, height)) in MASTERS {
        let (mut s, page) = drawing(Start::Template);
        let (_, answer) = dropped(&mut s, page, master);
        let id = id_of(&answer);
        let dir = Dir::new();
        let path = dir.path("a.vsdx");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let d = back.document().unwrap();
        let page = d.pages.iter().find(|p| !p.background).unwrap().id;
        let at = d.find_shape(Owner::Page(page), id).unwrap();
        assert_size(master, d, &at, (4.0 * width, 4.0 * height));
        let master_id = d.shape(&at).unwrap().master.unwrap();
        let shape = d.master(master_id).unwrap().shapes.iter().next().unwrap();
        for name in ["Width", "Height"] {
            let formula = match &shape.sheet.cell(name).unwrap().formula {
                FormulaSlot::Local(formula) => formula.source.to_string(),
                other => panic!("{master}: {name} holds no formula after reopening: {other:?}"),
            };
            assert!(formula.contains("ThePage!DrawingScale/ThePage!PageScale"), "{master}: {name}: {formula}");
        }
    }
}

fn symbols() -> Vec<Symbol> {
    let read = |row: tsv::Row| {
        let [master, units] = ["master", "page"].map(|name| &*Box::leak(row.get(name).to_owned().into_boxed_str()));
        let inches = |n: f64| if units == "metric" { n / 25.4 } else { n };
        let mut size = (inches(row.f64("width")), (row.get("height") != "-").then(|| inches(row.f64("height"))));
        if (master, units) == (KEEPS_ITS_METRIC_SIZE.0, "us") {
            size = (KEEPS_ITS_METRIC_SIZE.1.0 / 25.4, Some(KEEPS_ITS_METRIC_SIZE.1.1 / 25.4));
        }
        let on_paper = match row.get("keeps") {
            "paper" => true,
            "drawing" => false,
            other => panic!("{master} keeps {other}"),
        };
        Symbol { master, units, size, on_paper }
    };
    tsv::rows(SYMBOLS).into_iter().map(read).collect()
}

/// A blank page of `units` at 1 to `scale` with `master` on it.
pub(super) fn on_a_page(units: &str, scale: f64, master: &str) -> (Session, ShapeRef) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    if scale != 1.0 {
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": scale}));
    }
    let (at, _) = dropped(&mut s, 1, master);
    (s, at)
}

/// The size of the shape on the page: the width and the height, or the distance between the ends of a line.
fn size(d: &Document, at: &ShapeRef, is_line: bool) -> (f64, Option<f64>) {
    if is_line {
        let ends = ["BeginX", "BeginY", "EndX", "EndY"].map(|name| value(d, at, name));
        return ((ends[2] - ends[0]).hypot(ends[3] - ends[1]), None);
    }
    (value(d, at, "Width"), Some(value(d, at, "Height")))
}

/// The table holds each master of the two stencils once for each kind of page.
#[test]
fn the_table_of_symbols_holds_both_stencils_whole() {
    let listed: BTreeSet<(&str, &str)> = symbols().iter().map(|row| (row.master, row.units)).collect();
    let masters = STENCILS.into_iter().flat_map(|stencil| builtin_stencil(stencil).unwrap().masters()).map(|master| master.id);
    let wanted: BTreeSet<(&str, &str)> = masters.flat_map(|master| [(master, "metric"), (master, "us")]).collect();
    assert_eq!(listed, wanted);
    assert_eq!(symbols().len(), listed.len(), "each once");
}

/// A symbol has the size on paper that was read, on a page without a scale and on one of 1 to 4 or 1 to 5; a callout and the others that the table says to shrink do so.
#[test]
fn every_welding_and_tolerance_symbol_keeps_what_the_table_says_on_a_page_of_any_scale() {
    let mut wrong = Vec::new();
    for Symbol { master, units, size: (width, height), on_paper } in symbols() {
        let mut first = None;
        for scale in if units == "us" { US_SCALES } else { METRIC_SCALES } {
            let (s, at) = on_a_page(units, scale, master);
            let got = size(s.document().unwrap(), &at, height.is_none());
            // What one inch on paper of the master is in drawing units on this page.
            let times = if on_paper || scale > RANGE { scale } else { 1.0 };
            let one = *first.get_or_insert(got);
            let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-9 * scale;
            let read = |a: f64, b: f64| super::close(a / times * 25.4, b * 25.4);
            let is_right = near(got.0, one.0 * times) && got.1.zip(one.1).is_none_or(|(a, b)| near(a, b * times));
            let is_as_read = read(got.0, width) && got.1.zip(height).is_none_or(|(a, b)| read(a, b));
            if !is_right || !is_as_read {
                wrong.push(format!("{units} {master} at 1:{scale}: {got:?} in, {one:?} in at 1:1, read {width} by {height:?} on paper"));
            }
            assert_eq!(check_session(&s), Ok(()), "{units} {master} at 1:{scale}");
        }
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}

/// The places of the shape's handles and of its words, by name, with the lengths of its `User` rows: what the figure keeps besides its box.
fn places(d: &Document, at: &ShapeRef) -> BTreeMap<String, f64> {
    let (resolver, sheet) = (Resolver::new(d), SheetRef::Shape(at.clone()));
    let mut found: BTreeMap<String, f64> = WORDS
        .into_iter()
        .filter_map(|name| Some((name.to_owned(), number(resolver.resolve(&sheet, &CellAddr::direct(name))?.value.cell?)?)))
        .collect();
    for section in ["Control", "User"] {
        for key in resolver.effective_sections(&sheet, section).unwrap_or_default() {
            for (nth, row) in resolver.effective_rows(&sheet, &key).unwrap_or_default().iter().enumerate() {
                for (cell, held) in &row.cells {
                    let is_length = held.formula.cell.or(held.value.cell).is_some_and(|cell| matches!(cell.unit.as_deref(), Some("IN" | "MM")));
                    if let Some(length) = held.value.cell.filter(|_| is_length).and_then(number) {
                        found.insert(format!("{section} {nth} {}", cell.as_str()), length);
                    }
                }
            }
        }
    }
    found
}

fn number(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(Value::number)
}

/// A handle that keeps its distance from the box, a block of words outside it and a radius are lengths on paper too: they go with the box, not with the drawing.
#[test]
fn the_handles_and_the_words_of_a_symbol_go_with_its_size_on_paper() {
    let (mut wrong, mut handles) = (Vec::new(), 0);
    for Symbol { master, units, .. } in symbols().into_iter().filter(|row| row.on_paper) {
        let [one, scale, beyond] = if units == "us" { US_SCALES } else { METRIC_SCALES };
        let (s, at) = on_a_page(units, one, master);
        let wanted = places(s.document().unwrap(), &at);
        handles += wanted.keys().filter(|name| name.starts_with("Control")).count();
        for scale in [scale, beyond] {
            let (s, at) = on_a_page(units, scale, master);
            let got = places(s.document().unwrap(), &at);
            assert!(got.keys().eq(wanted.keys()), "{units} {master} at 1:{scale}: {got:?}");
            // Words measured on another page differ by what their letters do.
            let apart = |name: &String, a: f64, b: f64| (a - b * scale).abs() > if name.starts_with("Txt") { 1.0e-4 * scale } else { 1.0e-8 * scale };
            let others =
                got.iter().filter(|(name, at)| apart(name, **at, wanted[*name])).map(|(name, at)| format!("{name} {at}, {} at 1:1", wanted[name]));
            wrong.extend(others.map(|other| format!("{units} {master} at 1:{scale}: {other}")));
        }
    }
    assert!(handles > 0, "no symbol has a handle");
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}

/// What a drawing of the release before holds: the symbol with a plain size, under the identity it had then. It stays as it is on a page of 1 to 5, and a drop beside it brings the master
/// of today, whose size is the one on paper.
#[test]
fn an_older_drawing_keeps_its_symbol_and_a_new_drop_brings_the_master_of_today() {
    const OLDER: &str = "{D1AC03DA-0000-4000-8000-000000000007}";
    const SIDE: f64 = 5.0 / 25.4;
    let (mut s, _) = on_a_page("metric", 1.0, "me-welding-symbols.v-groove");
    s.edit("An older master", |doc| {
        let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
        let pairs = master.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { OLDER.to_owned() } else { value.to_owned() }));
        master.raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
        let sheet = Arc::make_mut(&mut Arc::make_mut(master.shapes.get_mut(0).unwrap()).sheet);
        for name in ["Width", "Height"] {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(SIDE).unwrap()).with_unit("MM")).unwrap();
        }
        Ok(())
    })
    .unwrap();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 5.0}));
    let (new, _) = dropped(&mut s, 1, "me-welding-symbols.v-groove");
    let d = s.document().unwrap();
    let old = ShapeRef::top(Owner::Page(1), 0);
    assert_size("the older symbol", d, &old, (SIDE, SIDE));
    assert_size("the new one", d, &new, (5.0 * SIDE, 5.0 * SIDE));
    let identity = |at: &ShapeRef| d.master(d.shape(at).unwrap().master.unwrap()).unwrap().raw.get("BaseID").unwrap().to_owned();
    assert_eq!(identity(&old), OLDER);
    assert_ne!(identity(&new), OLDER);
    assert_eq!(d.masters.len(), 2);
}
