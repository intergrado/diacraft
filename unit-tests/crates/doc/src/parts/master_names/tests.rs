use std::sync::Arc;

use crate::{Document, Master, MasterKeys};

/// A master to make: its `ID`, `NameU`, `Name` and `UniqueID`.
type Named<'a> = (u32, Option<&'a str>, Option<&'a str>, Option<&'a str>);

/// A drawing of one master for each `(id, NameU, UniqueID)`, in this order.
fn drawing(masters: &[(u32, Option<&str>, Option<&str>)]) -> Document {
    let mut doc = Document::empty();
    for (id, name, unique) in masters {
        doc.masters.push(Arc::new(Master { id: *id, name_u: name.map(Arc::from), unique_id: unique.map(Arc::from), ..Master::default() }));
    }
    doc
}

/// A drawing of one master for each `(id, NameU, Name, UniqueID)`, in this order.
fn drawing_with_names(masters: &[Named<'_>]) -> Document {
    let mut doc = Document::empty();
    for (id, name_u, name, unique) in masters {
        doc.masters.push(Arc::new(Master {
            id: *id,
            name: name.map(Arc::from),
            name_u: name_u.map(Arc::from),
            unique_id: unique.map(Arc::from),
            ..Master::default()
        }));
    }
    doc
}

fn found(doc: &Document, name: &str) -> Option<u32> {
    doc.master_by_use(name).map(|m| m.id)
}

#[test]
fn a_name_letter_for_letter_comes_first_and_else_the_first_master_in_any_letter_case() {
    let doc = drawing(&[(1, Some("HATCH"), None), (2, Some("Hatch"), None)]);
    assert_eq!(found(&doc, "Hatch"), Some(2));
    assert_eq!(found(&doc, "HATCH"), Some(1));
    assert_eq!(found(&doc, "hatch"), Some(1), "no master has it letter for letter: the first in any case");
    assert_eq!(found(&doc, "Hatching"), None);
}

#[test]
fn a_name_u_in_any_letter_case_comes_before_a_unique_id_in_any_letter_case() {
    let doc = drawing(&[(1, None, Some("abc")), (2, Some("ABC"), None)]);
    assert_eq!(found(&doc, "Abc"), Some(2));
    // Letter for letter, the first master that has the name either way.
    let doc = drawing(&[(1, None, Some("Door")), (2, Some("Door"), None)]);
    assert_eq!(found(&doc, "Door"), Some(1));
    assert_eq!(found(&doc, "DOOR"), Some(2), "NameU before UniqueID");
}

#[test]
fn a_master_with_no_name_u_is_found_by_its_name_and_a_name_u_comes_first() {
    let doc = drawing_with_names(&[
        (1, None, Some("HATCH"), None),
        (2, None, Some("Hatch"), None),
        (3, Some("Hatch"), Some("Other"), None),
        (4, Some("Tile"), Some("Brick"), None),
    ]);
    assert_eq!(found(&doc, "Hatch"), Some(3), "a NameU comes before a Name letter for letter");
    assert_eq!(found(&doc, "HATCH"), Some(3), "a NameU comes before a Name in any case");
    assert_eq!(found(&doc, "HATCHING"), None);
    assert_eq!(found(&doc, "Tile"), Some(4));
    assert_eq!(found(&doc, "tile"), Some(4));
    let doc = drawing_with_names(&[(1, None, Some("HATCH"), None), (2, None, Some("Hatch"), None)]);
    assert_eq!(found(&doc, "Hatch"), Some(2));
    assert_eq!(found(&doc, "HATCH"), Some(1));
    assert_eq!(found(&doc, "hatch"), Some(1), "no master has it letter for letter: the first in any case");
}

#[test]
fn letters_beyond_ascii_are_compared_in_any_case() {
    let doc = drawing(&[(1, Some("Ärger"), None)]);
    assert_eq!(found(&doc, "ÄRGER"), Some(1));
    assert_eq!(found(&doc, "ärger"), Some(1));
    assert_eq!(found(&doc, "Arger"), None);
    let doc = drawing_with_names(&[(1, None, Some("Ärger"), None)]);
    assert_eq!(found(&doc, "ÄRGER"), Some(1));
}

#[test]
fn a_unique_id_is_found_in_any_letter_case_with_the_white_space_round_it_left_out() {
    let doc = drawing(&[(1, Some("Hatch"), Some("{ABCDEF01-2345-6789-ABCD-EF0123456789}"))]);
    assert_eq!(found(&doc, "{abcdef01-2345-6789-abcd-ef0123456789}"), Some(1));
    assert_eq!(found(&doc, "  {ABCDEF01-2345-6789-ABCD-EF0123456789}\t"), Some(1));
    // A `NameU` is compared with its white space.
    assert_eq!(found(&doc, " hatch "), None);
}

#[test]
fn an_empty_name_finds_nothing() {
    let doc = drawing(&[(1, Some(""), Some(""))]);
    assert_eq!(found(&doc, ""), None);
    assert_eq!(found(&doc, "  "), None);
}

#[test]
fn the_list_of_the_masters_finds_what_the_drawing_finds() {
    let doc = drawing(&[
        (1, Some("HATCH"), None),
        (2, Some("Hatch"), None),
        (3, None, Some("Door")),
        (4, Some("Door"), Some("{ABCDEF01-2345-6789-ABCD-EF0123456789}")),
        (5, Some("Ärger"), Some("")),
    ]);
    let keys = MasterKeys::of(doc.masters.iter());
    let guids = ["{abcdef01-2345-6789-abcd-ef0123456789}", " {ABCDEF01-2345-6789-ABCD-EF0123456789} "];
    for name in ["Hatch", "HATCH", "hatch", "Door", "DOOR", "door", "ÄRGER", "", "  ", "none"].into_iter().chain(guids) {
        assert_eq!(keys.find(name), found(&doc, name), "{name:?}");
    }
    let doc = drawing_with_names(&[
        (1, None, Some("HATCH"), None),
        (2, None, Some("Hatch"), None),
        (3, Some("Tile"), Some("Brick"), None),
        (4, None, Some("Door"), Some("{ABCDEF01-2345-6789-ABCD-EF0123456789}")),
    ]);
    let keys = MasterKeys::of(doc.masters.iter());
    for name in ["Hatch", "HATCH", "hatch", "Tile", "tile", "Brick", "brick", "Door", "door", "", "  ", "none"].into_iter().chain(guids) {
        assert_eq!(keys.find(name), found(&doc, name), "{name:?}");
    }
}
