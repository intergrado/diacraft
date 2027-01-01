//! A gradient of a turned or flipped shape saved as `.odg`: another program turns none with its shape, so the file's definition is turned for it, or laid out in the upright
//! box round the shape where the gradient does not turn with its shape, and DiaCraft opens the file with the cells it saved.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_drawing, part_of};

/// The places of the stops of a gradient that spans its shape from end to end.
const WHOLE: (u32, u32) = (0, 1000);

fn first_page(s: &Session) -> u64 {
    u64::from(s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id)
}

/// A rectangle 1 in wide and 2 in high at the left `x`, with a gradient from white at the top to blue at the bottom that turns with it when `turns`.
fn rectangle(s: &mut Session, page: u64, x: f64, turns: bool) -> u64 {
    let id = run(s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[x, 3.0], [x + 1.0, 5.0]] }))["id"].as_u64().unwrap();
    let stops = json!([{ "position": 0, "color": "#FFFFFF" }, { "position": 1, "color": "#1F3F7F" }]);
    run(s, "shape.gradient", json!({ "ids": [id], "page": page, "angle": 90, "rotate_with_shape": turns, "stops": stops }));
    id
}

fn turn(s: &mut Session, page: u64, id: u64, angle: f64) {
    run(s, "shape.rotate", json!({ "ids": [id], "angle": angle, "page": page }));
}

/// The content and the styles of the saved file.
fn markup(dir: &Dir, name: &str) -> String {
    let bytes = dir.read(name);
    format!("{}{}", part_of(&bytes, "content.xml"), part_of(&bytes, "styles.xml"))
}

/// Whether the file names our definition of a linear gradient with `draw:angle` `tenths` of a degree, white at the place `white` and blue at `blue` (in thousandths).
fn names(markup: &str, tenths: u32, (white, blue): (u32, u32)) -> bool {
    markup.contains(&format!(r#"draw:fill-gradient-name="DiaCraft_20_gradient_20_0_20_{tenths}_20_ffffffp{white}_20_1f3f7fp{blue}""#))
}

/// The gradients of `ids` as `shape.formatting` says them.
fn gradients(s: &mut Session, page: u64, ids: &[u64]) -> Vec<Value> {
    ids.iter().map(|id| run(s, "shape.formatting", json!({ "ids": [id], "page": page }))["shapes"][0]["gradient"].clone()).collect()
}

fn reopened(path: &str) -> (Session, u64) {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let page = first_page(&s);
    (s, page)
}

#[test]
fn a_turned_and_a_flipped_shape_have_their_gradient_turned_in_the_file() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = first_page(&s);
    let quarter = rectangle(&mut s, page, 1.0, true);
    turn(&mut s, page, quarter, 90.0);
    let tilted = rectangle(&mut s, page, 3.0, true);
    turn(&mut s, page, tilted, 30.0);
    let back = rectangle(&mut s, page, 5.0, true);
    turn(&mut s, page, back, -135.0);
    let flipped = rectangle(&mut s, page, 7.0, true);
    run(&mut s, "shape.flip", json!({ "ids": [flipped], "axis": "vertical", "page": page }));
    let still = rectangle(&mut s, page, 9.0, false);
    turn(&mut s, page, still, -135.0);
    let ids = [quarter, tilted, back, flipped, still];
    let before = gradients(&mut s, page, &ids);
    let path = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let text = markup(&dir, "a.odg");
    // Between the quarter turns the box round the shape is longer than the shape, so the stops move toward the middle.
    for (tenths, places) in [(900, WHOLE), (300, (151, 849)), (2250, (167, 833)), (1800, WHOLE), (0, WHOLE)] {
        assert!(names(&text, tenths, places), "no definition at {tenths}: {text}");
    }
    let (mut again, page) = reopened(&path);
    assert_eq!(gradients(&mut again, page, &ids), before, "the cells of the opened file");
}

#[test]
fn a_shape_turned_after_it_was_opened_has_its_gradient_written_turned() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = first_page(&s);
    let id = rectangle(&mut s, page, 2.0, true);
    let path = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert!(names(&markup(&dir, "a.odg"), 0, WHOLE), "upright");
    let (mut opened, page) = reopened(&path);
    turn(&mut opened, page, id, 90.0);
    let before = gradients(&mut opened, page, &[id]);
    run(&mut opened, "file.save", json!({}));
    let text = markup(&dir, "a.odg");
    assert!(names(&text, 900, WHOLE), "{text}");
    let (mut again, page) = reopened(&path);
    assert_eq!(gradients(&mut again, page, &[id]), before);
}

#[test]
fn a_turned_group_turns_the_gradients_of_its_members() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = first_page(&s);
    let ids = [rectangle(&mut s, page, 1.0, true), rectangle(&mut s, page, 3.0, true)];
    let group = run(&mut s, "shape.group", json!({ "ids": ids, "page": page }))["id"].as_u64().unwrap();
    turn(&mut s, page, group, 90.0);
    let path = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let text = markup(&dir, "a.odg");
    assert!(names(&text, 900, WHOLE), "{text}");
    let (mut opened, page) = reopened(&path);
    turn(&mut opened, page, group, 180.0);
    run(&mut opened, "file.save", json!({}));
    let text = markup(&dir, "a.odg");
    assert!(names(&text, 1800, WHOLE), "turned by a half: {text}");
}

/// A copy, a turned copy and an instance of a master made of a shape whose gradient stands in a common style of another program's file: none turns its gradient with it, in the
/// window and in the file read again.
#[test]
fn what_is_made_of_a_shape_keeps_its_style_s_gradient_upright() {
    let common = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:angle="30deg"/><style:style style:name="P" style:family="graphic"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="G"/></style:style>"##;
    let mut drawing = Drawing::new().common(common);
    drawing.auto.push_str(r#"<style:style style:name="t" style:family="graphic" style:parent-style-name="P"/>"#);
    let drawing = drawing.page(r#"<draw:rect draw:style-name="t" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="3cm"/>"#);
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let page = first_page(&s);
    let ids = |s: &mut Session| -> Vec<u64> {
        let found = run(s, "select.by_type", json!({ "types": ["shape"], "page": page }));
        found["ids"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap()).collect()
    };
    let first = ids(&mut s)[0];
    run(&mut s, "master.from_shapes", json!({ "page": page, "shapes": [first], "name": "Made" }));
    run(&mut s, "shape.drop", json!({ "master": "Made", "stencil": "document", "page": page, "x": 5.0, "y": 3.0 }));
    run(&mut s, "edit.copy", json!({ "ids": [first] }));
    run(&mut s, "edit.paste", json!({ "x": 5.0, "y": 7.0, "page": page }));
    turn(&mut s, page, first, 30.0);
    run(&mut s, "edit.copy", json!({ "ids": [first] }));
    run(&mut s, "edit.paste", json!({ "x": 2.0, "y": 5.0, "page": page }));
    let all = ids(&mut s);
    assert_eq!(all.len(), 4, "the shape and what is made of it");
    let before = gradients(&mut s, page, &all);
    assert!(before.iter().all(|gradient| gradient["rotate_with_shape"] == false), "{before:?}");
    run(&mut s, "file.save", json!({}));
    let (mut again, page) = reopened(&dir.path("a.odg"));
    assert_eq!(gradients(&mut again, page, &all), before, "the file read again");
}
