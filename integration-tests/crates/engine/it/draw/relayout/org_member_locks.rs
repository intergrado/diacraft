//! A part of an org chart card that a person locked against deletion keeps the card through a change of family or of kind, which makes the card's parts again.
//! The lock a master gives a part itself (the band of every family) is no lock a person set, so every chart changes as before.

use std::sync::Arc;

use diacraft_doc::{Owner, RawAttrs};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group::{self, Part};
use serde_json::{Value, json};

use crate::draw::relayout::org_families::{guid, three_levels};
use crate::run;

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The member of the position `id` that is `part`.
fn member(s: &Session, id: u32, part: Part) -> u32 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    org_group::parts(doc, &at).of(part).unwrap_or_else(|| panic!("position {id} has no such part")).id
}

/// The first member of the position `id` that is a `look`: the band of an Outline card, whose master locks it against deletion.
fn band(s: &Session, id: u32) -> u32 {
    member(s, id, Part::Look)
}

/// The name shape `id` is shown by in the words of a refusal: its name, else its universal name, else `Sheet.<ID>`.
fn shown_name(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    shape.name.as_deref().or(shape.name_u.as_deref()).map_or_else(|| format!("Sheet.{id}"), str::to_owned)
}

fn lock(s: &mut Session, id: u32, on: bool) {
    run(s, "shape.protect", json!({"ids": [id], "locks": {"delete": on}}));
}

/// Runs a command that must be refused for the locked `member` of the position `position`, with nothing changed.
fn refused_for(s: &mut Session, command: &str, params: &Value, position: u32, member: u32) {
    let (steps, was) = (undo_steps(s), (guid(s, position), member_count(s, position)));
    let words = s.execute(command, params).expect_err("the change is refused").to_string();
    assert!(words.contains("locked against deletion") && words.contains("not changed"), "{command}: {words}");
    assert!(words.contains(&shown_name(s, position)) && words.contains(&shown_name(s, member)), "{command}: names both: {words}");
    assert_eq!(undo_steps(s), steps, "{command}: no step");
    assert_eq!((guid(s, position), member_count(s, position)), was, "{command}: nothing changed");
}

fn member_count(s: &Session, id: u32) -> usize {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    org_group::parts(doc, &at).members.len()
}

/// The change of family and the change of kind (of `position`) a lock must refuse.
fn both_changes(s: &mut Session, position: u32, locked: u32) {
    refused_for(s, "orgchart.change_family", &json!({"family": "round"}), position, locked);
    refused_for(s, "shape.run_action", &json!({"id": position, "page": 1, "row": "Consultant"}), position, locked);
}

#[test]
fn an_outline_chart_whose_parts_hold_only_their_masters_locks_changes_family_and_kind() {
    let mut s = Session::isolated();
    let [_, manager, _] = three_levels(&mut s);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(answer["changed"].as_u64(), Some(3), "{answer}");
    run(&mut s, "shape.run_action", json!({"id": manager, "page": 1, "row": "Consultant"}));
    run(&mut s, "orgchart.change_family", json!({"family": "outline"}));
}

#[test]
fn a_picture_or_name_part_a_person_locked_refuses_a_change_of_family_and_of_kind_and_unlocked_it_goes() {
    for part in [Part::Frame, Part::Name] {
        let mut s = Session::isolated();
        let [_, manager, _] = three_levels(&mut s);
        let held = member(&s, manager, part);
        lock(&mut s, held, true);
        both_changes(&mut s, manager, held);
        lock(&mut s, held, false);
        let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
        assert_eq!(answer["changed"].as_u64(), Some(3), "{part:?}: unlocked it goes: {answer}");
    }
}

#[test]
fn a_shape_a_person_added_to_a_card_and_locked_refuses_the_change_too() {
    let mut s = Session::isolated();
    let [_, manager, _] = three_levels(&mut s);
    let added = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0}))["id"].as_u64().unwrap();
    let added = u32::try_from(added).unwrap();
    run(&mut s, "shape.protect", json!({"ids": [manager], "locks": {"group": false}}));
    run(&mut s, "shape.add_to_group", json!({"group": manager, "ids": [added], "page": 1}));
    lock(&mut s, added, true);
    both_changes(&mut s, manager, added);
    // Unlocked, it is still a shape of the person's own, which the parts of another master would replace (of `docs/commands/shapes.md`): that is the reason now, and no lock.
    lock(&mut s, added, false);
    let (steps, was) = (undo_steps(&s), (guid(&s, manager), member_count(&s, manager)));
    let words = s.execute("orgchart.change_family", &json!({"family": "round"})).expect_err("a shape of the person's own refuses it").to_string();
    assert!(words.contains("a group of shapes of your own") && !words.contains("locked against deletion"), "{words}");
    assert_eq!(undo_steps(&s), steps, "no step");
    assert_eq!((guid(&s, manager), member_count(&s, manager)), was, "nothing changed");
    // Out of the card, it holds nothing back.
    run(&mut s, "shape.remove_from_group", json!({"ids": [added], "page": 1}));
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(answer["changed"].as_u64(), Some(3), "{answer}");
}

/// The master of position `id` given an identity that is not one of DiaCraft's, as a file's own master has.
fn make_the_master_foreign(s: &mut Session, id: u32) {
    s.edit("a file's master", |doc| {
        let at = doc.find_shape(Owner::Page(1), id).expect("the position");
        let master = doc.shape(&at).and_then(|shape| shape.master).expect("a master");
        let index = doc.masters.iter().position(|m| m.id == master).expect("the master");
        let master = Arc::make_mut(doc.masters.get_mut(index).unwrap());
        let other = "{0F0F0F0F-0000-4000-8000-0F0F0F0F0F0F}";
        master.unique_id = Some(Arc::from(other));
        let mut raw = RawAttrs::from_pairs(master.raw.iter().filter(|(name, _)| *name != "BaseID"));
        raw.push("BaseID", other);
        master.raw = raw;
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_chart_whose_masters_are_not_diacrafts_refuses_only_what_a_person_locked() {
    // What the master itself locks (the band) is no refusal.
    let mut s = Session::isolated();
    let [_, manager, _] = three_levels(&mut s);
    make_the_master_foreign(&mut s, manager);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(answer["changed"].as_u64(), Some(3), "{answer}");
    // What a person locked is, on the same master.
    let mut s = Session::isolated();
    let [_, manager, _] = three_levels(&mut s);
    make_the_master_foreign(&mut s, manager);
    let held = member(&s, manager, Part::Name);
    lock(&mut s, held, true);
    refused_for(&mut s, "orgchart.change_family", &json!({"family": "round"}), manager, held);
}

#[test]
fn the_band_that_its_master_locks_can_be_locked_again_by_no_one_and_refuses_nothing() {
    // The band reads locked from the master, so `shape.protect` writes nothing on it: it is the master's lock, and the change goes.
    let mut s = Session::isolated();
    let [_, manager, _] = three_levels(&mut s);
    let band = band(&s, manager);
    lock(&mut s, band, true);
    let answer = run(&mut s, "orgchart.change_family", json!({"family": "round"}));
    assert_eq!(answer["changed"].as_u64(), Some(3), "{answer}");
}
