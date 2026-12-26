//! Text edited in place: the editor opened on a shape and how it looks, a paragraph that reads right to left, the shape of a group that takes the
//! text, Copy and Cut of selected words, the right-click menu of an open text, the commands that leave it open, and the editor opened again by an Undo.

pub(super) mod bidi_text;
pub(super) mod enter_ends;
pub(super) mod group_text;
pub(crate) mod kept_open;
pub(crate) mod reopen;
pub(super) mod text;
pub(super) mod text_copy;
pub(super) mod text_menu;
pub(super) mod text_view;
