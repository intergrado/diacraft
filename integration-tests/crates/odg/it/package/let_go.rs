//! The drawing as a file of another type is to hold it: the entries of the `.odg` it was read from without those of a deleted shape,
//! and with those of a shape that an undo brought back.

use std::sync::Arc;

use diacraft_doc::{Document, Format};
use diacraft_odg::{PackageData, let_go, unshown};

use crate::write::package::write_picture::save;
use crate::write::plan::deleted_entries::{OBJECT, drawing, frame, image, object, object_files, without};
use crate::write::plan::write_core::{Open, PNG, open};

/// The names of the entries that `doc` holds beside its shapes.
fn held(doc: &Document) -> Vec<&str> {
    let mut names: Vec<&str> = doc.parts.iter().filter(|part| part.format == Format::Odf).map(|part| &*part.name).collect();
    names.sort_unstable();
    names
}

/// The manifest rows that `doc` holds beside its entries.
fn rows(doc: &Document) -> Vec<&str> {
    doc.ext.get().into_iter().flat_map(|data| data.odf.manifest_rows.iter()).map(|(name, _)| &**name).collect()
}

/// The object in the frame `a`, an object and a picture that nobody names, and the frame `b` with a picture of its own.
fn with_object() -> Open {
    let mut files = object_files();
    files.extend([("Object 9/content.xml", &b"NOBODY-NAMED"[..]), ("Pictures/loose.png", &PNG[..]), ("Pictures/b.png", &PNG[..])]);
    open(&drawing(&[frame("a", 2, &object()), frame("b", 6, &image("Pictures/b.png"))], &files))
}

#[test]
fn the_entries_of_a_deleted_object_go_and_what_nobody_named_stays() {
    let o = with_object();
    assert_eq!(held(&o.doc), ["Object 1/content.xml", "Object 1/styles.xml", "Object 9/content.xml", "Pictures/loose.png"]);
    assert!(let_go(&o.doc).is_none(), "nothing was deleted");
    let less = let_go(&without(&o.doc, &["a"])).expect("the object was let go");
    assert_eq!(held(&less), ["Object 9/content.xml", "Pictures/loose.png"]);
    assert!(rows(&o.doc).contains(&OBJECT[2].0) && !rows(&less).iter().any(|name| name.contains("Object 1")), "{:?}", rows(&less));
    assert!(rows(&less).contains(&"Pictures/b.png"), "a row of a picture that a shape shows stays");
    // The drawing itself keeps them, for an undo.
    assert!(let_go(&o.doc).is_none() && held(&o.doc).len() == 4);
}

#[test]
fn an_object_that_another_shape_names_or_that_a_text_holds_stays() {
    let in_text = format!("<draw:text-box><text:p>see {}</text:p></draw:text-box>", frame("n", 0, &object()));
    let beside = format!("<draw:text-box><text:p>see</text:p>{}</draw:text-box>", frame("n", 0, &object()));
    for other in [object(), in_text, beside] {
        let o = open(&drawing(&[frame("a", 2, &object()), frame("t", 6, &other)], &object_files()));
        assert!(let_go(&without(&o.doc, &["a"])).is_none(), "{other}");
        // With the text box the object in it goes.
        let less = let_go(&without(&o.doc, &["a", "t"])).unwrap_or_else(|| panic!("nothing went of {other}"));
        assert!(held(&less).is_empty(), "{:?}", held(&less));
        // What a shape's text holds is shown by the shape.
        assert!(unshown(&without(&o.doc, &["a"])).entries.is_empty(), "{other}");
    }
}

/// The package data of a file that an object was deleted from, put on the drawing that an undo gave the object back to: the object is the drawing's, and nothing else of it is.
#[test]
fn an_object_that_came_back_keeps_its_entries_when_the_file_has_them_no_more() {
    let o = with_object();
    let deleted = without(&o.doc, &["a"]);
    let saved = save(&deleted, &o.bytes, &o.index).unwrap();
    let data = diacraft_odg::read_package_data(&saved.bytes, &diacraft_odg::Limits::default()).unwrap();
    let given = |doc: &Document| {
        let mut doc = doc.clone();
        data.put(&mut doc, None);
        doc
    };
    assert_eq!(held(&given(&deleted)), ["Object 9/content.xml", "Pictures/loose.png"]);
    let undone = given(&o.doc);
    assert_eq!(held(&undone), held(&o.doc));
    for (part, was) in OBJECT.iter().take(2).map(|(name, _)| (part_of(&undone, name), part_of(&o.doc, name))) {
        assert!(Arc::ptr_eq(part, was));
    }
    // An entry of the drawing that no shape names is the file's to have or not.
    let mut other = o.doc.clone();
    PackageData::of(&Document::new_blank()).put(&mut other, None);
    assert_eq!(held(&other), ["Object 1/content.xml", "Object 1/styles.xml"]);
}

fn part_of<'d>(doc: &'d Document, name: &str) -> &'d Arc<diacraft_doc::Part> {
    doc.parts.iter().find(|part| &*part.name == name).unwrap_or_else(|| panic!("no part {name}"))
}
