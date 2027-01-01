//! The text area of a new connector's words: where another program puts them ([`words_padding`]), centred on the box of the line it draws.

use diacraft_doc::{Sheet, route_row};

use super::{Connector, WriteError, is_plain_line};
use crate::ext::native::Display;
use crate::read::values::cells;
use crate::read::values::names::Ns;
use crate::write::elements::words_padding::{WordsPadding, as_high_as_its_words, words_padding};
use crate::write::splice::shapes::route::{self, Seg};
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

/// The margin cells and the padding of each, a pair for each way: left and right, then top and bottom.
const SIDES: [(&str, &str); 4] =
    [("LeftMargin", "padding-left"), ("RightMargin", "padding-right"), ("TopMargin", "padding-top"), ("BottomMargin", "padding-bottom")];

impl Connector<'_, '_, '_, '_> {
    /// The text area of a connector with words: centred, unless a parent style places it, with paddings where the words stand off the middle of the box of the line that another program draws.
    pub(super) fn text_area(&mut self, ops: &mut Vec<Op>, style_names: &mut Vec<&'static str>, display: &mut Display) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let new_style = self.asread.is_none() && self.parents.graphic.is_none();
        let padding = self.words_padding()?;
        if new_style {
            ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-horizontal-align", val: Val::Text("center".to_owned()) });
        }
        if (new_style || padding != WordsPadding::default()) && middles_the_words(sheet) {
            ops.retain(|op| (op.ns, op.local) != (Ns::Draw, "textarea-vertical-align"));
            ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-vertical-align", val: Val::Text("middle".to_owned()) });
            style_names.retain(|name| *name != "VerticalAlign");
            display.adds.push("VerticalAlign");
        }
        for (first, values) in [(0, padding.across), (2, padding.down)] {
            let Some(values) = values else { continue };
            for (&(cell, local), value) in SIDES.iter().skip(first).zip(values) {
                ops.retain(|op| (op.ns, op.local) != (Ns::Fo, local));
                ops.push(Op { prop: GRAPHIC, ns: Ns::Fo, local, val: Val::Length(value) });
                style_names.retain(|name| *name != cell);
                display.adds.push(cell);
                display.native.push((cell, Some(cells::plain(value))));
            }
        }
        Ok(())
    }

    /// The paddings that put the words where the drawing shows them, against the line another program draws: for the type `line` the straight one between the ends, else the path written. A connector
    /// with no path that is not such a line is drawn as that program routes it, and takes none.
    fn words_padding(&mut self) -> Result<WordsPadding, WriteError> {
        let sheet = &*self.n.shape.sheet;
        let [across, down] = match &self.asread {
            Some(read) => self.ed.kept_text_area_moves(read)?,
            None => [true, true],
        };
        let straight = self.draw_type.as_deref() == Some("line") || self.no_path && is_plain_line(sheet);
        if self.no_path && !straight {
            return Ok(WordsPadding::default());
        }
        let ends = [Seg::Move(self.ends[0]), Seg::Line(self.ends[1])];
        let held;
        let line: &[Seg] = if straight {
            &ends
        } else if self.file_route.is_none() {
            &self.segs
        } else {
            held = route::in_model(sheet, &self.n.outer, &mut self.ed.work.cells_compared);
            held.as_deref().unwrap_or(&ends)
        };
        let margins = SIDES.map(|(cell, _)| sheet.cell(cell)?.value.as_ref()?.number());
        let padding = words_padding(sheet, &self.n.outer, line, margins);
        Ok(WordsPadding { across: padding.across.filter(|_| across), down: padding.down.filter(|_| down) })
    }
}

/// Whether the text area is to hold the words in its middle along its height: where no cell says a place, and where the block is as high as its words, which then stand in its middle whatever the
/// cell says. The words of another program keep its own rule.
fn middles_the_words(sheet: &Sheet) -> bool {
    let Some(cell) = sheet.cell("VerticalAlign") else { return true };
    as_high_as_its_words(sheet) && !route_row::words_in_box(sheet) && cell.value.as_ref().and_then(diacraft_doc::Value::number) != Some(1.0)
}
