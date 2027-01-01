//! A shape held where an upright and a level guide cross, when one of the two goes (`docs/commands/page.md`): the other holds it alone. `line_ends.rs` has the ends of lines.

use diacraft_engine::Session;
use serde_json::json;

use crate::snap::snap_glue::{assert_markers, formula, guide, guides_only, local, rows_from, single, sized_box, value};
use crate::{check_session, run};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// One of the two guides that hold a box where they cross goes: the box stays, and the other holds it as if it had been put on that one alone. One Undo brings both holds back.
#[test]
fn a_guide_of_a_crossing_that_goes_leaves_the_box_held_by_the_other() {
    for command in ["guide.delete", "shape.delete", "edit.cut"] {
        for upright_goes in [true, false] {
            // The upper right corner of a box 3 by 2 is on the crossing: its middle is at (4.5, 8).
            let mut s = guides_only();
            let (a, b) = (guide(&mut s, "vertical", 6.0), guide(&mut s, "horizontal", 9.0));
            let id = sized_box(&mut s, (3.0, 5.0), (3.0, 2.0));
            run(&mut s, "shape.move", json!({"ids": [id], "dx": 1.47, "dy": 2.96, "snap": true}));
            assert_eq!(rows_from(&s, id).len(), 2, "held at the crossing");
            let before = s.document().unwrap().clone();
            let (gone, left) = if upright_goes { (a, b) } else { (b, a) };
            let what = format!("{command}, the upright one goes: {upright_goes}");
            run(&mut s, command, json!({"ids": [gone]}));
            let pin = |s: &Session| (value(s, id, "PinX"), value(s, id, "PinY"));
            assert!(near(pin(&s).0, 4.5) && near(pin(&s).1, 8.0), "{what}: it stays: {:?}", pin(&s));
            // The glued cell and its row, the middle cell of the other axis, and the pins that follow the two.
            let (x, y, glued) = if upright_goes {
                (("AlignCenter", 4.5), ("AlignTop", 9.0), ("AlignTop".to_owned(), 6, left, "Angle".to_owned(), 4))
            } else {
                (("AlignRight", 6.0), ("AlignMiddle", 8.0), ("AlignRight".to_owned(), 3, left, "Angle".to_owned(), 4))
            };
            assert_eq!(rows_from(&s, id), vec![glued], "{what}");
            assert_eq!(local(&s, id, x.0), (Some(single("INTERSECTX", left, ("4.5", "8"))), Some(x.1), None), "{what}");
            assert_eq!(local(&s, id, y.0), (Some(single("INTERSECTY", left, ("4.5", "8"))), Some(y.1), None), "{what}");
            assert_markers(&s, id, &[x.0, y.0]);
            let pins = if upright_goes {
                ["LocPinX+AlignCenter-Width/2", "LocPinY+AlignTop-Height"]
            } else {
                ["LocPinX+AlignRight-Width", "LocPinY+AlignMiddle-Height/2"]
            };
            assert_eq!([formula(&s, id, "PinX").as_deref(), formula(&s, id, "PinY").as_deref()], pins.map(Some), "{what}");
            run(&mut s, "guide.move", json!({"id": left, "at": 7.0}));
            let follows = if upright_goes { (4.5, 6.0) } else { (5.5, 8.0) };
            assert!(near(pin(&s).0, follows.0) && near(pin(&s).1, follows.1), "{what}: it follows the guide that is left: {:?}", pin(&s));
            assert_eq!(check_session(&s), Ok(()), "{what}");
            run(&mut s, "edit.undo", json!({}));
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(s.document().unwrap(), &before, "{what}: one Undo brings both holds back");
        }
    }
}
