//! One end of a connector of the file that the model glues otherwise than the file does.

use super::super::GlueTo;

/// One end of a connector of the file that the model glues otherwise than the file does: glued to another shape or point, glued anew, or taken off its shape. The
/// glue of a connector the model made is not one: it is written with the connector ([`PageDiff::new_connects`](super::super::PageDiff::new_connects)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueEdit {
    /// The ordinal of the connector's element.
    pub ord: u32,
    /// The begin of the connector (`true`) or its end.
    pub start: bool,
    /// What the end is glued to now: `None` for an end that no connection of the model glues.
    pub to: Option<GlueTo>,
    /// The connection point that the end's own formulas name, for an end that no connection glues: an open of the file glues the end to it. Nothing is written of it, and the check of the
    /// file made takes the end glued to it as it takes a free end.
    pub by_formula: Option<GlueTo>,
}
