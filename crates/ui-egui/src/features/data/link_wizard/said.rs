//! The sentences Link Data says: the status bar after a run, and the question before a link takes another's place.

use serde_json::Value;

use diacraft_i18n::{tl, tn};

/// What the status bar says after a run: how many shapes were linked, and how many matched a row and kept the one they had, or were passed over on a locked layer.
pub(super) fn linked_words(answer: &Value, set: &str) -> String {
    let listed = |key: &str| answer.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    let (linked, kept) = (listed("linked"), listed("kept"));
    let locked = answer.get("locked").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
    let counted = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let mut said = if linked == 0 && kept == 0 {
        tl!("No shape matched a row of {set}.").replace("{set}", set)
    } else {
        tn!(counted(linked), "Linked {n} shape to rows of {set}.", "Linked {n} shapes to rows of {set}.").replace("{set}", set)
    };
    if kept > 0 {
        let sentence = tn!(counted(kept), "{n} shape kept the link it had.", "{n} shapes kept the links they had.");
        said = format!("{said} {sentence}");
    }
    if locked > 0 {
        let sentence = tn!(counted(locked), "{n} shape on a locked layer was passed over.", "{n} shapes on locked layers were passed over.");
        said = format!("{said} {sentence}");
    }
    said
}

/// The words of the question, a heading and the line under it: the data set's name, how many shapes are to be linked and how many of them hold another row of the set. Ours
/// provisionally: what the reference shows there is not read, so a reading changes this function.
pub(super) fn question_words(set: &str, shapes: usize, taken: usize) -> (String, &'static str) {
    match (shapes, taken) {
        (1, _) => (tl!("This shape is already linked to a row of {set}.").replace("{set}", set), tl!("Replace the link?")),
        (_, 1) => (tl!("One of these shapes is already linked to a row of {set}.").replace("{set}", set), tl!("Replace the link?")),
        (_, n) => {
            let n = u64::try_from(n).unwrap_or(u64::MAX);
            let asked =
                tn!(n, "{n} of these shapes is already linked to a row of {set}.", "{n} of these shapes are already linked to rows of {set}.");
            (asked.replace("{set}", set), tl!("Replace the links?"))
        }
    }
}
