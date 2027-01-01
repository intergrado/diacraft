//! The Format Painter carries the pattern masters of a shape: a fill pattern, a line pattern and both line ends, of the drawing or built in, and a plain source takes the patterns of its
//! target away. The painter is run as a person runs it, and what is checked is the drawing it changed.

use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, run_command};
use crate::window::mini_toolbar::mini_toolbar::two_rectangles;

const WIDE: [f32; 2] = [1280.0, 900.0];

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn run(w: &mut Window, command: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    w.rest();
    answer
}

fn look(w: &mut Window, id: u32) -> Value {
    let page = page_id(w);
    run(w, "shape.formatting", json!({"ids": [id], "page": page}))["shapes"][0].clone()
}

fn cell(w: &mut Window, id: u32, name: &str) -> Value {
    let page = page_id(w);
    run(w, "sheet.cell", json!({"id": id, "page": page, "cell": name}))
}

fn pattern(w: &mut Window, kind: &str, name: &str) -> u32 {
    let made = run(w, "pattern.new", json!({"kind": kind, "name": name}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn format(w: &mut Window, id: u32, mut params: Value) {
    if let Some(map) = params.as_object_mut() {
        map.insert("ids".to_owned(), json!([id]));
        map.insert("page".to_owned(), json!(page_id(w)));
    }
    run(w, "shape.format", params);
}

fn paint(w: &mut Window, source: u32, target: u32) {
    w.state_mut().select(&[source]);
    w.rest();
    let before = w.state().session().history().map_or(0, |h| h.undo_len());
    run_command(w, "format.painter", json!({"on": true}));
    run_command(w, "format.painter", json!({"to": [target]}));
    w.rest();
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), before + 1, "a paint is one undo step");
}

/// A fill pattern of the drawing on the source replaces the target's own pattern with the same master of the drawing.
#[test]
fn a_fill_pattern_of_the_drawing_is_painted_as_its_master() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    let dots = pattern(&mut w, "fill", "Dots");
    let other = pattern(&mut w, "fill", "Other");
    format(&mut w, source, json!({"fill_pattern_master": dots, "pattern_stencil": "document"}));
    format(&mut w, target, json!({"fill_pattern_master": other, "pattern_stencil": "document"}));
    let masters = w.state().session().document().unwrap().masters.len();
    paint(&mut w, source, target);
    let seen = look(&mut w, target);
    assert_eq!(seen["fill_pattern"], json!(254), "{seen}");
    assert_eq!(seen["fill_pattern_master"], json!("Dots"), "the target takes the source's master: {seen}");
    assert_eq!(cell(&mut w, target, "FillPattern")["formula"], json!("USE(\"Dots\")"));
    assert_eq!(w.state().session().document().unwrap().masters.len(), masters, "no second master came");
}

/// A built-in fill pattern the source wears is a master of the drawing after it, and the target names the same master.
#[test]
fn a_built_in_fill_pattern_is_painted_as_its_master() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    let other = pattern(&mut w, "fill", "Other");
    format(&mut w, source, json!({"fill_pattern_master": "fill-patterns-unscaled.diagonal-lines"}));
    format(&mut w, target, json!({"fill_pattern_master": other, "pattern_stencil": "document"}));
    assert_eq!(look(&mut w, source)["fill_pattern_master"], json!("Diagonal lines"), "the built-in master came into the drawing");
    let masters = w.state().session().document().unwrap().masters.len();
    paint(&mut w, source, target);
    let seen = look(&mut w, target);
    assert_eq!(seen["fill_pattern"], json!(254), "{seen}");
    assert_eq!(seen["fill_pattern_master"], json!("Diagonal lines"), "the target follows the built-in pattern by its master: {seen}");
    assert_eq!(cell(&mut w, target, "FillPattern")["formula"], json!("USE(\"Diagonal lines\")"));
    assert_eq!(w.state().session().document().unwrap().masters.len(), masters, "no second master came");
}

/// A line pattern of the drawing on the source replaces the target's own line pattern with the same master.
#[test]
fn a_line_pattern_is_painted_as_its_master() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    let beads = pattern(&mut w, "line", "Beads");
    let other = pattern(&mut w, "line", "Other");
    format(&mut w, source, json!({"line_pattern_master": beads, "pattern_stencil": "document"}));
    format(&mut w, target, json!({"line_pattern_master": other, "pattern_stencil": "document"}));
    paint(&mut w, source, target);
    let seen = look(&mut w, target);
    assert_eq!(seen["pattern"], json!(254), "{seen}");
    assert_eq!(seen["line_pattern_master"], json!("Beads"), "the target takes the line pattern's master: {seen}");
    assert_eq!(cell(&mut w, target, "LinePattern")["formula"], json!("USE(\"Beads\")"));
}

/// The begin and end line ends of the drawing on the source replace the target's own line ends with their masters.
#[test]
fn line_ends_are_painted_as_their_masters() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    let knob = pattern(&mut w, "line_end", "Knob");
    let hook = pattern(&mut w, "line_end", "Hook");
    let other = pattern(&mut w, "line_end", "Other");
    format(&mut w, source, json!({"begin_arrow_master": knob, "end_arrow_master": hook, "pattern_stencil": "document"}));
    format(&mut w, target, json!({"begin_arrow_master": other, "end_arrow_master": other, "pattern_stencil": "document"}));
    paint(&mut w, source, target);
    let seen = look(&mut w, target);
    assert_eq!(seen["begin_arrow"], json!(254), "{seen}");
    assert_eq!(seen["end_arrow"], json!(254), "{seen}");
    assert_eq!(seen["begin_arrow_master"], json!("Knob"), "the target takes the begin line end's master: {seen}");
    assert_eq!(seen["end_arrow_master"], json!("Hook"), "the target takes the end line end's master: {seen}");
    assert_eq!(cell(&mut w, target, "BeginArrow")["formula"], json!("USE(\"Knob\")"));
    assert_eq!(cell(&mut w, target, "EndArrow")["formula"], json!("USE(\"Hook\")"));
}

/// A plain source takes the fill pattern, the line pattern and both line ends of its target away.
#[test]
fn a_plain_source_takes_the_patterns_of_the_target_away() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    let dots = pattern(&mut w, "fill", "Dots");
    let beads = pattern(&mut w, "line", "Beads");
    let knob = pattern(&mut w, "line_end", "Knob");
    format(
        &mut w,
        target,
        json!({
            "fill_pattern_master": dots, "line_pattern_master": beads,
            "begin_arrow_master": knob, "end_arrow_master": knob, "pattern_stencil": "document"
        }),
    );
    paint(&mut w, source, target);
    let seen = look(&mut w, target);
    for key in ["fill_pattern_master", "line_pattern_master", "begin_arrow_master", "end_arrow_master"] {
        assert!(seen.get(key).is_none_or(Value::is_null), "a plain source takes {key} away: {seen}");
    }
    assert_ne!(seen["fill_pattern"], json!(254), "{seen}");
    assert_ne!(seen["pattern"], json!(254), "{seen}");
    assert!(seen["begin_arrow"].as_u64().is_some_and(|n| n <= 45), "{seen:?}");
    assert!(seen["end_arrow"].as_u64().is_some_and(|n| n <= 45), "{seen:?}");
    for (name, master) in [("FillPattern", "Dots"), ("LinePattern", "Beads"), ("BeginArrow", "Knob"), ("EndArrow", "Knob")] {
        assert_ne!(cell(&mut w, target, name)["formula"], json!(format!("USE(\"{master}\")")), "{name}");
    }
}

/// One Undo takes the painted pattern masters back and gives the target the look it had.
#[test]
fn one_undo_brings_back_the_patterns_the_painter_replaced() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    let dots = pattern(&mut w, "fill", "Dots");
    let beads = pattern(&mut w, "line", "Beads");
    let knob = pattern(&mut w, "line_end", "Knob");
    let other = pattern(&mut w, "fill", "Other");
    format(
        &mut w,
        source,
        json!({
            "fill_pattern_master": dots, "line_pattern_master": beads,
            "begin_arrow_master": knob, "end_arrow_master": knob, "pattern_stencil": "document"
        }),
    );
    format(&mut w, target, json!({"fill_pattern_master": other, "pattern_stencil": "document"}));
    let before = look(&mut w, target);
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    paint(&mut w, source, target);
    let painted = look(&mut w, target);
    assert_eq!(painted["fill_pattern_master"], json!("Dots"));
    assert_eq!(painted["line_pattern_master"], json!("Beads"));
    assert_eq!(painted["begin_arrow_master"], json!("Knob"));
    assert_eq!(painted["end_arrow_master"], json!("Knob"));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(look(&mut w, target), before, "one Undo gives back the look the target had");
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "and takes the paint back");
}

/// A width of 0 pt is a width, and is painted as any other.
#[test]
fn a_line_of_0_pt_is_painted_as_0_pt() {
    let mut w = edit_window(WIDE);
    let (source, target) = two_rectangles(&mut w);
    format(&mut w, source, json!({"weight": 0}));
    format(&mut w, target, json!({"weight": 3}));
    paint(&mut w, source, target);
    let seen = look(&mut w, target);
    assert_eq!(seen["weight"].as_f64(), Some(0.0), "{seen}");
}
