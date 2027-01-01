//! A recovery copy as the browser's database keeps it: the drawing in one store, and in another what the list needs, so that a list reads no drawing.

use diacraft_ui_egui::Kept;

use super::ids::is_id;
use super::limits::MOST_BYTES;
use crate::browser_store::{Field, Form, Kind, Record, Step};

/// The store of the drawings: `{info, bytes}` by id, `bytes` the native file of the drawing.
const DRAWINGS: &str = "recovery";

/// The store of what the list needs: `{info, length, written}` by id.
pub(super) const DETAILS: &str = "recovery_info";

/// What a read asks of a record of [`DRAWINGS`].
const DRAWING_FORM: Form = &[("bytes", Kind::Bytes)];

/// What a list asks of a record of [`DETAILS`].
pub(super) const DETAILS_FORM: Form = &[("info", Kind::Text), ("length", Kind::Number), ("written", Kind::Number)];

/// A recovery copy that is in the database, without its drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredCopy {
    pub id: String,
    /// The text of the window's beside the drawing.
    pub info: String,
    /// How many bytes the drawing has.
    pub length: u64,
    /// When the copy was written, in milliseconds since 1970; in a browser that has no locks, when its page last said that it holds it.
    pub written: f64,
    /// A living page holds it, this one or another.
    pub held: bool,
    /// It is not to be offered again.
    pub gone: bool,
}

impl StoredCopy {
    /// The copy that `record` of [`DETAILS`] stands for; `None` for a key that is no copy's.
    pub(super) fn of_record(id: String, record: Record) -> Option<StoredCopy> {
        let [(_, Field::Text(info)), (_, Field::Number(length)), (_, Field::Number(written))] = <[_; 3]>::try_from(record).ok()? else {
            return None;
        };
        is_id(&id).then(|| StoredCopy { id, info, length: bytes_of(length), written, held: false, gone: false })
    }

    /// The copy as the window's list takes it.
    pub(super) fn into_kept(self) -> Kept {
        Kept { id: self.id, info: Some(self.info), bytes_long: self.length }
    }

    /// Puts the details of the copy in the database, whose drawing stays as it is.
    pub(super) fn put_details(&self) -> Step {
        let number = |value: u64| Field::Number(u32::try_from(value).map_or(f64::from(u32::MAX), f64::from));
        let record = vec![("info", Field::Text(self.info.clone())), ("length", number(self.length)), ("written", Field::Number(self.written))];
        Step::Put { store: DETAILS, key: self.id.clone(), record }
    }

    /// Puts the copy with the drawing `bytes` in the database, over the one of its id: two steps for one change.
    pub(super) fn put(&self, bytes: Vec<u8>) -> [Step; 2] {
        let drawing = vec![("info", Field::Text(self.info.clone())), ("bytes", Field::Bytes(bytes))];
        [Step::Put { store: DRAWINGS, key: self.id.clone(), record: drawing }, self.put_details()]
    }
}

/// Takes the copy `id` out of both stores.
pub(super) fn delete(id: &str) -> [Step; 2] {
    [DRAWINGS, DETAILS].map(|store| Step::Delete { store, key: id.to_owned() })
}

/// Where the drawing of a copy is, and the form its record is asked for in.
pub(super) fn drawing_place() -> (&'static str, Form) {
    (DRAWINGS, DRAWING_FORM)
}

/// The number of bytes a record says. One that is no length counts as the largest there is, so that it never makes a copy seem smaller than it may be.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number from 0 to 64 MiB")]
fn bytes_of(length: f64) -> u64 {
    // Exact: 64 MiB is far below 2^53.
    let most = u32::try_from(MOST_BYTES).map_or(f64::from(u32::MAX), f64::from);
    if (0.0..=most).contains(&length) { length.floor() as u64 } else { MOST_BYTES }
}
