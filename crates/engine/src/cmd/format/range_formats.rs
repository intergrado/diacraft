//! The `formats` parameter of `shape.set_text` and `text.box`, ranges of characters and the letter formats each takes, the `box_formats` parameter of `text.box`, formats of all of its text,
//! and the reading of the lists a parameter holds.

use serde_json::{Map, Value};

use super::{LETTER_KEYS, text_format_of};
use crate::cmd::params::optional_bool;
use crate::cmd::{find_command, param_keys, required_u32};
use crate::draw::{MAX_TEXT_EDITS, RangeFormat};
use crate::error::{Result, bad, shown};
use crate::formatting::TextFormat;

/// The keys of `text.format` that say which shapes or characters, or the name of the step: `box_formats` takes none of them.
const NOT_OF_A_BOX: [&str; 5] = ["ids", "page", "start", "end", "label"];

/// The keys of `text.format` that say how a paragraph sits: `paragraph_formats` takes them.
const PARAGRAPH_KEYS: [&str; 15] = [
    "align",
    "direction",
    "ind_left",
    "ind_right",
    "ind_first",
    "space_before",
    "space_after",
    "line_spacing",
    "line_height",
    "bullet",
    "bullet_chars",
    "bullet_size",
    "bullet_points",
    "text_position",
    "tabs",
];

/// The formats `p` gives for `formats`, none when it gives none. Each entry is `start`, `end` and at least one of the letter keys of `text.format` ([`LETTER_KEYS`]). The engine checks the ranges against
/// the text.
pub(in crate::cmd) fn range_formats_of(p: &Value, cmd: &str) -> Result<Vec<RangeFormat>> {
    let Some(list) = range_list_of(p, "formats", cmd)? else { return Ok(Vec::new()) };
    list.iter().map(|entry| range_format_of(entry, cmd)).collect()
}

/// The formats `p` gives for `paragraph_formats`, none when it gives none. Each entry is `start`, `end` and at least one of [`PARAGRAPH_KEYS`], and formats
/// the paragraphs the characters are in.
pub(in crate::cmd) fn paragraph_formats_of(p: &Value, cmd: &str) -> Result<Vec<RangeFormat>> {
    let Some(list) = range_list_of(p, "paragraph_formats", cmd)? else { return Ok(Vec::new()) };
    list.iter().map(|entry| paragraph_format_of(entry, cmd)).collect()
}

fn paragraph_format_of(entry: &Value, cmd: &str) -> Result<RangeFormat> {
    let (map, start, end) = entry_of(entry, "paragraph_formats", cmd)?;
    if let Some(other) = map.keys().find(|key| !matches!(key.as_str(), "start" | "end") && !PARAGRAPH_KEYS.contains(&key.as_str())) {
        return Err(bad(cmd, format!("`paragraph_formats` takes the formats of paragraphs, not `{}`", shown(other))));
    }
    let format = text_format_of(entry, cmd)?;
    if format.is_empty() {
        return Err(bad(cmd, "an entry of `paragraph_formats` names no format"));
    }
    Ok(RangeFormat { start, end, format })
}

/// The formats `p` gives for `box_formats`, none when it gives none: each entry is the keys of `text.format` but those of [`NOT_OF_A_BOX`], with at least one of them.
pub(in crate::cmd) fn box_formats_of(p: &Value, cmd: &str) -> Result<Vec<TextFormat>> {
    let Some(list) = range_list_of(p, "box_formats", cmd)? else { return Ok(Vec::new()) };
    list.iter().map(|entry| box_format_of(entry, cmd)).collect()
}

fn box_format_of(entry: &Value, cmd: &str) -> Result<TextFormat> {
    let Some(map) = entry.as_object() else { return Err(bad(cmd, "each entry of `box_formats` must be an object")) };
    let keys = find_command("text.format").and_then(|spec| param_keys(spec.params).ok()).unwrap_or_default();
    if let Some(other) = map.keys().find(|key| NOT_OF_A_BOX.contains(&key.as_str()) || !keys.contains(&key.as_str())) {
        return Err(bad(cmd, format!("`box_formats` takes the formats of text.format, not `{}`", shown(other))));
    }
    let mut format = text_format_of(entry, cmd)?;
    format.no_proofing = optional_bool(entry, "no_proofing", cmd)?;
    if format.is_empty() {
        return Err(bad(cmd, "an entry of `box_formats` names no format"));
    }
    Ok(format)
}

/// What the keys of `text.format` in `p` ask for, checked as that command checks them, for a caller that keeps a format before a command takes it (the window's editor of a
/// box not yet made).
pub fn parse_text_format(p: &Value) -> Result<TextFormat> {
    text_format_of(p, "text.format")
}

/// The array of ranges `p` gives for `key`, if it gives one: at most [`MAX_TEXT_EDITS`] entries.
pub(in crate::cmd) fn range_list_of<'a>(p: &'a Value, key: &str, cmd: &str) -> Result<Option<&'a [Value]>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(list)) if list.len() <= MAX_TEXT_EDITS => Ok(Some(list)),
        Some(Value::Array(_)) => Err(bad(cmd, format!("`{key}` takes at most {MAX_TEXT_EDITS} ranges"))),
        Some(_) => Err(bad(cmd, format!("`{key}` must be an array"))),
    }
}

/// An entry of the array `key`: its keys, and the range its `start` and `end` name.
pub(in crate::cmd) fn entry_of<'a>(entry: &'a Value, key: &str, cmd: &str) -> Result<(&'a Map<String, Value>, usize, usize)> {
    let Some(map) = entry.as_object() else { return Err(bad(cmd, format!("each entry of `{key}` must be an object"))) };
    let offset =
        |name: &str| -> Result<usize> { usize::try_from(required_u32(entry, name, cmd)?).map_err(|_| bad(cmd, "`start` and `end` are too large")) };
    Ok((map, offset("start")?, offset("end")?))
}

fn range_format_of(entry: &Value, cmd: &str) -> Result<RangeFormat> {
    let (map, start, end) = entry_of(entry, "formats", cmd)?;
    if let Some(other) = map.keys().find(|key| !matches!(key.as_str(), "start" | "end") && !LETTER_KEYS.contains(&key.as_str())) {
        return Err(bad(cmd, format!("`formats` takes the formats of letters, not `{}`", shown(other))));
    }
    let format = text_format_of(entry, cmd)?;
    if format.is_empty() {
        return Err(bad(cmd, format!("an entry of `formats` names no format: give at least one of {}", LETTER_KEYS.join(", "))));
    }
    Ok(RangeFormat { start, end, format })
}
