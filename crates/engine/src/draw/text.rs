//! A shape's text: its text block, the text box, an edit of its characters, its letters that draw nothing, a connector's label and the ScreenTip.

pub mod screen_tip;

pub(crate) mod hidden_letters;
pub(super) mod label;
pub(super) mod label_line;
pub(crate) mod letter_language;
pub(crate) mod links_follow;
pub(super) mod text_block;
pub(super) mod text_box;
pub(crate) mod text_edit;
pub(super) mod text_edits;
pub(crate) mod text_end;
pub(super) mod typing_target;
pub(super) mod worded;
pub(crate) mod words_width;
