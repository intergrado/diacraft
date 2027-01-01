//! The bound of the forms that a copy works out, with a small one in place of the shipped one.

use std::sync::Arc;

use diacraft_doc::{Master, Shape, ShapeList, Text, TextPart};
use diacraft_vsdx::as_saved_alone;

use super::{SavedMasters, size_of};
use crate::stencil::bring::Identity;
use crate::stencil::bring::copying::Copying;
use crate::stencil::bring::tests::{doc_with, master};

const NO_IDS: Identity = Identity { unique_is_unique: false, base_is_unique: false };

/// The master `name` of one shape whose words are `runs` runs, each on another row of letters than the one before it.
fn worded(id: u32, name: &str, runs: u32) -> Master {
    let mut shape = Shape::new(5);
    let parts = (1..=runs).flat_map(|run| [TextPart::Cp(run), TextPart::Chars(Arc::from("a"))]).collect();
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    Master { shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..master(id, name, None, None) }
}

/// A form holds far more than the master that it is made from, and both count. Catches forms that are bounded one by one: a file with thousands of masters of one name would fill the memory.
#[test]
fn all_the_forms_of_a_copy_are_held_to_one_bound() {
    let doc = doc_with((0..20).map(|k| worded(10 + k, &format!("Star.{k}"), 100)).collect());
    let masters = || doc.masters.iter();
    let one = SavedMasters::default().form(&doc, masters().next().unwrap()).unwrap();
    let (read, held) = (size_of(masters().next().unwrap()), size_of(&one));
    assert!(held > 5 * read, "the form holds {held}, and the master {read}");
    let mut saved = SavedMasters::within(5 * (read + doc.styles.len() + held));
    crate::tally::stencil::reset();
    let made = masters().filter(|master| saved.form(&doc, master).is_some()).count();
    assert_eq!((made, crate::tally::stencil::master_forms_made()), (5, 5), "of twenty masters");
    assert!(saved.form(&doc, masters().next().unwrap()).is_some(), "a form that is held is given again");
}

/// The drawing holds the master as a save wrote it, which its form tells. Past the bound it is copied once more, and nothing is refused.
#[test]
fn a_copy_past_the_bound_of_the_forms_adds_the_master() {
    let from = doc_with(vec![worded(1, "Star", 100)]);
    for (most, added) in [(super::MAX_BRING_NODES, false), (500, true)] {
        let mut doc = doc_with(vec![as_saved_alone(&from, from.masters.get(0).unwrap())]);
        let mut copying = Copying::of_pasted();
        copying.saved = SavedMasters::within(most);
        let brought = copying.bring(&mut doc, &from, 0, NO_IDS).unwrap();
        assert_eq!((brought.added, doc.masters.len()), (added, 1 + usize::from(added)), "within {most}");
    }
}
