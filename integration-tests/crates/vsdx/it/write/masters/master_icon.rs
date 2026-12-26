//! A save into a file whose master row's `Icon` changed, came or went: the row says what the drawing says.

use std::sync::Arc;

use diacraft_doc::{Document, Master};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;
use crate::write::model::model_writer::text_of;

/// The part of the masters index.
const INDEX: &str = "/visio/masters/masters.xml";

/// A drawing with a master `Old` that has the icon `AAAB` and a master `Bare` that has none.
fn two_masters() -> Vec<u8> {
    let square = shape(5, r#"<Cell N="Width" V="1"/>"#);
    VsdxBuilder::new().master(MasterSpec::new(1, "Old").icon("AAAB").shapes(&square)).master(MasterSpec::new(2, "Bare").shapes(&square)).build()
}

/// The file saved from `original` with `edit` made to the drawing it reads as.
fn saved(original: &[u8], edit: impl Fn(&mut Master)) -> Vec<u8> {
    let (doc, _) = read_ok(original);
    let mut edited: Document = doc.clone();
    for at in 0..edited.masters.len() {
        if let Some(slot) = edited.masters.get_mut(at) {
            edit(Arc::make_mut(slot));
        }
    }
    write_with(&edited, Some(&OriginalBytes { bytes: original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap().bytes
}

fn icons(bytes: &[u8]) -> Vec<Option<String>> {
    read_ok(bytes).0.masters.iter().map(|m| m.icon.as_deref().map(str::to_owned)).collect()
}

/// The row of the master named `name` in the text of the masters index.
fn row<'a>(index: &'a str, name: &str) -> &'a str {
    let from = index.find(&format!("Name=\"{name}\"")).unwrap();
    let rest = &index[from..];
    &rest[..rest.find("</Master>").unwrap()]
}

/// A changed icon is written over the old, and an icon given to a row with none goes between its `PageSheet` and its `Rel`. Catches a save that is refused for a change to an icon, and one
/// that puts the new element after the `Rel`.
#[test]
fn a_changed_icon_replaces_the_old_and_a_new_one_goes_before_the_rel() {
    let original = two_masters();
    let file = saved(&original, |m| m.icon = Some(Arc::from("QUJD")));
    assert_eq!(icons(&file), [Some("QUJD".to_owned()), Some("QUJD".to_owned())]);
    let index = text_of(&file, INDEX);
    for name in ["Old", "Bare"] {
        let row = row(&index, name);
        let (sheet, icon, rel) = (row.find("PageSheet").unwrap(), row.find("<Icon>").unwrap(), row.find("<Rel ").unwrap());
        assert!(sheet < icon && icon < rel, "{row}");
        assert_eq!(row.matches("<Icon>").count(), 1, "{row}");
    }
}

/// An icon taken from a row leaves it with none. Catches a save that keeps the old element, or is refused.
#[test]
fn an_icon_taken_away_leaves_the_row() {
    let original = two_masters();
    let file = saved(&original, |m| m.icon = None);
    assert_eq!(icons(&file), [None, None]);
    assert!(!text_of(&file, INDEX).contains("<Icon"), "no element is left");
}
