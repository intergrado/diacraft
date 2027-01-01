//! The `UniqueID` of a master that was changed, and what names it. The documents are built here, with no session.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Master, Shape, ShapeList, Sheet};
use diacraft_testkit::theme::ThemeXml;

use super::super::tests::{A, B, C, doc_with, master};
use super::renew_changed;
use crate::stencil::unique::same_prefix;

fn unique(doc: &Document, id: u32) -> Option<&str> {
    doc.master(id).unwrap().unique_id.as_deref()
}

/// `doc` after `change` in the master `id`, for which the masters `asked` are looked at.
fn after(doc: &Document, id: u32, asked: &[u32], change: impl FnOnce(&mut Master)) -> Document {
    let mut now = doc.clone();
    let at = now.masters.iter().position(|m| m.id == id).unwrap();
    change(Arc::make_mut(now.masters.get_mut(at).unwrap()));
    renew_changed(&mut now, doc, asked).unwrap();
    now
}

fn prompt(words: &str) -> impl FnOnce(&mut Master) + '_ {
    move |master| master.raw.push("Prompt", words)
}

/// `sheet` with the formula `source` in its cell `Named`.
fn naming(sheet: &Arc<Sheet>, source: &str) -> Arc<Sheet> {
    let mut sheet = Sheet::clone(sheet);
    sheet.set_cell(&CellAddr::direct("Named"), Cell::with_formula(source, None)).unwrap();
    Arc::new(sheet)
}

fn named(sheet: &Sheet) -> &str {
    sheet.cells.get("Named").and_then(|cell| cell.formula.text()).unwrap()
}

/// Catches a master that is given one with no change, one that was not asked for, and one that keeps what it had.
#[test]
fn a_master_gets_a_new_unique_id_when_it_was_asked_for_and_is_another() {
    let doc = doc_with(vec![master(3, "Box", Some(A), Some(B)), master(4, "Disc", Some(C), None)]);
    let same = after(&doc, 3, &[3, 4], |_| ());
    assert_eq!(same, doc);
    assert_eq!(unique(&after(&doc, 3, &[4], prompt("x")), 3), Some(A));
    let now = after(&doc, 3, &[3, 4], prompt("x"));
    let given = unique(&now, 3).unwrap();
    assert!(!same_prefix(given, A) && given.as_bytes().get(15) == Some(&b'8'), "{given}");
    assert_eq!((now.master(3).unwrap().raw.get("BaseID"), unique(&now, 4)), (Some(B), Some(C)));
    // The same change of the same master gives the same one, and another change another.
    assert_eq!(unique(&after(&doc, 3, &[3], prompt("x")), 3), Some(given));
    assert_ne!(unique(&after(&doc, 3, &[3], prompt("y")), 3), Some(given));
    // A list that names it twice gives it one.
    assert_eq!(unique(&after(&doc, 3, &[3, 3], prompt("x")), 3), Some(given));
}

/// Catches one that stays without, and one that is worked out from nothing but the change.
#[test]
fn a_master_with_no_unique_id_gets_one_that_its_base_id_has_a_part_in() {
    let given = |base: &str| {
        let doc = doc_with(vec![master(3, "Box", None, Some(base))]);
        unique(&after(&doc, 3, &[3], prompt("x")), 3).unwrap().to_owned()
    };
    assert!(!same_prefix(&given(B), &given(C)));
}

/// Catches two masters that are one to the VSDX application.
#[test]
fn the_new_unique_id_is_none_that_another_master_has() {
    let twins = doc_with(vec![master(3, "Box", Some(A), Some(B)), master(4, "Box", Some(A), Some(B))]);
    let first = after(&twins, 3, &[3], prompt("x"));
    let both = after(&first, 4, &[4], prompt("x"));
    assert!(!same_prefix(unique(&both, 3).unwrap(), unique(&both, 4).unwrap()));
    // Two of one step too.
    let mut now = twins.clone();
    for at in 0..2 {
        Arc::make_mut(now.masters.get_mut(at).unwrap()).raw.push("Prompt", "x");
    }
    renew_changed(&mut now, &twins, &[3, 4]).unwrap();
    assert!(!same_prefix(unique(&now, 3).unwrap(), unique(&now, 4).unwrap()));
}

/// Every place a formula can stand: the document's sheet, a style's, a page's, a master's, and the shapes of a page and of a master. Catches a place that is forgotten, and a master that counts as
/// changed for the name it holds.
#[test]
fn every_use_of_the_old_unique_id_names_the_new_one() {
    let mut other = master(4, "Disc", Some(C), None);
    let mut doc = doc_with(vec![master(3, "Box", Some(A), Some(B))]);
    let held = format!("USE({})+USE(\"Box\")+USE({C})", A.to_ascii_lowercase());
    doc.sheet = naming(&doc.sheet, &held);
    let style = Arc::make_mut(doc.styles.get_mut(0).unwrap());
    style.sheet = naming(&style.sheet, &held);
    let mut shape = Shape::new(1);
    shape.sheet = naming(&shape.sheet, &held);
    let shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.sheet = naming(&page.sheet, &held);
    page.edit_shapes(|list| *list = shapes.clone());
    other.sheet = naming(&other.sheet, &held);
    other.edit_shapes(|list| *list = shapes);
    doc.add_master(other).unwrap();

    let now = after(&doc, 3, &[3], prompt("x"));
    let wanted = format!("USE({})+USE(\"Box\")+USE({C})", unique(&now, 3).unwrap());
    let disc = now.master(4).unwrap();
    let page = now.pages.get(0).unwrap();
    let sheets = [
        ("the document", &now.sheet),
        ("a style", &now.styles.get(0).unwrap().sheet),
        ("a page", &page.sheet),
        ("a shape of a page", &page.shapes.get(0).unwrap().sheet),
        ("a master", &disc.sheet),
        ("a shape of a master", &disc.shapes.get(0).unwrap().sheet),
    ];
    for (what, sheet) in sheets {
        assert_eq!(named(sheet), wanted, "{what}");
    }
    assert_eq!(disc.unique_id.as_deref(), Some(C), "the master that holds the name is no changed one");
}

/// Of two masters with one `UniqueID` the first is the one it names. Catches a formula that goes over to the second when that is changed.
#[test]
fn a_use_stays_with_the_first_of_two_masters_with_one_unique_id() {
    let mut doc = doc_with(vec![master(3, "Box", Some(A), Some(B)), master(4, "Disc", Some(A), Some(C))]);
    doc.sheet = naming(&doc.sheet, &format!("USE({A})"));
    assert_eq!(named(&after(&doc, 4, &[4], prompt("x")).sheet), format!("USE({A})"));
    assert_ne!(named(&after(&doc, 3, &[3], prompt("x")).sheet), format!("USE({A})"));
}

/// A colour set's theme part names the master that holds the colours. Catches a part that names a master no more, whose colours are then lost.
#[test]
fn a_theme_part_names_the_master_by_the_new_unique_id() {
    let mut doc = doc_with(vec![master(3, "Set", Some(A), Some(B))]);
    doc.themes.push(ThemeXml::default().custom_part(A));
    doc.themes.push(ThemeXml::default().part_with_guid(A));
    let now = after(&doc, 3, &[3], prompt("x"));
    let guid = |doc: &Document| doc.themes.get(0).unwrap().color_scheme_id.clone().unwrap().scheme_guid;
    assert_eq!(guid(&doc).as_deref(), Some(A));
    assert_eq!(guid(&now).as_deref(), unique(&now, 3));
    assert_eq!(now.themes.get(0).unwrap().slots, doc.themes.get(0).unwrap().slots);
    assert!(Arc::ptr_eq(now.themes.get(1).unwrap(), doc.themes.get(1).unwrap()), "a scheme of another number is its own, whatever GUID it has");
}
