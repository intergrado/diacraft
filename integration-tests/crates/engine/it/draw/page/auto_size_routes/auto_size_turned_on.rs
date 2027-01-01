//! Turning Auto Size on makes a page of another size whole sheets at once, in the step `Auto Size Page`; a page that is whole
//! sheets already loses its empty sheets, and a guarded width, a `.drawio` page and opening or saving keep the rules of the first edit.

use diacraft_engine::Session;
use diacraft_testkit::build::package::{PageSpec, VsdxBuilder};
use diacraft_testkit::mxfile::mxfile;
use serde_json::json;

use super::auto_size_shrink::pin;
use super::{auto_size, drop_at, near, size};
use crate::io::formats::drawiofile::drawio_print_setup::{boxed, page_of, paper};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run, snapshot};

fn close(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!(near(got.0, want.0) && near(got.1, want.1), "{what}: {got:?}, want {want:?}");
}

fn width_height_auto(s: &mut Session) -> (f64, f64, bool) {
    let setup = run(s, "page.setup", json!({}));
    (setup["width"].as_f64().unwrap(), setup["height"].as_f64().unwrap(), setup["auto_size"].as_bool().unwrap())
}

#[test]
fn turning_auto_size_on_makes_an_empty_page_whole_sheets_in_one_named_step() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 7.5, "height": 6.0}));
    let before = snapshot(&s);
    let answer = run(&mut s, "page.auto_size", json!({"on": true}));
    assert_eq!(
        (answer["width"].as_f64(), answer["height"].as_f64(), answer["auto_size"].as_bool()),
        (Some(8.5), Some(11.0), Some(true)),
        "one upright Letter sheet: {answer}"
    );
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(after.next_undo.as_deref(), Some("Auto Size Page"), "the step's name");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(width_height_auto(&mut s), (7.5, 6.0, false), "one undo gives the size and Auto Size off back");
    assert_eq!(snapshot(&s).document, before.document);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(width_height_auto(&mut s), (8.5, 11.0, true), "redo gives it again");
    assert_eq!(snapshot(&s).document, after.document);
    run(&mut s, "page.auto_size", json!({"on": false}));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Auto Size off"), "turning it off keeps its name");
    assert_eq!(width_height_auto(&mut s), (8.5, 11.0, false), "and the size");
}

#[test]
fn turning_auto_size_on_makes_whole_sheets_for_a_shape_on_the_right() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 10.0, "height": 6.0}));
    run(&mut s, "page.paper", json!({"preset": "letter", "orientation": "portrait"}));
    let id = drop_at(&mut s, 8.0, 3.0);
    run(&mut s, "shape.resize", json!({"id": id, "x": 7.0, "y": 2.5, "width": 2.0, "height": 1.0}));
    auto_size(&mut s, true);
    close(size(&mut s), (16.5, 11.0), "two upright Letter sheets hold the rectangle");
    let (x, y) = pin(&s, id);
    assert!(near(x, 8.0) && near(y, 3.0), "the rectangle keeps its place: {x}, {y}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_whole_page_loses_an_empty_sheet_when_auto_size_turns_on() {
    let mut s = blank_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    run(&mut s, "page.size", json!({"width": 16.5, "height": 11.0}));
    let id = drop_at(&mut s, 4.0, 5.0);
    auto_size(&mut s, true);
    close(size(&mut s), (8.5, 11.0), "the empty sheet at the right goes");
    let (x, y) = pin(&s, id);
    assert!(near(x, 4.0) && near(y, 5.0), "the shape stays: {x}, {y}");
}

#[test]
fn a_guarded_width_stays_when_auto_size_turns_on() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 12.0, "height": 6.0}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "PageWidth", "formula": "GUARD(12 in)"}));
    let id = drop_at(&mut s, 10.0, 3.0);
    auto_size(&mut s, true);
    close(size(&mut s), (12.0, 11.0), "the width under GUARD stays and the height becomes one sheet");
    let (x, y) = pin(&s, id);
    assert!(near(x, 10.0) && near(y, 3.0), "the shape stays: {x}, {y}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drawio_page_of_another_size_is_made_whole_by_its_file_format() {
    let dir = Dir::new();
    let xml = mxfile(&[page_of(&paper(("827", "1169"), 1.0), &boxed("a", (100.0, 400.0)))]);
    let mut s = opened(&dir.write("a4.drawio", xml.as_bytes()));
    close(size(&mut s), (8.27, 11.69), "opened on its format");
    auto_size(&mut s, false);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "PageWidth", "formula": "20 in"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "PageHeight", "formula": "12 in"}));
    close(size(&mut s), (20.0, 12.0), "a size of another count");
    auto_size(&mut s, true);
    close(size(&mut s), (8.27, 11.69), "the format's one sheet, not a printer sheet");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn opening_and_saving_do_not_make_a_page_of_another_size_whole() {
    let dir = Dir::new();
    let sheet = r#"<Cell N="PageWidth" V="7.5"/><Cell N="PageHeight" V="6"/><Cell N="DrawingResizeType" V="1"/>"#;
    let path = dir.write("open.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(sheet)).build());
    let mut s = opened(&path);
    assert_eq!(width_height_auto(&mut s), (7.5, 6.0, true), "opening changes nothing");
    assert_eq!(snapshot(&s).undo_steps, 0, "no step on opening");
    let saved = dir.path("saved.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut again = opened(&saved);
    assert_eq!(width_height_auto(&mut again), (7.5, 6.0, true), "saving and opening again change nothing");
    assert_eq!(snapshot(&again).undo_steps, 0);
    assert_eq!(check_session(&s), Ok(()));
}
