//! The sets of an outline that are painted one after the other, each lighter or darker than the fill of the shape (item 3): a box seen from its corner, of a front, a top and
//! a side.

use diacraft_doc::{CellAddr, FACES_ROW, RowKey};
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// `#729fcf`, 20 per cent lighter and 20 per cent darker, by the table of R65.
const FRONT: (u8, u8, u8) = (0x72, 0x9f, 0xcf);
const TOP: (u8, u8, u8) = (0x8b, 0xb0, 0xd9);
const SIDE: (u8, u8, u8) = (0x5b, 0x7f, 0xa6);

/// A point of the front, of the top and of the side, on the page.
const POINTS: [(f64, f64); 3] = [(1.8, 1.8), (2.0, 2.8), (2.8, 2.0)];

/// The figure, the top and the side, y up from the bottom of a frame of 2 by 2 inches.
const OUTLINE: [&[(f64, f64)]; 3] = [
    &[(0.0, 1.6), (0.4, 2.0), (2.0, 2.0), (2.0, 0.4), (1.6, 0.0), (0.0, 0.0), (0.0, 1.6)],
    &[(0.0, 1.6), (0.4, 2.0), (2.0, 2.0), (1.6, 1.6), (0.0, 1.6)],
    &[(1.6, 0.0), (1.6, 1.6), (2.0, 2.0), (2.0, 0.4), (1.6, 0.0)],
];

fn section(mut sb: ShapeBuilder, ix: u32, points: &[(f64, f64)], no_fill: bool) -> ShapeBuilder {
    for (n, (x, y)) in points.iter().enumerate() {
        let row = RowKey::Ix(n as u32 + 1);
        sb = sb
            .row_type("Geometry", Some(ix), row.clone(), if n == 0 { "MoveTo" } else { "LineTo" })
            .row_cell("Geometry", Some(ix), row.clone(), "X", &x.to_string())
            .row_cell("Geometry", Some(ix), row, "Y", &y.to_string());
    }
    let flag = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(if no_fill { "1" } else { "0" }));
    sb.set(CellAddr::in_section("Geometry", Some(ix), "NoFill"), flag)
}

/// The box, 2 by 2 inches at (1, 1), with this list of its faces.
fn boxed(faces: Option<&str>) -> ShapeBuilder {
    let mut sb = shape_at(1, 1.0, 1.0, 2.0, 2.0).cell("FillForegnd", "#729fcf").cell("LinePattern", "0");
    for (ix, points) in (0..).zip(OUTLINE) {
        sb = section(sb, ix, points, ix > 0);
    }
    match faces {
        Some(text) => sb.row_cell("User", None, RowKey::name(FACES_ROW), "Value", text),
        None => sb,
    }
}

fn shows(sb: ShapeBuilder, colours: [(u8, u8, u8); 3]) {
    let pic = draw(&one_page(vec![sb]));
    for ((x, y), colour) in POINTS.into_iter().zip(colours) {
        assert!(pic.is(x, y, colour, 1), "({x}, {y}) is {:?} and not {colour:?}", pic.at(x, y));
    }
}

#[test]
fn each_face_is_painted_in_its_shade_over_the_figure() {
    shows(boxed(Some("1,0;2,20;3,-20")), [FRONT, TOP, SIDE]);
    // A new fill colours the faces too: `#000000` is `#333333` when it is 20 per cent lighter, and black when it is darker.
    let black = boxed(Some("1,0;2,20;3,-20")).cell("FillForegnd", "#000000");
    shows(black, [(0, 0, 0), (0x33, 0x33, 0x33), (0, 0, 0)]);
}

#[test]
fn a_shape_whose_list_does_not_fit_its_outline_is_filled_as_its_cells_say() {
    for faces in [None, Some("1,0;2,20"), Some("1,0;2,20;3,-20;4,0"), Some("1,0;2,20;three"), Some("")] {
        shows(boxed(faces), [FRONT; 3]);
    }
}

#[test]
fn a_set_that_lies_partly_on_another_leaves_no_hole() {
    let filled = |ix| CellAddr::in_section("Geometry", Some(ix), "NoFill");
    let zero = || diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0"));
    let sb = |faces| boxed(faces).set(filled(1), zero()).set(filled(2), zero());
    shows(sb(Some("1,0;2,20;3,-20")), [FRONT, TOP, SIDE]);
    shows(sb(None), [FRONT, (255, 255, 255), (255, 255, 255)]);
}

#[test]
fn a_shape_with_no_fill_or_whose_figure_was_given_none_shows_no_face() {
    let white = [(255, 255, 255); 3];
    shows(boxed(Some("1,0;2,20;3,-20")).cell("FillPattern", "0"), white);
    let no_fill = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1"));
    shows(boxed(Some("1,0;2,20;3,-20")).set(CellAddr::in_section("Geometry", Some(0), "NoFill"), no_fill), white);
}
