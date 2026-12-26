//! How a copy came to the page: by Paste, by Duplicate, by a move or copy to another page, or as the shapes a master is made of.

/// How a copy came to the page: by Paste, by Duplicate, by a move or copy to another page, or as the shapes a master is made of. A paste joins a classifier list by its box alone, a
/// duplicate by the band below it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteRoute {
    /// A person's or a program's paste: on a page of another drawing scale the shapes follow the range of eight, as a drop does (`paste_scale.rs`).
    Paste,
    /// A paste that follows no drawing scale: the caller gives the shapes their size itself (the shapes of an SVG, `external.rs`).
    PasteAsHeld,
    Duplicate,
    /// A move or copy to another page of the drawing (`shape.transfer_page`, `transfer.rs`): the shapes follow the range of eight as a paste does and keep their places on paper, and a move
    /// takes the shapes' comments along (`move_comments`). The shapes of a drop on a tab (`arrives`) join the containers and lists of that page as a paste's do; those a command builds a page
    /// of join nothing by their places.
    Transfer {
        move_comments: bool,
        arrives: bool,
    },
    /// The copy of page shapes on a page of their own that a master is made of (`master.from_shapes`, `master.paste`): a paste that follows no drawing scale, and no shape takes a number of its
    /// kind, so that the master holds the names the shapes show.
    Master,
}

impl PasteRoute {
    /// Whether the copies come by a transfer to another page.
    pub(super) fn transfers(self) -> bool {
        matches!(self, PasteRoute::Transfer { .. })
    }

    /// Whether the copies go to another page all together or not at all: those of a move, whose originals go, and those that a command pairs with their originals.
    pub(super) fn takes_all(self) -> bool {
        matches!(self, PasteRoute::Transfer { move_comments, arrives } if move_comments || !arrives)
    }
}
