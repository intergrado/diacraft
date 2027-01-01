use diacraft_doc::RowKey;

use super::super::fixtures::{drawing, rows_of};
use super::*;

#[test]
fn a_row_is_a_resource_by_its_number_as_the_list_spells_it() {
    let doc = drawing(&[
        ("BpmnResources", "Clerk"),
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_1_Kind", "Entity"),
        ("BpmnResource_1_Settings", "k1"),
        ("BpmnResource_07", "Seven"),
        ("BpmnResource_0", "Zero"),
        ("BpmnResource_x", "X"),
        ("BpmnResource_1000001", "High"),
        ("BpmnResource_99999999999999999999", "Higher"),
        ("BpmnResourceNext", "4"),
    ]);
    let stored = Stored::read(&doc);
    assert_eq!(stored.names.into_iter().collect::<Vec<_>>(), [(1, "Clerk".to_owned())]);
    assert_eq!(stored.kinds.into_iter().collect::<Vec<_>>(), [(1, "Entity".to_owned())]);
    assert_eq!((stored.joined.as_deref(), stored.counter.as_deref(), stored.past), (Some("Clerk"), Some("4"), 2));
}

#[test]
fn a_list_that_stands_so_is_not_written_again() {
    let rows = [("BpmnResourceNext", "2"), ("BpmnResource_1", "Clerk"), ("BpmnResource_1_Kind", "Role"), ("BpmnResources", "Clerk")];
    let mut doc = drawing(&rows);
    let list = List::read(&doc);
    assert_eq!(write(&mut doc, &list, None), Ok(Vec::new()));
    assert_eq!(rows_of(&doc), rows.map(|(row, value)| (row.to_owned(), value.to_owned())));
}

#[test]
fn both_kinds_of_rows_are_written_alike() {
    let mut doc =
        drawing(&[("BpmnResources", "Finance;Clerk"), ("BpmnResource_1", "Clerk"), ("BpmnResource_4", "Auditor"), ("BpmnResource_4_Kind", "Person")]);
    let list = List::read(&doc);
    write(&mut doc, &list, None).unwrap();
    let rows = [
        ("BpmnResourceNext", "6"),
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_1_Kind", "Role"),
        ("BpmnResource_4", "Auditor"),
        // A word that is neither kind says Role and is not written over.
        ("BpmnResource_4_Kind", "Person"),
        ("BpmnResource_5", "Finance"),
        ("BpmnResource_5_Kind", "Role"),
        ("BpmnResources", "Finance;Clerk;Auditor"),
    ];
    assert_eq!(rows_of(&doc), rows.map(|(row, value)| (row.to_owned(), value.to_owned())));
}

#[test]
fn a_row_marked_deleted_is_no_resource_and_takes_no_write_away() {
    let mut doc = drawing(&[("BpmnResource_1", "Clerk"), ("BpmnResource_2", "Finance")]);
    let sheet = std::sync::Arc::make_mut(&mut doc.sheet);
    for row in ["BpmnResource_2", "BpmnResources"] {
        sheet.row_mut(&section(), &RowKey::name(row)).unwrap().del = true;
    }
    let list = List::read(&doc);
    assert_eq!(list.items.iter().map(|resource| resource.number).collect::<Vec<_>>(), [1]);
    write(&mut doc, &list, None).unwrap();
    assert_eq!(rows_of(&doc).last(), Some(&("BpmnResources".to_owned(), "Clerk".to_owned())));
}
