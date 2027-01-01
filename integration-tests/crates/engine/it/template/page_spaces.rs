//! The spacing cells and the route style that a new page holds beside its space between shapes: the usual ones, each template's own, and those of a scaled page
//! (`page_spaces.tsv`). A drawing that is opened keeps what it has.

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::{Page, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::Units;
use diacraft_engine::template::{build_variant, registered};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// The cells that a new page writes beside `AvenueSizeX` and `AvenueSizeY`.
const CELLS: [&str; 6] = ["BlockSizeX", "BlockSizeY", "LineToNodeX", "LineToNodeY", "LineToLineX", "LineToLineY"];

/// A thousandth of a millimetre, in drawing units of inches: what looks like a rounding of a length in the table is that length.
const ROUNDING: f64 = 0.001 / 25.4;

/// One row of `page_spaces.tsv`: the route style, the space between shapes in its unit and its two axes, and the block size, node space and line space.
struct Row {
    route: Option<f64>,
    avenue: Option<(f64, f64)>,
    spaces: [f64; 6],
}

/// What a page that holds none of them reads, in drawing units of inches, at its drawing scale: a block of 0.25 in on paper, and each line space 0.125 in of the drawing.
fn unread(page: &Page) -> [f64; 6] {
    let k = held(page, "DrawingScale").unwrap_or(1.0) / held(page, "PageScale").unwrap_or(1.0);
    [0.25 * k, 0.25 * k, 0.125, 0.125, 0.125, 0.125]
}

/// The number page `page`'s own sheet holds in `name`, in drawing units (inches).
fn held(page: &Page, name: &str) -> Option<f64> {
    page.sheet.cell(name)?.value.as_ref()?.number()
}

/// `values` as block x, block y, node x, node y, line x, line y, in mm or inches, as the six cells in inches.
fn six(units: Units, values: [f64; 6]) -> [f64; 6] {
    let k = if units == Units::Metric { 25.4 } else { 1.0 };
    values.map(|v| v / k)
}

/// The rows of `page_spaces.tsv`, by template and units.
fn table() -> BTreeMap<(&'static str, &'static str), Row> {
    let mut rows = BTreeMap::new();
    for line in include_str!("page_spaces.tsv").lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [template, units, route, avenue_x, avenue_y, bx, by, nx, ny, lx, ly] = fields[..] else { panic!("eleven fields: {line}") };
        let value = |text: &str| text.parse::<f64>().unwrap();
        let optional = |text: &str| (text != "-").then(|| value(text));
        let avenue = match (optional(avenue_x), optional(avenue_y)) {
            (Some(x), Some(y)) => Some((x, y)),
            (None, None) => None,
            _ => panic!("an avenue with one axis: {line}"),
        };
        let row = Row { route: optional(route), avenue, spaces: [value(bx), value(by), value(nx), value(ny), value(lx), value(ly)] };
        assert!(rows.insert((template, units), row).is_none(), "once: {line}");
    }
    rows
}

/// What is wrong with the route style, space between shapes, block size and line spaces of `page`, which are to be `row`: every one of them as a cell of the page on a metric page, and on a US one only those that differ from what it reads without one.
fn wrong_spaces(what: &str, page: &Page, units: Units, row: &Row) -> Vec<String> {
    let mut wrong = Vec::new();
    if let Some(want) = row.route {
        let read = held(page, "RouteStyle");
        if read.is_none_or(|v| (v - want).abs() > 1.0e-9) {
            wrong.push(format!("{what} RouteStyle: {read:?}, want {want}"));
        }
    }
    if let Some((x, y)) = row.avenue {
        let k = if units == Units::Metric { 25.4 } else { 1.0 };
        for (name, want) in [("AvenueSizeX", x / k), ("AvenueSizeY", y / k)] {
            let read = held(page, name);
            if read.is_none_or(|v| (v - want).abs() > ROUNDING) {
                wrong.push(format!("{what} {name}: {read:?} in, want {want} in"));
            }
        }
    }
    let want = six(units, row.spaces);
    for ((name, want), default) in CELLS.iter().zip(want).zip(unread(page)) {
        let found = held(page, name);
        let read = found.unwrap_or(default);
        if (read - want).abs() > ROUNDING {
            wrong.push(format!("{what} {name}: {read} in, want {want} in"));
        }
        let is_written = units == Units::Metric || (want - default).abs() > ROUNDING;
        if found.is_some() != is_written {
            wrong.push(format!("{what} {name}: the page holds {found:?}, and {} to hold one", if is_written { "is" } else { "is not" }));
        }
    }
    wrong
}

#[test]
fn every_new_page_of_every_template_holds_its_spaces_in_both_units() {
    let table = table();
    let mut used = HashSet::new();
    let mut wrong = Vec::new();
    for spec in registered() {
        for start in spec.variants() {
            let units = start.units.word();
            let Some(row) = table.get(&(spec.id, units)) else {
                wrong.push(format!("{} {units}: no row", spec.id));
                continue;
            };
            used.insert((spec.id, units));
            let built = build_variant("test", spec, start).unwrap_or_else(|e| panic!("{} {units}: {e}", spec.id));
            for page in built.document.pages.iter() {
                wrong.extend(wrong_spaces(&format!("{} {units}, page {}", spec.id, page.name), page, start.units, row));
            }
        }
    }
    let unused: Vec<_> = table.keys().filter(|key| !used.contains(*key)).collect();
    assert!(unused.is_empty(), "rows of no template: {unused:?}");
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

fn new_drawing(params: Value) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", params);
    s
}

fn spaces_of(s: &Session, page: u32) -> Vec<Option<f64>> {
    let page = doc(s).page(page).unwrap();
    ["AvenueSizeX", "AvenueSizeY"].iter().chain(&CELLS).map(|name| held(page, name)).collect()
}

/// The eight cells of a page in mm, `None` for one the page does not hold.
fn mm_of(s: &Session, page: u32) -> Vec<Option<f64>> {
    spaces_of(s, page).into_iter().map(|v| v.map(|inches| (inches * 25.4 * 1.0e6).round() / 1.0e6)).collect()
}

fn all(values: [f64; 8]) -> Vec<Option<f64>> {
    values.map(Some).to_vec()
}

/// V8 and the four pairs that Page Setup, `page.routing` and `page.set_routing` show of a new page.
#[test]
fn a_new_blank_metric_page_shows_its_four_pairs() {
    let mut s = new_drawing(json!({"units": "metric"}));
    assert_eq!(mm_of(&s, 1), all([7.5, 7.5, 5.0, 5.0, 2.5, 2.5, 2.5, 2.5]));
    let routing = run(&mut s, "page.routing", json!({}));
    for (key, mm) in [("between_shapes", 7.5), ("shape_size", 5.0), ("connector_to_shape", 2.5), ("connector_to_connector", 2.5)] {
        for axis in ["x", "y"] {
            let got = routing[key][axis].as_f64().unwrap();
            assert!((got - mm / 25.4).abs() < 1.0e-9, "{key}.{axis}: {got} in, want {mm} mm");
        }
        assert_eq!(routing["held"][key], true, "{key}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_added_takes_the_spaces_of_the_page_beside_it() {
    for (params, want) in [
        (json!({"units": "metric"}), all([7.5, 7.5, 5.0, 5.0, 2.5, 2.5, 2.5, 2.5])),
        (json!({"units": "metric", "template": "basic_flowchart"}), all([15.0, 15.0, 6.35, 6.35, 3.175, 3.175, 3.175, 3.175])),
        (json!({"units": "metric", "template": "cross_functional_flowchart"}), all([15.0, 15.0, 25.0, 15.0, 5.0, 5.0, 5.0, 5.0])),
    ] {
        for background in [false, true] {
            let mut s = new_drawing(params.clone());
            let made = id_of(&run(&mut s, "page.add", json!({ "background": background })));
            assert_eq!(mm_of(&s, made), want, "{params}, background {background}");
        }
    }
}

/// A US page with the usual values writes none of the three pairs; the space between shapes comes with the measure as the page beside holds it.
#[test]
fn a_us_page_added_writes_no_usual_value() {
    let mut s = new_drawing(json!({"units": "us"}));
    assert_eq!(spaces_of(&s, 1)[2..], [None; 6]);
    let made = id_of(&run(&mut s, "page.add", json!({})));
    assert_eq!(spaces_of(&s, made), [Some(0.375), Some(0.375), None, None, None, None, None, None]);
    let mut s = new_drawing(json!({"units": "us", "template": "basic_flowchart"}));
    let made = id_of(&run(&mut s, "page.add", json!({})));
    assert_eq!(spaces_of(&s, made), [Some(0.5), Some(0.5), Some(0.375), Some(0.375), None, None, None, None]);
}

#[test]
fn a_page_at_one_to_fifty_and_one_added_to_it_hold_the_spaces_times_the_scale() {
    let mut s = new_drawing(json!({"units": "metric"}));
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    let want = all([375.0, 375.0, 250.0, 250.0, 125.0, 125.0, 125.0, 125.0]);
    assert_eq!(mm_of(&s, 1), want);
    let made = id_of(&run(&mut s, "page.add", json!({})));
    assert_eq!(mm_of(&s, made), want);
}

/// At 1 to 48 the usual block size is what a page without the cells reads, so none is written; the usual line spaces are not, and are.
#[test]
fn a_us_page_at_one_to_forty_eight_writes_its_line_spaces_and_no_block_size() {
    let mut s = new_drawing(json!({"units": "us"}));
    run(&mut s, "page.scale", json!({"paper": 1, "drawing": 48, "paper_unit": "in", "drawing_unit": "in"}));
    let made = id_of(&run(&mut s, "page.add", json!({})));
    let want = [Some(18.0), Some(18.0), None, None, Some(6.0), Some(6.0), Some(6.0), Some(6.0)];
    assert_eq!(spaces_of(&s, 1), want, "the page whose scale was set");
    assert_eq!(spaces_of(&s, made), want, "the page added");
}

/// A drawing of the version before: a metric page that holds its space between shapes and nothing else.
fn earlier_drawing() -> Session {
    let mut s = new_drawing(json!({"units": "metric"}));
    s.edit("a page as an earlier version made it", |d| {
        let mut sheet = d.counted_mut(&SheetRef::Page(1)).unwrap();
        for name in CELLS {
            sheet.remove_cell(&diacraft_doc::CellAddr::direct(name));
        }
        Ok(())
    })
    .unwrap();
    s
}

#[test]
fn an_opened_drawing_gets_no_cell_and_a_page_added_to_it_gets_the_usual_ones() {
    let dir = Dir::new();
    for ext in ["vsdx", "odg", "diacraft"] {
        let mut s = earlier_drawing();
        let path = dir.path(&format!("earlier.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
        run(&mut s, "file.save", json!({}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        let first = doc(&s).first_foreground_page().unwrap().id;
        assert_eq!(spaces_of(&s, first)[2..], [None; 6], "{ext}: nothing is written into an opened page");
        let made = id_of(&run(&mut s, "page.add", json!({})));
        assert_eq!(mm_of(&s, made), all([7.5, 7.5, 5.0, 5.0, 2.5, 2.5, 2.5, 2.5]), "{ext}: the page added is a new one");
        assert_eq!(spaces_of(&s, first)[2..], [None; 6], "{ext}: the opened page as it was");
    }
}
