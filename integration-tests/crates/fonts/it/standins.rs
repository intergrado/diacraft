//! The table of stand-ins: the names that take each list of faces, and what draws them where
//! the machine lacks the face itself.

use diacraft_fonts::MatchKind;
use diacraft_fonts::standin::{key, stand_ins};
use diacraft_fonts::synth::SynthFont;

use crate::{REGULAR, bundled, only};

/// The faces made to the widths of Arial, then Arial itself.
const ARIAL_FACES: &[&str] = &["liberation sans", "arimo", "arial"];

/// Each list of names with the stand-ins it takes, best first.
const TABLE: &[(&[&str], &[&str])] = &[
    (
        &[
            "albany",
            "albany amt",
            "nimbus sans",
            "nimbus sans l",
            "freesans",
            "tex gyre heros",
            "arialmt",
            "arial-boldmt",
            "arial unicode ms",
            "helvetica",
            "helvetica neue",
        ],
        ARIAL_FACES,
    ),
    (
        &["thorndale", "thorndale amt", "times", "nimbus roman", "nimbus roman no9 l", "freeserif", "tex gyre termes", "timesnewromanpsmt"],
        &["liberation serif", "tinos", "times new roman"],
    ),
    (
        &[
            "cumberland",
            "cumberland amt",
            "courier",
            "nimbus mono",
            "nimbus mono l",
            "nimbus mono ps",
            "freemono",
            "tex gyre cursor",
            "couriernewpsmt",
        ],
        &["liberation mono", "cousine", "courier new"],
    ),
    (&["segoe ui", "segoe ui semibold", "tahoma", "trebuchet ms", "microsoft sans serif"], ARIAL_FACES),
    (&["verdana", "bitstream vera sans"], &["dejavu sans"]),
    (&["bitstream vera serif"], &["dejavu serif"]),
    (&["bitstream vera sans mono"], &["dejavu sans mono"]),
    (&["century gothic", "itc avant garde gothic"], &["urw gothic", "tex gyre adventor", "liberation sans", "arimo", "arial"]),
    (&["palatino linotype", "palatino", "book antiqua"], &["p052", "tex gyre pagella", "caladea", "cambria"]),
    (&["georgia"], &["gelasio", "p052", "caladea", "cambria"]),
    (&["bookman old style"], &["urw bookman", "tex gyre bonum"]),
    (&["century schoolbook", "new century schoolbook"], &["c059", "tex gyre schola"]),
    (&["arial narrow", "helvetica narrow"], &["liberation sans narrow", "nimbus sans narrow"]),
];

/// The names of the table that are not above: the pairs of the open faces' makers and the faces of an Excalidraw scene.
const PAIRED: &[&str] = &[
    "arial",
    "times new roman",
    "courier new",
    "liberation sans",
    "liberation serif",
    "liberation mono",
    "calibri",
    "calibri light",
    "cambria",
    "carlito",
    "caladea",
    "virgil",
    "excalifont",
    "cascadia",
    "comic shanns",
];

#[test]
fn every_name_of_the_table_takes_its_stand_ins_best_first() {
    for &(names, faces) in TABLE {
        for &name in names {
            assert_eq!(stand_ins(name), faces, "{name}");
        }
    }
}

#[test]
fn every_name_and_stand_in_of_the_table_is_a_key_and_no_name_stands_in_for_itself() {
    let names = TABLE.iter().flat_map(|&(names, _)| names).chain(PAIRED).copied();
    for name in names {
        assert_eq!(key(name), name, "the name as `key` gives it");
        for &face in stand_ins(name) {
            assert_eq!(key(face), face, "{name}: a stand-in as `key` gives it");
            assert_ne!(face, name, "{name} stands in for itself");
        }
    }
}

#[test]
fn a_name_of_the_table_that_the_machine_lacks_draws_in_the_face_of_its_widths() {
    let db = only(&[SynthFont::new("Carlito").ascii(500), SynthFont::new("Liberation Sans").ascii(550)]);
    for name in ["Segoe UI", "Albany", "Tahoma"] {
        let r = db.resolve(name, REGULAR);
        assert_eq!((r.face.family(), r.kind), ("Liberation Sans", MatchKind::StandIn), "{name}");
    }
    // A face near Carlito and a name nobody knows take the default of the class.
    for name in ["Segoe UI Light", "Some Face"] {
        let r = db.resolve(name, REGULAR);
        assert_eq!((r.face.family(), r.kind), ("Carlito", MatchKind::Default), "{name}");
    }
}

#[test]
fn a_name_whose_stand_ins_the_machine_lacks_takes_the_default_of_its_class() {
    let r = only(&[SynthFont::new("Carlito").ascii(500)]).resolve("Segoe UI", REGULAR);
    assert_eq!((r.face.family(), r.kind), ("Carlito", MatchKind::Default));
}

#[test]
fn verdana_draws_in_the_dejavu_sans_that_every_build_carries() {
    let r = bundled().resolve("Verdana", REGULAR);
    assert_eq!((r.face.family(), r.kind), ("DejaVu Sans", MatchKind::StandIn));
}
