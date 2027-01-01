use std::rc::Rc;

use diacraft_color::Rgba;
use diacraft_doc::{SectionKey, Shape, Value};
use kurbo::{BezPath, Point, Vec2};

use super::*;

const RED: Colour = Colour { rgb: Rgba { r: 255, g: 0, b: 0, a: 255 }, trans: 0.0 };

fn made(item: Item) -> Shape {
    Builder::new(96.0, &mut Vec::new()).make(item).unwrap()
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or_else(|| panic!("no {name}"))
}

fn formula(shape: &Shape, name: &str) -> String {
    shape.sheet.cells.get(name).and_then(|c| c.formula.text()).unwrap_or_default().to_owned()
}

#[track_caller]
fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1.0e-9, "{got}, wanted {want}");
}

#[test]
fn an_upright_ellipse_taller_than_wide_is_not_turned() {
    let ellipse = Some((Point::new(48.0, 48.0), Vec2::new(12.0, 0.0), Vec2::new(0.0, 24.0)));
    let paint = Paint { fill: Some(Ink::Solid(RED)), line: None };
    let axes = Axes { x: Vec2::new(1.0, 0.0), mirrored: false };
    let shape = made(Item::Shape(Box::new(ShapeItem { path: BezPath::new(), ellipse, axes, paint, alt: Alt::default() })));
    close(number(&shape, "Width"), 0.25);
    close(number(&shape, "Height"), 0.5);
    close(number(&shape, "Angle"), 0.0);
    let rows = shape.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert_eq!(rows.rows.first().unwrap().row_type.as_deref(), Some("Ellipse"));
}

fn label(measured: Option<Measured>, anchor: Anchor) -> Shape {
    let run = Run {
        text: "Hi".to_owned(),
        family: Some(Rc::from("Arial")),
        size: 24.0,
        bold: false,
        italic: false,
        underline: false,
        strike: false,
        colour: RED,
        pos: 0,
    };
    made(Item::Text(Box::new(TextItem {
        lines: vec![TextLine { runs: vec![run], below: 0.0 }],
        anchor,
        origin: Point::new(48.0, 48.0),
        axes: Axes { x: Vec2::new(1.0, 0.0), mirrored: false },
        right_to_left: false,
        letters: None,
        measured,
        alt: Alt::default(),
    })))
}

#[test]
fn a_measured_label_is_as_wide_as_it_was_measured_and_its_block_never_breaks_a_line() {
    let shape = label(Some(Measured { width: 30.0, scale: 1.0 }), Anchor::Start);
    close(number(&shape, "Width"), 30.0 / 96.0);
    close(number(&shape, "Height"), 0.25 * 1.2);
    // The baseline is three quarters down the line, half an inch up the page.
    close(number(&shape, "PinY") + number(&shape, "Height") * 0.25 - number(&shape, "LocPinY"), 0.5);
    close(number(&shape, "PinX") - number(&shape, "LocPinX"), 0.5);
    assert_eq!(formula(&shape, "TxtWidth"), "MAX(Width*1,TEXTWIDTH(TheText))");
    assert_eq!((formula(&shape, "TxtPinX"), formula(&shape, "TxtLocPinX")), ("Width*0".to_owned(), "TxtWidth*0".to_owned()));
    let centred = label(Some(Measured { width: 30.0, scale: 1.0 }), Anchor::Middle);
    close(number(&centred, "PinX"), 0.5);
    assert_eq!(formula(&centred, "TxtPinX"), "Width*0.5");
    let ended = label(Some(Measured { width: 30.0, scale: 1.0 }), Anchor::End);
    close(number(&ended, "PinX") + number(&ended, "LocPinX"), 0.5);
    assert_eq!(formula(&ended, "TxtPinX"), "Width*1");
}

#[test]
fn a_label_on_a_page_with_a_drawing_scale_has_a_box_in_drawing_units_and_letters_on_paper() {
    let shape = label(Some(Measured { width: 300.0, scale: 10.0 }), Anchor::Start);
    close(number(&shape, "Width"), 300.0 / 96.0);
    close(number(&shape, "Height"), 10.0 * 0.25 * 1.2);
    let size = shape.sheet.section(&SectionKey::new("Character", None)).and_then(|c| c.rows.first()).and_then(|r| r.cells.get("Size")).unwrap();
    close(size.value.as_ref().and_then(Value::number).unwrap(), 0.25);
}

#[test]
fn the_nearest_pattern_is_told_by_the_marks_the_gaps_and_the_cap() {
    assert_eq!(Line::nearest_pattern(&[], 1.0, 0), 1);
    assert_eq!(Line::nearest_pattern(&[14.0, 10.0], 2.0, 0), 2);
    assert_eq!(Line::nearest_pattern(&[1.0, 2.0], 1.0, 0), 23);
    // Flat, the same list draws as a dot and a longer gap.
    assert_eq!(Line::nearest_pattern(&[1.0, 2.0], 1.0, 1), 10);
    assert_eq!(Line::nearest_pattern(&[5.0, 2.0, 1.0, 2.0], 1.0, 0), 11);
    // A line of no width has no widths to take its marks in.
    assert_eq!(Line::nearest_pattern(&[5.0, 2.0], 0.0, 0), 2);
}

#[test]
fn a_round_gradient_keeps_its_ends_and_no_more_colours_than_a_shape_holds() {
    let stops: Rc<[(f64, Colour)]> = (0..=100).map(|i| (f64::from(i) / 100.0, RED)).collect();
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((96.0, 0.0));
    path.line_to((0.0, 96.0));
    path.close_path();
    let paint = Paint { fill: Some(Ink::Radial { stops }), line: None };
    let axes = Axes { x: Vec2::new(1.0, 0.0), mirrored: false };
    let mut notes = Vec::new();
    let item = Item::Shape(Box::new(ShapeItem { path, ellipse: None, axes, paint, alt: Alt::default() }));
    let shape = Builder::new(96.0, &mut notes).make(item).unwrap();
    let rows = shape.sheet.section(&SectionKey::new("FillGradient", None)).unwrap();
    let at = |row: &diacraft_doc::Row| row.cells.get("GradientStopPosition").and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
    assert_eq!(rows.rows.len(), 10);
    assert_eq!((at(rows.rows.first().unwrap()), at(rows.rows.last().unwrap())), (0.0, 1.0));
    assert_eq!(notes.iter().map(|n| (n.kind, n.count)).collect::<Vec<_>>(), [(crate::read::NoteKind::GradientStops, 1)]);
}
