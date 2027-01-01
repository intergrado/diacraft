//! The pictures of a page in parts, as the drawer gives them.

use diacraft_render::{Pieces, Rendered, SkipKind};

/// The pictures of an [`Apart`](super::Apart), as the drawer gives them.
pub struct Drawn {
    /// The page without the shapes that stand alone; `None` where it was not asked for.
    pub ground: Option<Rendered>,
    pub pieces: Pieces,
    pub before: Option<Pieces>,
}

impl Drawn {
    /// Whether every picture shows all it should. One that a limit of time cut short would show shapes that come and go.
    pub(super) fn is_whole(&self) -> bool {
        let cut = |picture: &Rendered| {
            [SkipKind::FrameBudget, SkipKind::TextBudget, SkipKind::Cancelled, SkipKind::Recovered, SkipKind::ViewRefused]
                .into_iter()
                .any(|kind| picture.count(kind) > 0)
        };
        !(self.ground.as_ref().is_some_and(cut) || cut(&self.pieces.picture) || self.before.as_ref().is_some_and(|before| cut(&before.picture)))
    }
}
