//! A picture that a drawing links to and does not hold: a save that writes its shape anew writes the frame and the address again. A path beside a flat
//! drawing is a link out of the package that is made of it; every other address is written as it was.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeType, TextPart};
use diacraft_odg::{Limits, WriteOptions, Written, read, write_with};

use super::write_picture::save;
use crate::package::flat::{Flat, frame};
use crate::package::flat_write::text_of;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open_bytes, part};
use crate::write::shapes::write_layers_review::set_text_of;
use crate::write::shapes::write_new::push_shape;

/// The five addresses of V65, and each as the package made of the flat drawing says it.
const ADDRESSES: [(&str, &str); 5] = [
    ("plan.svg", "../plan.svg"),
    ("https://example.com/plan.svg", "https://example.com/plan.svg"),
    ("/srv/plan.svg", "/srv/plan.svg"),
    ("../plan.svg", "../plan.svg"),
    ("#page2", "#page2"),
];

/// A page with one frame, whose picture is linked to `address`.
fn linked_to(address: &str) -> Drawing {
    let image = format!(r#"<draw:image xlink:href="{address}" xlink:type="simple" xlink:show="embed" draw:mime-type="image/svg+xml"/>"#);
    Drawing::a4().page(&frame(&image))
}

/// The shapes of the first page.
fn shapes(doc: &Document) -> Vec<&Shape> {
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| &**shape).collect()
}

/// Where the picture of `shape` is linked to, when the shape shows one that is not held.
fn address_of(shape: &Shape) -> Option<&str> {
    assert_eq!(shape.kind, ShapeType::Foreign);
    let foreign = shape.foreign.as_ref()?;
    assert!(foreign.picture.is_none());
    foreign.ext.get()?.odf.raw.get("xlink:href")
}

/// The characters of a shape's text.
fn words_of(shape: &Shape) -> String {
    let parts = shape.text.iter().flat_map(|text| text.parts.iter());
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// `written` read again, and saved once more with no edit.
fn again(written: Written, model: &Document) -> Document {
    let second = save(model, &written.bytes, &written.index).unwrap_or_else(|e| panic!("the second save is refused: {e}"));
    assert!(!second.edited, "a second save is no edit");
    open_bytes(written.bytes).doc
}

#[test]
fn a_flat_drawing_saved_as_a_package_keeps_the_address_of_a_linked_picture() {
    for (address, written_as) in ADDRESSES {
        let doc = Flat::of(&linked_to(address)).read().0;
        assert_eq!(address_of(shapes(&doc)[0]), Some(address));
        let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{address}: the save is refused: {e}"));
        assert_eq!(written.notes, Vec::new(), "{address}: nothing is left out");
        let content = part(&written.bytes, "content.xml");
        let image = format!(r#"xlink:href="{written_as}" xlink:type="simple" xlink:show="embed" draw:mime-type="image/svg+xml"/>"#);
        assert_eq!((content.matches("<draw:frame ").count(), content.matches(&image).count()), (1, 1), "{address}: {content}");
        let back = read(&written.bytes, &Limits::default()).unwrap().0;
        assert_eq!(address_of(shapes(&back)[0]), Some(written_as), "{address}");
    }
}

/// `o` with a second shape, a copy of its first one.
fn with_a_copy(mut o: Open) -> Open {
    let mut copy = shapes(&o.doc)[0].clone();
    copy.id = 77;
    copy.name = Some(Arc::from("copy"));
    copy.name_u = Some(Arc::from("copy"));
    push_shape(&mut o.doc, copy);
    o
}

#[test]
fn a_copy_of_a_linked_picture_is_saved_into_the_file_with_its_address() {
    for (address, in_a_package) in ADDRESSES {
        let flat = with_a_copy(open_bytes(Flat::of(&linked_to(address)).bytes()));
        let written = save(&flat.doc, &flat.bytes, &flat.index).unwrap_or_else(|e| panic!("{address}: the save is refused: {e}"));
        assert_eq!(text_of(&written.bytes).matches(&format!("xlink:href=\"{address}\"")).count(), 2, "{address}, in a flat drawing");
        let back = again(written, &flat.doc);
        assert_eq!(shapes(&back).into_iter().map(address_of).collect::<Vec<_>>(), [Some(address); 2]);

        let package = with_a_copy(open_bytes(linked_to(address).bytes()));
        let written = save(&package.doc, &package.bytes, &package.index).unwrap_or_else(|e| panic!("{address}: the save is refused: {e}"));
        let back = again(written, &package.doc);
        assert_eq!(shapes(&back).into_iter().map(address_of).collect::<Vec<_>>(), [Some(address), Some(in_a_package)], "in a package");
    }
}

/// The words of a linked picture are in its image, as those of a picture that is held are, whether the frame is written anew or is the file's.
#[test]
fn words_on_a_linked_picture_are_saved_in_its_image() {
    let mut o = open_bytes(linked_to("../plan.svg").bytes());
    let id = shapes(&o.doc)[0].id;
    set_text_of(&mut o, id, vec![TextPart::Chars(Arc::from("typed words"))]);
    let anew = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save as a new file is refused: {e}"));
    let into_the_file = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save into the file is refused: {e}"));
    for (how, written) in [("anew", anew), ("into the file", into_the_file)] {
        assert_eq!(written.notes, Vec::new(), "{how}");
        let content = part(&written.bytes, "content.xml");
        let image = content.split("<draw:image ").nth(1).and_then(|rest| rest.split("</draw:image>").next()).unwrap_or_default();
        assert!(image.contains("typed words"), "{how}: {content}");
        let back = read(&written.bytes, &Limits::default()).unwrap().0;
        let shape = shapes(&back)[0];
        assert_eq!((address_of(shape), words_of(shape).as_str()), (Some("../plan.svg"), "typed words"), "{how}");
    }
}
