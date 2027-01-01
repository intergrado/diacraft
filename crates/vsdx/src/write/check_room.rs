//! The room of the check of the file made ([`WriteOptions::check_room`]), less what the writer finds it holds beside what its caller counted.

use diacraft_doc::Document;
use diacraft_sheetxml::model::grown;

use super::plan::NO_ROOM_TO_CHECK;
use super::{R, WriteOptions};

/// `options` for a save of `doc` that writes `made`, the writer's own copy of it: the copy is held until the check is done, so what it holds beside `doc` is taken from the room of the check.
///
/// # Errors
/// The copy holds more than there is room for.
pub(super) fn beside_the_copy(options: &WriteOptions, doc: &Document, made: &Document) -> R<WriteOptions> {
    let Some(room) = options.check_room.filter(|_| !std::ptr::eq(doc, made)) else { return Ok(options.clone()) };
    let copy = grown(doc, made, u64::MAX).bytes;
    Ok(WriteOptions { check_room: Some(room.checked_sub(copy).ok_or(NO_ROOM_TO_CHECK)?), ..options.clone() })
}

/// The most bytes of model that the check may hold beside the drawing and the file made, which takes `file` bytes.
///
/// # Errors
/// The file takes more than the caller counted by more than there is room for.
pub(super) fn beside_the_file(options: &WriteOptions, file: usize) -> R<u64> {
    let Some(room) = options.check_room else { return Ok(u64::MAX) };
    room.checked_sub((file as u64).saturating_sub(options.counted_file)).ok_or(NO_ROOM_TO_CHECK)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/write/check_room/tests.rs"]
mod tests;
