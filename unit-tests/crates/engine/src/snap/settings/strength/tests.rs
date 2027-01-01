use std::sync::Arc;

use diacraft_doc::Document;

use super::super::tests::{doc_with, words};
use super::super::{InForce, SnapSettings};
use super::*;

#[test]
fn the_switches_are_the_parts_and_nothing_else_is() {
    let mut doc = doc_with(&SnapSettings::default().words());
    let before = doc.snap_words();
    assert!(SnapSettings { snap: false, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words(), before, "a switch moves no word, and the flag 32768 is not set");
    let child = doc.diacraft_child("snap").unwrap();
    assert_eq!((child.attrs.get("snap"), child.attrs.get("glue"), child.attrs.len()), (Some("0"), Some("1"), 2));
    assert!(!SnapSettings::of(&doc).snap && SnapSettings::of(&doc).glue);
    // Back on, and the child goes (a file with no choice has no part).
    assert!(SnapSettings::default().apply(&mut doc));
    assert!(doc.diacraft_child("snap").is_none() && doc.diacraft.is_none());
    // A held flag 32768 is not the switch.
    let doc = doc_with(&words(Some("32777"), Some("98615"), None, None));
    let s = SnapSettings::of(&doc);
    assert!(s.snap && s.glue);
}

#[test]
fn no_strength_is_written_to_the_part() {
    let mut doc = doc_with(&SnapSettings::default().words());
    let before = doc.snap_words();
    let strong = Strength { grid: 9, extensions: 0, ..Strength::default() };
    assert!(SnapSettings { strength: strong, ..SnapSettings::default() }.apply(&mut doc));
    assert_eq!(doc.snap_words(), before, "no word holds a strength");
    assert!(doc.diacraft_child("snap").is_none() && doc.diacraft.is_none(), "and no part: a strength is no part of a drawing");
    assert!(SnapSettings { snap: false, strength: strong, ..SnapSettings::default() }.apply(&mut doc));
    let held: Vec<(&str, &str)> = doc.diacraft_child("snap").unwrap().attrs.iter().collect();
    assert_eq!(held, [("snap", "0"), ("glue", "1")]);
}

#[test]
fn a_strength_attribute_of_a_file_is_not_read_and_is_dropped_by_the_next_change_of_a_switch() {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child("snap", Some(&[("strength_grid", "40"), ("strength_extensions", "21")])));
    assert_eq!(SnapSettings::of(&doc).strength, Strength::default());
    assert!(SnapSettings { glue: false, ..SnapSettings::of(&doc) }.apply(&mut doc));
    let held: Vec<(&str, &str)> = doc.diacraft_child("snap").unwrap().attrs.iter().collect();
    assert_eq!(held, [("snap", "1"), ("glue", "0")], "what was not read is not kept");
}

#[test]
fn data_of_another_version_refuses_a_switch_and_a_strength_alone_writes_nothing() {
    let mut doc = Document::new_blank();
    doc.diacraft = Some(Arc::new(diacraft_doc::RawElement {
        name: Arc::from("dc:Data"),
        attrs: diacraft_doc::RawAttrs::from_pairs([("xmlns:dc", diacraft_doc::DIACRAFT_URN), ("dc:version", "7")]),
        children: vec![diacraft_doc::RawNode::Element(diacraft_doc::RawElement {
            name: Arc::from("dc:snap"),
            attrs: diacraft_doc::RawAttrs::from_pairs([("strength_grid", "40")]),
            children: Vec::new(),
        })],
    }));
    let kept = doc.diacraft.clone();
    assert_eq!(SnapSettings::of(&doc).strength, Strength::default());
    assert!(SnapSettings { strength: Strength { grid: 8, ..Strength::default() }, ..SnapSettings::default() }.apply(&mut doc), "nothing to write");
    assert!(!SnapSettings { snap: false, ..SnapSettings::default() }.apply(&mut doc), "refused");
    assert_eq!(doc.diacraft, kept);
}

/// The settings of a document are read by the strengths that are in force, the session's while its command runs, and by the defaults outside one.
#[test]
fn the_strengths_in_force_are_those_the_settings_are_read_by() {
    let doc = Document::new_blank();
    let strong = Strength { guides: 40, ..Strength::default() };
    {
        let _outer = InForce::enter(strong);
        assert_eq!(SnapSettings::of(&doc).strength, strong);
        {
            let _inner = InForce::enter(Strength::default());
            assert_eq!(SnapSettings::of(&doc).strength, Strength::default());
            InForce::change(Strength { grid: 0, ..Strength::default() });
            assert_eq!(SnapSettings::of(&doc).strength.grid, 0);
        }
        assert_eq!(SnapSettings::of(&doc).strength, strong, "the one before is put back");
    }
    assert_eq!(SnapSettings::of(&doc).strength, Strength::default());
}

#[test]
fn a_persons_setting_and_the_engines_strengths_are_the_same_values() {
    assert_eq!(Strength::from(diacraft_prefs::SnapPrefs::default()), Strength::default());
    let odd = Strength { ruler: 1, grid: 2, guides: 3, points: 4, geometry: 5, extensions: 999 };
    assert_eq!(Strength::from(diacraft_prefs::SnapPrefs::from(odd)), odd);
    assert_eq!(diacraft_prefs::MAX_SNAP_STRENGTH, STRENGTH_MAX);
}
