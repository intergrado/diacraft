//! An undo group in progress (a batch is one): its edits are not recorded one by one; the group records one step at the end.

use std::sync::Arc;

use diacraft_doc::Document;

use super::held::Held;
use crate::draw::Grown;

/// An undo group in progress.
pub(super) struct Group {
    /// Whether any edit has been made since the group began.
    pub(super) edited: bool,
    /// Whether an edit of the group records its step whatever it leaves ([`Session::edit_always`](super::Session::edit_always)): the group then records its step too, even when the drawing is as it began.
    pub(super) keep: bool,
    /// Whether a command of the group asked for its step though it changed nothing ([`Session::edit_or_empty_step`](super::Session::edit_or_empty_step)). It is no edit: a group of such commands records
    /// the step, and a group whose edits net nothing records none.
    pub(super) empty: bool,
    /// The document the group began from: the step the group records, held by the group, and never let go of by an edit of it.
    pub(super) start: Arc<Document>,
    /// What the session held when the group began: put back with the document when the group is taken back.
    pub(super) held: Held,
    /// What Auto Size did to the pages in the edits of the group.
    pub(super) grown: Grown,
}

impl Group {
    /// A group that begins from `start`, when the session held `held`.
    pub(super) fn new(start: Arc<Document>, held: Held) -> Group {
        Group { edited: false, keep: false, empty: false, start, held, grown: Grown::default() }
    }
}
