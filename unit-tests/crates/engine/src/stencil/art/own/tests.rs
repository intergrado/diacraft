//! What the cells of a shape paint of a drawing.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape};

use super::*;

const FILLED: DrawnPath = DrawnPath { at: 0, fill: true, line: true, runs: &[] };
const OPEN: DrawnPath = DrawnPath { at: 0, fill: false, line: true, runs: &[] };
const SOLID: DrawnPath = DrawnPath { at: 0, fill: true, line: false, runs: &[] };

fn shape(cells: &[(&str, &str)]) -> Shape {
    let mut shape = Shape::new(5);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, text) in cells {
        let cell =
            if text.contains(['(', '!']) || *text == "LineColor" { Cell::with_formula(text, None) } else { Cell::constant(Value::from_text(text)) };
        sheet.set_cell(&CellAddr::direct(name), cell).unwrap();
    }
    shape
}

const fn stroke(ink: Ink, width: f64) -> Option<Stroke> {
    Some(Stroke { ink, width, dashed: false })
}

const fn layer(fill: Option<Ink>, line: Option<Stroke>) -> Layer {
    Layer { fill, line, paths: &[] }
}

#[test]
fn a_plain_shape_paints_outlines_and_lines_of_its_own_weight_and_no_solid_part() {
    let own = Own::of(&shape(&[("LineWeight", "0.01")]));
    assert!(own.paints(&layer(Some(Ink::Fill), stroke(Ink::Line, 1.0)), &FILLED));
    assert!(own.paints(&layer(None, stroke(Ink::Line, 1.0)), &OPEN));
    assert!(!own.paints(&layer(None, stroke(Ink::Line, 1.5)), &OPEN), "a heavier line needs a member");
    assert!(!own.paints(&layer(Some(Ink::Line), None), &SOLID), "one shape has one fill");
}

#[test]
fn a_symbol_filled_with_its_lines_colour_paints_solid_parts_and_leaves_outlines_open() {
    let own = Own::of(&shape(&[("FillForegnd", "LineColor"), ("LineWeight", "0.01")]));
    assert!(own.paints(&layer(Some(Ink::Line), stroke(Ink::Line, 1.0)), &SOLID));
    let outline = layer(Some(Ink::Fill), stroke(Ink::Line, 1.0));
    assert_eq!(own.fill_of(&outline), None);
    assert!(own.paints(&outline, &FILLED), "as a line");
}

#[test]
fn a_sign_whose_fill_and_line_are_both_black_paints_its_solid_ground_itself() {
    let own = Own::of(&shape(&[("FillForegnd", "0"), ("LinePattern", "0")]));
    assert!(own.paints(&layer(Some(Ink::Line), None), &SOLID));
    assert!(!own.paints(&layer(None, stroke(Ink::Line, 1.0)), &OPEN), "it draws no line");
}

#[test]
fn a_colour_of_the_drawing_that_the_shape_has_is_the_shapes_own() {
    let own = Own::of(&shape(&[("FillForegnd", "RGB(44,115,150)"), ("LineColor", "#ffffff"), ("LineWeight", "0.03")]));
    assert_eq!(own.named(Ink::Colour(0x002c_7396)), Ink::Fill);
    assert_eq!(own.named(Ink::Colour(0x00ff_ffff)), Ink::Line);
    assert_eq!(own.named(Ink::Colour(0x0012_3456)), Ink::Colour(0x0012_3456));
    // The width of a stroke in the line's colour is said against the line, and one nobody can tell from it is it.
    let share = own.share_of_line(stroke(Ink::Colour(0x00ff_ffff), 0.015).unwrap()).unwrap();
    assert!((share - 0.5).abs() < 1e-9, "{share}");
    assert_eq!(own.share_of_line(stroke(Ink::Colour(0x00ff_ffff), 0.032).unwrap()), Some(1.0));
    assert_eq!(own.share_of_line(stroke(Ink::Colour(0x0012_3456), 0.03).unwrap()), None);
}

#[test]
fn a_colour_that_follows_the_theme_is_known_by_what_it_is_with_no_theme() {
    let own = Own::of(&shape(&[("LineColor", "THEMEVAL(\"LineColor\",RGB(89,89,89))"), ("LineWeight", "0.01")]));
    assert_eq!(own.named(Ink::Colour(0x0059_5959)), Ink::Line);
}

#[test]
fn a_dashed_frame_paints_the_dashed_paths_alone() {
    let own = Own::of(&shape(&[("LinePattern", "2"), ("FillPattern", "0"), ("LineWeight", "0.01")]));
    let dashed = Stroke { ink: Ink::Line, width: 1.0, dashed: true };
    assert!(own.paints(&layer(Some(Ink::Fill), Some(dashed)), &FILLED), "with no fill, as the shape has none");
    assert!(!own.paints(&layer(None, stroke(Ink::Line, 1.0)), &OPEN));
}

#[test]
fn a_text_that_is_no_colour_names_none() {
    for text in ["", "#12", "#gggggg", "RGB(1,2)", "RGB(1,2,300)", "THEMEVAL()", "7"] {
        assert_eq!(named(text), None, "{text}");
    }
}
