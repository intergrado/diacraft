//! The cells of the block of words that run down: how long it is along the columns, and where it stands.

use super::{Along, Area, Down, Fit, Formulas, Holder, WordsSaid};
use diacraft_doc::block_pin::laid_local_pin;

/// The cells of the formulas of [`formulas`], in their order.
pub(crate) const DOWN_CELLS: [&str; 3] = ["TxtHeight", "TxtPinY", "TxtLocPinY"];

/// The width of the words set on one line, with the left and the right margin.
const WORDS: &str = "TEXTWIDTH(TheText)";

/// The height a column needs: the words as they run across, with the top and the bottom margin in place of the left and the right one. Margins are lengths on the paper, and `TEXTWIDTH` gives one of the
/// drawing.
const COLUMN: &str = "TEXTWIDTH(TheText)+(TopMargin+BottomMargin-LeftMargin-RightMargin)*ThePage!DrawingScale/ThePage!PageScale";

/// Whether the words of a `holder` of which `said` is said keep to one column: those of a custom shape that does not wrap, of a text box that grows as high as its words and of every plain shape,
/// unless the words shrink to fit.
pub(super) fn keeps_to_one_column(holder: Holder, said: WordsSaid) -> bool {
    let shrinks = said.fit == Some(Fit::Shrink);
    match holder {
        Holder::Custom => said.breaks == Some(false) && !shrinks,
        Holder::TextBox => said.grows_high == Some(true),
        Holder::Plain => !shrinks,
        Holder::Connector => false,
    }
}

/// The formulas the markup gives [`DOWN_CELLS`], in their order, each `None` where it gives the cell none: words that break and name no place take no cell, and a block with no place stated stands
/// where has it. `mirrored` says that the shape is flipped top to bottom, which mirrors the block with it: its own pin is then at the other edge of the block.
pub(super) fn formulas(holder: Holder, said: WordsSaid, down: Down, area: Option<&Area>, mirrored: bool) -> Formulas {
    let along = area.map_or("Height", |area| &area.height);
    let stated = down.along.is_some();
    let height = match (keeps_to_one_column(holder, said), holder, stated) {
        (false, _, true) => format!("MIN({along},{COLUMN})"),
        (false, _, false) => return Formulas::default(),
        (true, Holder::TextBox, true) => format!("MIN(MAX({along},{WORDS}),{COLUMN})"),
        (true, Holder::TextBox, false) => format!("MAX({along},{WORDS})"),
        (true, _, true) => COLUMN.to_owned(),
        (true, _, false) => format!("MAX({along},{COLUMN})"),
    };
    let (pin, local) = match down.along {
        Some(Along::Top) => (Some(area.map_or("Height*1", |area| &area.top)), Some(edge(true, mirrored))),
        Some(Along::Bottom) => (Some(area.map_or("Height*0", |area| &area.bottom)), Some(edge(false, mirrored))),
        Some(Along::Middle) | None => (area.map(|area| area.upright_middle.as_str()), None),
    };
    [Some(height), pin.map(str::to_owned), local.map(str::to_owned)]
}

/// The formula of `TxtLocPinY` of a block held to the top of the area (`top`) or to its foot, on a shape flipped top to bottom (`mirrored`) or not.
fn edge(top: bool, mirrored: bool) -> &'static str {
    if top != mirrored { "TxtHeight*1" } else { "TxtHeight*0" }
}

/// The word of `draw:textarea-vertical-align` that places the block along its columns as the formulas of its cells do, the reverse of [`formulas`]: `height` of `TxtHeight` and `local` of
/// `TxtLocPinY`, on a shape flipped top to bottom (`mirrored`) or not. `None` where they name no place.
pub(crate) fn along_said(height: Option<&str>, local: Option<&str>, mirrored: bool) -> Option<&'static str> {
    match local {
        Some(local) if local == edge(true, mirrored) => Some("top"),
        Some(local) if local == edge(false, mirrored) => Some("bottom"),
        // A block in the middle has no pin of its own: its height alone says that a place is stated.
        _ => height.is_some_and(|height| height.starts_with("MIN(") || height == COLUMN).then_some("middle"),
    }
}

/// The values of the formulas while the block is as long as the area: the area's height and where its bottom and its top are up the frame.
pub(super) fn values(down: Down, [height, bottom, top]: [f64; 3], mirrored: bool) -> [f64; 3] {
    let laid = |local| laid_local_pin(local, height, mirrored);
    match down.along {
        Some(Along::Top) => [height, top, laid(height)],
        Some(Along::Bottom) => [height, bottom, laid(0.0)],
        Some(Along::Middle) | None => [height, f64::midpoint(bottom, top), height / 2.0],
    }
}
