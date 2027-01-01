//! The paddings a save names on the style of a new element with words: each side where a read of what is written would give another margin than the drawing
//! shows, and not where it gives the same.

use diacraft_doc::{CellAddr, OdfDoc, Shape, ShapeRef, SheetRef};

use super::{Editor, WriteError};
use crate::ext::fingerprint::plain_of;
use crate::ext::names::is_drawn;
use crate::read::values::names::Ns;
use crate::write::markup::lengths::same;
use crate::write::styling::stylemap::{DOWN_MARGINS, GRAPHIC, MARGINS, Op, Val};

impl Editor<'_, '_> {
    /// Settles the paddings among `ops`, the attributes of the style of a new element, which stands at `at` in the drawing. `held` names the style of the
    /// file that the element takes over. In a drawing that holds nothing of an `.odg`, all four are named. Words that run down turn the paddings of a shape that `turns`. `dia` is what the style
    /// holds of DiaCraft's data: with that of a shape that DiaCraft drew a read gives no margins of its own, so `ops` stands.
    pub(in crate::write) fn settle_margins(
        &mut self,
        (shape, at, held): (&Shape, &ShapeRef, Option<&str>),
        (turns, dia): (bool, &[(String, String)]),
        ops: &mut Vec<Op>,
    ) -> Result<(), WriteError> {
        let sheet = &*shape.sheet;
        let is_picture = shape.foreign.as_ref().is_some_and(|foreign| foreign.picture.is_some());
        // (A line and a connector have no margins of the reader's.)
        let is_left_as_it_is = is_picture || is_drawn(dia) || sheet.cells.has_end("BeginX");
        if is_left_as_it_is || shape.text.as_deref().is_none_or(|text| plain_of(text).is_empty()) {
            return Ok(());
        }
        let held = held.filter(|name| !name.is_empty());
        let down = turns && self.runs_down(held, ops)?;
        let kept = match held {
            Some(name) => self.remainder_of(name)?,
            None => None,
        };
        let from_odg = self.doc.ext.get().is_some_and(|data| data.odf != OdfDoc::default());
        let style = sheet.links.line.unwrap_or(0);
        let on_page = SheetRef::Shape(at.clone());
        let mut steps = 0;
        let mut left_out = false;
        for (cell, local) in if down { DOWN_MARGINS } else { MARGINS } {
            let found = self.resolver.resolve(&on_page, &CellAddr::direct(cell));
            // (What nothing gives a margin draws as none.)
            let shown = found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()?.number())).unwrap_or(0.0);
            steps += 1;
            let given_back = from_odg && same(shown, self.work.words_above.drawing.margin_read(self.doc, (style, local), &mut steps));
            // (An attribute that the style taken over keeps would stand where the side is left out.)
            let is_kept =
                kept.as_ref().is_some_and(|kept| kept.attrs.iter().any(|(ns, name, _)| *ns == Ns::Fo && (name == local || name == "padding")));
            match ops.iter().position(|op| op.ns == Ns::Fo && op.local == local) {
                Some(at) if given_back && !is_kept => {
                    ops.remove(at);
                    left_out = true;
                }
                None if !given_back => ops.push(Op { prop: GRAPHIC, ns: Ns::Fo, local, val: Val::Length(shown) }),
                _ => {}
            }
        }
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        // (The shorthand goes out with the sides that are written: with none, a style that says nothing else is not needed for it.)
        let names_a_side = ops.iter().any(|op| op.ns == Ns::Fo && op.local.starts_with("padding-") && !matches!(op.val, Val::Remove));
        if left_out && !names_a_side {
            ops.retain(|op| op.ns != Ns::Fo || !op.local.starts_with("padding"));
        }
        Ok(())
    }
}
