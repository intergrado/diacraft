use diacraft_doc::{Cell, Held, HeldGroup, Passthrough, RawAttrs, Row, Section, Value};

use super::*;

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_text(&value.to_string()))
}

/// The outline of a line `across` wide, as a read makes it, and a bend in its middle where `bent`.
fn outline(bent: bool, across: f64) -> Section {
    let row = |ix: u32, kind: &str, (x, y): (f64, f64)| Row::indexed(ix, Some(kind), vec![("X", number(x)), ("Y", number(y))]);
    let mut section = Section::new("Geometry", Some(0));
    section.rows.push(row(1, "MoveTo", (0.0, 0.0)));
    if bent {
        section.rows.push(row(2, "LineTo", (across / 2.0, 1.0)));
    }
    section.rows.push(row(if bent { 3 } else { 2 }, "LineTo", (across, 0.0)));
    section
}

/// The cells of a line from (1, 1) to (5, 1) of its page, and of the sections given.
fn line(sections: Vec<Section>) -> Sheet {
    let mut sheet = Sheet::default();
    let cells = [
        ("BeginX", 1.0),
        ("BeginY", 1.0),
        ("EndX", 5.0),
        ("EndY", 1.0),
        ("PinX", 3.0),
        ("PinY", 1.0),
        ("Width", 4.0),
        ("Height", 0.0),
        ("LocPinX", 2.0),
        ("LocPinY", 0.0),
    ];
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), number(value));
    }
    for section in sections {
        sheet.sections.push(Arc::new(section));
    }
    sheet
}

/// A shape whose styles in the file named no cap, or one that they say nothing of.
fn base(no_cap: bool) -> Shape {
    let mut shape = Shape::new(1);
    if no_cap {
        let attrs = RawAttrs::from_pairs([("svg:stroke-linecap", "")]);
        shape.ext.make_mut().odf.held.push(Held { group: HeldGroup::Line, stamp: None, attrs, kept: Passthrough::new() });
    }
    shape
}

fn names(sections: &[SectionKey]) -> Vec<&str> {
    sections.iter().map(|key| key.name.as_str()).collect()
}

/// A line of two points is the straight one between its ends, whatever width its rows were left with; one with a corner keeps it; one that draws nothing has no path.
#[test]
fn the_route_is_the_line_between_the_ends_or_the_corners_it_draws() {
    let straight = Some(Route::Path(vec![Seg::Move((1.0, 1.0)), Seg::Line((5.0, 1.0))]));
    let mut steps = 0;
    assert_eq!(route(&line(vec![outline(false, 4.0)]), &Affine::IDENTITY, &mut steps), straight);
    assert_eq!(route(&line(vec![outline(false, 3.0)]), &Affine::IDENTITY, &mut steps), straight, "a width that is not worked out yet");
    let bent = route(&line(vec![outline(true, 4.0)]), &Affine::IDENTITY, &mut steps);
    assert_eq!(bent, Some(Route::Path(vec![Seg::Move((1.0, 1.0)), Seg::Line((3.0, 2.0)), Seg::Line((5.0, 1.0))])));
    assert_eq!(route(&line(Vec::new()), &Affine::IDENTITY, &mut steps), None, "a line that draws none");
}

/// The data says that the cells of a route are gone, holds the rows of the line, and says of the sections the line does not have that there are none.
#[test]
fn the_data_says_what_a_read_gives_a_connector_and_no_line() {
    let delta = beside_the_element(&base(false), &line(vec![outline(false, 4.0)]), None);
    assert_eq!(delta.removed_cells, ROUTE_CELLS);
    assert_eq!(delta.sections.len(), 1, "the rows of the line");
    assert_eq!(names(&delta.removed_sections), [crate::sections::USER, "Connection"]);
    assert!(delta.restated.is_empty() && delta.cells.is_empty());
    let nothing = beside_the_element(&base(false), &line(Vec::new()), None);
    assert_eq!(names(&nothing.removed_sections), ["Geometry", crate::sections::USER, "Connection"]);
}

/// What an edit put in the data already is there once.
#[test]
fn a_section_that_rides_already_is_not_doubled() {
    let sheet = line(vec![outline(false, 4.0)]);
    let first = beside_the_element(&base(true), &sheet, None);
    let again = beside_the_element(&base(true), &sheet, Some(first.clone()));
    assert_eq!((again.sections.len(), again.removed_sections.len()), (first.sections.len(), first.removed_sections.len()));
    assert_eq!(again.removed_cells, first.removed_cells);
}

/// The flat ends that a read gives a line whose styles name no cap ride, for it gives a connector none.
#[test]
fn the_flat_ends_of_a_style_that_names_no_cap_ride() {
    let mut sheet = line(vec![outline(false, 4.0)]);
    let cap = CellName::new("LineCap");
    sheet.cells.insert(cap.clone(), number(1.0));
    let rides = |no_cap: bool| beside_the_element(&base(no_cap), &sheet, None);
    let delta = rides(true);
    assert_eq!(delta.cells.get(&cap), sheet.cells.get(&cap));
    assert_eq!(delta.restated, [("LineCap", Said::Unjudged)]);
    assert!(!rides(false).cells.contains_key(&cap), "a cap that the file names is read back from it");
}
