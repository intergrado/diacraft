//! Keeping Autolink After Refresh in the drawing: the document sheet's User row and its value through every file, and the one step of Undo that
//! changes it. All values are invented.

use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::xml::{El, parse};
use diacraft_container::zip::Archive;
use diacraft_doc::{Document, FormulaSlot, Row, RowKey, SectionKey};
use diacraft_engine::Session;
use serde_json::json;

use crate::support::native_common::Dir;
use crate::{blank_session, run};

const ROW: &str = "msvDontApplyLinkAfterRefresh";

/// The row of the document sheet's User section, when it is there.
fn row_of(doc: &Document) -> Option<Arc<Row>> {
    let section = doc.sheet.section(&SectionKey::new("User", None)).filter(|section| !section.del)?;
    let row = section.row(&RowKey::name(ROW)).filter(|row| !row.del)?;
    Some(Arc::clone(row))
}

fn row_in(s: &Session) -> Option<Arc<Row>> {
    row_of(s.document()?)
}

fn reads(s: &mut Session) -> Option<serde_json::Value> {
    s.execute("data.autolink_after_refresh", &json!({})).ok()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn assert_row(row: &Row, value: &str) {
    let held = row.cells.get("Value").unwrap_or_else(|| panic!("the row has no Value cell: {row:?}"));
    assert_eq!(held.value.as_ref().map(|v| v.text()), Some(value), "the row's Value");
    assert_eq!(held.unit.as_deref(), Some("BOOL"), "the row's Value unit");
    let prompt = row.cells.get("Prompt").unwrap_or_else(|| panic!("the row has no Prompt cell: {row:?}"));
    assert_eq!(prompt.formula, FormulaSlot::NoFormula, "the row's Prompt holds no formula");
    assert_eq!(prompt.value.as_ref().map(|v| v.text()), Some(""), "the row's Prompt is empty");
}

fn open(path: &str) -> Session {
    let mut s = Session::isolated();
    s.execute("file.open", &json!({"path": path})).unwrap_or_else(|e| panic!("{path} did not open: {e}"));
    s
}

/// The bytes of the part `name` of the archive in `dir`.
fn part_bytes(dir: &Dir, file: &str, name: &str) -> Vec<u8> {
    let bytes = dir.read(file);
    if file.ends_with(".vsdx") {
        let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
        return package.part(name).unwrap_or_else(|| panic!("{file} has no {name}")).to_vec();
    }
    let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position(name).unwrap_or_else(|| panic!("{file} has no {name}"));
    archive.inflate(at, &mut Work::default()).unwrap()
}

fn find_user_row(el: &El) -> Option<&El> {
    if el.is("Section")
        && el.attr("N") == Some("User")
        && let Some(row) = el.children_named("Row").find(|row| row.attr("N") == Some(ROW))
    {
        return Some(row);
    }
    el.elements().find_map(find_user_row)
}

fn assert_part_row(bytes: &[u8], value: &str) {
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    let tree = parse(text.as_bytes()).unwrap();
    let row = find_user_row(&tree).unwrap_or_else(|| panic!("no User row in the document sheet: {text}"));
    let held = row.children_named("Cell").find(|cell| cell.attr("N") == Some("Value")).unwrap_or_else(|| panic!("no Value cell: {text}"));
    assert_eq!(held.attr("V"), Some(value), "Value V in {text}");
    assert_eq!(held.attr("U"), Some("BOOL"), "Value U in {text}");
    let prompt = row.children_named("Cell").find(|cell| cell.attr("N") == Some("Prompt")).unwrap_or_else(|| panic!("no Prompt cell: {text}"));
    assert_eq!(prompt.attr("V").unwrap_or(""), "", "Prompt V in {text}");
    assert_eq!(prompt.attr("F"), Some("No Formula"), "Prompt F in {text}");
}

fn trip(ext: &str, part: &str) {
    let dir = Dir::new();
    let file = format!("drawing.{ext}");
    let path = dir.path(&file);
    let mut s = blank_session();
    assert!(row_in(&s).is_none(), "{ext}: a new drawing has no row");
    assert_eq!(s.execute("data.autolink_after_refresh", &json!({})).ok(), Some(json!({"on": true})), "{ext}: a new drawing reads ticked");
    assert_eq!(
        s.execute("data.autolink_after_refresh", &json!({"on": false})).ok(),
        Some(json!({"on": false, "changed": true})),
        "{ext}: clearing it"
    );
    let row = row_in(&s).unwrap_or_else(|| panic!("{ext}: clearing adds the row"));
    assert_row(&row, "1");

    run(&mut s, "file.save_as", json!({"path": path}));
    assert_part_row(&part_bytes(&dir, &file, part), "1");
    let mut opened = open(&path);
    assert_eq!(opened.execute("data.autolink_after_refresh", &json!({})).ok(), Some(json!({"on": false})), "{ext}: opened again it reads cleared");
    assert_row(&row_in(&opened).expect("the opened drawing holds the row"), "1");
    assert_eq!(
        opened.execute("data.autolink_after_refresh", &json!({"on": true})).ok(),
        Some(json!({"on": true, "changed": true})),
        "{ext}: ticking it again"
    );
    assert_row(&row_in(&opened).expect("ticking keeps the row"), "0");
    run(&mut opened, "file.save", json!({}));
    assert_part_row(&part_bytes(&dir, &file, part), "0");
    let mut again = open(&path);
    assert_row(&row_in(&again).expect("the row stays after ticking"), "0");
    assert_eq!(again.execute("data.autolink_after_refresh", &json!({})).ok(), Some(json!({"on": true})), "{ext}: opened again it reads ticked");
}

#[test]
fn autolink_after_refresh_is_kept_through_vsdx() {
    trip("vsdx", crate::support::DOCUMENT_PART);
}

#[test]
fn autolink_after_refresh_is_kept_through_diacraft() {
    trip("diacraft", "document.xml");
}

#[test]
fn autolink_after_refresh_is_kept_through_odg() {
    trip("odg", "DiaCraft/document.xml");
}

#[test]
fn autolink_after_refresh_is_one_undo_step_and_setting_what_is_set_is_no_step() {
    let mut s = blank_session();
    assert!(!s.is_dirty(), "a new drawing is clean");
    assert_eq!(reads(&mut s), Some(json!({"on": true})), "a new drawing reads ticked");
    let before = undo_steps(&s);
    assert_eq!(run(&mut s, "data.autolink_after_refresh", json!({"on": true})), json!({"on": true, "changed": false}));
    assert_eq!(undo_steps(&s), before, "setting what is set is no step");
    assert!(!s.is_dirty(), "setting what is set leaves the drawing clean");

    assert_eq!(run(&mut s, "data.autolink_after_refresh", json!({"on": false})), json!({"on": false, "changed": true}));
    assert_eq!(undo_steps(&s), before + 1, "clearing is one undo step");
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Autolink After Refresh"));
    assert!(s.is_dirty(), "the change marks the drawing changed");
    assert_eq!(reads(&mut s), Some(json!({"on": false})));
    assert_eq!(run(&mut s, "data.autolink_after_refresh", json!({"on": false})), json!({"on": false, "changed": false}));
    assert_eq!(undo_steps(&s), before + 1, "setting what is set is no step");

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(reads(&mut s), Some(json!({"on": true})), "undo takes the clearing back");
    assert!(!s.is_dirty(), "undo leaves the drawing clean again");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(reads(&mut s), Some(json!({"on": false})), "redo brings the clearing again");
    assert_eq!(undo_steps(&s), before + 1);

    assert_eq!(run(&mut s, "data.autolink_after_refresh", json!({"on": true})), json!({"on": true, "changed": true}));
    assert_eq!(undo_steps(&s), before + 2, "ticking is one undo step");
    assert_row(&row_in(&s).expect("the row stays"), "0");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(reads(&mut s), Some(json!({"on": false})));
    assert_row(&row_in(&s).expect("the row is there again"), "1");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(reads(&mut s), Some(json!({"on": true})));
}
