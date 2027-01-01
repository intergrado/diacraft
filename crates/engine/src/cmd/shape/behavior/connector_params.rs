//! The words of the Connector tab in `shape.set_behavior`: `route_style`, `direction`, `appearance`, `reroute`, `jump_add` and `jump_style`.

use serde_json::{Value, json};

use crate::cmd::optional_text;
use crate::draw::Reroute;
use crate::draw::connector_tab::{APPEARANCE_WORDS, Change, JUMP_ADD_WORDS, JUMP_STYLE_WORDS, Values};
use crate::error::{Result, bad, shown};

/// The words the style list takes.
const STYLE_WORDS: [&str; 11] = [
    "page_default",
    "right_angle",
    "straight",
    "org_chart",
    "flowchart",
    "tree",
    "network",
    "centre_to_centre",
    "simple",
    "simple_horizontal_vertical",
    "simple_vertical_horizontal",
];

/// The words a direction takes.
const DIRECTION_WORDS: [&str; 4] = ["top_to_bottom", "bottom_to_top", "left_to_right", "right_to_left"];

/// The place in `words` of the word `key` holds, or the words of what it takes.
fn place(p: &Value, key: &str, cmd: &str, words: &[&str]) -> Result<Option<u8>> {
    let Some(word) = optional_text(p, key, cmd)? else { return Ok(None) };
    words
        .iter()
        .position(|w| *w == word)
        .and_then(|at| u8::try_from(at).ok())
        .map(Some)
        .ok_or_else(|| bad(cmd, format!("`{key}` must be one of {}, not `{}`", words.join(", "), shown(word))))
}

/// What a call asks of the Connector tab's lists.
pub(super) fn connector_change(p: &Value, cmd: &str) -> Result<Change> {
    let style = place(p, "route_style", cmd, &STYLE_WORDS)?;
    let direction = place(p, "direction", cmd, &DIRECTION_WORDS)?;
    let reroute = match optional_text(p, "reroute", cmd)? {
        None => None,
        Some(word) => Some(
            Reroute::from_word(word)
                .ok_or_else(|| bad(cmd, format!("`reroute` must be freely, as_needed, never or on_crossover, not `{}`", shown(word))))?,
        ),
    };
    let word_at = |words: &[&'static str], at: u8| words.get(usize::from(at)).map(|w| (*w).to_owned());
    Ok(Change {
        route_style: style.and_then(|at| word_at(&STYLE_WORDS, at)),
        direction: direction.and_then(|at| word_at(&DIRECTION_WORDS, at)),
        appearance: place(p, "appearance", cmd, &APPEARANCE_WORDS)?,
        reroute,
        jump_add: place(p, "jump_add", cmd, &JUMP_ADD_WORDS)?,
        jump_style: place(p, "jump_style", cmd, &JUMP_STYLE_WORDS)?,
    })
}

/// The lists of a connector's tab, `null` for a shape that is no connector.
pub(super) fn connector_json(values: Option<&Values>) -> Value {
    values.map_or(Value::Null, |v| {
        json!({
            "route_style": v.route_style,
            "direction": v.direction,
            "appearance": v.appearance,
            "reroute": v.reroute,
            "jump_add": v.jump_add,
            "jump_style": v.jump_style,
        })
    })
}
