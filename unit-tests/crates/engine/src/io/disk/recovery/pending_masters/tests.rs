//! The tests of the masters a recovery copy adds for master windows: what each is made of, and what a window that cannot be written leaves.

use diacraft_doc::{Master, RawAttrs, Shape};

use super::*;
use crate::master_window::window_document;

/// A document with a hidden master 3 "Box" of one shape.
fn owner() -> Document {
    let mut doc = Document::new_blank();
    let raw = RawAttrs::from_pairs([("Hidden", "1"), ("BaseID", "{11111111-2222-4333-8444-555555555555}"), ("Prompt", "A box")]);
    let mut master = Master { id: 3, name: Some(Arc::from("Box")), name_u: Some(Arc::from("Box")), raw, ..Master::default() };
    master.unique_id = Some(Arc::from("{AAAAAAAA-BBBB-4CCC-8DDD-EEEEEEEEEEEE}"));
    master.rel_id = Some(Arc::from("rId3"));
    master.edit_shapes(|list| list.push(Arc::new(Shape { id: 1, ..Shape::default() })));
    doc.add_master(master).unwrap();
    doc
}

fn window_of(owner: &Document) -> PendingWindow {
    let mark = owner.master(3).unwrap().mark.clone();
    PendingWindow { master: 3, mark, doc: Arc::new(window_document(owner, 0).unwrap()) }
}

/// A document with hidden masters 3, 4 and so on of `names`, each of one shape.
fn owner_with(names: &[&str]) -> Document {
    let mut doc = Document::new_blank();
    for (k, name) in names.iter().enumerate() {
        let id = 3 + u32::try_from(k).unwrap();
        let raw = RawAttrs::from_pairs([("Hidden", "1")]);
        let mut master = Master { id, name: Some(Arc::from(*name)), name_u: Some(Arc::from(*name)), raw, ..Master::default() };
        master.edit_shapes(|list| list.push(Arc::new(Shape { id: 1, ..Shape::default() })));
        doc.add_master(master).unwrap();
    }
    doc
}

/// The window of the master at `at` in `owner`.
fn window_at(owner: &Document, at: usize) -> PendingWindow {
    let master = owner.masters.get(at).unwrap();
    PendingWindow { master: master.id, mark: master.mark.clone(), doc: Arc::new(window_document(owner, at).unwrap()) }
}

#[test]
fn the_new_master_is_a_copy_that_a_person_sees_with_an_identity_of_its_own() {
    let owner = owner();
    let (made, names) = with_pending(&owner, &[window_of(&owner)]);
    assert_eq!(names, ["Box (recovered)"]);
    assert_eq!(made.masters.len(), 2);
    let (was, new) = (made.masters.get(0).unwrap(), made.masters.get(1).unwrap());
    assert_eq!(was, owner.masters.get(0).unwrap(), "the master itself is as it was");
    assert_eq!((new.id, new.name.as_deref(), new.name_u.as_deref()), (4, Some("Box (recovered)"), Some("Box (recovered)")));
    assert!(was.hidden() && !new.hidden(), "a hidden master's changes are in a master that is listed");
    assert!(new.unique_id.is_some() && new.unique_id != was.unique_id);
    assert_eq!((new.raw.get("BaseID"), new.raw.get("Prompt")), (was.raw.get("BaseID"), Some("A box")), "the rest is the master's");
    assert_eq!(new.rel_id, None, "it names no part of the package");
    assert_eq!(new.shapes.len(), 1);
}

/// The master was deleted while its window was open: its changes are kept all the same, under the name the window opened with.
#[test]
fn a_window_whose_master_is_gone_is_kept_under_its_name() {
    let mut owner = owner();
    let window = window_of(&owner);
    owner.masters.remove(0);
    let (made, names) = with_pending(&owner, &[window]);
    assert_eq!(names, ["Box (recovered)"]);
    assert!(made.masters.get(0).is_some_and(|master| master.unique_id.is_some() && master.shapes.len() == 1));
}

#[test]
fn a_window_with_no_page_or_no_shape_leaves_the_others_and_the_owner_as_they_are() {
    let owner = owner();
    let mut empty = window_document(&owner, 0).unwrap();
    empty.pages.get_mut(0).map(|page| Arc::make_mut(page).edit_shapes(|list| *list = diacraft_doc::ShapeList::new())).unwrap();
    let mut no_page = Document::new_blank();
    no_page.pages = diacraft_doc::SharedVec::new();
    let mark = window_of(&owner).mark;
    let bad = [empty, no_page].map(|doc| PendingWindow { master: 3, mark: mark.clone(), doc: Arc::new(doc) });
    let (made, names) = with_pending(&owner, &bad);
    assert!(names.is_empty());
    assert_eq!(made.masters, owner.masters);
    let [first, second] = bad;
    let (made, names) = with_pending(&owner, &[first, window_of(&owner), second]);
    assert_eq!((names.len(), made.masters.len()), (1, 2), "a window that is refused does not stop the next");
}

/// Catches the changes of a window lost, or a copy that takes something of another master that has its master's number by now.
#[test]
fn a_window_whose_masters_number_another_master_has_is_kept_with_nothing_of_that_one() {
    let mut owner = owner();
    let window = window_of(&owner);
    owner.masters.remove(0);
    let raw = RawAttrs::from_pairs([("BaseID", "{99999999-2222-4333-8444-555555555555}"), ("Prompt", "Another")]);
    let mut other = Master { id: 3, name: Some(Arc::from("Other")), name_u: Some(Arc::from("Other")), raw, ..Master::default() };
    other.edit_shapes(|list| list.push(Arc::new(Shape { id: 7, ..Shape::default() })));
    owner.add_master(other).unwrap();
    let (made, names) = with_pending(&owner, &[window]);
    assert_eq!(names, ["Box (recovered)"]);
    assert_eq!(made.masters.len(), 2);
    let (there, new) = (made.masters.get(0).unwrap(), made.masters.get(1).unwrap());
    assert_eq!(there, owner.masters.get(0).unwrap(), "the other master is as it was");
    assert_eq!(new.name.as_deref(), Some("Box (recovered)"));
    assert_eq!(new.raw.get("Prompt"), None, "no prompt of the other master");
    assert_ne!(new.raw.get("BaseID"), there.raw.get("BaseID"));
    assert_eq!(new.shapes.iter().map(|shape| shape.id).collect::<Vec<u32>>(), [1], "the window's shape");
}

/// A master that already says `(recovered)` does not get the word twice when its window has changes.
#[test]
fn a_recovered_master_keeps_the_word_once() {
    let owner = owner_with(&["Box (recovered)"]);
    let (_, names) = with_pending(&owner, &[window_at(&owner, 0)]);
    assert_eq!(names, ["Box (recovered).1"]);
}

/// A recovered master with a number behind the word loses the number and the word: the next name is `Box (recovered)` when it is free, else what a free name gives.
#[test]
fn a_numbered_recovered_master_loses_the_number_and_the_word() {
    let owner = owner_with(&["Box (recovered).1"]);
    let (_, names) = with_pending(&owner, &[window_at(&owner, 0)]);
    assert_eq!(names, ["Box (recovered)"]);
    let owner = owner_with(&["box (Recovered)", "Box (recovered).1"]);
    let (_, names) = with_pending(&owner, &[window_at(&owner, 1)]);
    assert_eq!(names, ["Box (recovered).2"]);
}

/// The ending counts in any case, every ending is cut, and a name that is nothing but `(recovered)` gets `Master`.
#[test]
fn recovered_endings_are_cut_in_any_case_and_nothing_becomes_master() {
    let owner = owner_with(&["Box (Recovered)"]);
    let (_, names) = with_pending(&owner, &[window_at(&owner, 0)]);
    assert_eq!(names, ["Box (recovered).1"]);
    let owner = owner_with(&["Box (recovered) (recovered)"]);
    let (_, names) = with_pending(&owner, &[window_at(&owner, 0)]);
    assert_eq!(names, ["Box (recovered)"]);
    let owner = owner_with(&["(recovered)"]);
    let (_, names) = with_pending(&owner, &[window_at(&owner, 0)]);
    assert_eq!(names, ["Master (recovered)"]);
}

/// No `ID` is left: the window is left out and nothing is said to be there.
#[test]
fn a_document_with_no_master_id_left_takes_no_window() {
    let mut owner = owner();
    owner.add_master(Master { id: u32::MAX, ..Master::default() }).unwrap();
    let window = window_of(&owner);
    let (made, names) = with_pending(&owner, &[window]);
    assert!(names.is_empty());
    assert_eq!(made.masters.len(), 2);
}
