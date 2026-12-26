//! A page that lost its empty sheets, saved, opened again and printed.

use diacraft_engine::Session;
use serde_json::json;

use super::super::{drop_at, near, size};
use super::{delete, upright};
use crate::run;
use crate::support::odg_build::Dir;

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// An upright page whose drawing was carried by a sheet at the left and one at the bottom, with the shape on those sheets.
fn with_a_shape_past_the_corner() -> (Session, u32) {
    let mut s = upright();
    drop_at(&mut s, 4.0, 5.0);
    let corner = drop_at(&mut s, -2.0, -2.0);
    (s, corner)
}

/// How many sheets `file.print` wrote, a page of the PDF for each.
fn printed(s: &mut Session, dir: &Dir) -> u64 {
    run(s, "file.print", json!({"path": dir.path("p.pdf")}))["sheet_count"].as_u64().unwrap()
}

#[test]
fn the_four_formats_keep_the_smaller_page_and_the_place_of_its_shape() {
    for extension in ["diacraft", "vsdx", "odg", "drawio"] {
        let dir = Dir::new();
        let (mut s, corner) = with_a_shape_past_the_corner();
        delete(&mut s, &[corner]);
        let path = dir.path(&format!("small.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = reopened(&path);
        let (width, height) = size(&mut again);
        assert!((width - 8.5).abs() < 0.01 && (height - 11.0).abs() < 0.01, "{extension}: {width} by {height}");
        let page = again.document().unwrap().pages.iter().find(|page| !page.background).unwrap().clone();
        assert_eq!(page.shapes.len(), 1, "{extension}");
        let pin = |name: &str| page.shapes.get(0).unwrap().sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap();
        assert!((pin("PinX") - 4.0).abs() < 0.01 && (pin("PinY") - 5.0).abs() < 0.01, "{extension}: {}, {}", pin("PinX"), pin("PinY"));
    }
}

#[test]
fn a_large_page_that_was_saved_and_opened_again_loses_its_sheets_at_the_next_edit_that_empties_one() {
    for extension in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let (mut s, corner) = with_a_shape_past_the_corner();
        let path = dir.path(&format!("large.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = reopened(&path);
        assert!(near(size(&mut again).0, 16.5), "{extension}: {:?}", size(&mut again));
        delete(&mut again, &[corner]);
        let now = size(&mut again);
        assert!(near(now.0, 8.5) && near(now.1, 11.0), "{extension}: {now:?}");
    }
}

#[test]
fn the_print_and_the_pdf_of_the_page_have_the_sheets_that_are_left() {
    let dir = Dir::new();
    let (mut s, corner) = with_a_shape_past_the_corner();
    assert_eq!(run(&mut s, "file.print_preview", json!({}))["sheet_count"], 4);
    assert_eq!(printed(&mut s, &dir), 4);
    delete(&mut s, &[corner]);
    let setup = run(&mut s, "page.setup", json!({}));
    assert_eq!((setup["sheets"]["across"].as_u64(), setup["sheets"]["down"].as_u64()), (Some(1), Some(1)), "{setup}");
    assert_eq!(run(&mut s, "file.print_preview", json!({}))["sheet_count"], 1);
    assert_eq!(printed(&mut s, &dir), 1);
}
