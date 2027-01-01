//! What a window holds of its system clipboard.

use super::super::offer::Platform;
use super::super::paste_offer::Offered;
use super::box_paste::BoxPaste;
use super::{Putting, Reading};

/// What a window holds of its system clipboard.
#[derive(Default)]
pub(crate) struct Board {
    pub(super) putting: Option<Putting>,
    pub(super) reading: Option<Reading>,
    /// A drawing among pasted files, offered to be opened (`paste_offer.rs`).
    pub offered: Option<Offered>,
    /// The Paste Special dialog, while it is open (`paste_special.rs`).
    pub special: Option<crate::dialogs::paste_special::SpecialDialog>,
    /// Paste Special's read of one format, on its way.
    pub one: Option<crate::dialogs::paste_special::OneReading>,
    /// Paste as Hyperlink's list and read, on their way (`paste_hyperlink.rs`).
    pub link: Option<crate::dialogs::paste_hyperlink::LinkReading>,
    /// The list of the clipboard's formats the open Paste menu asked for, which says whether Paste as Hyperlink is quiet.
    pub link_probe: Option<crate::dialogs::paste_hyperlink::LinkProbe>,
    /// Whether the window system's clipboard keys arrive as keys.
    pub raw_keys: bool,
    /// The system whose clipboard formats a copy offers, in its order: this one's unless a test names another (`DiacraftApp::with_copy_platform`).
    pub copy_platform: Option<Platform>,
    /// A paste the page raised this frame (the browser's paste event): taken by the frame's clipboard events, and dropped at its end.
    pub page_paste: bool,
    /// The read of the formats of a paste into the open text box, on its way (`box_paste.rs`).
    pub(super) box_paste: Option<BoxPaste>,
    /// The frame in which a paste of the plain words was asked, for the open text's next paste (`shift_paste.rs`).
    pub(super) plain_paste: Option<u64>,
    /// The window's context, as the last frame had it: what a host's wake asks a frame of.
    pub(super) ctx: Option<egui::Context>,
}

impl Board {
    /// The window's context, once the window has drawn a frame: for what a command does that runs with no context at hand.
    pub(crate) fn context(&self) -> Option<egui::Context> {
        self.ctx.clone()
    }

    /// Whether a paste's read of the system clipboard is still waiting for its answer.
    pub(crate) fn waits_for_a_read(&self) -> bool {
        self.reading.is_some() || self.one.is_some() || self.box_paste.is_some()
    }
}
