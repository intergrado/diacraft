//! The format of the text block that `TEXTWIDTH` and `TEXTHEIGHT` lay a text out in, read from the cells of its shape.

use diacraft_doc::{CellAddr, SheetRef, text_wrap};
use diacraft_text::BlockFormat;

use crate::eval::Evaluator;
use crate::eval::values::value::Value;

impl Evaluator<'_, '_> {
    /// The margins, the alignment, the direction and the tab step of the block of `sheet`, and whether its words stay whole.
    pub(super) fn block_format(&mut self, sheet: &SheetRef) -> Result<BlockFormat, Value> {
        let d = BlockFormat::default();
        let direct = |name: &str| CellAddr::direct(name);
        Ok(BlockFormat {
            left_margin: self.format_number(sheet, &direct("LeftMargin"), 0.0)?,
            right_margin: self.format_number(sheet, &direct("RightMargin"), 0.0)?,
            top_margin: self.format_number(sheet, &direct("TopMargin"), 0.0)?,
            bottom_margin: self.format_number(sheet, &direct("BottomMargin"), 0.0)?,
            vertical_align: self.format_byte(sheet, &direct("VerticalAlign"), d.vertical_align)?,
            text_direction: self.format_byte(sheet, &direct("TextDirection"), 0)?,
            default_tab_stop: self.format_number(sheet, &direct("DefaultTabStop"), d.default_tab_stop)?,
            whole_words: self.keeps_words_whole(sheet),
            font_lines: self.doc.line_measure.is_font(),
            // A background draws nothing that is measured, and the block's height does not change what is. A measure is made in the file's own faces, on a
            // handwritten page too (`hand-drawn.md`).
            ..d
        })
    }

    /// Whether the words of the text of `sheet` stay whole ([`text_wrap`]). A row that holds an error is no 1: the text is measured as it is drawn.
    fn keeps_words_whole(&mut self, sheet: &SheetRef) -> bool {
        let number = match self.format_view(sheet, text_wrap::cell()) {
            Ok(Some(Value::Number(q))) => Some(q.stored),
            _ => None,
        };
        text_wrap::keeps_words_whole(number)
    }
}
