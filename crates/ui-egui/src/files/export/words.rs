//! What the window says of an export: that it was written and what it could not keep, or why it was not.

use std::path::Path;

use diacraft_engine::{EngineError, shown};
use diacraft_i18n::{filled, reason, tl, tn};
use serde_json::Value;

use crate::window::sentence::sentence;

/// What a person is told when the file they chose is the drawing's own.
pub(crate) fn own_file_text(name: &str) -> String {
    let words = tl!("{name} was not exported: that is the drawing's own file, which an export never writes. Choose another name.");
    filled(words, &[("name", name)])
}

/// What a person is told when the name they chose ends in something an export is not written as.
pub(crate) fn other_extension_text(name: &str, extension: &str) -> String {
    let words = tl!(
        "{name} was not exported: Export writes a PNG, JPG, GIF, TIFF, BMP, SVG, EMF, WMF or PDF picture of a page, a .html web page or a .pptx presentation of the drawing, a .drawio copy or a .bpmn process model of it, an .excalidraw scene of a page or a .mmd Mermaid flowchart of one, and \".{extension}\" is none of them. Name the file with .png, .jpg, .gif, .tif, .bmp, .svg, .svgz, .emf, .emz, .wmf, .wmz, .pdf, .html, .pptx, .drawio, .bpmn, .excalidraw or .mmd."
    );
    filled(words, &[("name", name), ("extension", extension)])
}

/// The name of the file at `path`, as a sentence says it.
pub(super) fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| tl!("the file").to_owned(), |name| shown(&name.to_string_lossy(), 64))
}

/// "Exported plan.png.", the first sentence of what is said of a picture that was written.
pub(super) fn exported_head(name: &str) -> String {
    filled(tl!("Exported {name}."), &[("name", name)])
}

/// "Exported plan.png.", which the browser puts its word on the download after, and, when the page has things DiaCraft left out or drew approximately, how many kinds. For a presentation, also which of its slides are hidden and how many custom
/// properties it has no place for.
pub(crate) fn exported_text(name: &str, done: &Value) -> String {
    let mut words = exported_head(name);
    if let Some(sentence) = skipped_text(done, done.get("slides").is_some()) {
        words.push(' ');
        words.push_str(&sentence);
    }
    for sentence in [hidden_slides_text(done), properties_left_out_text(done)].into_iter().flatten() {
        words.push(' ');
        words.push_str(&sentence);
    }
    words
}

/// The sentence that says how many kinds of thing on the page, or on the pages (`many`), were drawn by a stand-in or left out. `None` when none was.
pub(crate) fn skipped_text(done: &Value, many: bool) -> Option<String> {
    let kinds = skipped_kinds(done);
    let n = u64::try_from(kinds).unwrap_or(u64::MAX);
    Some(match (kinds, many) {
        (0, _) => return None,
        (1, true) => tl!("One kind of thing on the pages was left out or drawn approximately.").to_owned(),
        (1, false) => tl!("One kind of thing on the page was left out or drawn approximately.").to_owned(),
        (_, true) => tn!(
            n,
            "{n} kind of thing on the pages was left out or drawn approximately.",
            "{n} kinds of things on the pages were left out or drawn approximately."
        ),
        (_, false) => tn!(
            n,
            "{n} kind of thing on the page was left out or drawn approximately.",
            "{n} kinds of things on the page were left out or drawn approximately."
        ),
    })
}

/// Which pages of a presentation are marked hidden, with at most two names. `None` when none is.
fn hidden_slides_text(done: &Value) -> Option<String> {
    let hidden = done.get("hidden")?.as_array()?;
    let name = |at: usize| hidden.get(at).and_then(|page| page.get("name")).and_then(Value::as_str).map(|name| shown(name, 64)).unwrap_or_default();
    let count = u64::try_from(hidden.len()).unwrap_or(u64::MAX);
    let names = match hidden.len() {
        0 => return None,
        1 => return Some(filled(tl!("One page is marked hidden, so its slide is hidden: {name}."), &[("name", &name(0))])),
        2 => {
            let two = tl!(
                // i18n: The names of two pages.
                "{first} and {second}"
            );
            filled(two, &[("first", &name(0)), ("second", &name(1))])
        }
        _ => {
            let more = tn!(
                count.saturating_sub(2),
                // i18n: {first} and {second} are names of pages; {n} is how many more pages there are.
                "{first}, {second} and {n} more",
                "{first}, {second} and {n} more"
            );
            filled(&more, &[("first", &name(0)), ("second", &name(1))])
        }
    };
    let words = tn!(
        count,
        "{n} page is marked hidden, so its slide is hidden: {names}.",
        "{n} pages are marked hidden, so their slides are hidden: {names}."
    );
    Some(filled(&words, &[("names", &names)]))
}

/// How many custom properties a presentation left out. `None` when it left out none. The answer names at most 20.
fn properties_left_out_text(done: &Value) -> Option<String> {
    let left_out = done.get("properties_left_out")?.as_array()?.len();
    let n = u64::try_from(left_out).unwrap_or(u64::MAX);
    Some(match left_out {
        0 => return None,
        1 => tl!("One custom property was left out.").to_owned(),
        2..20 => tn!(n, "{n} custom property was left out.", "{n} custom properties were left out."),
        _ => tl!("20 or more custom properties were left out.").to_owned(),
    })
}

fn skipped_kinds(done: &Value) -> usize {
    done.get("skipped")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter(|s| s.get("kind").and_then(Value::as_str).is_some_and(|k| k != "Guide")).count())
}

/// What a person is told when an export did not work: the engine's own words (they hold no path and no class), as a sentence.
pub(crate) fn export_failure_text(name: &str, error: &EngineError) -> String {
    match &error.clone().without_past_steps() {
        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => {
            let words = tl!("{name} was not exported. {why} The drawing is as it was.");
            filled(words, &[("name", name), ("why", &sentence(&shown(&reason(msg), 300)))])
        }
        EngineError::Internal { .. } => {
            let words = tl!(
                "DiaCraft met an internal problem while exporting {name}, so it was not written. The drawing is as it was. Please report this bug."
            );
            filled(words, &[("name", name)])
        }
        other => not_exported(name, &shown(&crate::commands::refusal::refusal_reason(other), 300)),
    }
}

/// That the file `name` was not exported, with the reason `why` as it is or in the display language.
pub(super) fn not_exported(name: &str, why: &str) -> String {
    filled(tl!("{name} was not exported: {why}."), &[("name", name), ("why", &reason(why))])
}
