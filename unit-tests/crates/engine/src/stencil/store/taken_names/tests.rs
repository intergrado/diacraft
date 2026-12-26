//! Unit tests of the free name a master takes.

use std::sync::Arc;

use diacraft_doc::{Document, Master};

use super::*;

fn named(id: u32, name: &str) -> Master {
    Master { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Master::default() }
}

fn with(names: &[&str]) -> Document {
    let mut doc = Document::new_blank();
    for (k, name) in names.iter().enumerate() {
        doc.add_master(named(u32::try_from(k).unwrap() + 1, name)).unwrap();
    }
    doc
}

fn both(master: &Master) -> (Option<&str>, Option<&str>) {
    (master.name.as_deref(), master.name_u.as_deref())
}

/// A master whose name another holds is renamed, both names with the same number, and one whose name is free stays. Catches a clash that is kept and a `NameU` that is left behind.
#[test]
fn a_master_that_clashes_in_name_is_numbered_in_both_names() {
    let mut taken = TakenNames::of(&with(&["Star"]));
    let mut clashing = named(2, "Star");
    assert!(taken.take(&mut clashing));
    assert_eq!(both(&clashing), (Some("Star.1"), Some("Star.1")));
    let mut free = named(3, "Ring");
    assert!(!taken.take(&mut free));
    assert_eq!(both(&free), (Some("Ring"), Some("Ring")), "a master nothing clashes with stays");
}

/// Either name held is a clash, and the number is the one free for both. Catches a number that one of the two holds.
#[test]
fn the_number_is_free_for_both_names() {
    let mut taken = TakenNames::of(&with(&["Punkte.1", "Dots"]));
    let mut master = Master { name_u: Some(Arc::from("Punkte")), ..named(3, "Dots") };
    assert!(taken.take(&mut master));
    assert_eq!(both(&master), (Some("Dots.2"), Some("Punkte.2")));
}

/// The names taken by the masters added are held for those added after. Catches a second master of the call named as the first.
#[test]
fn masters_added_after_one_another_are_apart_from_each_other() {
    let mut taken = TakenNames::of(&with(&["Box"]));
    let names: Vec<String> = (0..3)
        .map(|k| {
            let mut master = named(k, "box");
            taken.take(&mut master);
            master.name.unwrap().to_string()
        })
        .collect();
    assert_eq!(names, ["box.1", "box.2", "box.3"]);
}

/// A copied master whose name clashes is given the one free number at once, among as many masters as a drawing holds. Catches a search that reads every master again for each name it tries.
#[test]
fn a_clashing_master_is_numbered_at_once_among_as_many_masters_as_a_drawing_holds() {
    let count = diacraft_doc::MAX_MASTERS - 1;
    let mut doc = Document::new_blank();
    for k in 0..count - 1 {
        let name = if k == 0 { "Star".to_owned() } else { format!("Star.{k}") };
        doc.add_master(named(u32::try_from(k).unwrap() + 1, &name)).unwrap();
    }
    let mut copy = named(u32::try_from(count).unwrap(), "Star");
    TakenNames::of(&doc).take(&mut copy);
    let wanted = format!("Star.{}", count - 1);
    assert_eq!(both(&copy), (Some(wanted.as_str()), Some(wanted.as_str())));
}

/// Catches a second drop that does not find the renamed copy, and a name that merely starts the same taken for one.
#[test]
fn a_copy_name_is_the_name_or_the_name_and_a_number() {
    for (held, wanted, same) in
        [("Mine", "Mine", true), ("Mine.12", "Mine", true), ("Mine.a", "Mine", false), ("Mine.1", "Mine.2", false), ("Mines", "Mine", false)]
    {
        assert_eq!(is_copy_name(Some(held), Some(wanted)), same, "{held} of {wanted}");
    }
    assert!(is_copy_name(None, None));
    assert!(!is_copy_name(Some("Mine"), None));
}

/// The two sizes of one built-in shape are one kind. Catches a number that is left on a built-in name, or taken off a user's own.
#[test]
fn a_built_in_master_is_called_by_its_name_without_the_number_it_was_given() {
    let mut doc = Document::new_blank();
    let spec = crate::stencil::find_master("rectangle").unwrap();
    let id = crate::stencil::ensure_master(&mut doc, spec).unwrap();
    let mut built_in = (**doc.master(id).unwrap()).clone();
    built_in.name = Some(Arc::from("Rectangle.1"));
    assert_eq!(kind_of(&built_in), Some("Rectangle"));
    assert_eq!(kind_of(&named(9, "Rectangle.1")), Some("Rectangle.1"), "a user's master is called as it is");
}
