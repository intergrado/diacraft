use super::super::tests::{A, B, C, doc_with, master};
use super::Identity;

#[test]
fn identity_counts_the_ids_of_the_masters_of_a_document() {
    let from = doc_with(vec![
        master(1, "One", Some(A), Some(B)),
        master(2, "Two", Some(A), Some(C)),
        master(3, "Three", Some(C), Some(C)),
        master(4, "Four", None, None),
    ]);
    // The one UniqueID on two masters of two BaseIDs: they are not alike, and each is told by the two ids together.
    assert_eq!(Identity::within(&from, 0), Identity { unique_is_unique: true, base_is_unique: true });
    assert_eq!(Identity::within(&from, 1), Identity { unique_is_unique: true, base_is_unique: false });
    assert_eq!(Identity::within(&from, 2), Identity { unique_is_unique: true, base_is_unique: false });
    assert_eq!(Identity::within(&from, 3), Identity { unique_is_unique: false, base_is_unique: false }, "no id says nothing");
    assert_eq!(Identity::within(&from, 9), Identity { unique_is_unique: false, base_is_unique: false });
}

/// Two masters with ids alike count as sharing the `UniqueID`: its first three groups are the same in any letter case, and the `BaseID`s are the same or one is missing.
#[test]
fn a_unique_id_is_shared_by_the_masters_that_are_alike() {
    let identity = |unique, base| Identity { unique_is_unique: unique, base_is_unique: base };
    let other_end = "{aaaaaaaa-0000-4000-8e40-00608cf305b2}";
    let from = doc_with(vec![master(1, "One", Some(A), Some(B)), master(2, "Two", Some(other_end), Some(&B.to_lowercase()))]);
    assert_eq!([Identity::within(&from, 0), Identity::within(&from, 1)], [identity(false, false); 2], "one version, copied");
    let from = doc_with(vec![master(1, "One", Some(A), Some(B)), master(2, "Two", Some(A), None), master(3, "Three", Some(A), Some(C))]);
    assert_eq!(Identity::within(&from, 0), identity(false, true), "alike to the one with no BaseID");
    assert_eq!(Identity::within(&from, 1), identity(false, false), "alike to both");
    assert_eq!(Identity::within(&from, 2), identity(false, true));
    // Two versions of one master: the `UniqueID`s tell them apart, and the `BaseID` does not.
    let from = doc_with(vec![master(1, "One", Some(A), Some(B)), master(2, "Two", Some(C), Some(B))]);
    assert_eq!([Identity::within(&from, 0), Identity::within(&from, 1)], [identity(true, false); 2]);
    // A blank id is none.
    let from = doc_with(vec![master(1, "One", Some(" "), Some(""))]);
    assert_eq!(Identity::within(&from, 0), identity(false, false));
}
