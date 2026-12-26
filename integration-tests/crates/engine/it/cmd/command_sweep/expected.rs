//! What `{}` is expected to do to a command: the classes of the sweep's table, and the marks a call that changes nothing leaves.

/// The keys of an answer that count (or say) what the call changed: a command that changed nothing answers 0 for each, `false`, or an empty list.
pub(super) const COUNTS_OF_CHANGES: &[&str] = &[
    "moved",
    "resized",
    "styled",
    "formatted",
    "rotated",
    "flipped",
    "changed",
    "changed_pages",
    "written",
    "reset",
    "pinned",
    "sized",
    "renamed",
    "cells_rewritten",
    "shapes_linked",
];

/// What `{}` does to a command in a session that has a document, both undo and redo steps and
/// nothing else special.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WithEmptyParams {
    Succeeds,
    NeedsParams,
    /// Refused as a failure, not as bad parameters: the command works on a file that this session's drawing does not have yet.
    NeedsAFile,
    /// Not enabled: it has nothing to work on yet (a paste with nothing on the clipboard).
    NothingYet,
    /// Refused as a failure: with no shapes named a copy takes the page's, and this session's page has none. So does a run of a process.
    NeedsShapes,
    /// Refused as a failure: it works on a master window, and the session has none open.
    NeedsAWindow,
}

/// Whether `after`, a session's marks (undo steps, redo steps, revision, unsaved), is what a call of `id` that left the document as it was leaves, `before` being the marks before it: the same.
/// Update Alignment Box alone makes its one step also when every box fits already: one undo step more and no redo step, the revision
/// moved as at any step, and the unsaved mark as it was.
pub(super) fn as_it_was(id: &str, before: (usize, usize, u64, bool), after: (usize, usize, u64, bool)) -> bool {
    if id == "shape.update_alignment_box" {
        (after.0, after.1, after.3) == (before.0 + 1, 0, before.3) && after.2 != before.2
    } else {
        after == before
    }
}
