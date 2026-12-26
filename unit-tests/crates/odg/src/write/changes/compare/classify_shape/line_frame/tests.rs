use diacraft_doc::{Cell, Shape};

use super::super::super::tests::{number, sheet};
use super::*;
use crate::ext::fingerprint::{OutlineFp, name_fp};
use crate::read::Affine;
use crate::write::elements::own::PageTurn;

fn formula(text: &str, value: &str) -> Cell {
    Cell::read(Some(text), Some(value), None, None, &mut 1_000)
}

/// The line from (1, 1) to (5, 1) of the frame that the reader gives it, `width` inches wide: 4 is the way between its ends.
fn line(width: f64) -> Arc<Sheet> {
    let half = (width / 2.0).to_string();
    let says = if width == 4.0 { formula("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", "4") } else { number(width) };
    Arc::new(sheet(&[
        ("BeginX", number(1.0)),
        ("BeginY", number(1.0)),
        ("EndX", number(5.0)),
        ("EndY", number(1.0)),
        ("PinX", formula("(BeginX+EndX)/2", "3")),
        ("PinY", formula("(BeginY+EndY)/2", "1")),
        ("Width", says),
        ("Height", number(0.0)),
        ("LocPinX", formula("Width*0.5", &half)),
        ("LocPinY", formula("Height*0.5", "0")),
        ("Angle", formula("ATAN2(EndY-BeginY,EndX-BeginX)", "0")),
    ]))
}

fn shape(sheet: Arc<Sheet>) -> Shape {
    let mut shape = Shape::new(1);
    shape.sheet = sheet;
    shape
}

/// The shape on the page, in a group whose map to it is `outer`.
fn node(shape: &Shape, outer: Affine) -> Node<'_> {
    Node { shape, ord: 1, id: shape.id, parent: None, home: Home::Page, outer, outer_turn: PageTurn::NONE, own_turn: None, of_changed_master: false }
}

/// The names of the cells that ride in DiaCraft's data for the change from `was` to `now`.
fn carried(was: &Arc<Sheet>, now: &Arc<Sheet>) -> Vec<String> {
    let delta = unsaid_by_the_ends(was, now, &FROM_THE_ENDS, None);
    delta.map_or_else(Vec::new, |delta| delta.cells.keys().map(|name| name.as_str().to_owned()).collect())
}

/// A width that is typed over rides with the local pin, whose formula is the reader's and whose value is not. So do both when the width is the way between the ends again.
#[test]
fn a_typed_width_rides_with_the_local_pin() {
    let (read, wider) = (line(4.0), line(7.0));
    for (was, now) in [(&read, &wider), (&wider, &read)] {
        let mut names = carried(was, now);
        names.sort();
        assert_eq!(names, ["LocPinX", "Width"]);
    }
    assert_eq!(carried(&wider, &line(7.0)), Vec::<String>::new(), "the same frame");
}

/// A line whose end was moved has another frame by the reader's own formulas: nothing rides.
#[test]
fn the_frame_of_a_line_whose_end_moved_is_the_readers() {
    let read = line(4.0);
    let mut longer = (*read).clone();
    for (name, value) in [("EndX", number(7.0)), ("PinX", formula("(BeginX+EndX)/2", "4")), ("LocPinX", formula("Width*0.5", "3"))] {
        longer.cells.insert(CellName::new(name), value);
    }
    longer.cells.insert(CellName::new("Width"), formula("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", "6"));
    assert_eq!(carried(&read, &Arc::new(longer)), Vec::<String>::new());
}

/// The frame is another by its size, or by where a group around the shape is.
#[test]
fn a_frame_is_another_by_its_size_and_by_its_place_on_the_page() {
    let (read, same, wider) = (shape(line(4.0)), shape(line(4.0)), shape(line(7.0)));
    let here = |shape| node(shape, Affine::IDENTITY);
    assert!(!is_reframed(&here(&read), &here(&read)) && !is_reframed(&here(&read), &here(&same)));
    assert!(is_reframed(&here(&read), &here(&wider)) && is_reframed(&here(&wider), &here(&read)));
    let aside = Affine { e: 0.5, ..Affine::IDENTITY };
    assert!(is_reframed(&here(&read), &node(&read, aside)));
}

#[test]
fn a_path_and_the_points_of_a_polyline_are_the_outlines_of_a_shape_with_two_ends() {
    let of = |kind| {
        let fp = name_fp(None);
        Natives { outline: Some(OutlineFp { kind, whole: fp, path: fp, modifiers: fp, rest: fp }), ..Natives::default() }
    };
    assert!(is_outlined(Some(&of(OutlineKind::Path))) && is_outlined(Some(&of(OutlineKind::Points))));
    assert!(!is_outlined(Some(&of(OutlineKind::Custom))) && !is_outlined(Some(&Natives::default())) && !is_outlined(None));
}
