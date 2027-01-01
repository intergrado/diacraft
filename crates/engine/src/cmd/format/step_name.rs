//! The name of a step that formats: **one table for `document.next_format`, `shape.format` and `text.format`**, by the keys of the call.
//! A step is named after the control its keys belong to; a call that holds the keys of several controls has no such name, and each command names it in its own words.

use serde_json::Value;

use crate::undo_label;

/// The keys that say where a call formats, where its masters are or the units its lengths show in, and not what.
const PLACES: [&str; 7] = ["ids", "page", "label", "start", "end", "pattern_stencil", "unit"];

/// The name of the control a key belongs to, with its value where the control is one of several that share the key.
fn name_of_key(key: &str, value: &Value) -> Option<&'static str> {
    let word = value.as_str().map(str::trim).unwrap_or_default().to_ascii_lowercase();
    Some(match key {
        "font" => "Font",
        "size" => "Font Size",
        "bold" => "Bold",
        "italic" => "Italic",
        "underline" => "Underline",
        "double_underline" => crate::step!("Double Underline"),
        "strike" => "Strikethrough",
        "double_strike" => crate::step!("Double Strikethrough"),
        "color" => "Font Color",
        "case" => match word.as_str() {
            "normal" => "Normal",
            "all_caps" => "All Caps",
            "initial_caps" => "Capitalize Each Word",
            "small_caps" => "Small Caps",
            _ => "Change Case",
        },
        "align" => match word.as_str() {
            "left" => "Align Left",
            "center" => "Align Center",
            "right" => "Align Right",
            "justify" => "Justify",
            _ => crate::step!("Distributed"),
        },
        "valign" => match word.as_str() {
            "top" => "Align Top",
            "bottom" => "Align Bottom",
            _ => "Align Middle",
        },
        "bullet" => "Bullets",
        "indent" => {
            if word == "decrease" {
                "Decrease Indent"
            } else {
                "Increase Indent"
            }
        }
        "direction" => {
            if word == "rtl" {
                "Right-to-Left"
            } else {
                "Left-to-Right"
            }
        }
        "vertical" => "Vertical Text",
        "fill" => crate::step!("Fill Color"),
        "line" => crate::step!("Line Color"),
        "weight" => crate::step!("Line Weight"),
        "pattern" | "dash_style" => crate::step!("Line Pattern"),
        "begin_arrow" | "end_arrow" | "begin_marker" | "end_marker" | "begin_arrow_master" | "end_arrow_master" => crate::step!("Line Ends"),
        // What only the Format Shape pane sets on a fill, and on a line.
        "fill_transparency" | "fill_pattern" | "fill_background" | "fill_pattern_master" => undo_label::FILL_EFFECTS,
        "line_transparency" | "line_cap" | "compound" | "rounding" | "line_pattern_master" | "begin_arrow_size" | "end_arrow_size" => {
            undo_label::LINE_STYLE
        }
        _ => return None,
    })
}

/// The name of the controls the keys of `p` belong to: `Some` when they belong to one, `None` when they belong to several, or to a control that gives no name, or `p` holds none. A key given as
/// `null` is one left out.
pub(super) fn of_keys(p: &Value) -> Option<&'static str> {
    let Value::Object(map) = p else { return None };
    let mut found: Option<&'static str> = None;
    for (key, value) in map.iter().filter(|(key, value)| !value.is_null() && !PLACES.contains(&key.as_str())) {
        let name = name_of_key(key, value)?;
        if found.is_some_and(|seen| seen != name) {
            return None;
        }
        found = Some(name);
    }
    found
}
