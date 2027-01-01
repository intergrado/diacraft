//! The one page default of the dimensions (SV7): the first dimension of a page brings it by its stencil, Set As Page Default writes it, and all
//! dimensions of both stencils follow.

use diacraft_doc::{CellAddr, RowKey, SheetRef};

use super::*;
use crate::draw::Reader;

const HORIZONTAL: &str = "dimensioning-engineering.horizontal";
const ARCHITECTURAL: &str = "dimensioning-architectural.horizontal";

/// The three rows of the page: the places of the precision, the unit and the units display in their lists; `None` for one the page does not hold.
fn default(s: &Session) -> [Option<f64>; 3] {
    let reader = Reader::new(s.document().unwrap());
    let sheet = SheetRef::Page(1);
    ["LPrec", "LUnits", "ShowUnits"].map(|name| {
        let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
        reader.is_set(&sheet, &addr).then(|| reader.addr_number(&sheet, &addr))
    })
}

/// Drops `master` out of the stencil `stencil`.
fn drop_from(s: &mut Session, stencil: &str, master: &str, at: (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": at.0, "y": at.1}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_page_gets_its_default_from_its_first_dimension_by_the_stencil_it_comes_from() {
    for (stencil, master, places, says) in [
        ("dimensioning-engineering", HORIZONTAL, [2.0, 0.0, 0.0], "1.00"),
        ("dimensioning-architectural", ARCHITECTURAL, [2.0, 1.0, 1.0], "1\""),
        ("dimensioning-engineering", "dimensioning-engineering.radius", [2.0, 0.0, 0.0], "R 0.25"),
        ("dimensioning-architectural", "dimensioning-engineering.radius", [2.0, 1.0, 1.0], "R 1/4\""),
    ] {
        let mut s = drawing("us");
        assert_eq!(default(&s), [None; 3]);
        let steps = undo_len(&s);
        let id = drop_from(&mut s, stencil, master, AT);
        assert_eq!(default(&s), places.map(Some), "{master} from {stencil}");
        assert_eq!(shown(&s, id), says, "{master} from {stencil}");
        assert_eq!(undo_len(&s), steps + 1, "in the step of the drop");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(default(&s), [None; 3], "undo takes the default back too");
    }
    // On a metric page the two stencils bring the same.
    let mut s = drawing("metric");
    let id = drop_from(&mut s, "dimensioning-architectural", ARCHITECTURAL, AT);
    assert_eq!(default(&s), [2.0, 0.0, 0.0].map(Some));
    assert_eq!(shown(&s, id), "25.00");
    // What measures no length brings none, and the second dimension changes nothing.
    let mut s = drawing("us");
    drop_at(&mut s, "dimensioning-engineering.centerline", AT);
    drop_at(&mut s, "dimensioning-engineering.angle-center", AT);
    assert_eq!(default(&s), [None; 3]);
    let first = drop_at(&mut s, ARCHITECTURAL, AT);
    let second = drop_at(&mut s, HORIZONTAL, AT);
    assert_eq!(default(&s), [2.0, 1.0, 1.0].map(Some));
    assert_eq!([shown(&s, first), shown(&s, second)], ["1\"", "1\""], "Engineering's says it as the page does");
    // The other way round, as it was read too (ask 472).
    let mut s = drawing("us");
    let first = drop_from(&mut s, "dimensioning-engineering", HORIZONTAL, AT);
    let second = drop_from(&mut s, "dimensioning-architectural", "dimensioning-engineering.radius", AT);
    assert_eq!(default(&s), [2.0, 0.0, 0.0].map(Some));
    assert_eq!([shown(&s, first), shown(&s, second)], ["1.00", "R 0.25"], "Architectural's says it as the page does");
}

/// SV7: Set As Page Default on one Horizontal of either stencil, with 0.0, Centimeters and Show Units.
#[test]
fn set_as_page_default_reaches_every_dimension_of_both_stencils_at_once() {
    for setter in [ARCHITECTURAL, HORIZONTAL] {
        let mut s = drawing("us");
        let mut put = |master: &str| drop_at(&mut s, master, AT);
        let architectural = put(ARCHITECTURAL);
        let engineering = put(HORIZONTAL);
        let others = [
            (put("dimensioning-architectural.horizontal-baseline"), "2.5cm."),
            (put("dimensioning-engineering.horizontal-baseline"), "2.5cm."),
            (put("dimensioning-engineering.ordinate-horizontal"), "1.3cm."),
            (put("dimensioning-engineering.radius"), "R 0.6cm."),
            (put("dimensioning-architectural.room-measure"), "Room :\n2.0in. X 2.0in."),
        ];
        let room = others[4].0;
        let kept = put("dimensioning-engineering.vertical");
        set_data(&mut s, kept, "Precision", "0.000");
        set_data(&mut s, kept, "Units", "Inches");
        let as_dropped = |s: &Session| others.map(|(id, _)| shown(s, id));
        let was = as_dropped(&s);
        let id = if setter == HORIZONTAL { engineering } else { architectural };
        for (row, value) in [("Precision", "0.0"), ("Units", "Centimeters"), ("UnitsDisplay", "Show Units")] {
            set_data(&mut s, id, row, value);
        }
        action(&mut s, id, "Set As Page Default");
        assert_eq!(default(&s), [1.0, 7.0, 1.0].map(Some), "{setter}");
        assert_eq!([shown(&s, architectural), shown(&s, engineering)], ["2.5cm.", "2.5cm."], "{setter}");
        for (id, says) in others {
            assert_eq!(shown(&s, id), says, "{setter}: shape {id}");
        }
        assert_eq!(shown(&s, kept), "1.000in.", "a choice of its own stays");
        action(&mut s, room, "Revert To Page Default");
        assert_eq!(shown(&s, room), "Room :\n5.0cm. X 5.0cm.", "{setter}: the room takes the unit at its own Revert");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(default(&s), [2.0, 1.0, 1.0].map(Some), "{setter}: undone");
        assert_eq!(as_dropped(&s), was, "{setter}: undone");
    }
}

/// Revert To Page Default takes a dimension's own precision and units display away, so that it follows the page again.
#[test]
fn a_reverted_dimension_follows_the_page_again() {
    let mut s = drawing("metric");
    let (first, second) = (drop_at(&mut s, HORIZONTAL, AT), drop_at(&mut s, HORIZONTAL, (AT.0, AT.1 - 2.0)));
    set_data(&mut s, first, "Precision", "0");
    set_data(&mut s, first, "UnitsDisplay", "Show Units");
    assert_eq!([shown(&s, first), shown(&s, second)], ["25mm.", "25.00"]);
    action(&mut s, first, "Revert To Page Default");
    assert_eq!(shown(&s, first), "25.00");
    set_data(&mut s, second, "Precision", "0.0");
    action(&mut s, second, "Set As Page Default");
    assert_eq!([shown(&s, first), shown(&s, second)], ["25.0", "25.0"]);
}

/// The precision of an angle is no precision of a length: its default is that of the angles (ours).
#[test]
fn the_default_of_an_angle_is_that_of_the_angles_alone() {
    let mut s = drawing("metric");
    let (angle, other) = (drop_at(&mut s, "dimensioning-engineering.angle-center", AT), drop_at(&mut s, "dimensioning-engineering.angle-even", AT));
    let line = drop_at(&mut s, HORIZONTAL, AT);
    assert_eq!([shown(&s, angle), shown(&s, other)], ["90.0°", "90.0°"]);
    set_data(&mut s, angle, "Precision", "0");
    action(&mut s, angle, "Set As Page Default");
    assert_eq!([shown(&s, angle), shown(&s, other), shown(&s, line)], ["90°", "90°", "25.00"]);
}

/// SV7: feet and inches to the nearest sixteenth, whatever Precision says.
#[test]
fn feet_and_inches_have_the_fraction_of_an_inch() {
    let mut s = drawing("us");
    let id = drop_at(&mut s, "dimensioning-engineering.horizontal", (1.0, 1.0));
    set_data(&mut s, id, "Units", "Feet-Inch (1'-0\")");
    let begin = cell(&s, id, "BeginX");
    for (inches, says) in [
        (147.5, "12'-3 1/2\""),
        (147.25, "12'-3 1/4\""),
        (147.0, "12'-3\""),
        (144.5, "12'-0 1/2\""),
        (96.0, "8'-0\""),
        (11.99, "1'-0\""),
        (3.0625, "3 1/16\""),
        (1.0, "1\""),
        (0.9375, "15/16\""),
        (0.5, "1/2\""),
        (0.01, "0\""),
    ] {
        run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": begin + inches}));
        for precision in ["0", "0.00", "0.0000"] {
            set_data(&mut s, id, "Precision", precision);
            assert_eq!(shown(&s, id), says, "{inches} in at {precision}");
        }
    }
}
