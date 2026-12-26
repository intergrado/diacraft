//! The padding on one side of a shape's text area.

use diacraft_doc::Cell;

use super::{Kind, P, Typed, View};
use crate::read::Reader;
use crate::read::values::cells;

/// The cell of the padding on `side` of the shape whose chain is `view`: the nearer of the side's own attribute and `fo:padding`, and on one style the side's own wins. `None` where the chain says
/// neither, or says a length that is none.
pub(crate) fn padding(r: &mut Reader, view: &View<'_>, side: P) -> Option<Cell> {
    let specific = view.typed(r, Kind::Graphic, side);
    let all = view.typed(r, Kind::Graphic, P::Padding);
    let value = match (specific, all) {
        (Some((s, hs)), Some((a, ha))) => {
            if hs.rank() <= ha.rank() {
                s
            } else {
                a
            }
        }
        (Some((s, _)), None) => s,
        (None, Some((a, _))) => a,
        (None, None) => return None,
    };
    match value {
        Typed::Length(Some(l)) => Some(cells::length(l.inches, l.unit.word())),
        _ => None,
    }
}
