//! The reader laid on a stretched box (`read_stretched`) and the size a root states, read or not (`stated_size`).

use diacraft_doc::SectionKey;
use diacraft_svg::read::{Limits, ReadError, Stretch, read_stretched, stated_size};

use crate::read_support::*;

#[test]
fn a_stretched_read_scales_the_geometry_by_each_side_and_the_lengths_by_their_own() {
    let svg = drawing(
        4.0,
        2.0,
        "<rect x=\"50\" y=\"40\" width=\"200\" height=\"100\" fill=\"#ff0000\" stroke=\"#0000ff\" stroke-width=\"2\"/>\
         <text x=\"300\" y=\"150\" font-size=\"20\">Words</text>",
    );
    let stretch = Stretch { x: 2.0, y: 3.0, lengths: 2.0, fine: 3.0 };
    let s = read_stretched(svg.as_bytes(), &Limits::default(), stretch).expect("it reads");
    close(s.size.0, 8.0, "the width");
    close(s.size.1, 6.0, "the height");
    let shapes = top(&s);
    let rect = &shapes[0].sheet;
    close(num(rect, "Width"), 4.0, "the rectangle's width");
    close(num(rect, "Height"), 3.0, "the rectangle's height");
    close(num(rect, "PinX"), 3.0, "its pin");
    close(num(rect, "PinY"), 3.3, "its pin from the bottom");
    close(num(rect, "LineWeight"), 0.04, "the line's width is scaled by the lengths' scale");
    let size = shapes[1].sheet.section(&SectionKey::new("Character", None)).and_then(|c| c.rows.first()).and_then(|r| r.cells.get("Size"));
    close(size.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a size"), 0.4, "the letters' size too");
    // An uneven stretch is the picture's, and nothing of it is said to be drawn differently.
    assert_eq!(s.notes, Vec::new());
    // One scale of one is the read itself.
    let same = read_stretched(svg.as_bytes(), &Limits::default(), Stretch { x: 1.0, y: 1.0, lengths: 1.0, fine: 1.0 }).expect("it reads");
    assert_eq!(format!("{:?}", same.document), format!("{:?}", ok(&svg).document));
}

/// A stretch by one scale on both sides is the plain read made that much larger, whatever the lines are: the sizes of their corners included, which a line that does not scale and a line that does
/// reach in different ways.
#[test]
fn an_even_stretch_is_the_plain_read_made_larger_for_lines_that_scale_and_lines_that_do_not() {
    for effect in ["", " vector-effect=\"non-scaling-stroke\""] {
        let svg = drawing(
            3.0,
            2.0,
            &format!(
                "<polyline points=\"20,20 120,40 40,160\" fill=\"none\" stroke=\"#000000\" stroke-width=\"12\" stroke-linejoin=\"miter\" stroke-miterlimit=\"8\"{effect}/>"
            ),
        );
        let plain = ok(&svg);
        let big = read_stretched(svg.as_bytes(), &Limits::default(), Stretch { x: 2.0, y: 2.0, lengths: 2.0, fine: 2.0 }).expect("it reads");
        let (a, b) = (&top(&plain)[0].sheet, &top(&big)[0].sheet);
        for name in ["Width", "Height", "PinX", "PinY", "LineWeight"] {
            close(num(b, name), 2.0 * num(a, name), &format!("{name} {effect}"));
        }
    }
}

#[test]
fn a_stretch_that_is_none_is_refused() {
    let svg = drawing(1.0, 1.0, "<rect width=\"10\" height=\"10\"/>");
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let stretch = Stretch { x: 1.0, y: bad, lengths: 1.0, fine: 1.0 };
        assert!(matches!(read_stretched(svg.as_bytes(), &Limits::default(), stretch), Err(ReadError::Malformed { .. })), "{bad}");
    }
}

#[test]
fn the_stated_size_is_the_roots_own_and_300_by_150_pixels_for_what_it_leaves_out() {
    let size = |root: &str| stated_size(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" {root}</svg>").as_bytes(), &Limits::default());
    let mm = size("width=\"50mm\" height=\"20mm\">").expect("stated");
    close(mm.0, 50.0 / 25.4, "mm");
    close(mm.1, 20.0 / 25.4, "mm");
    let view = size("viewBox=\"0 0 400 200\">").expect("the view box");
    close(view.0, 400.0 / 96.0, "view box width");
    close(view.1, 200.0 / 96.0, "view box height");
    // Content the reader refuses to draw is not looked at.
    let none = size("><filter id=\"b\"><feGaussianBlur/></filter><rect width=\"9\" height=\"9\" filter=\"url(#b)\"/>").expect("assumed");
    close(none.0, 3.125, "assumed width");
    close(none.1, 1.5625, "assumed height");
    assert_eq!(size("width=\"0\" height=\"10\">"), Err(ReadError::Empty));
    assert_eq!(stated_size(b"<html/>", &Limits::default()), Err(ReadError::NotSvg));
}
