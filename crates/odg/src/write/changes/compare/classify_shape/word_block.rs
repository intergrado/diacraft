//! The cells of a text block that the markup of a shape of the file gives, told from a person's: a cell with the formula the markup gives is the file's, whatever its value,
//! and any other is carried in DiaCraft's data.

mod words_place;

use diacraft_doc::Sheet;

use super::super::{Flip, Pair, hidden_texts};
use super::{words_in_data_only, words_of};
use crate::read::styling::words::{Formulas, Holder, MarkupWords, Place, WordBlock, WordsSaid, is_given, keeps_on_one_line};
use crate::write::elements::own::{self, Tier2Delta, Tier2Edit};
use crate::write::elements::shapes::AsRead;
use crate::write::paragraphs::text::TextEdit;
use crate::write::styling::stylemap::{CellVal, StyleEdit};
use crate::write::{WriteError, WriteWork};
pub(in crate::write::changes::compare) use words_place::words_place;

/// What a save does to the cells of a shape's block of words.
#[derive(Default)]
pub(in crate::write::changes::compare) struct Block {
    /// What the markup gives the cells after the save; `None` where that is not known, and the data says each of them.
    given: Option<Formulas>,
    /// The data of the style is to say a cell it does not say as it is, or to let go of one.
    pub(super) edited: bool,
    /// The markup says something of the words.
    said: bool,
    /// The shape was read without the cells of the markup ([`MarkupWords::by_data_alone`]).
    by_data_alone: bool,
    /// The words run down, so the cells are those along the columns.
    down: bool,
    /// What a custom shape written in place of the element says of the words, for an element whose flips changed.
    as_custom: Option<(Option<Formulas>, Option<bool>)>,
}

impl Block {
    /// Puts in `edit`, the data of a shape that changed, what it has to say of the cells of the block.
    pub(super) fn settle(self, edit: &mut Tier2Edit) {
        if !self.said {
            return;
        }
        let model = std::sync::Arc::clone(&edit.model);
        let sheet: &Sheet = &model.sheet;
        edit.block.down = self.down;
        if self.edited || self.by_data_alone {
            edit.settle_block(self.given.as_ref(), sheet);
        } else if let Some(given) = &self.given {
            let names = edit.block.cells();
            edit.block.of_markup =
                names.into_iter().zip(given).any(|(name, text)| text.is_some() && is_given(sheet.cells.get(name), text.as_deref()));
        }
        edit.block.as_custom = self.as_custom;
    }
}

/// What the save does to the cells of the block, and the change of the data without those that the markup gives.
pub(in crate::write::changes::compare) fn word_block(
    pair: &Pair<'_>,
    (text, flip): (Option<&TextEdit>, Option<&Flip>),
    delta: Option<Tier2Delta>,
    work: &WriteWork,
) -> (Option<Tier2Delta>, Block) {
    let Some(words) = pair.words else { return (delta, placed_anew(pair)) };
    // (What the file gives the cells and the words is what the baseline has of them: [`Pair::file`] holds neither on a page that a save of the session made or changed.)
    let (base, sheet) = (&*pair.base.shape.sheet, &*pair.doc.shape.sheet);
    let read = if words.by_data_alone || !had_words(pair) { Formulas::default() } else { words.block.formulas(words.flips) };
    let flips = if words.block.holder() == Holder::Custom { flips_now(pair, words) } else { words.flips };
    let has_words = has_words(pair, text, work);
    let held = words.block.holder() == Holder::Custom && !words.says_height && text.is_some_and(TextEdit::holds_text);
    let block = if held { words.block.clone().with_held_frame() } else { words.block.clone() };
    let given = if has_words { block.formulas(flips) } else { Formulas::default() };
    // The style sheets a shape names say something of its words, too: where they say another now, the data says each of the cells.
    // (So it does where the element is another after the save: a connector places its words by other cells than a line does.)
    let known = !has_words || !pair.becomes_connector() && pair.restyled.is_none_or(|above| words.block.stands_on(above));
    let changed =
        |name: &str| delta.as_ref().is_some_and(|delta| delta.cells.contains_key(name) || delta.removed_cells.iter().any(|gone| gone == name));
    // What the data says of a cell stands until the cell changes, and what the markup says of one until another formula stands in it. A cell that neither says, as that of the text area of a shape
    // without words, stands as long as the markup gives the cell what it gave before.
    let names = words.block.names();
    let stands = names.into_iter().zip(read.iter().zip(&given)).all(|(name, (read, given))| {
        let carried = words.by_data_alone || !is_given(base.cells.get(name), read.as_deref());
        if carried { !changed(name) && (words.by_data_alone || read == given) } else { is_given(sheet.cells.get(name), given.as_deref()) }
    });
    let edited = !known || !stands || (pair.in_file && !words.by_data_alone && read != given);
    let rewritten = flip.is_some_and(Flip::changed) && matches!(words.block.holder(), Holder::Plain | Holder::TextBox);
    let as_custom = rewritten.then(|| as_custom(pair, words, has_words)).flatten().map(|(given, breaks)| (known.then_some(given), breaks));
    let delta = delta.map(|mut delta| {
        own::forget_cells(&mut delta, &names);
        delta
    });
    let down = words.block.down().is_some();
    let block = Block { given: known.then_some(given), edited, said: true, by_data_alone: words.by_data_alone, down, as_custom };
    (delta.filter(|delta| !delta.is_empty()), block)
}

/// Whether the markup of the file holds the words that the shape was read with.
pub(super) fn had_words(pair: &Pair<'_>) -> bool {
    !words_of(pair.base.shape).is_empty() && !words_in_data_only(pair)
}

/// Whether it does after the save.
pub(super) fn has_words(pair: &Pair<'_>, text: Option<&TextEdit>, work: &WriteWork) -> bool {
    !words_of(pair.doc.shape).is_empty() && !hidden_texts::is_hidden(pair, work) && (text.is_some() || !words_in_data_only(pair))
}

/// The element's mirrors after the save.
fn flips_now(pair: &Pair<'_>, words: &MarkupWords) -> (bool, bool) {
    let (was, now) = (own::page_flips(&pair.base.shape.sheet, pair.base.outer_turn), own::page_flips(&pair.doc.shape.sheet, pair.doc.outer_turn));
    match now {
        Some(factors) if was != now => mirrors(factors),
        _ => words.flips,
    }
}

/// The mirrors that the factors of [`own::page_flips`] say.
fn mirrors((x, y): (f64, f64)) -> (bool, bool) {
    (x == -1.0, y == -1.0)
}

/// What a custom shape written in place of the element gives the cells, and the `fo:wrap-option` it says where its chain of styles says another: whether its words break.
fn as_custom(pair: &Pair<'_>, words: &MarkupWords, has_words: bool) -> Option<(Formulas, Option<bool>)> {
    let flips = mirrors(own::page_flips(&pair.doc.shape.sheet, pair.doc.outer_turn)?);
    // (Words that run down take no width from their block: the styles that the file says keep them to one column or not.)
    let breaks = match words.block.down() {
        Some(_) => !words.block.keeps_to_one_column(),
        None => !keeps_on_one_line(pair.doc.shape.sheet.cell("TxtWidth")),
    };
    let block: WordBlock = words.block.as_custom(breaks);
    let given = if has_words { block.formulas(flips) } else { Formulas::default() };
    Some((given, (pair.restyled.is_some() || words.block.breaks() != Some(breaks)).then_some(breaks)))
}

/// The block of a shape whose words the markup left as they are: its data says each cell where the style sheets above it would place them now, or keep those of a text box on one line.
fn placed_anew(pair: &Pair<'_>) -> Block {
    let shape = pair.doc.shape;
    let places = |[_, now]: [WordsSaid; 2]| now.place.and_then(Place::stated).is_some() || now.grows_wide == Some(true);
    // (The words of a group, of a picture and of an object are none of these.)
    let is_other = own::is_drawn_group(shape) || shape.foreign.is_some() || words_of(shape).is_empty();
    if is_other || !pair.restyled.is_some_and(places) {
        return Block::default();
    }
    Block { edited: true, said: true, ..Block::default() }
}

/// `style` with how the words stand in the file: whether they run from top to bottom, and, for a custom shape, whether they break, where the style sheets
/// above it say another now than its words did.
pub(in crate::write::changes::compare) fn say_words(
    pair: &Pair<'_>,
    (style, text): (Option<StyleEdit>, Option<&TextEdit>),
    work: &mut WriteWork,
) -> Result<Option<StyleEdit>, WriteError> {
    let down = pair.words.is_some_and(|words| words.block.down().is_some());
    let style = if down { style } else { say_height(pair, (style, text), work)? };
    let style = style.map(|edit| StyleEdit { down, ..edit });
    let Some([_, now]) = pair.restyled.filter(|_| AsRead::of(pair.base.shape).is_ok_and(|read| read.element == "custom-shape")) else {
        return Ok(style);
    };
    // (The words of a shape of which nothing is noted break.)
    let breaks = pair.words.map_or(Some(true), |words| words.block.breaks());
    Ok(style.map(|edit| StyleEdit { words_break: breaks.filter(|breaks| now.breaks != Some(*breaks)), ..edit }))
}

/// `style` with the top that the words of the shape stand at by the reader's default, for a save that puts data of DiaCraft's on
/// its style. With the data of a shape that DiaCraft drew ([`names::marks_drawn`](crate::ext::names::marks_drawn)) a read keeps the middle where no height is named.
pub(in crate::write::changes::compare) fn say_top(pair: &Pair<'_>, style: Option<StyleEdit>) -> Option<StyleEdit> {
    let sheet = &pair.doc.shape.sheet;
    // (`cell_number` counts a cell that is not there as 0.)
    if sheet.cell("VerticalAlign").and_then(|_| own::cell_number(sheet, "VerticalAlign")) != Some(0.0) {
        return style;
    }
    let mut edit = style.unwrap_or_default();
    if !edit.changes.iter().any(|(cell, _)| *cell == "VerticalAlign") {
        edit.changes.push(("VerticalAlign", Some(CellVal { text: "0".to_owned(), number: Some(0.0), unit: None, automatic: false })));
    }
    Some(edit)
}

/// `style` with where level words stand along the height in a file whose styles name no place for them. Words typed into a
/// shape that had none stand in the middle, as the session shows them, which the shape's own style then says, and a shape whose words were all taken out
/// keeps the top it was read with. A change of the words alone says nothing.
fn say_height(pair: &Pair<'_>, (style, text): (Option<StyleEdit>, Option<&TextEdit>), work: &mut WriteWork) -> Result<Option<StyleEdit>, WriteError> {
    let (base, sheet) = (&*pair.base.shape.sheet, &*pair.doc.shape.sheet);
    let (had, has) = (had_words(pair), has_words(pair, text, work));
    let is_picture = pair.doc.shape.foreign.as_ref().is_some_and(|foreign| foreign.picture.is_some());
    let is_line = AsRead::of(pair.base.shape).is_ok_and(|read| matches!(&*read.element, "line" | "connector" | "measure"));
    // (A save that edits no words leaves those of the markup as they are.)
    if text.is_none() || had == has || pair.is_group() || is_picture || is_line {
        return Ok(style);
    }
    // (`cell_number` counts a cell that is not there as 0, which is a place here.)
    let cells = [base, sheet].map(|sheet| sheet.cell("VerticalAlign").and_then(|_| own::cell_number(sheet, "VerticalAlign")));
    let (id, mut steps) = (sheet.links.line.unwrap_or(0), 0);
    let (doc, memo) = (pair.fills.document, &mut work.words_above.drawing);
    let shown = match cells {
        [Some(0.0), Some(0.0)] if had => Some(0.0),
        [_, None] if has => Some(memo.number(doc, (id, "VerticalAlign", true), &mut steps).unwrap_or(1.0)),
        _ => None,
    };
    let named =
        shown.is_some() && (memo.of(doc, id, &mut steps).height.is_some() || memo.number(doc, (id, "VerticalAlign", false), &mut steps).is_some());
    work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
    let Some(shown) = shown.filter(|_| !named) else { return Ok(style) };
    let mut edit = style.unwrap_or_default();
    edit.changes.retain(|(cell, _)| *cell != "VerticalAlign");
    edit.changes.push(("VerticalAlign", Some(CellVal { text: format!("{shown}"), number: Some(shown), unit: None, automatic: false })));
    Ok(Some(edit))
}
