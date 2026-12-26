//! What a person is told of a save: what the file does not hold, and why nothing was saved.

use diacraft_engine::odgfile::drop_note_words;
use diacraft_engine::{EngineError, shown};
use diacraft_i18n::{filled, reason, tl, tn};
use serde_json::Value;

use super::WORDS_SHOWN;
use crate::commands::refusal::refusal_reason;
use crate::window::sentence::sentence;

/// The words of a save's note for the banner, in the display language: the drop note of an `.odg` piece by piece, any other as one text.
pub(super) fn banner_of(note: &Value) -> Option<String> {
    let said = |text: &str| reason(text).into_owned();
    drop_note_words(note, &said).or_else(|| note.get("words").and_then(Value::as_str).map(said))
}

/// What a save says of what it did not write: the first note in its words and the number of the rest, all of them in the log. It starts with a space when it says anything.
pub(super) fn save_notes(done: &Value, name: &str) -> String {
    let notes = done.get("warning_count").and_then(Value::as_u64).unwrap_or(0);
    if notes > 0 {
        log::warn!("saving {name} gave {notes} notes");
    }
    let first = done.get("warnings").and_then(Value::as_array).and_then(|w| w.first()).and_then(Value::as_str);
    match (notes, first) {
        (0, _) => String::new(),
        (1, Some(first)) => format!(" {}", sentence(&reason(first))),
        (n, Some(first)) => {
            let more = tn!(n.saturating_sub(1), "({n} more note about the file is in the log.)", "({n} more notes about the file are in the log.)");
            format!(" {} {more}", sentence(&reason(first)))
        }
        (n, None) => format!(" {}", tn!(n, "({n} note about the file is in the log.)", "({n} notes about the file are in the log.)")),
    }
}

/// What a person is told when a save did not work: the engine's own words (they hold no path and no class), as a sentence.
pub(crate) fn save_failure_text(name: &str, error: &EngineError) -> String {
    save_failure_of("drawing", &shown(name, 200), error)
}

/// `save_failure_text` for the save of a `what`, "drawing" or "stencil".
pub(super) fn save_failure_of(what: &str, name: &str, error: &EngineError) -> String {
    match &error.clone().without_past_steps() {
        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => {
            let why = sentence(&shown(&reason(msg), WORDS_SHOWN));
            filled(unchanged(what), &[("name", name), ("why", &why)])
        }
        EngineError::Internal { .. } => filled(a_bug(what), &[("name", name)]),
        other => {
            let why = shown(&refusal_reason(other), WORDS_SHOWN);
            filled(tl!("{name} was not saved: {why}."), &[("name", name), ("why", &why)])
        }
    }
}

/// The sentence of a save of a `what` that was refused for a reason of the file: nothing was changed.
fn unchanged(what: &str) -> &'static str {
    match what {
        // i18n: {name}: a file's or a stencil's name. {why}: why it was not saved, a sentence.
        "stencil" => tl!("{name} was not saved. {why} The stencil is as it was, and the file on the disk was not changed."),
        "master" => tl!("{name} was not saved. {why} The master is as it was, and the file on the disk was not changed."),
        _ => tl!("{name} was not saved. {why} The drawing is as it was, and the file on the disk was not changed."),
    }
}

/// The sentence of a save of a `what` that met a fault of the program.
fn a_bug(what: &str) -> &'static str {
    match what {
        "stencil" => {
            tl!("DiaCraft met an internal problem while saving {name}, so it was not saved. The stencil is as it was. Please report this bug.")
        }
        "master" => {
            tl!("DiaCraft met an internal problem while saving {name}, so it was not saved. The master is as it was. Please report this bug.")
        }
        _ => tl!("DiaCraft met an internal problem while saving {name}, so it was not saved. The drawing is as it was. Please report this bug."),
    }
}
