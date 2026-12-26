//! A connector that the file holds no path of.

use std::sync::Arc;

use crate::read::values::names::{Attrs, Ns};
use crate::read::values::units;

/// The most bytes of a `draw:line-skew` that is kept: three lengths are a few dozen.
const MOST_BYTES: usize = 256;

/// A connector whose element says its ends and its kind and no path (a file of ODF 1.0 or 1.1 has no place for one). The drawing has it as the straight line between its ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrouted {
    /// The place of its page in `Document::pages`.
    pub page: usize,
    /// Its `ID` on the page, at whatever depth it stands.
    pub id: u32,
    /// How far its legs stand from LibreOffice's own route, when the element says it.
    pub skew: Option<Box<Skew>>,
}

/// The `draw:line-skew` of a connector with no path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skew {
    /// The attribute, its lengths those of the drawing.
    pub said: Arc<str>,
    /// The ids of the glue points the element names, the start's first; `None` for the whole of a shape and for a free end.
    pub named: [Option<u32>; 2],
}

impl Skew {
    /// The skew that the attributes `attrs` of a connector say.
    pub(crate) fn of(attrs: &Attrs<'_>) -> Option<Box<Skew>> {
        let said = attrs.peek(Ns::Draw, "line-skew").filter(|said| !said.is_empty() && said.len() <= MOST_BYTES)?;
        let named = ["start-glue-point", "end-glue-point"]
            .map(|name| attrs.peek(Ns::Draw, name).and_then(units::integer).and_then(|id| u32::try_from(id).ok()));
        Some(Box::new(Skew { said: Arc::from(said), named }))
    }
}
