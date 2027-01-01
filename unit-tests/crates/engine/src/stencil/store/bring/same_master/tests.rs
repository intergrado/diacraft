//! Which master of a drawing is the one that comes, step by step. The documents are built here, with no session.

use std::sync::Arc;

use diacraft_doc::{Document, Master};

use super::super::tests::{A, B, C, D, doc_with, master};
use super::super::{Identity, bring_master};
use super::{Way, find_same_master, unique_id_for};
use crate::stencil::unique::{prefix_key, renewed};

const BOTH: Identity = Identity { unique_is_unique: true, base_is_unique: true };
/// The `BaseID` of a master of a built-in stencil, by its form.
const BUILT_IN: &str = "{D1AC0001-0001-4000-8000-000000000001}";
const EVERY: [Way; 3] = [Way::Dropped, Way::Pasted, Way::ByIds];

fn dropped(doc: &Document, source: &Master, identity: Identity) -> Option<u32> {
    find_same_master(doc, source, identity, Way::Dropped)
}

fn ticked(id: u32, name: &str, unique: Option<&str>, base: Option<&str>) -> Master {
    let mut held = master(id, name, unique, base);
    held.raw.push("MatchByName", "1");
    held
}

#[test]
fn a_unique_id_matches_when_the_base_ids_agree_or_one_side_has_none() {
    let source = master(1, "Box", Some(A), Some(B));
    // Same UniqueID and BaseID: the very master.
    assert_eq!(dropped(&doc_with(vec![master(7, "Box", Some(A), Some(B))]), &source, BOTH), Some(7));
    // GUIDs are compared in any case, with their blanks trimmed.
    let lower = A.to_ascii_lowercase();
    assert_eq!(dropped(&doc_with(vec![master(7, "Box", Some(&format!(" {lower} ")), Some(B))]), &source, BOTH), Some(7));
    // Same UniqueID, another BaseID: another master that happens to hold the number.
    assert_eq!(dropped(&doc_with(vec![master(7, "Box", Some(A), Some(C))]), &source, BOTH), None);
    // Same UniqueID, and the document's master has no BaseID: nothing says they differ.
    assert_eq!(dropped(&doc_with(vec![master(7, "Box", Some(A), None)]), &source, BOTH), Some(7));
    // Nothing alike.
    assert_eq!(dropped(&doc_with(vec![master(7, "Box", Some(C), Some(C))]), &source, BOTH), None);
    // The first three groups are the id: the last two are another program's own.
    let resaved = "{AAAAAAAA-0000-4000-8E40-00608CF305B2}";
    assert_eq!(dropped(&doc_with(vec![master(7, "Box", Some(resaved), Some(B))]), &source, BOTH), Some(7));
}

/// Another `UniqueID` is another version of the master, for a person who drops or pastes. What is brought for something else is the drawing's all the same.
#[test]
fn a_base_id_matches_another_unique_id_and_the_same_name_is_preferred() {
    let source = master(1, "Box", Some(A), Some(B));
    let find = |doc: &Document, way| find_same_master(doc, &source, BOTH, way);
    let named = doc_with(vec![master(3, "Other", Some(C), Some(B)), master(4, "Box", Some(D), Some(B))]);
    assert_eq!(find(&named, Way::ByIds), Some(4), "of two with the BaseID the one called the same");
    let others = doc_with(vec![master(3, "Other", Some(C), Some(B)), master(4, "Else", Some(D), Some(B))]);
    assert_eq!(find(&others, Way::ByIds), Some(3), "else the first");
    for doc in [&named, &others] {
        assert_eq!([find(doc, Way::Dropped), find(doc, Way::Pasted)], [None, None]);
    }
    // Where either has no UniqueID nothing says that they are two versions.
    let bare = doc_with(vec![master(3, "Other", None, Some(B)), master(4, "Box", None, Some(B)), master(5, "Box", Some(C), Some(B))]);
    assert_eq!(dropped(&bare, &source, BOTH), Some(4));
    let source = master(1, "Box", None, Some(B));
    assert_eq!(dropped(&doc_with(vec![master(6, "Else", Some(C), Some(B))]), &source, Identity { unique_is_unique: false, ..BOTH }), Some(6));
}

#[test]
fn an_id_that_other_masters_of_the_source_hold_matches_nothing_by_itself() {
    let source = master(1, "Box", Some(A), Some(B));
    let doc = doc_with(vec![master(7, "Box", Some(A), Some(B))]);
    // With the UniqueID shared, the BaseID alone decides; with both shared nothing does.
    assert_eq!(dropped(&doc, &source, Identity { unique_is_unique: false, base_is_unique: true }), Some(7));
    assert_eq!(dropped(&doc, &source, Identity { unique_is_unique: false, base_is_unique: false }), None);
    assert_eq!(dropped(&doc, &source, Identity { unique_is_unique: true, base_is_unique: false }), Some(7));
}

/// A tick on the drawing's master is its owner's word that the name decides. The master that comes has no say, and what is brought for something else does not ask.
#[test]
fn the_drawings_master_that_is_ticked_is_found_by_its_name_whatever_the_ids_say() {
    let source = master(1, "Box", Some(A), Some(B));
    let doc = doc_with(vec![master(2, "Else", Some(A), Some(B)), ticked(3, "BOX", Some(C), Some(D)), ticked(4, "Box", Some(D), Some(C))]);
    assert_eq!(EVERY.map(|way| find_same_master(&doc, &source, BOTH, way)), [Some(3), Some(3), Some(2)]);
    // The universal name is the one that counts, and the name of a master that has no universal one.
    let mut translated = ticked(5, "Kasten", Some(C), Some(D));
    translated.name_u = Some(Arc::from("Box"));
    assert_eq!(dropped(&doc_with(vec![translated]), &source, BOTH), Some(5));
    let mut local = ticked(6, "Box", Some(C), Some(D));
    local.name_u = Some(Arc::from("Crate"));
    assert_eq!(dropped(&doc_with(vec![local]), &source, BOTH), None);
    let mut unnamed = ticked(7, "Box", Some(C), Some(D));
    unnamed.name_u = None;
    assert_eq!(dropped(&doc_with(vec![unnamed]), &source, BOTH), Some(7));
    // No tick, one taken away and one on the master that comes say nothing.
    let mut cleared = master(8, "Box", Some(C), Some(D));
    cleared.raw.push("MatchByName", "0");
    let doc = doc_with(vec![master(9, "Box", Some(C), Some(D)), cleared]);
    assert_eq!(dropped(&doc, &source, BOTH), None);
    assert_eq!(dropped(&doc, &ticked(1, "Box", Some(A), Some(B)), BOTH), None);
}

/// A copy whose own id was taken when it came is known by the one it was given.
#[test]
fn a_copy_that_was_given_another_unique_id_for_a_clash_is_found_by_it() {
    let source = master(1, "Box", Some(A), Some(B));
    let stranger = master(2, "Stranger", Some(A), Some(C));
    let mut doc = doc_with(vec![stranger]);
    for (n, base) in [(1, D), (2, B)] {
        let given = unique_id_for(&doc, Some(A)).unwrap();
        assert_eq!(&*given, renewed(A, n), "copy {n}");
        assert_eq!(dropped(&doc, &source, BOTH), None, "none of the source's own BaseID yet");
        doc.add_master(master(10 + u32::try_from(n).unwrap(), "Box", Some(&given), Some(base))).unwrap();
    }
    assert_eq!(dropped(&doc, &source, BOTH), Some(12));
    assert!(!bring_master(&mut doc, &doc_with(vec![source]), 0, BOTH).unwrap().added);
}

/// A copy made in a stencil beside its original has an id made in the same way. It was made to be changed, so it is a master of its own, and the original is not taken for it.
#[test]
fn a_copy_made_beside_its_original_in_the_stencil_is_not_the_original() {
    let (original, copy) = (master(1, "Box", Some(A), Some(B)), master(2, "Box.2", Some(&renewed(A, 1)), Some(B)));
    let only_copy = doc_with(vec![copy.clone()]);
    assert_eq!(dropped(&only_copy, &original, BOTH), None);
    assert_eq!(dropped(&only_copy, &copy, BOTH), Some(2));
    let both = doc_with(vec![copy.clone(), original.clone()]);
    assert_eq!((dropped(&both, &original, BOTH), dropped(&both, &copy, BOTH)), (Some(1), Some(2)), "each its own, in either order");
}

/// Two builds give a built-in master one `BaseID` and two `UniqueID`s. In a paste two unchanged copies of it are one master; a changed one is another.
#[test]
fn unchanged_copies_of_a_built_in_master_are_one_in_a_paste_alone() {
    let made = |digit: char| format!("{{12345678-9ABC-{digit}DEF-8000-000000000001}}");
    let held = |unique: Option<&str>, base| doc_with(vec![master(7, "Box", unique, Some(base))]);
    let source = master(1, "Box", Some(A), Some(BUILT_IN));
    let doc = held(Some(&made('4')), BUILT_IN);
    assert_eq!(EVERY.map(|way| find_same_master(&doc, &source, BOTH, way)), [None, Some(7), Some(7)]);
    let pasted = |doc: &Document, source: &Master| find_same_master(doc, source, BOTH, Way::Pasted);
    for digit in ['0', '8', '5'] {
        assert_eq!(pasted(&held(Some(&made(digit)), BUILT_IN), &source), None, "the drawing's was changed: {digit}");
        assert_eq!(pasted(&doc, &master(1, "Box", Some(&made(digit)), Some(BUILT_IN))), None, "the one that comes was changed: {digit}");
    }
    assert_eq!(pasted(&held(None, BUILT_IN), &source), Some(7), "no UniqueID says of no change");
    // One changed copy, told by its own id.
    let changed = master(1, "Box", Some(&made('8')), Some(BUILT_IN));
    assert_eq!(pasted(&held(Some(&made('8')), BUILT_IN), &changed), Some(7));
    // A master of any other stencil goes by its `UniqueID`.
    assert_eq!(pasted(&held(Some(&made('4')), B), &master(1, "Box", Some(A), Some(B))), None);
    // Of several the one of the same name, else the first; also from a drawing that holds a changed copy beside.
    let several = doc_with(vec![
        master(3, "Changed", Some(&made('8')), Some(BUILT_IN)),
        master(4, "Else", Some(C), Some(BUILT_IN)),
        master(5, "Box", Some(D), Some(BUILT_IN)),
    ]);
    assert_eq!(find_same_master(&several, &source, Identity { base_is_unique: false, ..BOTH }, Way::Pasted), Some(5));
    assert_eq!(pasted(&several, &master(1, "Crate", Some(A), Some(BUILT_IN))), Some(4));
}

/// The id a copy is given is the first that no master of the drawing starts as, also after the first is taken.
#[test]
fn the_unique_id_of_a_copy_is_its_own_where_the_drawing_has_none_like_it() {
    let mut doc = doc_with(vec![master(1, "One", Some(C), None)]);
    assert_eq!(unique_id_for(&doc, Some(A)).as_deref(), Some(A));
    assert_eq!(unique_id_for(&doc, None), None);
    doc.add_master(master(2, "Two", Some(A), None)).unwrap();
    let first = unique_id_for(&doc, Some(A)).unwrap();
    doc.add_master(master(3, "Three", Some(&first), None)).unwrap();
    let second = unique_id_for(&doc, Some(A)).unwrap();
    let keys = [A, &*first, &*second].map(prefix_key);
    assert!(keys[0] != keys[1] && keys[1] != keys[2] && keys[0] != keys[2], "{keys:?}");
}
