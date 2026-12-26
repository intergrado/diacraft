//! A data object or a data store of the file from its shape: its name and its state from the text, what it stands for with other shapes, and whether it is an input
//! or an output of its process.

use diacraft_bpmn::write::model::{Data, DataKind, Key, Text};

use super::super::pools::common;
use super::super::shape_words::{ShapeWords, cut};
use crate::bpmnfile::user_rows;
use crate::bpmnfile::written::Class;
use crate::draw::Reader;

/// The data store of the shape whose words are `words`. `note` takes each class of what the file changes, with its case.
pub(super) fn store(reader: &Reader<'_>, words: &ShapeWords<'_, '_>, key: Key, note: &mut dyn FnMut(Class, String)) -> Data {
    let mut text = |text: &str| cut(text, || note(Class::TextCut, words.case()));
    let mut common = common(key, text(&words.name()));
    common.categories = words.categories(|| note(Class::TextCut, words.case()));
    Data { common, kind: DataKind::Store { shared: user_rows::object_id(reader, words.sheet()).map(Text::from) } }
}

/// The data object of the shape whose words are `words`. `is_in_process` says whether it stands in a process itself, where alone BPMN has inputs and outputs.
pub(super) fn object(reader: &Reader<'_>, words: &ShapeWords<'_, '_>, key: Key, is_in_process: bool, note: &mut dyn FnMut(Class, String)) -> Data {
    let shown = words.name();
    let (name, state) = parted(&shown);
    let state = state.map_or_else(|| words.row("BpmnState"), str::to_owned);
    let mut text = |text: &str| cut(text, || note(Class::TextCut, words.case()));
    let (mut common, state) = (common(key, text(name)), text(&state));
    let is_collection = words.is_true("BpmnCollection");

    let role = words.row("BpmnDataRole");
    let is = |word: &str| role.eq_ignore_ascii_case(word);
    match (is("Input"), is("Output")) {
        (true, _) if is_in_process => return Data { common, kind: DataKind::Input { is_collection, state } },
        (_, true) if is_in_process => return Data { common, kind: DataKind::Output { is_collection, state } },
        (true, _) => note(Class::KindChanged, format!("{}: data input, saved as a data object", words.case())),
        (_, true) => note(Class::KindChanged, format!("{}: data output, saved as a data object", words.case())),
        (false, false) => {}
    }
    common.categories = words.categories(|| note(Class::TextCut, words.case()));
    let shared = user_rows::object_id(reader, words.sheet()).map(Text::from);
    Data { common, kind: DataKind::Object { is_collection, state, shared } }
}

/// The name and the state that the text of a data object says. The state is what a last line of its own has in square brackets, and `None` when there is no such line.
fn parted(text: &str) -> (&str, Option<&str>) {
    let (before, last) = text.rsplit_once('\n').unwrap_or(("", text));
    match last.trim().strip_prefix('[').and_then(|last| last.strip_suffix(']')) {
        Some(state) => (before.trim(), Some(state.trim())),
        None => (text, None),
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/beside/data/tests.rs"]
mod tests;
