//! Where the words of another program's connector stand (the label of a connector): a save that writes the connector again leaves them where they were, also when a
//! save before it took a shape out that stood before it, so that the file numbers the connector otherwise than the drawing on the screen does.

use super::*;
use crate::support::odg_build::{Drawing, open_drawing};

/// The cells that say where the words of a connector stand.
const PLACE: [&str; 8] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle", "TxtWidth", "TxtHeight", "LeftMargin"];

/// The connector with words, whose style moves them to the left, after a connector that is glued to it when `glued`.
fn drawing(glued: bool) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto =
        r#"<style:style style:name="wire" style:family="graphic"><style:graphic-properties fo:padding-left="-0.8cm"/></style:style>"#.to_owned();
    let end = if glued { r#" draw:end-shape="id2""# } else { "" };
    drawing.page(&format!(
        r#"<draw:connector svg:x1="7cm" svg:y1="4cm" svg:x2="5cm" svg:y2="5cm"{end}/><draw:connector draw:style-name="wire" draw:id="id2" xml:id="id2" svg:x1="5cm" svg:y1="5cm" svg:x2="4.97cm" svg:y2="5.7cm"><text:p>noon</text:p></draw:connector>"#
    ))
}

/// Where the words of the one shape that has words stand in `s`: each cell as its formula, and its value in millionths of its unit.
fn place(s: &Session) -> Vec<(&'static str, Option<String>, Option<f64>)> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let mut with_words = page.shapes.iter().filter(|shape| shape.text.is_some());
    let shape = with_words.next().unwrap();
    assert!(with_words.next().is_none());
    let held = |name: &'static str| {
        let cell = shape.sheet.cell(name);
        let value = cell.and_then(|cell| cell.value.as_ref()?.number()).map(|value| (value * 1e6).round());
        (name, cell.and_then(|cell| cell.formula.text()).map(str::to_owned), value)
    };
    PLACE.into_iter().map(held).collect()
}

/// [`place`] in the file `bytes`, opened in a session of its own.
fn place_in(bytes: &[u8]) -> Vec<(&'static str, Option<String>, Option<f64>)> {
    place(&open_bytes_in(&Dir::new(), "b.odg", bytes))
}

#[test]
fn the_words_of_a_connector_stand_where_they_stood_once_a_shape_before_it_is_back() {
    for glued in [true, false] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(glued));
        let first = place(&s);
        assert!(first.iter().any(|(_, formula, _)| formula.as_deref().is_some_and(|f| f.contains("TEXTWIDTH"))), "{first:?}");
        run(&mut s, "shape.delete", json!({ "ids": [1] }));
        saved(&mut s, &dir, "the first save");
        assert_eq!(place_in(&dir.read("a.odg")), first, "glued {glued}, the first save");
        for turn in ["edit.undo", "edit.redo", "edit.undo"] {
            run(&mut s, turn, json!({}));
            let file = saved(&mut s, &dir, turn);
            assert_eq!(place_in(&file), first, "glued {glued}, {turn}: {}", part_of(&file, "content.xml"));
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        }
    }
}

/// Each edit of the connector after a save that took a shape away before it, without an undo: the edit is written, and the words stand where they stood.
#[test]
fn the_words_of_a_connector_stand_where_they_stood_when_it_is_edited_after_a_shape_before_it_went() {
    for (what, command, params) in [
        ("a move", "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.25 })),
        ("a line colour", "shape.format", json!({ "ids": [2], "line": "#ff0000" })),
    ] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(false));
        run(&mut s, "shape.delete", json!({ "ids": [1] }));
        saved(&mut s, &dir, what);
        run(&mut s, command, params);
        let held = place(&s);
        let file = saved(&mut s, &dir, what);
        assert_eq!(place_in(&file), held, "{what}: {}", part_of(&file, "content.xml"));
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}
