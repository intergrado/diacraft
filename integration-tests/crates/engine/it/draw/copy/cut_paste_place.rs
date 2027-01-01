//! A cut and a paste on the page the shapes came from: the first paste puts the copies back at their old place when none of the
//! shapes on the clipboard stands on the page any more, and the pastes after it step from there.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, paste_step};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

const TOL: f64 = 1.0e-8;

const SEVEN_AND_HALF_BY_SIX: &str = r#"<Cell N="PageWidth" V="7.5"/><Cell N="PageHeight" V="6"/><Cell N="DrawingResizeType" V="1"/><Cell N="PageLeftMargin" V="0.25"/><Cell N="PageRightMargin" V="0.25"/><Cell N="PageTopMargin" V="0.25"/><Cell N="PageBottomMargin" V="0.25"/>"#;

const TWO_SHEETS: &str = r#"<Cell N="PageWidth" V="17"/><Cell N="PageHeight" V="11"/><Cell N="DrawingResizeType" V="1"/><Cell N="PaperKind" V="1"/><Cell N="PrintPageOrientation" V="1"/><Cell N="PageLeftMargin" V="0"/><Cell N="PageRightMargin" V="0"/><Cell N="PageTopMargin" V="0"/><Cell N="PageBottomMargin" V="0"/>"#;

type P = (f64, f64);

fn corners(d: &Document, page: u32, id: u32) -> [P; 4] {
    shape_corners(d, page, id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

fn shifted(c: [P; 4], by: P) -> [P; 4] {
    c.map(|p| (p.0 + by.0, p.1 + by.1))
}

fn near_p(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < TOL && (a.1 - b.1).abs() < TOL
}

fn assert_corners(what: &str, d: &Document, page: u32, id: u32, want: [P; 4]) {
    let got = corners(d, page, id);
    assert!(got.iter().zip(&want).all(|(g, w)| near_p(*g, *w)), "{what}: shape {id} has corners {got:?}, want {want:?}");
}

fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn boxed(id: u32, (x, y): (f64, f64)) -> String {
    let cells = [("PinX", x), ("PinY", y), ("Width", 1.2), ("Height", 0.8), ("LocPinX", 0.6), ("LocPinY", 0.4)];
    shape(id, &cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect::<String>())
}

fn opened_page(dir: &Dir, sheet: &str, pins: &[(f64, f64)]) -> Session {
    let boxes: String = pins.iter().zip(1..).map(|(pin, id)| boxed(id, *pin)).collect();
    let page = PageSpec::new(1, "Page-1").sheet(sheet).shapes(&boxes);
    opened(&dir.write("page.vsdx", &VsdxBuilder::new().page(page).build()))
}

fn page_size(s: &Session) -> (f64, f64) {
    let setup = diacraft_engine::draw::read_setup(doc(s), 1).unwrap();
    (setup.width, setup.height)
}

/// Two rectangles at (2, 3) and (6, 4), with the corners each has.
fn two_rectangles() -> (Session, [P; 4], [P; 4]) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let d = doc(&s);
    let (ca, cb) = (corners(d, 1, a), corners(d, 1, b));
    (s, ca, cb)
}

#[test]
fn a_cut_and_paste_of_two_rectangles_stands_at_their_old_place_and_later_pastes_step() {
    let (mut s, ca, cb) = two_rectangles();
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.cut", json!({"ids": [1, 2]}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("first paste", d, 1, first[0], ca);
    assert_corners("first paste", d, 1, first[1], cb);
    let second = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("second paste", d, 1, second[0], shifted(ca, (step, -step)));
    assert_corners("second paste", d, 1, second[1], shifted(cb, (step, -step)));
    let third = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("third paste", d, 1, third[0], shifted(ca, (2.0 * step, -2.0 * step)));
    assert_corners("third paste", d, 1, third[1], shifted(cb, (2.0 * step, -2.0 * step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_window_cut_through_copy_only_and_keep_clipboard_pastes_at_the_old_place() {
    let (mut s, ca, cb) = two_rectangles();
    let step = paste_step(doc(&s), 1);
    assert_eq!(run(&mut s, "edit.cut", json!({"ids": [1, 2], "copy_only": true})), json!({"page": 1, "copied": 2}));
    assert_eq!(run(&mut s, "edit.cut", json!({"ids": [1, 2], "keep_clipboard": true})), json!({"page": 1, "cut": 2}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("first paste", d, 1, first[0], ca);
    assert_corners("first paste", d, 1, first[1], cb);
    let second = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("second paste", d, 1, second[0], shifted(ca, (step, -step)));
    assert_corners("second paste", d, 1, second[1], shifted(cb, (step, -step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_cut_undone_then_pasted_with_nothing_selected_steps() {
    let (mut s, ca, cb) = two_rectangles();
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.cut", json!({"ids": [1, 2]}));
    run(&mut s, "edit.undo", json!({}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({"selected": []})));
    let d = doc(&s);
    assert_corners("after an undo", d, 1, ids[0], shifted(ca, (step, -step)));
    assert_corners("after an undo", d, 1, ids[1], shifted(cb, (step, -step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_locked_against_deletion_stays_and_a_paste_after_its_cut_steps() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let ca = corners(doc(&s), 1, a);
    let step = paste_step(doc(&s), 1);
    run(&mut s, "shape.protect", json!({"ids": [a], "locks": {"delete": true}}));
    let answer = run(&mut s, "edit.cut", json!({"ids": [a]}));
    assert_eq!(answer["cut"], json!(0));
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 1, "the locked shape stays");
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("after a cut that kept it", d, 1, ids[0], shifted(ca, (step, -step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_cut_and_paste_on_another_page_stands_at_its_old_place_and_back_on_the_first_page_stands_there_too() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let ca = corners(doc(&s), 1, a);
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    let there = ids_of(&run(&mut s, "edit.paste", json!({"page": second})));
    let d = doc(&s);
    assert_corners("on another page", d, second, there[0], ca);
    let back = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})));
    let d = doc(&s);
    assert_corners("back on the first page", d, 1, back[0], ca);
    let once_more = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})));
    let d = doc(&s);
    assert_corners("once more on the first page", d, 1, once_more[0], shifted(ca, (step, -step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_copy_and_paste_steps() {
    let (mut s, ca, cb) = two_rectangles();
    let step = paste_step(doc(&s), 1);
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("after a copy", d, 1, ids[0], shifted(ca, (step, -step)));
    assert_corners("after a copy", d, 1, ids[1], shifted(cb, (step, -step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_group_member_cut_alone_and_pasted_on_the_page_lands_where_it_was() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "ellipse", 6.0, 4.0);
    run(&mut s, "shape.group", json!({"ids": [a, b]}));
    let ca = corners(doc(&s), 1, a);
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_corners("a group member", d, 1, ids[0], ca);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_window_is_told_when_a_paste_goes_to_the_old_place() {
    let (mut s, _, _) = two_rectangles();
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let told = |s: &Session, page: u32| s.clipboard().unwrap().old_place(doc(s), page).unwrap().is_some();
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    assert!(!told(&s, 1), "a copy");
    run(&mut s, "edit.cut", json!({"ids": [1, 2], "copy_only": true}));
    assert!(!told(&s, 1), "the shapes stand there yet");
    let was: Vec<P> = [1, 2].into_iter().flat_map(|id| corners(doc(&s), 1, id)).collect();
    run(&mut s, "edit.cut", json!({"ids": [1, 2]}));
    let (left, bottom, right, top) = s.clipboard().unwrap().old_place(doc(&s), 1).unwrap().expect("after a cut");
    let low = was.iter().fold((f64::MAX, f64::MAX), |m, p| (m.0.min(p.0), m.1.min(p.1)));
    let high = was.iter().fold((f64::MIN, f64::MIN), |m, p| (m.0.max(p.0), m.1.max(p.1)));
    assert!(near_p((left, bottom), low) && near_p((right, top), high), "the box of the two: {:?}", (left, bottom, right, top));
    assert!(told(&s, second), "another page, after a cut");
    run(&mut s, "edit.paste", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert!(!told(&s, 1), "pasted once, though the paste was undone");
    assert!(told(&s, second), "and on another page, which has had no paste yet");
    // The cut is undone, so that the two stand again to be copied.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    assert!(told(&s, second), "another page, after a copy");
}

#[test]
fn edit_paste_after_a_cut_that_made_the_page_bigger_keeps_the_old_place() {
    let dir = Dir::new();
    let mut s = opened_page(&dir, SEVEN_AND_HALF_BY_SIX, &[(2.0, 3.0), (4.0, 3.0)]);
    let ca = corners(doc(&s), 1, 1);
    run(&mut s, "edit.cut", json!({"ids": [1], "page": 1}));
    assert!(near_p(page_size(&s), (8.5, 11.0)), "the Cut made whole sheets: {:?}", page_size(&s));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_corners("edit.paste has no view", doc(&s), 1, ids[0], ca);
    let step = paste_step(doc(&s), 1);
    let next = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_corners("the next paste steps", doc(&s), 1, next[0], shifted(ca, (step, -step)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn cut_made_the_page_bigger_holds_only_for_the_first_paste_on_the_page_the_shapes_were_cut_from() {
    let dir = Dir::new();
    let mut s = opened_page(&dir, SEVEN_AND_HALF_BY_SIX, &[(2.0, 3.0), (4.0, 3.0)]);
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let grew = |s: &Session, page: u32| s.clipboard().unwrap().cut_made_the_page_bigger(doc(s), page);
    run(&mut s, "edit.cut", json!({"ids": [1], "page": 1}));
    assert!(grew(&s, 1), "the Cut made the page bigger");
    assert!(!grew(&s, second), "only on the page the shapes were cut from");
    run(&mut s, "edit.undo", json!({}));
    assert!(!grew(&s, 1), "after the undo the page is its old size again");
    run(&mut s, "edit.cut", json!({"ids": [1], "page": 1}));
    assert!(grew(&s, 1), "cut again");
    run(&mut s, "edit.paste", json!({}));
    assert!(!grew(&s, 1), "only the first paste on that page");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn cut_made_the_page_bigger_is_false_when_the_cut_took_a_sheet_away() {
    let dir = Dir::new();
    let mut s = opened_page(&dir, TWO_SHEETS, &[(3.0, 5.0), (12.0, 5.0)]);
    run(&mut s, "edit.cut", json!({"ids": [2], "page": 1}));
    assert!(near_p(page_size(&s), (8.5, 11.0)), "the emptied second sheet went: {:?}", page_size(&s));
    assert!(!s.clipboard().unwrap().cut_made_the_page_bigger(doc(&s), 1), "a smaller page keeps the old rule");
    assert_eq!(check_session(&s), Ok(()));
}

/// A page without a size, as a crooked file may have one, has its shapes cut and pasted as any other. Catches a cut that is refused because the page's size cannot be read.
#[test]
fn a_shape_is_cut_from_a_page_without_a_size() {
    let (mut s, _, _) = two_rectangles();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "PageWidth", "formula": "0"}));
    let ids: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(&mut s, "edit.cut", json!({"ids": ids, "page": 1}));
    assert!(!s.clipboard().unwrap().cut_made_the_page_bigger(doc(&s), 1), "no size to compare with");
    assert_eq!(ids_of(&run(&mut s, "edit.paste", json!({"page": 1}))).len(), ids.len());
}
