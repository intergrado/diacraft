//! The runs and paragraphs copied, as the two writers take them: each format once, and the paragraphs with their pieces.

use super::char_look::CharLook;
use super::para::Para;

/// The distance between the default tab stops where no cell says: half an inch.
pub(super) const DEFAULT_TAB_INCHES: f64 = 0.5;

/// The runs and paragraphs copied.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rich {
    pub(super) looks: Vec<CharLook>,
    pub(super) paragraphs: Vec<Para>,
    /// The block's `DefaultTabStop`, in paper inches.
    pub(super) default_tab: f64,
}

impl Default for Rich {
    fn default() -> Rich {
        Rich { looks: Vec::new(), paragraphs: Vec::new(), default_tab: DEFAULT_TAB_INCHES }
    }
}
