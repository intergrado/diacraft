use super::super::tests::grouped;
use super::*;
use crate::draw::write_length;

fn sheet_of(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap())
}

/// The formula and the number that the shape `id` holds itself in the cell `name`.
fn held(doc: &Document, id: u32, name: &str) -> (Option<String>, f64) {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let cell = doc.shape(&at).unwrap().sheet.cell(name).unwrap();
    (cell.formula.text().map(str::to_owned), cell.value.as_ref().unwrap().number().unwrap())
}

/// A drawing after an edit that made the group 8 inches wide and wrote the numbers 2 and 1 in `PinX` and `Width` of its first member, as it was before and after.
fn edited() -> (Document, Document, u32, u32) {
    let (before, ids, group) = grouped(2);
    let mut after = before.clone();
    let (outer, member) = (sheet_of(&after, group), sheet_of(&after, ids[0]));
    write_length(&mut after, &outer, "Width", 8.0).unwrap();
    write_length(&mut after, &member, "PinX", 2.0).unwrap();
    write_length(&mut after, &member, "Width", 1.0).unwrap();
    (before, after, group, ids[0])
}

#[test]
fn a_number_written_in_an_edit_that_sized_the_group_too_is_a_share_of_the_new_size() {
    let (before, mut after, group, member) = edited();
    let up = held(&after, member, "PinY");
    tie_again(&mut after, &before, 1).unwrap();
    assert_eq!(held(&after, member, "PinX"), (Some(format!("Sheet.{group}!Width*0.25")), 2.0));
    assert_eq!(held(&after, member, "Width"), (Some(format!("Sheet.{group}!Width*0.125")), 1.0));
    assert_eq!(held(&after, member, "PinY"), up, "a cell the edit did not write");
}

#[test]
fn a_number_given_for_a_cell_by_name_stands_and_the_cell_beside_it_is_a_share_again() {
    let (before, mut after, group, member) = edited();
    tie_again_but(&mut after, &before, 1, &[member], &["Width"]).unwrap();
    assert_eq!(held(&after, member, "Width"), (None, 1.0));
    assert_eq!(held(&after, member, "PinX"), (Some(format!("Sheet.{group}!Width*0.25")), 2.0));
    // The name of another shape holds nothing back.
    let (before, mut after, group, member) = edited();
    tie_again_but(&mut after, &before, 1, &[group], &["Width"]).unwrap();
    assert_eq!(held(&after, member, "Width"), (Some(format!("Sheet.{group}!Width*0.125")), 1.0));
}

#[test]
fn a_page_that_is_not_there_and_an_edit_of_another_page_change_nothing() {
    let (before, mut after, _, member) = edited();
    tie_again(&mut after, &before, 7).unwrap();
    assert_eq!(held(&after, member, "PinX"), (None, 2.0));
    let same = before.clone();
    let mut again = before.clone();
    tie_again(&mut again, &before, 1).unwrap();
    assert!(again.pages.iter().zip(same.pages.iter()).all(|(a, b)| Arc::ptr_eq(a, b)), "nothing was changed, and nothing is written");
}
