//! The names of the steps that format shapes and text, as a program reads them.

use serde_json::{Value, json};

use diacraft_engine::Session;

use crate::{blank_session, run};

/// A new drawing with a rectangle that shows words and a drawn line, neither formatted.
fn drawing() -> (Session, u64, u64) {
    let mut s = blank_session();
    let shape = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}))["id"].as_u64().unwrap();
    run(&mut s, "shape.set_text", json!({"id": shape, "text": "Hello world"}));
    let line = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]}))["id"].as_u64().unwrap();
    (s, shape, line)
}

/// Runs `command` on the shape `id` with `keys` added and answers the name of the step it made.
#[track_caller]
fn formats(s: &mut Session, command: &str, id: u64, keys: &Value) -> String {
    let mut params = keys.clone();
    params.as_object_mut().unwrap().insert("ids".to_owned(), json!([id]));
    let steps = s.history().map_or(0, |history| history.undo_len());
    run(s, command, params);
    assert!(s.history().map_or(0, |history| history.undo_len()) > steps, "{command} {keys} made no step");
    s.history().and_then(|history| history.next_undo_label()).unwrap_or_default().to_owned()
}

#[test]
fn a_shape_format_of_one_control_takes_its_name() {
    let cases = [
        (json!({"fill": "#ff0000"}), "Fill Color"),
        (json!({"line": "#ff0000"}), "Line Color"),
        (json!({"weight": 3}), "Line Weight"),
        (json!({"pattern": 2}), "Line Pattern"),
        (json!({"dash_style": "reed-pulse"}), "Line Pattern"),
        (json!({"end_arrow": 4}), "Line Ends"),
        (json!({"begin_arrow": 4, "end_arrow": 4}), "Line Ends"),
        (json!({"begin_arrow": 4, "begin_arrow_size": 4}), "Format shapes"),
        (json!({"begin_arrow_size": 4}), "Line Style"),
        (json!({"fill_transparency": 30}), "Fill Effects"),
        (json!({"fill_pattern": 2}), "Fill Effects"),
        (json!({"line_transparency": 30}), "Line Style"),
        (json!({"line_cap": "square"}), "Line Style"),
        (json!({"compound": "double"}), "Line Style"),
        (json!({"rounding": 0.1}), "Line Style"),
    ];
    for (keys, name) in cases {
        let (mut s, shape, line) = drawing();
        // An arrow shows on a line only, and a rectangle takes every other key.
        let id = if keys.to_string().contains("arrow") { line } else { shape };
        assert_eq!(formats(&mut s, "shape.format", id, &keys), name, "{keys}");
    }
}

#[test]
fn a_call_of_several_controls_stays_format_and_a_label_goes_before_all() {
    let (mut s, shape, _) = drawing();
    assert_eq!(formats(&mut s, "shape.format", shape, &json!({"fill": "#ff0000", "weight": 3})), "Format shapes");
    assert_eq!(formats(&mut s, "shape.format", shape, &json!({"fill": "#00ff00", "label": "Fill Effects"})), "Fill Effects");
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"bold": true, "italic": true})), "Format text");
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"bold": false, "ind_left": 0.5})), "Format text", "a key of no control beside one");
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"italic": false, "label": "Set Text"})), "Set Text");
}

#[test]
fn a_text_format_of_one_control_takes_its_name() {
    let cases = [
        (json!({"bold": true}), "Bold"),
        (json!({"italic": true}), "Italic"),
        (json!({"underline": true}), "Underline"),
        (json!({"strike": true}), "Strikethrough"),
        (json!({"double_underline": true}), "Double Underline"),
        (json!({"double_strike": true}), "Double Strikethrough"),
        (json!({"font": "Liberation Sans"}), "Font"),
        (json!({"size": 18}), "Font Size"),
        (json!({"color": "#ff0000"}), "Font Color"),
        (json!({"align": "left"}), "Align Left"),
        (json!({"align": "right"}), "Align Right"),
        (json!({"align": "justify"}), "Justify"),
        (json!({"valign": "top"}), "Align Top"),
        (json!({"valign": "bottom"}), "Align Bottom"),
        (json!({"case": "all_caps"}), "All Caps"),
        (json!({"case": "small_caps"}), "Small Caps"),
        (json!({"case": "initial_caps"}), "Capitalize Each Word"),
        (json!({"bullet": 1}), "Bullets"),
        (json!({"indent": "increase"}), "Increase Indent"),
        (json!({"direction": "rtl"}), "Right-to-Left"),
        (json!({"vertical": true}), "Vertical Text"),
    ];
    for (keys, name) in cases {
        let (mut s, shape, _) = drawing();
        assert_eq!(formats(&mut s, "text.format", shape, &keys), name, "{keys}");
    }
}

#[test]
fn the_keys_that_go_back_name_their_controls_too() {
    let (mut s, shape, _) = drawing();
    formats(&mut s, "text.format", shape, &json!({"align": "left"}));
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"align": "center"})), "Align Center");
    formats(&mut s, "text.format", shape, &json!({"valign": "top"}));
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"valign": "middle"})), "Align Middle");
    formats(&mut s, "text.format", shape, &json!({"case": "all_caps"}));
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"case": "normal"})), "Normal");
    formats(&mut s, "text.format", shape, &json!({"indent": "increase"}));
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"indent": "decrease"})), "Decrease Indent");
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"bold": true})), "Bold");
    assert_eq!(formats(&mut s, "text.format", shape, &json!({"bold": false})), "Bold", "off is the same control");
}

#[test]
fn the_next_shapes_format_takes_the_same_names() {
    let cases = [
        (json!({"align": "left"}), "Align Left"),
        (json!({"align": "right"}), "Align Right"),
        (json!({"pattern": 2}), "Line Pattern"),
        (json!({"end_arrow": 4}), "Line Ends"),
        (json!({"line_cap": "square"}), "Line Style"),
        (json!({"line_transparency": 30}), "Line Style"),
        (json!({"fill_transparency": 30}), "Fill Effects"),
        (json!({"rounding": 0.1}), "Line Style"),
        (json!({"case": "all_caps"}), "All Caps"),
        (json!({"fill": "#ff0000"}), "Fill Color"),
    ];
    for (keys, name) in cases {
        let mut s = blank_session();
        assert_eq!(run(&mut s, "document.next_format", keys.clone())["label"], name, "{keys}");
    }
    let mut s = blank_session();
    run(&mut s, "document.next_format", json!({"align": "left"}));
    assert_eq!(run(&mut s, "document.next_format", json!({"align": "center"}))["label"], "Align Center");
}

#[test]
fn a_quick_styles_tile_is_apply_quick_styles() {
    let (mut s, shape, _) = drawing();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(formats(&mut s, "shape.quick_style", shape, &json!({"row": 2, "column": 3})), "Apply Quick Styles");
}
