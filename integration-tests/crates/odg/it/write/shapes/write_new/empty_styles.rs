//! A new shape or a new style in a part whose `office:automatic-styles` is an empty element.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName};

use super::{push_shape, rectangle};
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, open_bytes, part, real};

/// `content.xml`, as a package, with its (empty) `office:automatic-styles` written as `tag`.
fn with_empty_auto_styles(tag: &str) -> Vec<u8> {
    let d = Drawing::a4().page(&custom("s1", "1cm"));
    let files: Vec<(String, Vec<u8>)> = d
        .files()
        .into_iter()
        .map(|(name, bytes)| {
            if name == "content.xml" {
                let text = String::from_utf8(bytes).unwrap();
                assert!(text.contains("<office:automatic-styles></office:automatic-styles>"), "the builder's empty container");
                (name, text.replace("<office:automatic-styles></office:automatic-styles>", tag).into_bytes())
            } else {
                (name, bytes)
            }
        })
        .collect();
    crate::support::build::package(crate::support::build::DRAWING, files)
}

/// A new shape writes two styles (the graphic style and the paragraph style) and so puts two into the container: into an empty `<office:automatic-styles/>` that
/// was two edits of the same two bytes, refused as "two edits change the same bytes" (a wrong word for a file that is nothing wrong). The container is opened
/// once, holds both in the order they were made, and is closed once, whichever way the empty element is written.
#[test]
fn a_new_shape_in_a_part_whose_automatic_styles_is_an_empty_element_is_written() {
    for tag in ["<office:automatic-styles/>", "<office:automatic-styles />", "<office:automatic-styles  />"] {
        let mut o = open_bytes(with_empty_auto_styles(tag));
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, rectangle(id, "Rectangle.1", (2.0, 3.0, 4.0, 2.0)));
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{tag}: {e}"));
        let after = part(&saved.bytes, "content.xml");
        assert_eq!(after.matches("<office:automatic-styles").count(), 1, "{tag}: one container: {after}");
        // The container's tag keeps whatever stood before its `/` (`<office:automatic-styles >` for `<office:automatic-styles />`): the one edit is the `/`.
        let (open, close) = (after.find("<office:automatic-styles").unwrap(), after.find("</office:automatic-styles>").unwrap());
        let container = &after[open..close];
        let inside = &container[container.find('>').unwrap() + 1..];
        assert!(
            inside.starts_with("<style:style style:name=\"gr1\"") && inside.ends_with("<style:style style:name=\"P1\" style:family=\"paragraph\"/>"),
            "{tag}: the graphic style and then the paragraph style, nothing else: {container}"
        );
        assert!(after.contains(&custom("s1", "1cm")), "{tag}: the shape that was there is as it was");
        // Read back, the new shape is as the model has it, and a second save is no edit.
        let back = open_bytes(saved.bytes.clone());
        let fill = back
            .doc
            .pages
            .get(0)
            .unwrap()
            .shapes
            .get(1)
            .unwrap()
            .sheet
            .cell("FillForegnd")
            .and_then(|c| c.value.as_ref())
            .map(|v| v.text().to_owned());
        assert_eq!(fill.as_deref(), Some("#336699"), "{tag}");
        let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
        assert!(!again.edited && again.bytes == saved.bytes, "{tag}: a second save is no edit");
    }
}

/// **One** style into the empty container (a shape that had none is given a fill, which is one new graphic style): the one edit that opens the container is made
/// by the first style and not by the second, which a single style never reaches.
#[test]
fn one_new_style_in_an_empty_automatic_styles_element_opens_and_closes_it() {
    let mut o = open_bytes(with_empty_auto_styles("<office:automatic-styles/>"));
    let shape = crate::write::plan::write_core::shape_mut(&mut o.doc, 0, 1);
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("FillForegnd"), Cell::constant(diacraft_doc::Value::from_text("#336699")));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let after = part(&saved.bytes, "content.xml");
    let (open, close) = (after.find("<office:automatic-styles").unwrap(), after.find("</office:automatic-styles>").unwrap());
    let container = &after[open..close];
    assert!(container.starts_with("<office:automatic-styles><style:style style:name=\"gr1\""), "opened: {container}");
    assert_eq!(container.matches("<style:style ").count(), 1, "one style: {container}");
    assert_eq!(after.matches("<office:automatic-styles").count(), 1);
    assert_eq!(open_bytes(saved.bytes).doc.pages.get(0).unwrap().shapes.len(), 1);
}

/// The same in a flat drawing, whose one container is written by the same editor.
#[test]
fn a_new_shape_in_a_flat_drawing_whose_automatic_styles_is_an_empty_element_is_written() {
    // The one container is the whole element: written empty it holds no page layout either (the reader says so and uses its own size).
    let mut flat = crate::package::flat::Flat::of(&Drawing::a4().page(&custom("s1", "1cm")));
    flat.auto = "<office:automatic-styles/>".to_owned();
    let bytes = flat.bytes();
    assert!(String::from_utf8_lossy(&bytes).contains("<office:automatic-styles/>"));
    let mut o = open_bytes(bytes);
    let id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, rectangle(id, "Rectangle.1", (2.0, 3.0, 4.0, 2.0)));
    let saved = diacraft_odg::write_with(
        &o.doc,
        Some(&diacraft_odg::OriginalPackage { bytes: &o.bytes, index: &o.index }),
        &diacraft_odg::WriteOptions::default(),
    )
    .unwrap();
    let after = String::from_utf8(saved.bytes.clone()).unwrap();
    assert_eq!(after.matches("<office:automatic-styles").count(), 1, "one container: {after}");
    assert!(
        after.contains("<office:automatic-styles><style:style style:name=\"gr1\"")
            && after.contains("<style:style style:name=\"P1\" style:family=\"paragraph\"/></office:automatic-styles>"),
        "{after}"
    );
    let again = diacraft_odg::write_with(
        &o.doc,
        Some(&diacraft_odg::OriginalPackage { bytes: &saved.bytes, index: &saved.index }),
        &diacraft_odg::WriteOptions::default(),
    )
    .unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "a second save is no edit");
}
