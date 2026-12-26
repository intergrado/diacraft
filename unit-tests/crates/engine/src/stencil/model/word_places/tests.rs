use diacraft_doc::{Document, Shape};

use super::*;
use crate::stencil::{Units, ensure_master_in, find_master};

/// Whether `shape` or one of its members is one the row is for, as it was or as the row left it.
fn has_words_of(place: &Place, shape: &Shape) -> bool {
    matches(place.of, shape)
        || place.says.is_some_and(|says| words_of(shape).0 == says)
        || shape.children.iter().any(|member| has_words_of(place, member))
}

#[test]
fn every_row_of_the_table_finds_its_words_on_its_master() {
    let mut missed = Vec::new();
    for place in table::PLACES {
        let mut doc = Document::new_blank();
        let spec = find_master(place.master).unwrap_or_else(|| panic!("no master {}", place.master));
        let id = ensure_master_in(&mut doc, spec, Units::Metric).unwrap();
        let master = doc.master(id).unwrap();
        let found = (0..master.shapes.len()).any(|at| has_words_of(place, master.shapes.get(at).unwrap()));
        if !found {
            missed.push(format!("{}: no shape has the words of the row {:?}", place.master, place.of));
        }
    }
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

#[test]
fn the_rows_stand_in_the_order_of_their_masters() {
    assert!(table::PLACES.is_sorted_by(|a, b| a.master <= b.master));
}
