//! The tails of the four ribbons are the group's fill made darker by the tint -25 (S-R9), on a white group, on a coloured one and under a theme.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::run;

const RIBBONS: [&str; 4] = ["decorative.ribbon", "decorative.down-ribbon", "decorative.curved-up-ribbon", "decorative.curved-down-ribbon"];

/// What the cell `name` of the tails of the ribbon `id`, its member, holds, as the last recalculation left it.
fn held(s: &Session, id: u32, name: &str) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap().child(0);
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name));
    let value = found.and_then(|found| found.value.cell).and_then(|cell| cell.value.clone());
    value.unwrap_or_else(|| panic!("{id}: no value in {name}")).text().to_ascii_uppercase()
}

/// How transparent the tails of the ribbon `id` are, from 0 to 1. The root style of a new drawing holds no such cell, and a cell found nowhere is 0.
fn transparency(s: &Session, id: u32) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap().child(0);
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct("FillForegndTrans"));
    found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref().and_then(diacraft_doc::Value::number)).unwrap_or(0.0)
}

/// The red, green and blue of the colour that `formula` gives on the ribbon `id`.
fn worked(s: &Session, id: u32, formula: &str) -> [i32; 3] {
    let doc = s.document().unwrap();
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let done = diacraft_calc::evaluate_text_with(doc, &at, None, formula, &diacraft_calc::EvalOptions::default(), &diacraft_calc::Budget::default());
    let diacraft_calc::EvalResult::Value(diacraft_calc::Value::Color(colour)) = done.result else { panic!("{formula}: {:?}", done.result) };
    [colour.r, colour.g, colour.b].map(i32::from)
}

/// The colour of the front of the ribbon `id`, which is the group's fill: the root style gives it as an index of the colour table, and a theme as its own colour.
fn front_of(s: &Session, id: u32) -> [i32; 3] {
    worked(s, id, "RGB(RED(FillForegnd),GREEN(FillForegnd),BLUE(FillForegnd))")
}

/// The red, green and blue of a colour written `#RRGGBB`.
fn channels(colour: &str) -> [i32; 3] {
    let hex = colour.strip_prefix('#').unwrap_or_else(|| panic!("{colour} is no colour"));
    [0, 2, 4].map(|at| i32::from_str_radix(&hex[at..at + 2], 16).unwrap())
}

fn assert_near(what: &str, colour: &str, want: [i32; 3]) {
    let held = channels(colour);
    assert!(held.iter().zip(want).all(|(held, want)| (held - want).abs() <= 1), "{what}: {colour}, not {want:?}");
}

/// The tails of each ribbon read 228 on a white group and 185 on a group of the red 238, 0, 0: the group's fill darker by the tint -25, not by the shade 15. The fill pattern and the transparency stay the
/// ones every part has.
#[test]
fn the_tails_of_each_ribbon_are_darker_than_its_front_by_the_tint_and_follow_the_groups_fill() {
    for ribbon in RIBBONS {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({"units": "metric"}));
        let id = u32::try_from(run(&mut s, "shape.drop", json!({"master": ribbon, "page": 1, "x": 4.0, "y": 5.0}))["id"].as_u64().unwrap()).unwrap();
        assert_eq!(front_of(&s, id), [255, 255, 255], "{ribbon}: the front on drop");
        assert_near(&format!("{ribbon}: the tails on a white group"), &held(&s, id, "FillForegnd"), [228, 228, 228]);
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "FillForegnd", "formula": "RGB(238,0,0)"}));
        assert_near(&format!("{ribbon}: the tails on a red group"), &held(&s, id, "FillForegnd"), [185, 0, 0]);
        assert_eq!(held(&s, id, "FillPattern"), "1", "{ribbon}: the tails' fill pattern");
        assert!(transparency(&s, id).abs() < 1e-9, "{ribbon}: the tails are opaque");
    }
}

/// Under a theme the tails follow the group's fill by the same tint: a theme gives the group, which draws the ribbon's front, its colour at once, and a Quick Style another one.
#[test]
fn the_tails_of_each_ribbon_follow_the_groups_fill_under_a_theme() {
    for ribbon in RIBBONS {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({"units": "metric"}));
        let id = u32::try_from(run(&mut s, "shape.drop", json!({"master": ribbon, "page": 1, "x": 4.0, "y": 5.0}))["id"].as_u64().unwrap()).unwrap();
        let plain = held(&s, id, "FillForegnd");
        let mut fronts = vec![front_of(&s, id)];
        assert_eq!(fronts, [[255, 255, 255]], "{ribbon}: the front on drop");
        for (command, params) in [("theme.apply", json!({"theme": "tidepool"})), ("shape.quick_style", json!({"ids": [id], "row": 2, "column": 3}))] {
            run(&mut s, command, params);
            let front = front_of(&s, id);
            assert!(!fronts.contains(&front), "{ribbon}: the front did not take the colour of {command}");
            fronts.push(front);
            let tails = held(&s, id, "FillForegnd");
            assert_ne!(tails, plain, "{ribbon}: the tails did not follow {command}");
            // The tint of the theme's colour, worked out on the group from the colour as numbers.
            let want = worked(&s, id, &format!("TINT(RGB({},{},{}),-25)", front[0], front[1], front[2]));
            assert_near(&format!("{ribbon}: the tails under {command}"), &tails, want);
        }
    }
}
