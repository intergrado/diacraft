//! The line and the fill of the box a connector's label draws round its words.

use diacraft_doc::{Cell as DocCell, Cells};

use crate::PaperScale;
use crate::model::figures;
use crate::style::Colour;

/// The line and the fill of a label's box: its border, 1 px wide on a page of the scale `paper`, and its background. A box without one of them has the pattern 0 for it: the box is there to
/// be selected, and a line or a fill set on it later shows.
pub(super) fn box_cells(cells: &mut Cells, border: Option<Colour>, background: Option<Colour>, paper: PaperScale) {
    if let Some(border) = border {
        cells.put("LineWeight", DocCell::inches(paper.inches(1.0)));
        cells.put("LinePattern", DocCell::number(1.0));
        cells.put("LineColor", DocCell::text_constant(&border.to_hex()));
        let see_through = figures::fill::with_alpha(0.0, border.a);
        if see_through > 0.0 {
            cells.put("LineColorTrans", DocCell::number(see_through));
        }
    } else {
        cells.put("LinePattern", DocCell::number(0.0));
    }
    let Some(fill) = background else {
        cells.put("FillPattern", DocCell::number(0.0));
        return;
    };
    cells.put("FillPattern", DocCell::number(1.0));
    cells.put("FillForegnd", DocCell::text_constant(&fill.to_hex()));
    let see_through = figures::fill::with_alpha(0.0, fill.a);
    if see_through > 0.0 {
        cells.put("FillForegndTrans", DocCell::number(see_through));
    }
}
