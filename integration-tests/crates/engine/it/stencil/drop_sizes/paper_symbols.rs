//! The other masters that are as large on paper on every page: symbols, notes and title blocks. `page_formula/paper_symbols.tsv` says which on a US page and
//! `page_formula/paper_symbols_metric.tsv` which on a metric one, and which side of the others does so. The Activity box, the labels of the space plan and the Note of UML are never
//! lower than their words need at their width.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RawAttrs, RowKey, ShapeRef, SheetRef, Value};
use diacraft_engine::stencil::{builtin_stencil, find_master};
use diacraft_testkit_base::tsv;
use serde_json::json;

use super::page_formula::{dropped, on_a_page, value};
use crate::{check_session, run};

const US: Table = Table { units: "us", text: include_str!("page_formula/paper_symbols.tsv"), unit: 1.0, near: 0.002 };

/// The metric table gives millimetres.
const METRIC: Table = Table { units: "metric", text: include_str!("page_formula/paper_symbols_metric.tsv"), unit: 1.0 / 25.4, near: 0.05 / 25.4 };

/// The range of eight: beyond it every master keeps its size on paper.
const RANGE: f64 = 8.0;

/// The stencils whose every master, but those a table says keep their size in the drawing, is as large on paper on every page.
const WHOLE_US: [&str; 5] =
    ["ee-analog-digital-logic", "ee-composite-assemblies", "ee-fundamental-items-classic", "ee-maintenance-symbols", "house-of-quality"];

const WHOLE_METRIC: [&str; 8] = [
    "ee-analog-digital-logic",
    "ee-composite-assemblies",
    "ee-fundamental-items-classic",
    "ee-maintenance-symbols",
    "ee-maps-charts",
    "ee-rotating-mechanical",
    "house-of-quality",
    "plumbing",
];

/// The classifiers of UML and six callouts, whose box is as large as their words need, and so larger on a page to scale, whichever form drops.
const FOLLOW_WORDS: [&str; 10] = [
    "callouts.angled-stamp",
    "callouts.braces-with-text",
    "callouts.full-bracket-text",
    "callouts.line-with-text",
    "callouts.partial-bracket-text",
    "callouts.rounded-stamp",
    "uml-class.class",
    "uml-class.enumeration",
    "uml-class.interface",
    "uml-class.member",
];

/// Each master of the table, the size it has on paper at 1 to 1 where the table gives one, and what a drop on a page of another scale keeps.
struct Table {
    units: &'static str,
    text: &'static str,
    /// What one of the table's sizes is in inches, and how near to it a drop comes.
    unit: f64,
    near: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keeps {
    /// Both sides are lengths on paper.
    Paper,
    /// The height is a length on paper, the width one in the drawing.
    Height,
    /// Both sides are sizes in the drawing.
    Drawing,
}

struct Row {
    master: String,
    size: Option<(f64, f64)>,
    keeps: Keeps,
}

fn table(of: &Table) -> Vec<Row> {
    let read = |row: tsv::Row| {
        let master = row.get("master").to_owned();
        let size = (row.get("width") != "-").then(|| (row.f64("width") * of.unit, row.f64("height") * of.unit));
        let keeps = match row.get("keeps") {
            "paper" => Keeps::Paper,
            "height" => Keeps::Height,
            "drawing" => Keeps::Drawing,
            other => panic!("{master} keeps {other}"),
        };
        Row { master, size, keeps }
    };
    tsv::rows(of.text).into_iter().map(read).collect()
}

/// The width and the height of the shape, or the distance between the ends of a line.
fn size(d: &Document, at: &ShapeRef) -> (f64, f64) {
    if d.shape(at).unwrap().sheet.cell("BeginX").is_some() {
        let ends = ["BeginX", "BeginY", "EndX", "EndY"].map(|name| value(d, at, name));
        return ((ends[2] - ends[0]).hypot(ends[3] - ends[1]), 0.0);
    }
    (value(d, at, "Width"), value(d, at, "Height"))
}

/// The size on a page at 1 to `scale` of a master that is `one` at 1 to 1.
fn expected(keeps: Keeps, one: (f64, f64), scale: f64) -> (f64, f64) {
    if scale > RANGE {
        return (one.0 * scale, one.1 * scale);
    }
    match keeps {
        Keeps::Paper => (one.0 * scale, one.1 * scale),
        Keeps::Height => (one.0, one.1 * scale),
        Keeps::Drawing => one,
    }
}

/// Drops every master of the table on a page of 1 to 1 and of 1 to `scale`, in the table's units, and compares.
fn every_master_keeps_what_the_table_says_at(of: &Table, scale: f64) {
    let mut wrong = Vec::new();
    for Row { master, size: read, keeps } in table(of) {
        if find_master(&master).unwrap_or_else(|| panic!("no master {master}")).is_pattern_only() || FOLLOW_WORDS.contains(&master.as_str()) {
            continue;
        }
        let (s, at) = on_a_page(of.units, 1.0, &master);
        let one = size(s.document().unwrap(), &at);
        if let Some((width, height)) = read
            && ((one.0 - width).abs() > of.near || (one.1 - height).abs() > of.near)
        {
            wrong.push(format!("{master} at 1:1: {one:?} in, the table has {width} by {height}"));
        }
        let (s, at) = on_a_page(of.units, scale, &master);
        let got = size(s.document().unwrap(), &at);
        let want = expected(keeps, one, scale);
        if (got.0 - want.0).abs() > 1.0e-6 * scale || (got.1 - want.1).abs() > 1.0e-6 * scale {
            wrong.push(format!("{master} at 1:{scale}: {got:?} in, want {want:?}"));
        }
        assert_eq!(check_session(&s), Ok(()), "{master} at 1:{scale}");
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_symbol_keeps_what_the_table_says_on_a_us_page_of_1_to_4() {
    every_master_keeps_what_the_table_says_at(&US, 4.0);
}

#[test]
fn every_symbol_keeps_what_the_table_says_on_a_us_page_of_1_to_8() {
    every_master_keeps_what_the_table_says_at(&US, 8.0);
}

#[test]
fn every_symbol_keeps_its_size_on_paper_on_a_us_page_of_1_to_48() {
    every_master_keeps_what_the_table_says_at(&US, 48.0);
}

#[test]
fn every_symbol_keeps_what_the_table_says_on_a_metric_page_of_1_to_5() {
    every_master_keeps_what_the_table_says_at(&METRIC, 5.0);
}

#[test]
fn every_symbol_keeps_its_size_on_paper_on_a_metric_page_of_1_to_50() {
    every_master_keeps_what_the_table_says_at(&METRIC, 50.0);
}

/// A master added to a stencil that changes as a whole must be given its line in the table.
#[test]
fn the_tables_hold_every_master_of_the_stencils_that_change_as_a_whole() {
    let mut missing = Vec::new();
    for (of, whole) in [(&US, &WHOLE_US[..]), (&METRIC, &WHOLE_METRIC[..])] {
        let listed: Vec<String> = table(of).into_iter().map(|row| row.master).collect();
        let held = whole.iter().flat_map(|stencil| builtin_stencil(stencil).unwrap().masters()).map(|master| master.id);
        missing.extend(held.filter(|id| !listed.iter().any(|held| held == id)).map(|id| (of.units, id)));
    }
    assert!(missing.is_empty(), "{missing:?}");
}

/// The values of the size and of the pin of every member of the shape at `at`.
fn members(d: &Document, at: &ShapeRef) -> Vec<[f64; 4]> {
    let children = d.shape(at).unwrap().children.len();
    (0..u32::try_from(children).unwrap()).map(|nth| ["Width", "Height", "PinX", "PinY"].map(|name| value(d, &at.child(nth), name))).collect()
}

#[test]
fn the_members_of_a_title_block_follow_its_box_on_a_page_of_1_to_4() {
    let (one, at) = on_a_page("us", 1.0, "title-blocks.title-block-large");
    let wanted = members(one.document().unwrap(), &at);
    assert!(wanted.len() > 1, "the block has members");
    let (four, at) = on_a_page("us", 4.0, "title-blocks.title-block-large");
    let got = members(four.document().unwrap(), &at);
    assert_eq!(got.len(), wanted.len());
    for (nth, (got, wanted)) in got.iter().zip(&wanted).enumerate() {
        assert!(got.iter().zip(wanted).all(|(a, b)| (a - 4.0 * b).abs() <= 1.0e-6), "member {nth}: {got:?}, want four times {wanted:?}");
    }
}

/// The handle of a Note stands below it by a length on paper, and at a share of its width in the drawing. Its fold is a length on paper too.
#[test]
fn the_handle_and_the_fold_of_a_note_go_with_its_height_on_a_page_of_1_to_4() {
    let places = |d: &Document, at: &ShapeRef| {
        let row = |section: &str, name: &str, cell: &str| {
            let addr = CellAddr::in_row(section, None, RowKey::name(name), cell);
            diacraft_doc::Resolver::new(d)
                .resolve(&SheetRef::Shape(at.clone()), &addr)
                .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number))
                .unwrap_or_else(|| panic!("no {section}.{name}.{cell}"))
        };
        [row("Control", "Association", "X"), row("Control", "Association", "Y"), row("User", "FoldSize", "Value")]
    };
    let (one, at) = on_a_page("us", 1.0, "uml-class.note");
    let [x, y, fold] = places(one.document().unwrap(), &at);
    let (four, at) = on_a_page("us", 4.0, "uml-class.note");
    let got = places(four.document().unwrap(), &at);
    for (got, want) in got.into_iter().zip([x, 4.0 * y, 4.0 * fold]) {
        assert!((got - want).abs() <= 1.0e-6, "{got}, want {want}");
    }
}

/// What a drawing of an earlier release holds: a title block with a plain size under the identity it had then. It stays as it is on a page of 1 to 4, and a drop beside it brings the
/// master of today, whose size is the one on paper.
#[test]
fn an_older_drawing_keeps_its_title_block_and_a_new_drop_brings_the_master_of_today() {
    const OLDER: &str = "{D1AC02D9-0001-4000-8000-000000000006}";
    let (mut s, _) = on_a_page("us", 1.0, "title-blocks.title-block-large");
    let at = ShapeRef::top(Owner::Page(1), 0);
    let held = size(s.document().unwrap(), &at);
    s.edit("An older master", |doc| {
        let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
        let pairs = master.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { OLDER.to_owned() } else { value.to_owned() }));
        master.raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
        let sheet = Arc::make_mut(&mut Arc::make_mut(master.shapes.get_mut(0).unwrap()).sheet);
        for (name, side) in [("Width", held.0), ("Height", held.1)] {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(side).unwrap()).with_unit("IN")).unwrap();
        }
        Ok(())
    })
    .unwrap();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 4.0}));
    let (new, _) = dropped(&mut s, 1, "title-blocks.title-block-large");
    let d = s.document().unwrap();
    assert!((size(d, &at).0 - held.0).abs() <= 1.0e-9, "the older block stays");
    assert!((size(d, &new).0 - 4.0 * held.0).abs() <= 1.0e-9, "the new one is as large on paper as the block on a blank page");
    let identity = |at: &ShapeRef| d.master(d.shape(at).unwrap().master.unwrap()).unwrap().raw.get("BaseID").unwrap().to_owned();
    assert_eq!(identity(&at), OLDER);
    assert_ne!(identity(&new), OLDER);
    assert_eq!(d.masters.len(), 2);
}

/// The Activity box holds its name: on a page of 1 to 4 the name is four times as large beside the box, and the box is as high as it needs.
#[test]
fn an_activity_box_is_never_lower_than_its_name_needs() {
    let (one, at) = on_a_page("us", 1.0, "idef0.activity-box");
    let held = size(one.document().unwrap(), &at);
    assert!((held.0 - 1.25).abs() <= 1.0e-6 && (held.1 - 0.75).abs() <= 1.0e-6, "{held:?}");
    let (mut four, at) = on_a_page("us", 4.0, "idef0.activity-box");
    let got = size(four.document().unwrap(), &at);
    assert!((got.0 - 1.25).abs() <= 1.0e-6, "the width stays in the drawing: {got:?}");
    assert!(got.1 > 1.5, "the name takes several lines: {got:?}");
    let id = four.document().unwrap().shape(&at).unwrap().id;
    // The box holds a `LockHeight`, so its height goes by its words alone: a narrower box takes more lines and is higher.
    // A resize takes its box on paper, a quarter of the lengths in the drawing: the box is made 0.625 in wide, half of what it was.
    run(&mut four, "shape.resize", json!({"id": id, "page": 1, "x": 4.0, "y": 4.0, "width": 0.625 / 4.0, "height": got.1 / 4.0}));
    let narrow = size(four.document().unwrap(), &at);
    assert!((narrow.0 - 0.625).abs() <= 1.0e-6 && narrow.1 > got.1 + 1.0e-6, "a narrower box is higher: {narrow:?}");
    assert_eq!(check_session(&four), Ok(()));
}

/// A label of the space plan holds no words on a drop, so it is as dropped on every page. Words typed into it make it as high as they need.
#[test]
fn a_label_of_the_space_plan_is_never_lower_than_its_words_need() {
    for master in ["asset", "computer", "person", "printer"].map(|name| format!("space-plan-resources.{name}")) {
        let (one, at) = on_a_page("us", 1.0, &master);
        let held = size(one.document().unwrap(), &at);
        let (mut four, at) = on_a_page("us", 4.0, &master);
        let dropped_as = size(four.document().unwrap(), &at);
        assert!((dropped_as.1 - held.1).abs() <= 1.0e-6, "{master}: no words, {dropped_as:?}, at 1:1 {held:?}");
        let id = four.document().unwrap().shape(&at).unwrap().id;
        run(&mut four, "shape.set_text", json!({"id": id, "page": 1, "text": "A name of several words that takes some lines"}));
        let got = size(four.document().unwrap(), &at);
        assert!((got.0 - held.0).abs() <= 1.0e-6, "{master}: the width stays: {got:?}");
        assert!(got.1 > 4.0 * held.1, "{master}: as high as the words: {got:?}");
        assert_eq!(check_session(&four), Ok(()));
    }
}

/// A Note of UML holds no words on a drop, so its height is the one on paper. Words typed into it make it as high as they need, on a metric and on a US page.
#[test]
fn a_note_of_uml_is_its_height_on_paper_and_higher_for_more_words() {
    for units in ["metric", "us"] {
        let (one, at) = on_a_page(units, 1.0, "uml-class.note");
        let held = size(one.document().unwrap(), &at);
        let (mut five, at) = on_a_page(units, 5.0, "uml-class.note");
        let dropped_as = size(five.document().unwrap(), &at);
        assert!((dropped_as.0 - held.0).abs() <= 1.0e-6 && (dropped_as.1 - 5.0 * held.1).abs() <= 1.0e-6, "{units}: {dropped_as:?}, at 1:1 {held:?}");
        let id = five.document().unwrap().shape(&at).unwrap().id;
        let text = "A note of several words that takes a number of lines in a box of this width, with more words than the box can show";
        run(&mut five, "shape.set_text", json!({"id": id, "page": 1, "text": text}));
        let got = size(five.document().unwrap(), &at);
        assert!(got.1 > 5.0 * held.1 + 1.0e-6, "{units}: as high as the words: {got:?}");
        assert_eq!(check_session(&five), Ok(()));
    }
}

/// A House of Quality counts its cells: on a page of 1 to 4 it has the same cells, each four times as large, and Add Column adds one as large as the others.
#[test]
fn a_house_of_quality_on_a_page_of_1_to_4_counts_the_same_cells_and_adds_one_as_large() {
    let (one, at) = on_a_page("us", 1.0, "house-of-quality.matrix");
    let held = size(one.document().unwrap(), &at);
    let (mut four, at) = on_a_page("us", 4.0, "house-of-quality.matrix");
    let got = size(four.document().unwrap(), &at);
    assert!((got.0 - 4.0 * held.0).abs() <= 1.0e-6 && (got.1 - 4.0 * held.1).abs() <= 1.0e-6, "{got:?}, at 1:1 {held:?}");
    let id = four.document().unwrap().shape(&at).unwrap().id;
    let row = run(&mut four, "shape.actions", json!({"id": id}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["label"] == "Add Column")
        .map(|item| item["row"].as_str().unwrap().to_owned())
        .expect("Add Column is on the menu");
    run(&mut four, "shape.run_action", json!({"id": id, "row": row}));
    let wider = size(four.document().unwrap(), &at);
    assert!((wider.0 - got.0 * 7.0 / 6.0).abs() <= 1.0e-6, "one column more of six: {wider:?}, before {got:?}");
    assert_eq!(check_session(&four), Ok(()));
}

/// The size follows the scale the page is given after the drop: a north arrow dropped at 1 to 4 is its size on paper again when the page is set back to 1 to 1.
#[test]
fn a_north_arrow_follows_a_scale_set_after_the_drop() {
    let (one, at) = on_a_page("us", 1.0, "annotations.north-arrow-1");
    let held = size(one.document().unwrap(), &at);
    let (mut four, at) = on_a_page("us", 4.0, "annotations.north-arrow-1");
    assert!((size(four.document().unwrap(), &at).0 - 4.0 * held.0).abs() <= 1.0e-6);
    run(&mut four, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 1.0}));
    assert!((size(four.document().unwrap(), &at).0 - held.0).abs() <= 1.0e-6, "back at 1 to 1");
    assert_eq!(check_session(&four), Ok(()));
}
