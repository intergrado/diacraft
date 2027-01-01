//! The anchor and the rounded rectangle of draw.io's form mock-ups: the anchor draws no outline, only its label; the rounded rectangle is a box whose corners are the `rSize` px of its
//! style, 10 with none.

use super::super::{Ctx, Path};
use super::pen::whole_box;

/// One of the form mock-ups of `mxgraph.mockup.forms` that draw.io draws itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Mockup {
    Anchor,
    Rrect,
}

impl Mockup {
    /// The shape that draw.io names `name`; `None` for any other.
    pub(in crate::model) fn of(name: &str) -> Option<Mockup> {
        Some(match name {
            "mxgraph.mockup.forms.anchor" => Mockup::Anchor,
            "mxgraph.mockup.forms.rrect" => Mockup::Rrect,
            _ => return None,
        })
    }

    /// Its paths in its frame, before the direction and the flips turn them.
    pub(super) fn paths(self, _cx: &Ctx<'_>) -> Vec<Path> {
        match self {
            Mockup::Anchor => Vec::new(),
            Mockup::Rrect => vec![whole_box()],
        }
    }
}
