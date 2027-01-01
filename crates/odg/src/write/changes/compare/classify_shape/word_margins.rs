//! The paddings a save names on the style of a shape of the file that it changes, where a read of what is written would give other margins than the drawing
//! shows, and leaves out where it gives the same.

use super::super::Pair;
use super::word_block::{had_words, has_words};
use crate::write::elements::own;
use crate::write::elements::shapes::AsRead;
use crate::write::markup::lengths::same;
use crate::write::paragraphs::text::TextEdit;
use crate::write::styling::stylemap::{CellVal, DOWN_MARGINS, MARGINS, StyleEdit};
use crate::write::{WriteError, WriteWork};

/// One side for an element that a read gives margins of its own, and for one that it gives none.
struct Side {
    cell: &'static str,
    read: Written,
    drawn: Written,
}

/// The margin of one side of a shape as a save writes it, and whether it is written for the margin that the drawing shows and not for what the style held.
type Written = (Option<CellVal>, bool);

/// `style` with the paddings of a shape settled: one whose words the save typed into a shape that had none, or took out, or one with margins of the reader's
/// own (the bits of `given`, in the order of the margin cells). It carries the edit for an element that is written as a drawn one ([`StyleEdit::if_drawn`]),
/// where that differs: a read gives such a shape no margins of its own.
pub(in crate::write::changes::compare) fn settle_margins(
    pair: &Pair<'_>,
    (style, text): (Option<StyleEdit>, Option<&TextEdit>),
    given: u8,
    work: &mut WriteWork,
) -> Result<Option<StyleEdit>, WriteError> {
    let has = has_words(pair, text, work);
    let typed = text.is_some() && had_words(pair) != has;
    let shape = pair.doc.shape;
    let is_picture = shape.foreign.as_ref().is_some_and(|foreign| foreign.picture.is_some());
    if given == 0 && !typed || pair.is_group() || is_picture {
        return Ok(style);
    }
    // (Words typed into a shape of a master take the margins of the master.)
    let of_master = shape.master.is_some() || shape.master_shape.is_some();
    let (base, sheet) = (&*pair.base.shape.sheet, &*shape.sheet);
    let is_line = AsRead::of(pair.base.shape).is_ok_and(|read| matches!(&*read.element, "line" | "connector" | "measure"));
    let line = sheet.links.line.unwrap_or(0);
    let link = sheet.links.text.unwrap_or(line);
    let down = !is_line && pair.words.is_some_and(|words| words.block.down().is_some());
    let mut steps = 0;
    let mut sides = Vec::new();
    for (bit, (cell, local)) in (if down { DOWN_MARGINS } else { MARGINS }).into_iter().enumerate() {
        let held = sheet.cell(cell);
        let own_value = held.and_then(|_| own::cell_number(sheet, cell));
        let written = style.as_ref().and_then(|edit| edit.margins.iter().find(|(name, _)| *name == cell)).map(|(_, value)| value.clone());
        // (A side that the four written together take along stays: a plain value as it is, that of a formula as it was last worked out.)
        let value = || held.and_then(|held| CellVal::of(held).ok().or_else(|| CellVal::cached(held))).filter(|value| value.number.is_some());
        let keep = written.unwrap_or_else(value);
        // A side that a person set is written as they set it.
        if base.cell(cell).and_then(|_| own::cell_number(base, cell)) != own_value {
            sides.push(Side { cell, read: (keep.clone(), false), drawn: (keep, false) });
            continue;
        }
        let (doc, memo) = (pair.fills.document, &mut work.words_above.drawing);
        let inherited = memo.number(doc, (link, cell, true), &mut steps);
        // (What nothing gives a margin draws as none.)
        let shown = own_value.or(inherited).unwrap_or(0.0);
        // (A read gives margins to a shape with words alone, and none to a line or a connector.)
        let given_back = if has && !is_line { memo.margin_read(doc, (line, local), &mut steps) } else { inherited.unwrap_or(0.0) };
        let is_given = given & (1 << bit) != 0;
        let asked = is_given || typed && !of_master;
        // A read gives a side of its own back, where it is not named.
        let left = if is_given { None } else { keep };
        let of = |named: bool| if named { (Some(length(shown)), true) } else { (left.clone(), false) };
        sides.push(Side { cell, read: of(asked && !same(shown, given_back)), drawn: of(asked) });
    }
    work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
    let if_drawn = if sides.iter().any(|side| side.drawn.1 && !side.read.1) {
        Some(written_sides(style.clone(), &sides, |side| &side.drawn, down))
    } else {
        None
    };
    let writes_margins = style.as_ref().is_some_and(|edit| !edit.margins.is_empty());
    let style =
        if writes_margins || sides.iter().any(|side| side.read.1) { Some(written_sides(style, &sides, |side| &side.read, down)) } else { style };
    Ok(StyleEdit::with_drawn(style, if_drawn))
}

fn length(inches: f64) -> CellVal {
    CellVal { text: inches.to_string(), number: Some(inches), unit: None, automatic: false }
}

/// `style` with the paddings that `pick` takes of `sides`: the four go together, and one that has no value here is left out of the style.
fn written_sides(style: Option<StyleEdit>, sides: &[Side], pick: fn(&Side) -> &Written, down: bool) -> StyleEdit {
    let mut edit = style.unwrap_or_default();
    edit.down |= down;
    edit.margins.clear();
    for side in sides {
        let (value, named) = pick(side);
        if *named && !edit.changes.iter().any(|(changed, _)| *changed == side.cell) {
            edit.changes.push((side.cell, value.clone()));
        }
        edit.margins.push((side.cell, value.clone()));
    }
    edit
}
