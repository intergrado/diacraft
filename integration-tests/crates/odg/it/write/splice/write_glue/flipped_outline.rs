//! A flip of a plain element of the file writes it as a custom shape (the bullet on flips, item 2), whose standard points beside one flip are numbered as LibreOffice draws them.
//! **A connector that the same save glues to it, a new one or one of the file, names the point by the number that the element made has**, and not by that of the element the file had.

use diacraft_odg::Written;

use super::*;
use crate::write::plan::write_core::Open;
use crate::write::plan::write_splice_flip::put;

/// The frame of the shape `T`, centimetres from the top left.
const PLACED: &str = r#"draw:name="T" xml:id="t" draw:id="t" svg:x="12cm" svg:y="10cm" svg:width="4cm" svg:height="2cm""#;

/// Each plain element with an outline, by its name and what its start tag says beside the frame.
const PLAIN: [(&str, &str); 6] = [
    ("polygon", r#"svg:viewBox="0 0 100 100" draw:points="0,0 100,0 50,100""#),
    ("polyline", r#"svg:viewBox="0 0 100 100" draw:points="0,0 100,50 30,100""#),
    ("path", r#"svg:viewBox="0 0 100 100" svg:d="M0 0L100 0L50 100Z""#),
    ("regular-polygon", r#"draw:corners="5" draw:concave="false""#),
    ("rect", ""),
    ("ellipse", ""),
];

/// The shape `T` and the new connector.
const T: u32 = 2;
const NEW: u32 = 9;

/// A (`a`), the plain element T (`t`) and the connector `c` from A to a free end: the shapes 1 to 3.
fn drawn((name, says): (&str, &str)) -> Open {
    let plain = format!("<draw:{name} {PLACED} {says}/>");
    open(&Drawing::a4().page(&[rect("A", Some("a"), FRAME_A), plain, connector("c", Some(("a", Some(1))), None, (6.0, 4.0, 9.0, 11.0))].concat()))
}

/// Flips T as `flips` says, on x and on y.
fn flip(doc: &mut Document, flips: (bool, bool)) {
    for (name, on) in [("FlipX", flips.0), ("FlipY", flips.1)] {
        if on {
            put(doc, T, name, 1.0);
        }
    }
}

/// A new connector, made as the one of the file, from the right side of A to the row `row` of T.
fn add_connector(doc: &mut Document, row: u32) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut made = Shape::clone(page.shapes.iter().find(|shape| shape.id == 3).unwrap());
    made.id = NEW;
    made.name = None;
    page.shapes.push(Arc::new(made));
    glue_ends(doc, &[(NEW, true, Some((A, 103)), (6.0, PAGE_H - 4.0)), (NEW, false, Some((T, 100 + row)), (12.0, 18.0))]);
}

/// Saves the drawing and holds the file to its glue.
#[track_caller]
fn keeps(case: &str, o: &Open) -> Written {
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{case}: {refused}"));
    let back = open_bytes(written.bytes.clone());
    let by_place = |doc: &Document| {
        let places: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let at = |id: u32| places.iter().position(|place| *place == id);
        glue_list(doc).into_iter().map(|(from, end, to, part)| (at(from), end, at(to), part)).collect::<Vec<_>>()
    };
    assert_eq!(by_place(&back.doc), by_place(&o.doc), "{case}: {}", part(&written.bytes, "content.xml"));
    written
}

#[test]
fn a_new_connector_is_on_the_side_it_was_glued_to_of_an_element_the_save_flips() {
    for plain in PLAIN {
        for flips in [(true, false), (false, true), (true, true)] {
            for row in 0..4 {
                let mut o = drawn(plain);
                flip(&mut o.doc, flips);
                add_connector(&mut o.doc, row);
                keeps(&format!("{} flipped {flips:?}, row {row}", plain.0), &o);
            }
        }
    }
}

#[test]
fn a_connector_of_the_file_is_glued_anew_to_the_side_named_of_an_element_the_save_flips() {
    for plain in PLAIN {
        for flips in [(true, false), (false, true), (true, true)] {
            for row in 0..4 {
                let mut o = drawn(plain);
                flip(&mut o.doc, flips);
                glue_end(&mut o.doc, 3, false, Some((T, 100 + row)), (12.0, 18.0));
                keeps(&format!("{} flipped {flips:?}, row {row}", plain.0), &o);
            }
        }
    }
}

/// An element that is flipped in one save and has a connector glued to it in the next, and one that is flipped back in the save that glues the connector.
#[test]
fn a_new_connector_is_on_the_side_it_was_glued_to_before_and_after_the_flip_is_saved() {
    for plain in PLAIN {
        for (row, back) in [(1, false), (3, false), (1, true), (3, true)] {
            let mut o = drawn(plain);
            flip(&mut o.doc, (true, false));
            let mut o = open_bytes(real(&o.doc, &o.bytes, &o.index).unwrap().bytes);
            if back {
                put(&mut o.doc, T, "FlipX", 0.0);
            }
            add_connector(&mut o.doc, row);
            keeps(&format!("{} flipped before, back {back}, row {row}", plain.0), &o);
        }
    }
}
