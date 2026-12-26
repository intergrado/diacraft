//! The sample a data graphic's tile shows: a scratch rectangle that holds the fields its items read, and for an item on an expression the text the expression gives on the first shape of
//! the page, else the word Text.

use diacraft_i18n::tl;
use serde_json::{Value, json};

use super::{Probe, SAMPLE_NUMBER, image_of, scratch};

/// The longest text worked out from an expression that a tile shows.
const MOST_SAMPLE_CHARS: usize = 200;

/// The data graphic `graphic` as a tile draws it: the field of each item on an expression is the literal of what `work` answers for it, the word Text for a text item and the sample number for
/// another where it answers nothing. → that, and the texts of those samples.
pub(super) fn with_worked_samples(graphic: &Value, mut work: impl FnMut(&str) -> Option<String>) -> (Value, Vec<String>) {
    let mut drawn = graphic.clone();
    let mut samples = Vec::new();
    for item in drawn["items"].as_array_mut().into_iter().flatten() {
        let Some(field) = item["field"].as_str().filter(|field| !field.starts_with('{')) else { continue };
        let text = item["type"] == "text";
        let worked = work(field).unwrap_or_else(|| (if text { tl!("Text") } else { SAMPLE_NUMBER }).to_owned());
        let worked: String = worked.chars().take(MOST_SAMPLE_CHARS).collect();
        let number = !text && diacraft_calc::parse_decimal(&worked).is_some();
        item["field"] = json!(if number { worked.clone() } else { format!("\"{}\"", worked.replace('"', "\"\"")) });
        samples.push(worked);
    }
    (drawn, samples)
}

/// What `sheet.evaluate` answered, as the text a sample shows: `None` for a formula that does not parse or ends in an error.
pub(super) fn worked_text(answer: &Value) -> Option<String> {
    if !answer["error"].is_null() || !answer["parse_error"].is_null() {
        return None;
    }
    let plain = answer["unit"].as_str().is_none_or(str::is_empty);
    match answer["value"].as_f64().filter(|_| plain) {
        Some(number) => Some(number.to_string()),
        None => answer["shown"].as_str().filter(|shown| !shown.is_empty()).map(str::to_owned),
    }
}

/// The fields a data graphic reads: the labels in braces of its items, and whether each is read as a number.
fn fields_read(graphic: &Value) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for item in graphic["items"].as_array().into_iter().flatten() {
        let Some(label) = item["field"].as_str().and_then(|f| f.strip_prefix('{')).and_then(|f| f.strip_suffix('}')) else { continue };
        let number = item["type"] != "text";
        match out.iter_mut().find(|(known, _)| known == label) {
            Some(found) => found.1 |= number,
            None => out.push((label.to_owned(), number)),
        }
    }
    out
}

/// What a data graphic of the drawing draws: the picture, found by giving a scratch rectangle that holds its fields the data graphic.
pub(super) fn probe_graphic(graphic: &Value, pixels: u32) -> Probe {
    let Some(name) = graphic["name"].as_str() else { return Probe::Nothing };
    let Some((mut session, page, id)) = scratch(&fields_read(graphic), false) else { return Probe::Nothing };
    if session.execute("data_graphic.define", graphic).is_err() {
        return Probe::Nothing;
    }
    match session.execute("data_graphic.apply", &json!({"graphic": name, "ids": [id], "page": page})) {
        Ok(_) => {}
        Err(diacraft_engine::EngineError::NotLoaded { stencil, .. }) => return Probe::NotLoaded(stencil),
        Err(diacraft_engine::EngineError::StencilUnavailable { .. }) => return Probe::NoPicture,
        Err(_) => return Probe::Nothing,
    }
    image_of(&mut session, page, pixels).map_or(Probe::NoPicture, Probe::Image)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/graphic/samples/tests.rs"]
mod tests;
