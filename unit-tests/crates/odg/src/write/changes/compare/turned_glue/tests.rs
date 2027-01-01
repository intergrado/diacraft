use super::*;
use crate::read::Place;
use crate::write::elements::geometry::{GluePoint, GlueRow};

fn frame(degrees: f64, flip: (bool, bool)) -> GlueFrame {
    GlueFrame { place: Place { angle: degrees.to_radians(), flip, boxed: Boxed::Frame }, size: (3.0, 2.0) }
}

/// An edit whose shape went from `was` to `now`, with one point.
fn edit(was: GlueFrame, now: GlueFrame) -> PointsEdit {
    let rows = vec![GlueRow { row: 4, point: GluePoint { x: 0.25, y: 0.5, way: None } }];
    PointsEdit { now: rows.clone(), was: rows, frame: Some(now), was_frame: Some(was), moved: now.moved_since(&was) }
}

/// An element that says none of its shape's flips has not moved for a flip alone, and is written for a turn in the frame it says.
#[test]
fn an_element_that_says_no_flips_moves_with_a_turn_and_not_with_a_flip() {
    let upright = frame(0.0, (false, false));
    let flipped = edit(upright, frame(0.0, (true, false)));
    assert!(flipped.moved && !read_unflipped(&flipped, (false, false)).moved);
    let turned = read_unflipped(&edit(upright, frame(30.0, (true, false))), (false, false));
    assert!(turned.moved);
    assert_eq!(turned.frame, Some(frame(30.0, (false, false))));
}

#[test]
fn a_quarter_turn_is_no_turn_off_the_axes_and_two_flips_are_half_a_turn() {
    use std::f64::consts::{FRAC_PI_2, PI};
    assert!(!off_the_quarter_turns(FRAC_PI_2) && !off_the_quarter_turns(-PI) && off_the_quarter_turns(0.1));
    assert!(!turn_or_flips_changed((0.0, (true, true)), (PI, (false, false))));
    assert!(turn_or_flips_changed((0.0, (true, false)), (0.0, (false, false))));
}

/// Both writers' one rule: a row whose way out would be read from the file as another rides, one along the page's axes does not, and an outline's rows always do once it is turned.
#[test]
fn the_rows_of_a_turned_frame_ride_only_when_a_way_out_is_along_no_axis_of_the_page() {
    use diacraft_doc::{Cell, CellName, Held, Passthrough, RawAttrs, Value};
    use std::sync::Arc;
    let sheet = |way: (f64, f64)| {
        let mut row = Row { ix: Some(4), ..Row::default() };
        for (name, v) in [("X", 1.0), ("Y", 1.0), ("DirX", way.0), ("DirY", way.1)] {
            row.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
        }
        row.ext.make_mut().odf.held =
            Some(Held { group: HeldGroup::Glue, stamp: None, attrs: RawAttrs::from_pairs([("draw:id", "4")]), kept: Passthrough::new() });
        let mut section = Section::new("Connection", None);
        section.rows.push(Arc::new(row));
        let mut sheet = Sheet::default();
        for (name, v) in [("Width", 3.0), ("Height", 2.0)] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
        }
        sheet.sections.push(Arc::new(section));
        sheet
    };
    let upright = frame(0.0, (false, false));
    let rides = |way: (f64, f64), element: &str, degrees: f64| rows_ride(&sheet(way), element, (&upright, &frame(degrees, (false, false))), &mut 0);
    for element in ["frame", "rect", "custom-shape"] {
        assert!(!rides((1.0, 0.0), element, 0.0) && !rides((1.0, 0.0), element, 90.0) && !rides((0.0, 0.0), element, 30.0), "{element}");
        assert!(rides((1.0, 0.0), element, 30.0), "{element}");
    }
    assert!(rides((0.0, 0.0), "polygon", 90.0) && !rides((0.0, 0.0), "polygon", 0.0));
    assert!(rides((0.0, 0.0), "regular-polygon", 90.0), "an element the save leaves as it is");
}
