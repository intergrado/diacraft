//! The tab stops of a text in an `.odg` that DiaCraft writes: each paragraph's style holds the stops that the paragraph uses, counted from its indent as
//! ODF counts them, and the drawing opened again has the stops it had.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, content_of, open_bytes_in, read_back, without_ours};

const FOUR: &str = concat!(
    r#"<style:tab-stops><style:tab-stop style:position="25.4mm"/><style:tab-stop style:position="50.8mm" style:type="center"/>"#,
    r#"<style:tab-stop style:position="76.2mm" style:type="right"/><style:tab-stop style:position="101.6mm" style:type="char" style:char="."/></style:tab-stops>"#
);

fn stops() -> Value {
    json!([
        { "position": 1.0, "alignment": "left" },
        { "position": 2.0, "alignment": "center" },
        { "position": 3.0, "alignment": "right" },
        { "position": 4.0, "alignment": "decimal" }
    ])
}

/// A new metric drawing with a box of the words `a<tab>b<tab>c<tab>d<tab>e`, formatted by `format`, and the box's number.
fn boxed(format: Value) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    let made = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [7.0, 4.0]] }));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "a\tb\tc\td\te" }));
    let mut format = format;
    format["ids"] = json!([id]);
    run(&mut s, "text.format", format);
    (s, id)
}

/// What the Text dialog shows of the shape `id`: its own entry of the reply.
fn settings(s: &mut Session, id: u32) -> Value {
    run(s, "text.settings", json!({ "ids": [id] }))["shapes"][0].clone()
}

/// Saves `s` as `a.odg`, opens the file in a new session and gives its bytes, and what the Text dialog shows of the box in both, which must be alike.
#[track_caller]
fn saved_and_opened(dir: &Dir, s: &mut Session, id: u32) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let bytes = dir.read("a.odg");
    let had = settings(s, id);
    let mut again = open_bytes_in(dir, "again.odg", &bytes);
    let got = settings(&mut again, id);
    for key in ["tabs", "default_tab", "ind_left"] {
        assert!(!had[key].is_null(), "{key} is shown: {had}");
        assert_eq!(got[key], had[key], "{key}: {}", content_of(&bytes));
    }
    let (_, report) = read_back(&bytes);
    assert_eq!(report.kept("paragraph_tabs"), 0, "our own stops are the drawing's, and none is left out of it");
    bytes
}

#[test]
fn odg_tab_stops_of_a_new_shape_stand_in_its_paragraph_style_and_come_back() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "tabs": stops() }));
    let content = content_of(&saved_and_opened(&dir, &mut s, id));
    assert!(content.contains(FOUR), "{content}");
}

#[test]
fn odg_tab_stops_of_an_indented_paragraph_are_counted_from_its_indent() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "tabs": [{ "position": 2.0 }], "ind_left": 1.0 }));
    let content = content_of(&saved_and_opened(&dir, &mut s, id));
    assert!(content.contains(r#"<style:tab-stops><style:tab-stop style:position="25.4mm"/></style:tab-stops>"#), "{content}");
    assert!(content.contains(r#"fo:margin-left="25.4mm""#), "{content}");
}

#[test]
fn odg_tab_stops_default_distance_of_a_shape_stands_in_its_paragraph_style() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "default_tab": 1.0 }));
    let content = content_of(&saved_and_opened(&dir, &mut s, id));
    assert!(content.contains(r#"style:tab-stop-distance="25.4mm""#), "{content}");
}

#[test]
fn odg_tab_stops_changed_in_a_saved_drawing_are_written_again_and_taken_out_with_the_last() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "tabs": stops() }));
    saved_and_opened(&dir, &mut s, id);
    let mut again = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    run(&mut again, "text.format", json!({ "ids": [id], "tabs": [{ "position": 1.5, "alignment": "right" }] }));
    let content = content_of(&saved_and_opened(&dir, &mut again, id));
    assert!(content.contains(r#"<style:tab-stops><style:tab-stop style:position="38.1mm" style:type="right"/></style:tab-stops>"#), "{content}");
    assert!(!content.contains(FOUR), "no style holds the stops that no text has: {content}");
    let mut bare = open_bytes_in(&dir, "c.odg", &dir.read("a.odg"));
    run(&mut bare, "text.format", json!({ "ids": [id], "tabs": [] }));
    let content = content_of(&saved_and_opened(&dir, &mut bare, id));
    assert!(!content.contains("style:tab-stop "), "{content}");
}

#[test]
fn odg_tab_stops_default_distance_changed_in_a_saved_drawing_is_written_again() {
    // The paragraph has a style of its own in the file before the change: by its alignment, by its stops, and by a distance saved before.
    for before in [json!({ "align": "left" }), json!({ "tabs": stops() }), json!({ "default_tab": 1.0 })] {
        let dir = Dir::new();
        let (mut s, id) = boxed(before);
        saved_and_opened(&dir, &mut s, id);
        run(&mut s, "text.format", json!({ "ids": [id], "default_tab": 2.0 }));
        let content = content_of(&saved_and_opened(&dir, &mut s, id));
        assert!(content.contains(r#"style:tab-stop-distance="50.8mm""#), "{content}");
        assert!(!content.contains(r#"style:tab-stop-distance="25.4mm""#), "{content}");
    }
}

#[test]
fn odg_tab_stops_of_a_master_stand_in_the_shapes_dropped_from_it() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "tabs": stops() }));
    let master = run(&mut s, "master.from_shapes", json!({ "page": 1, "shapes": [id] }))["id"].as_u64().unwrap();
    run(&mut s, "shape.delete", json!({ "ids": [id] }));
    let dropped = run(&mut s, "shape.drop", json!({ "master": master, "stencil": "document", "page": 1, "x": 5.0, "y": 5.0 }));
    let dropped = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let content = content_of(&saved_and_opened(&dir, &mut s, dropped));
    assert!(content.contains(FOUR), "{content}");
}

#[test]
fn odg_tab_stops_a_drawing_without_our_data_reads_the_places_that_were_drawn() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "tabs": [{ "position": 2.0 }], "ind_left": 1.0 }));
    let bytes = saved_and_opened(&dir, &mut s, id);
    let mut bare = open_bytes_in(&dir, "bare.odg", &without_ours(&bytes));
    let drawn = bare.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    let got = settings(&mut bare, drawn);
    assert_eq!(got["tabs"], json!([{ "position": 2.0, "alignment": "left" }]), "{}", content_of(&bytes));
}

#[test]
fn odg_tab_stops_a_stop_left_of_the_indent_is_written_with_a_negative_place() {
    let dir = Dir::new();
    let (mut s, id) = boxed(json!({ "tabs": [{ "position": 0.5 }], "ind_left": 1.0, "ind_first": -1.0 }));
    let content = content_of(&saved_and_opened(&dir, &mut s, id));
    assert!(content.contains(r#"<style:tab-stop style:position="-12.7mm"/>"#), "{content}");
}
