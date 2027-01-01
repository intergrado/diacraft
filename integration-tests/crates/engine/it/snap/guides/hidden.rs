//! Hidden guides (the Guides box of View, Show, cleared): one pulls what is dragged and holds nothing anew, and what it held before it was hidden stays held. Lengths are paper inches.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{blank_session, check_session, run};

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// How many rows hold shape `id` to guide `g`.
fn rows(s: &Session, id: u32, g: u32) -> usize {
    s.document().unwrap().page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id && c.to_sheet == g).count()
}

fn show_guides(s: &mut Session, on: bool) {
    run(s, "window.settings.set", json!({"guides": on}));
}

/// An upright guide at x 4 where nothing else pulls, and a rectangle with its middle at (6, 5). → (session, guide, rectangle).
fn guide_and_rectangle() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let g = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0})));
    let r = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 6.0, "y": 5.0})));
    (s, g, r)
}

#[test]
fn a_hidden_guide_pulls_a_shape_and_does_not_hold_it() {
    let (mut s, g, r) = guide_and_rectangle();
    show_guides(&mut s, false);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.0), "pulled onto the guide by its middle: {answer}");
    assert_eq!((answer["snap"]["holds"].clone(), answer["snap"]["held"].clone(), rows(&s, r, g)), (json!([]), json!([]), 0), "{answer}");
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near(value(&s, r, "PinX"), 4.0), "it stays when the guide moves");
    // Shown again, the same drag holds.
    show_guides(&mut s, true);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": 0.97, "dy": 0.0, "snap": true}));
    assert_eq!((answer["snap"]["held"].clone(), rows(&s, r, g)), (json!([r]), 1), "{answer}");
}

#[test]
fn a_hidden_guide_pulls_a_line_s_end_and_does_not_hold_it() {
    let (mut s, g, _) = guide_and_rectangle();
    show_guides(&mut s, false);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 8], [7, 8]]})));
    let answer = run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"x": 4.03, "y": 7.0}, "snap": true}));
    assert!(near(value(&s, line, "EndX"), 4.0) && rows(&s, line, g) == 0 && answer["end"].is_null(), "{answer}");
}

#[test]
fn what_was_held_before_the_guide_was_hidden_stays_held() {
    let (mut s, g, r) = guide_and_rectangle();
    run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert_eq!(rows(&s, r, g), 1);
    show_guides(&mut s, false);
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near(value(&s, r, "PinX"), 5.0), "it goes with the hidden guide");
    // Moved along the guide and sized about the middle that is on it, it stays held.
    run(&mut s, "shape.move", json!({"ids": [r], "dx": 0.01, "dy": 1.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 5.0) && near(value(&s, r, "PinY"), 6.0), "{} {}", value(&s, r, "PinX"), value(&s, r, "PinY"));
    assert_eq!(rows(&s, r, g), 1);
    run(&mut s, "shape.move", json!({"ids": [r], "dx": 1.0, "dy": 0.0, "snap": true}));
    assert_eq!(rows(&s, r, g), 0, "moved off the guide it is let go");
    assert_eq!(check_session(&s), Ok(()));
}

/// A window has a Guides box of its own, and says with the snap whether its guides show: that goes before the drawing's box, for a shape, for its size and for a line's end.
#[test]
fn a_window_that_says_whether_its_guides_show_goes_before_the_drawing() {
    for shown in [false, true] {
        let (mut s, g, r) = guide_and_rectangle();
        show_guides(&mut s, !shown);
        let snap = json!({"guides_shown": shown});
        let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": snap}));
        assert!(near(value(&s, r, "PinX"), 4.0), "pulled either way: {answer}");
        assert_eq!(rows(&s, r, g), usize::from(shown), "the window's guides show: {shown}: {answer}");
        let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 8], [7, 8]]})));
        run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"x": 4.03, "y": 7.0}, "snap": snap}));
        assert_eq!((near(value(&s, line, "EndX"), 4.0), rows(&s, line, g)), (true, 2 * usize::from(shown)), "a line's end, shown: {shown}");
        let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1, "y": 9}, "to": {"x": 4.03, "y": 9.5}, "snap": snap})));
        assert_eq!(rows(&s, wire, g), 2 * usize::from(shown), "a connector's end, shown: {shown}");
        let other = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 7.0, "y": 2.0})));
        run(&mut s, "shape.resize", json!({"id": other, "x": 4.03, "y": 1.0, "width": 4.0, "height": 2.0, "snap": snap}));
        assert_eq!(rows(&s, other, g), usize::from(shown), "a side that is sized onto it, shown: {shown}");
        assert_eq!(check_session(&s), Ok(()));
    }
    let (mut s, _, r) = guide_and_rectangle();
    let refused = s.execute("shape.move", &json!({"ids": [r], "dx": 1.0, "dy": 0.0, "snap": {"guides_shown": "no"}})).unwrap_err().to_string();
    assert!(refused.contains("`snap.guides_shown` must be true or false"), "{refused}");
}
