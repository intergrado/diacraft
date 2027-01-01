//! What a page in parts is asked for.

use std::time::Duration;

use crate::canvas::glide::pace::PATIENCE;

/// How long the picture of the shapes that a drag moves may take on the worker. The drag does not wait for it, so it may be longer than a glide's: it keeps a page past it from holding the
/// worker, which has the page itself to draw.
const LATEST_FOR_A_DRAG: Duration = Duration::from_millis(250);

/// What a page in parts is asked for. Each has the last answer to itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// Shapes that glide: the page shows what it showed until the parts have come, and its own picture is held back.
    Glide,
    /// Shapes that go with the pointer over the page, which stays as it is.
    Drag,
}

impl Purpose {
    /// How long the pictures may take on a thread of their own.
    pub(super) fn patience(self) -> Duration {
        match self {
            Purpose::Glide => PATIENCE,
            Purpose::Drag => LATEST_FOR_A_DRAG,
        }
    }

    /// Whether the parts stand in the place of the page's own picture, so that the ones asked for before are of no use.
    pub(super) fn is_for_the_page(self) -> bool {
        self == Purpose::Glide
    }
}
