//! The paper of a page whose sheet names none (`docs/commands/page.md`): the paper whose size the page itself has, and
//! else US Letter. `page.setup`, the page's sheets, Auto Size and the print all take that one answer. No cell is written, but by a growth of a page whose paper its
//! size says, which the size says no longer afterwards.

use diacraft_doc::{CellAddr, CellEdit, SheetRef, Value, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::{blank_session, borderless_session, check_session, run};

/// A4 and A3 upright, in inches, to a hundredth, as a file holds them.
const A4: (f64, f64) = (8.27, 11.69);
const A3: (f64, f64) = (11.69, 16.54);
/// `PaperKind` of A4.
const A4_CODE: &str = "9";

/// Sets cells of the page's sheet the way a file would hold them.
fn set_cells(s: &mut Session, cells: &[(&str, String)]) {
    s.edit("test: set page cells", |doc| {
        for (name, value) in cells {
            doc.write_cell(&SheetRef::Page(1), &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), WriteOrigin::Automation)
                .map_err(|e| EngineError::Failed { cmd: "test".into(), msg: e.to_string() })?;
        }
        Ok(())
    })
    .unwrap();
}

/// `s` with a page of `size` inches that grows by itself and names no paper, and two shapes on it. → the shapes' ids.
fn page_of(s: &mut Session, size: (f64, f64)) -> [u32; 2] {
    // The page says the way it is held, as it lies: one that says no way holds its paper upright.
    let way = if size.0 > size.1 { "2" } else { "1" };
    set_cells(
        s,
        &[
            ("PageWidth", size.0.to_string()),
            ("PageHeight", size.1.to_string()),
            ("DrawingResizeType", "1".to_owned()),
            ("PrintPageOrientation", way.to_owned()),
        ],
    );
    [(2.0, 2.0), (size.0 - 2.0, size.1 - 2.0)].map(|(x, y)| {
        let r = run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
        u32::try_from(r["id"].as_u64().unwrap()).unwrap()
    })
}

fn size_of(setup: &Json) -> (f64, f64) {
    (setup["width"].as_f64().unwrap(), setup["height"].as_f64().unwrap())
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-2 && (a.1 - b.1).abs() < 1.0e-2
}

fn paper_cell(s: &Session) -> Option<String> {
    s.document()?.page(1)?.sheet.cell("PaperKind")?.value.as_ref().map(|v| v.text().to_owned())
}

/// The page is one sheet of the paper `name`, `sheet` inches as held: in its setup and in its print, and it keeps its size when a shape goes.
fn one_sheet_of(size: (f64, f64), name: &str, sheet: (f64, f64)) {
    let mut s = blank_session();
    let [first, _] = page_of(&mut s, size);
    let held = paper_cell(&s);
    let setup = run(&mut s, "page.setup", json!({}));
    let paper = &setup["paper"];
    assert_eq!(paper["assumed"], true, "{size:?}: {setup}");
    assert!(near((paper["width"].as_f64().unwrap(), paper["height"].as_f64().unwrap()), sheet), "{size:?}: {setup}");
    assert_eq!((setup["sheets"]["across"].as_u64(), setup["sheets"]["down"].as_u64()), (Some(1), Some(1)), "{size:?}: {setup}");
    let print = run(&mut s, "file.print_preview", json!({}));
    assert_eq!(print["pages"][0]["paper"]["name"], name, "{size:?}: {print}");
    assert_eq!(print["pages"][0]["paper"]["known"], true, "{size:?}: a page that names no paper is no unknown paper");
    assert_eq!(print["sheet_count"], 1, "{size:?}: {print}");
    run(&mut s, "shape.delete", json!({"ids": [first], "page": 1}));
    let after = run(&mut s, "page.setup", json!({}));
    assert!(near(size_of(&after), size), "{size:?}: the page keeps its size after a deletion, {after}");
    assert_eq!(paper_cell(&s), held, "{size:?}: no paper is written");
    assert_eq!(held, None, "{size:?}: the page names no paper");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_of_a4_on_its_side_that_names_no_paper_is_one_sheet_of_a4() {
    one_sheet_of((A4.1, A4.0), "A4", (A4.1, A4.0));
}

#[test]
fn a_page_of_a4_upright_that_names_no_paper_is_one_sheet_of_a4() {
    one_sheet_of(A4, "A4", A4);
}

#[test]
fn a_page_of_a3_that_names_no_paper_is_one_sheet_of_a3() {
    one_sheet_of((A3.1, A3.0), "A3", (A3.1, A3.0));
}

#[test]
fn a_page_of_letter_that_names_no_paper_is_one_sheet_of_letter() {
    one_sheet_of((11.0, 8.5), "Letter", (11.0, 8.5));
}

/// Tabloid, Ledger and `11 x 17 in` have one size: the first of the table is taken.
#[test]
fn a_page_of_a_size_that_several_papers_have_takes_the_first_of_the_table() {
    one_sheet_of((17.0, 11.0), "Tabloid", (17.0, 11.0));
}

#[test]
fn a_page_of_no_paper_s_size_stays_on_letter() {
    // (No shape is put on these pages: the first edit of a page with Auto Size on writes its paper.)
    let unedited = |(width, height): (f64, f64)| {
        let mut s = blank_session();
        set_cells(&mut s, &[("PageWidth", width.to_string()), ("PageHeight", height.to_string()), ("PrintPageOrientation", "2".to_owned())]);
        run(&mut s, "page.setup", json!({}))
    };
    let setup = unedited((10.0, 7.0));
    assert_eq!(setup["paper"]["assumed"], true);
    assert_eq!((setup["paper"]["width"].as_f64(), setup["paper"]["height"].as_f64()), (Some(11.0), Some(8.5)), "{setup}");
    // A side 0.03 in longer than A4's is another size.
    let setup = unedited((A4.1 + 0.03, A4.0));
    assert_eq!(setup["paper"]["height"].as_f64(), Some(8.5), "{setup}");
}

/// Two Letter sheets on their side, one above the other, with no margins, are as large as a sheet of Tabloid: a page of several sheets is not
/// guessed at.
#[test]
fn a_page_of_two_letter_sheets_is_not_taken_for_the_paper_of_its_size() {
    let mut s = borderless_session();
    set_cells(&mut s, &[("PageWidth", "11".to_owned()), ("PageHeight", "17".to_owned())]);
    let setup = run(&mut s, "page.setup", json!({}));
    assert_eq!(setup["paper"]["width"].as_f64().unwrap().min(setup["paper"]["height"].as_f64().unwrap()), 8.5, "{setup}");
    assert_eq!(run(&mut s, "file.print_preview", json!({}))["pages"][0]["paper"]["name"], "Letter");
}

#[test]
fn a_page_that_names_a_paper_with_no_known_size_is_guessed_at_too_and_print_says_it_is_unknown() {
    let mut s = blank_session();
    set_cells(&mut s, &[("PageWidth", A4.0.to_string()), ("PageHeight", A4.1.to_string()), ("PaperKind", "999".to_owned())]);
    let setup = run(&mut s, "page.setup", json!({}));
    assert_eq!((setup["paper"]["kind"].as_u64(), setup["paper"]["assumed"].as_bool()), (Some(999), Some(true)));
    assert!(near((setup["paper"]["width"].as_f64().unwrap(), setup["paper"]["height"].as_f64().unwrap()), A4), "{setup}");
    let print = run(&mut s, "file.print_preview", json!({}));
    let paper = &print["pages"][0]["paper"];
    assert_eq!((paper["name"].as_str(), paper["known"].as_bool()), (Some("A4"), Some(false)), "{print}");
}

#[test]
fn auto_size_grows_a_page_that_names_no_paper_by_sheets_of_the_paper_of_its_size() {
    let mut s = blank_session();
    page_of(&mut s, (A4.1, A4.0));
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 14.0, "y": 4.0}));
    let setup = run(&mut s, "page.setup", json!({}));
    // One sheet of A4 on its side more, less the two quarter inch margins: 11.69 and 11.19 in.
    let wide = setup["width"].as_f64().unwrap();
    assert!((wide - (A4.1 + 297.0 / 25.4 - 0.5)).abs() < 1.0e-2, "{setup}");
}

/// Moves shape `id` along the page by `dx` inches.
fn drag(s: &mut Session, id: u32, dx: f64) {
    run(s, "shape.move_by", json!({"ids": [id], "dx": dx, "dy": 0.0, "page": 1}));
}

/// A page of `size` inches that names no paper grows when a shape is dragged past its right edge, and lets the sheet go when the shape comes back:
/// it is as wide as it was.
fn dragged_out_and_back(size: (f64, f64)) {
    let mut s = blank_session();
    let [_, second] = page_of(&mut s, size);
    drag(&mut s, second, 6.0);
    let grown = run(&mut s, "page.setup", json!({}));
    assert!(size_of(&grown).0 > size.0 + 1.0, "{size:?}: the page grew, {grown}");
    drag(&mut s, second, -6.0);
    let back = run(&mut s, "page.setup", json!({}));
    assert!(near(size_of(&back), size), "{size:?}: the page is as wide as it was, {back}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_of_a4_on_its_side_is_as_wide_again_after_a_shape_went_out_and_came_back() {
    dragged_out_and_back((A4.1, A4.0));
}

#[test]
fn a_page_of_a4_upright_is_as_wide_again_after_a_shape_went_out_and_came_back() {
    dragged_out_and_back(A4);
}

#[test]
fn the_paper_of_a_page_that_grows_is_written_with_the_growth_and_undone_with_it() {
    let mut s = blank_session();
    let [_, second] = page_of(&mut s, (A4.1, A4.0));
    assert_eq!(paper_cell(&s), None, "the page names no paper");
    drag(&mut s, second, 6.0);
    assert_eq!(paper_cell(&s).as_deref(), Some(A4_CODE), "the size no longer says the paper");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(paper_cell(&s), None);
    assert!(near(size_of(&run(&mut s, "page.setup", json!({}))), (A4.1, A4.0)));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(paper_cell(&s).as_deref(), Some(A4_CODE));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_of_no_paper_s_size_that_grows_is_given_letter_in_whole_sheets() {
    let mut s = blank_session();
    let [_, second] = page_of(&mut s, (10.0, 7.0));
    drag(&mut s, second, 6.0);
    assert!(size_of(&run(&mut s, "page.setup", json!({}))).0 > 11.0, "the page grew");
    // The edit writes the paper where the page said none, US Letter too.
    assert_eq!(paper_cell(&s).as_deref(), Some("1"));
    drag(&mut s, second, -6.0);
    // The page was made whole sheets by its first edit, and keeps one.
    assert!(near(size_of(&run(&mut s, "page.setup", json!({}))), (11.0, 8.5)));
    assert_eq!(check_session(&s), Ok(()));
}
