//! **The label of a connector stays centred on its place while its words change** (`docs/commands/connectors.md`). A route puts the turning
//! centre of the label at the middle of its block, and a block that is as wide as its words is another one with the next words, when no route is made.

use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::native_common::pinned;

/// A connector between two rectangles, its label's block as `width` and `centre` say, routed again by a move of the second. → its `ID`.
fn routed_again(s: &mut Session, width: &str, centre: &str) -> u64 {
    let shape =
        |s: &mut Session, x: f64, y: f64| run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": y }))["id"].as_u64().unwrap();
    let (from, to) = (shape(s, 2.0, 2.0), shape(s, 6.0, 7.0));
    let line = run(s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } }))["id"].as_u64().unwrap();
    run(s, "shape.set_text", json!({ "id": line, "text": "a" }));
    for (cell, formula) in [("TxtWidth", width), ("TxtLocPinX", centre)] {
        run(s, "sheet.set_cell", json!({ "id": line, "cell": cell, "formula": formula }));
    }
    run(s, "shape.move", json!({ "ids": [to], "dx": 1.0, "dy": 0.5 }));
    line
}

/// The formula of `TxtLocPinX` of the shape `id`, and the numbers of it and of `TxtWidth`.
fn block(s: &Session, id: u64) -> (Option<String>, f64, f64) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
    let cell = |name: &str| shape.sheet.cell(name).unwrap();
    let number = |name: &str| cell(name).value.as_ref().unwrap().text().parse().unwrap();
    (cell("TxtLocPinX").formula.text().map(str::to_owned), number("TxtLocPinX"), number("TxtWidth"))
}

#[test]
fn a_label_as_wide_as_its_words_stays_centred_when_they_change_after_a_route() {
    let mut s = pinned();
    let line = routed_again(&mut s, "TEXTWIDTH(TheText)", "3 in");
    for words in ["a", "quite a lot of words", "few"] {
        run(&mut s, "shape.set_text", json!({ "id": line, "text": words }));
        let (formula, centre, width) = block(&s, line);
        assert!((centre - width / 2.0).abs() < 1e-9, "{words:?}: the centre {centre} of a block {width} wide");
        assert_eq!(formula.as_deref(), Some("TxtWidth*0.5"), "{words:?}");
    }
}

#[test]
fn a_label_of_a_fixed_width_is_centred_by_a_route() {
    let mut s = pinned();
    let line = routed_again(&mut s, "2", "3 in");
    let (_, centre, width) = block(&s, line);
    assert_eq!((centre, width), (1.0, 2.0));
}

#[test]
fn the_label_of_a_line_that_is_straight_again_holds_the_formulas_of_its_pin_again() {
    let mut s = pinned();
    let shape = |s: &mut Session, x: f64| run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": 2.0 }))["id"].as_u64().unwrap();
    let (from, to) = (shape(&mut s, 2.0), shape(&mut s, 6.0));
    let line = run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } }))["id"].as_u64().unwrap();
    let pin = |s: &Session| {
        let page = s.document().unwrap().pages.get(0).unwrap();
        let shape = page.shapes.iter().find(|shape| u64::from(shape.id) == line).unwrap();
        ["TxtPinX", "TxtPinY"].map(|name| {
            let cell = shape.sheet.cell(name).unwrap();
            (cell.formula.text().map(str::to_owned), cell.value.as_ref().unwrap().text().parse::<f64>().unwrap())
        })
    };
    let straight = pin(&s);
    assert_eq!(straight.clone().map(|(formula, _)| formula), ["Width*0.5", "Height*0.5"].map(|formula| Some(formula.to_owned())), "straight");
    // With a corner near its begin the line has its middle on its long leg.
    run(&mut s, "shape.move", json!({ "ids": [to], "dx": 0.0, "dy": 0.25 }));
    assert_eq!(pin(&s).map(|(formula, _)| formula), [None, None], "beside the middle of the frame");
    run(&mut s, "shape.move", json!({ "ids": [to], "dx": 0.0, "dy": -0.25 }));
    for ((formula, value), (was, at)) in pin(&s).into_iter().zip(straight) {
        assert_eq!(formula, was, "straight again");
        assert!((value - at).abs() < 1e-8, "{value} is not {at}");
    }
}
