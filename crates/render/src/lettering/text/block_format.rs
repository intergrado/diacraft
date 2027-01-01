//! The format of a shape's text block, read from its cells.

use diacraft_doc::{SheetRef, text_wrap};
use diacraft_text::BlockFormat;

use super::automatic;
use crate::cells::read::{Cx, Val};

/// The format of the text block of the sheet at `at`, `height` paper inches tall.
pub(super) fn block_format(cx: &Cx<'_, '_>, at: &SheetRef, height: Option<f64>) -> BlockFormat {
    let d = BlockFormat::default();
    BlockFormat {
        left_margin: cx.num(at, "LeftMargin"),
        right_margin: cx.num(at, "RightMargin"),
        top_margin: cx.num(at, "TopMargin"),
        bottom_margin: cx.num(at, "BottomMargin"),
        vertical_align: cx.num_or(at, "VerticalAlign", f64::from(d.vertical_align)).clamp(0.0, 255.0) as u8,
        text_direction: cx.num(at, "TextDirection").clamp(0.0, 255.0) as u8,
        default_tab_stop: cx.num_or(at, "DefaultTabStop", d.default_tab_stop),
        background: automatic::block_ground(cx, at),
        height,
        // What a page draws by hand is for the page to say (`writes_by_hand`): a measure is made in the file's own faces.
        handwritten: false,
        whole_words: keeps_words_whole(cx, at),
        font_lines: cx.doc.line_measure.is_font(),
    }
}

/// Whether the words of the text stay whole ([`text_wrap`]).
fn keeps_words_whole(cx: &Cx<'_, '_>, at: &SheetRef) -> bool {
    let number = match cx.val(at, text_wrap::cell()) {
        Val::Num(n) => Some(n),
        Val::Missing | Val::Color(_) | Val::Text(_) => None,
    };
    text_wrap::keeps_words_whole(number)
}
