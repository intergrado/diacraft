//! A shape taken away by a delete or a cut makes whole sheets of a page of another size, as a move does, and a page of whole sheets
//! loses the sheet that a deletion empties.

use diacraft_engine::Session;
use diacraft_testkit::build::package::{PageSpec, VsdxBuilder, shape};
use serde_json::json;

use super::auto_size_shrink::pin;
use super::{near, size};
use crate::support::native_common::{Dir, opened};
use crate::{check_session, run, snapshot};

const SEVEN_AND_HALF_BY_SIX: &str = r#"<Cell N="PageWidth" V="7.5"/><Cell N="PageHeight" V="6"/><Cell N="DrawingResizeType" V="1"/><Cell N="PageLeftMargin" V="0.25"/><Cell N="PageRightMargin" V="0.25"/><Cell N="PageTopMargin" V="0.25"/><Cell N="PageBottomMargin" V="0.25"/>"#;

const TWO_SHEETS: &str = r#"<Cell N="PageWidth" V="17"/><Cell N="PageHeight" V="11"/><Cell N="DrawingResizeType" V="1"/><Cell N="PaperKind" V="1"/><Cell N="PrintPageOrientation" V="1"/><Cell N="PageLeftMargin" V="0"/><Cell N="PageRightMargin" V="0"/><Cell N="PageTopMargin" V="0"/><Cell N="PageBottomMargin" V="0"/>"#;

fn boxed(id: u32, (x, y): (f64, f64)) -> String {
    let cells = [("PinX", x), ("PinY", y), ("Width", 1.2), ("Height", 0.8), ("LocPinX", 0.6), ("LocPinY", 0.4)];
    shape(id, &cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect::<String>())
}

fn opened_page(dir: &Dir, sheet: &str, pins: &[(f64, f64)]) -> Session {
    let boxes: String = pins.iter().zip(1..).map(|(pin, id)| boxed(id, *pin)).collect();
    let page = PageSpec::new(1, "Page-1").sheet(sheet).shapes(&boxes);
    opened(&dir.write("page.vsdx", &VsdxBuilder::new().page(page).build()))
}

fn close(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!(near(got.0, want.0) && near(got.1, want.1), "{what}: {got:?}, want {want:?}");
}

#[test]
fn a_shape_deleted_or_cut_from_a_page_of_another_size_makes_whole_sheets_as_a_move_does() {
    for (command, name, count) in [("shape.delete", "Delete", "deleted"), ("edit.cut", "Cut", "cut")] {
        let dir = Dir::new();
        let mut s = opened_page(&dir, SEVEN_AND_HALF_BY_SIX, &[(2.0, 2.0), (4.0, 3.0)]);
        let before = snapshot(&s);
        close(size(&mut s), (7.5, 6.0), "opened at its own size");
        let answer = run(&mut s, command, json!({"ids": [1], "page": 1}));
        assert_eq!(answer[count], json!(1), "{name}: {answer}");
        close(size(&mut s), (8.5, 11.0), &format!("{name}: a shape taken away makes whole sheets"));
        let kept = pin(&s, 2);
        assert!(near(kept.0, 4.0) && near(kept.1, 3.0), "{name}: the other shape stays: {kept:?}");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "{name}: one step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{name}: one undo gives the shape and the page back");
        close(size(&mut s), (7.5, 6.0), &format!("{name}: undone size"));
        let moved = snapshot(&s);
        run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.125, "dy": 0.0, "page": 1}));
        close(size(&mut s), (8.5, 11.0), &format!("{name}: a move makes whole sheets"));
        let now = pin(&s, 2);
        assert!(near(now.0, 4.125) && near(now.1, 3.0), "{name}: the shape moved: {now:?}");
        assert_eq!(snapshot(&s).undo_steps, moved.undo_steps + 1, "{name}: the move is one step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, moved.document, "{name}: one undo gives the page and the shape back");
        close(size(&mut s), (7.5, 6.0), &format!("{name}: undone move size"));
        let (x, y) = pin(&s, 2);
        assert!(near(x, 4.0) && near(y, 3.0), "{name}: undone shape: {x}, {y}");
        assert_eq!(check_session(&s), Ok(()), "{name}");
    }
}

#[test]
fn deleting_the_shape_of_the_second_sheet_of_a_whole_page_takes_that_sheet_away() {
    let dir = Dir::new();
    let mut s = opened_page(&dir, TWO_SHEETS, &[(3.0, 5.0), (12.0, 5.0)]);
    close(size(&mut s), (17.0, 11.0), "two whole Letter sheets across");
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.delete", json!({"ids": [2], "page": 1}));
    assert_eq!(answer["deleted"], json!(1), "{answer}");
    close(size(&mut s), (8.5, 11.0), "the emptied second sheet goes");
    let (x, y) = pin(&s, 1);
    assert!(near(x, 3.0) && near(y, 5.0), "the first shape stays: {x}, {y}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    close(size(&mut s), (17.0, 11.0), "one undo gives the sheet and the shape back");
    assert_eq!(check_session(&s), Ok(()));
}
