//! The page's spacing cells keep their length on paper when its drawing scale changes: a cell the page holds with a number is scaled by the change of the
//! drawing units to a paper inch, a cell with a formula of its own stays, and a value taken from the root or the clearance default gets its own cell on the page.

use diacraft_doc::{Cell, CellAddr, CellEdit, SheetRef, Value, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::relayout::relayout::bounds;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::{Dir, PINNED};
use crate::{blank_session, check_session, run, snapshot};

const CLEARANCE_CELLS: [&str; 4] = ["LineToNodeX", "LineToNodeY", "LineToLineX", "LineToLineY"];
const SPACES: [&str; 8] = ["AvenueSizeX", "AvenueSizeY", "BlockSizeX", "BlockSizeY", "LineToNodeX", "LineToNodeY", "LineToLineX", "LineToLineY"];

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1.0e-6 * want.abs().max(1.0e-300)
}

fn assert_close(what: &str, got: f64, want: f64) {
    assert!(near(got, want), "{what}: got {got}, want {want}");
}

/// The number a cell directly under page `page`'s sheet holds itself, if it holds one.
fn cell_number(s: &Session, page: u32, name: &str) -> Option<f64> {
    let cell = s.document()?.page(page)?.sheet.cell(name)?;
    cell.value.as_ref()?.number()
}

fn page_number(s: &Session, page: u32, name: &str) -> f64 {
    cell_number(s, page, name).unwrap_or_else(|| panic!("page {page} holds no number in {name}"))
}

fn cell_unit(s: &Session, page: u32, name: &str) -> Option<String> {
    s.document()?.page(page)?.sheet.cell(name)?.unit.as_ref().map(|u| u.to_string())
}

fn cell_formula(s: &Session, page: u32, name: &str) -> Option<String> {
    s.document()?.page(page)?.sheet.cell(name)?.formula.text().map(str::to_owned)
}

fn set_cell(s: &mut Session, sheet: SheetRef, name: &str, cell: Cell) {
    s.edit("test: set a spacing cell", |doc| {
        doc.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Cell(cell), WriteOrigin::Automation)
            .map_err(|e| EngineError::Failed { cmd: "test".into(), msg: e.to_string() })?;
        Ok(())
    })
    .unwrap();
}

fn set_length(s: &mut Session, sheet: SheetRef, name: &str, value: f64, unit: &str) {
    let text = value.to_string();
    set_cell(s, sheet, name, Cell::constant(Value::from_text(&text)).with_unit(unit));
}

/// A new metric drawing: A4 portrait, one to one, whose page holds AvenueSizeX and AvenueSizeY at 7.5 mm.
fn metric_drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

/// Sets the six cells the metric and US templates do not hold, in paper inches at one to one.
fn set_other_spaces(s: &mut Session) {
    run(
        s,
        "page.set_routing",
        json!({
            "shape_size": {"x": 0.2, "y": 0.25},
            "connector_to_connector": {"x": 0.1, "y": 0.15},
            "connector_to_shape": {"x": 0.125, "y": 0.3},
        }),
    );
}

fn first_page(s: &Session) -> u32 {
    s.document().expect("a document").pages.iter().next().map(|p| p.id).expect("a page")
}

fn number_of(v: &Json, key: &str, axis: &str) -> f64 {
    v[key][axis].as_f64().unwrap_or_else(|| panic!("no {key}.{axis} in {v}"))
}

#[test]
fn scale_spaces_metric_page_has_the_same_lengths_on_paper_at_one_to_fifty_and_again_at_one_to_one() {
    let mut s = metric_drawing();
    set_other_spaces(&mut s);
    let before: Vec<(f64, Option<String>)> = SPACES.iter().map(|name| (page_number(&s, 1, name), cell_unit(&s, 1, name))).collect();
    assert_eq!(cell_unit(&s, 1, "AvenueSizeX").as_deref(), Some("MM"));
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    for (name, (value, _)) in SPACES.iter().zip(&before) {
        assert_close(&format!("{name} at 1:50"), page_number(&s, 1, name), value * 50.0);
    }
    for (name, (_, unit)) in SPACES.iter().zip(&before) {
        assert_eq!(cell_unit(&s, 1, name).as_deref(), unit.as_deref(), "{name} keeps its own unit");
    }
    run(&mut s, "page.scale", json!({"preset": "metric_1_1"}));
    for (name, (value, _)) in SPACES.iter().zip(&before) {
        assert_close(&format!("{name} again at 1:1"), page_number(&s, 1, name), *value);
    }
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_us_page_has_the_same_lengths_on_paper_at_a_quarter_inch_to_the_foot() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    set_other_spaces(&mut s);
    let before: Vec<f64> = SPACES.iter().map(|name| page_number(&s, 1, name)).collect();
    let layout_before = run(&mut s, "page.layout", json!({}));
    run(&mut s, "page.scale", json!({"preset": "arch_1_4"}));
    for (name, value) in SPACES.iter().zip(&before) {
        assert_close(&format!("{name} at 1/4 in to the foot"), page_number(&s, 1, name), value * 48.0);
    }
    let layout_after = run(&mut s, "page.layout", json!({}));
    assert_close("spacing x on paper", number_of(&layout_after, "spacing", "x"), number_of(&layout_before, "spacing", "x"));
    assert_close("spacing y on paper", number_of(&layout_after, "spacing", "y"), number_of(&layout_before, "spacing", "y"));
    run(&mut s, "page.scale", json!({"preset": "none"}));
    for (name, value) in SPACES.iter().zip(&before) {
        assert_close(&format!("{name} again at 1:1"), page_number(&s, 1, name), *value);
    }
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_a_cell_with_a_formula_of_its_own_stays() {
    let mut s = blank_session();
    let formula = Cell::with_formula("0.4+0.1", Some(Value::from_text("0.5"))).with_unit("IN");
    set_cell(&mut s, SheetRef::Page(1), "AvenueSizeX", formula);
    set_length(&mut s, SheetRef::Page(1), "AvenueSizeY", 0.4, "MM");
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 2, "drawing_unit": "in"}));
    assert_eq!(cell_formula(&s, 1, "AvenueSizeX").as_deref(), Some("0.4+0.1"));
    assert_close("AvenueSizeX formula value", page_number(&s, 1, "AvenueSizeX"), 0.5);
    assert_eq!(cell_unit(&s, 1, "AvenueSizeX").as_deref(), Some("IN"));
    assert_close("AvenueSizeY constant", page_number(&s, 1, "AvenueSizeY"), 0.8);
    assert_eq!(cell_unit(&s, 1, "AvenueSizeY").as_deref(), Some("MM"));
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_a_page_that_holds_no_spacing_cell_takes_scaled_values_from_the_root() {
    let mut s = blank_session();
    let root = SheetRef::Style(0);
    let values = [0.3, 0.4, 0.25, 0.2, 0.15, 0.16, 0.12, 0.13];
    for (name, value) in SPACES.iter().zip(values) {
        set_length(&mut s, root.clone(), name, value, "IN");
    }
    for name in SPACES {
        assert!(cell_number(&s, 1, name).is_none(), "the page holds no {name} before the scale changes");
    }
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    for (name, value) in SPACES.iter().zip(values) {
        let got = cell_number(&s, 1, name);
        assert!(got.is_some(), "{name}: the page gets a value of its own, not {got:?}");
        assert_close(name, got.unwrap(), value * 10.0);
        assert_eq!(cell_unit(&s, 1, name).as_deref(), Some("IN_F"), "{name}: the page's new drawing unit");
    }
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_with_no_cell_and_no_root_value_scales_the_clearance_defaults() {
    let mut s = blank_session();
    let layout_before = run(&mut s, "page.layout", json!({}));
    let routing_before = run(&mut s, "page.routing", json!({}));
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    let layout_after = run(&mut s, "page.layout", json!({}));
    assert_close("spacing x on paper", number_of(&layout_after, "spacing", "x"), number_of(&layout_before, "spacing", "x"));
    assert_close("block x on paper", number_of(&layout_after, "block", "x"), number_of(&layout_before, "block", "x"));
    for name in CLEARANCE_CELLS {
        let got = cell_number(&s, 1, name);
        assert!(got.is_some(), "{name}: a clearance default not counted on paper gets a value of its own, not {got:?}");
        assert_close(name, got.unwrap(), 0.125 * 10.0);
        assert_eq!(cell_unit(&s, 1, name).as_deref(), Some("IN_F"), "{name}: the page's new drawing unit");
    }
    let routing_after = run(&mut s, "page.routing", json!({}));
    for key in ["connector_to_shape", "connector_to_connector"] {
        for axis in ["x", "y"] {
            assert_close(&format!("{key}.{axis} on paper"), number_of(&routing_after, key, axis), number_of(&routing_before, key, axis));
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_chosen_twice_is_no_second_step_and_no_second_write() {
    let mut s = metric_drawing();
    set_other_spaces(&mut s);
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    assert_close("AvenueSizeX at 1:50", page_number(&s, 1, "AvenueSizeX"), 7.5 / 25.4 * 50.0);
    let after: Vec<f64> = SPACES.iter().map(|name| page_number(&s, 1, name)).collect();
    let steps = snapshot(&s).undo_steps;
    let again = run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    assert_eq!(snapshot(&s).undo_steps, steps, "a scale chosen twice writes nothing: {again}");
    for (name, value) in SPACES.iter().zip(&after) {
        assert_eq!(page_number(&s, 1, name), *value, "{name} is unchanged by the second choice");
    }
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_undo_takes_the_spacing_cells_back_to_the_bit() {
    let mut s = metric_drawing();
    let before = snapshot(&s);
    let avenue = page_number(&s, 1, "AvenueSizeX");
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    assert_close("AvenueSizeX at 1:50", page_number(&s, 1, "AvenueSizeX"), avenue * 50.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one Undo puts every cell back to the bit");
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_page_layout_says_the_same_space_on_paper_before_and_after() {
    let mut s = metric_drawing();
    let before = run(&mut s, "page.layout", json!({}));
    assert_close("the metric template's spacing x on paper", number_of(&before, "spacing", "x"), 7.5 / 25.4);
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    let after = run(&mut s, "page.layout", json!({}));
    assert_close("spacing x on paper after 1:50", number_of(&after, "spacing", "x"), number_of(&before, "spacing", "x"));
    assert_close("spacing y on paper after 1:50", number_of(&after, "spacing", "y"), number_of(&before, "spacing", "y"));
    assert_close("block x on paper after 1:50", number_of(&after, "block", "x"), number_of(&before, "block", "x"));
    assert_close("block y on paper after 1:50", number_of(&after, "block", "y"), number_of(&before, "block", "y"));
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_auto_space_at_one_to_fifty_leaves_7_5_mm_on_paper() {
    let mut s = metric_drawing();
    let scale = 50.0;
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    let shapes: Vec<u32> = [1.0, 3.0, 6.0].iter().map(|x| drop_shape(&mut s, "rectangle", *x, 4.0)).collect();
    let r = run(&mut s, "shape.autospace", json!({"ids": shapes}));
    assert_close("Auto Space spacing x on paper", number_of(&r, "spacing", "x"), 7.5 / 25.4);
    let d = doc(&s);
    let boxes: Vec<(f64, f64, f64, f64)> = shapes.iter().map(|id| bounds(d, *id)).collect();
    for pair in boxes.windows(2) {
        let gap_mm = (pair[1].0 - pair[0].2) / scale * 25.4;
        assert!(near(gap_mm, 7.5), "Auto Space leaves {gap_mm} mm on paper between the columns, not 7.5 mm");
    }
    check_session(&s).unwrap();
}

#[test]
fn scale_spaces_vsdx_odg_and_diacraft_keep_the_scaled_cells() {
    let mut s = metric_drawing();
    set_other_spaces(&mut s);
    let before: Vec<f64> = SPACES.iter().map(|name| page_number(&s, 1, name)).collect();
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    let expected: Vec<(String, f64, Option<String>)> =
        SPACES.iter().map(|name| ((*name).to_owned(), page_number(&s, 1, name), cell_unit(&s, 1, name))).collect();
    for ((name, (_, value, _)), old) in SPACES.iter().zip(&expected).zip(before) {
        assert_close(&format!("{name} at 1:50"), *value, old * 50.0);
    }
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let file = format!("spaces.{extension}");
        let path = dir.path(&file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        back.pin_clock(Some(PINNED));
        run(&mut back, "file.open", json!({"path": path}));
        let page = first_page(&back);
        for (name, value, unit) in &expected {
            let got = cell_number(&back, page, name);
            assert!(got.is_some(), "{extension}: {name} is kept, not {got:?}");
            assert_close(&format!("{extension}: {name}"), got.unwrap(), *value);
            assert_eq!(cell_unit(&back, page, name).as_deref(), unit.as_deref(), "{extension}: {name} keeps its unit");
        }
    }
}

#[test]
fn scale_spaces_a_value_past_what_a_cell_takes_is_left() {
    let mut s = blank_session();
    set_length(&mut s, SheetRef::Page(1), "AvenueSizeX", 600_000.0, "IN");
    set_length(&mut s, SheetRef::Page(1), "AvenueSizeY", 0.4, "IN");
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 2, "drawing_unit": "in"}));
    assert_close("AvenueSizeX past the cell's limit stays", page_number(&s, 1, "AvenueSizeX"), 600_000.0);
    assert_close("AvenueSizeY within the limit scales", page_number(&s, 1, "AvenueSizeY"), 0.8);
    check_session(&s).unwrap();
}
