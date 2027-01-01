//! **The text block of a label whose words stay whole, in a file for other programs** (of `docs/commands/file.md`).
//!
//! `User.DiaCraftWrap` (`diacraft_doc::text_wrap`) is DiaCraft's own: any other program breaks a word that is longer than the text block. So a VSDX file and an `.odg` hold a wider block for
//! a label with such a word, where the word stands in the drawing ([`formats`]).
//!
//! * **It is the file's and not the drawing's**, as the masters of a flowchart with lanes are: [`put_in`] gives it to the copy that is written, and [`taken_out`] takes it off a drawing that is
//!   read. So a label whose words are edited here wraps as it did, and one saved as a draw.io file has the block it was read with.
//! * A label that no edit touched keeps the block its file holds, whatever faces this machine measures it in.
//! * A block with a pin that a person set in it, and one whose lines run down, are left as they are.
//! * A VSDX file holds every cell of a block that has one: a label that had none has none again when the file is read, and an instance has its master's (`given_back.rs`).

mod block;
mod formats;
mod given_back;

use std::collections::HashMap;

use diacraft_calc::{Budget, EvalOptions, EvalResult, OperandMode, evaluate_text_with, width_for_words};
use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, Lookup, MAX_SHAPE_DEPTH, Owner, Resolved, RowKey, SectionKey, Shape, ShapeList, ShapeRef, SheetRef, Value,
    first_rows, text_wrap,
};

use super::hold::{put_on_page, rewrite_places};
use crate::draw::{Reader, shown_parts_with};
use block::{Block, Wider};
use formats::{NO_BLANK, OF_THE_TEXT, Own, Side, is_in_the_middle, is_written_again, own_width, taken_off, turned_over};
use given_back::{given_back, says_nothing_new};

/// The steps of the evaluator that one save, or one open, may spend on these labels: those of one commit. The labels past them have the block they had.
const STEPS: u64 = Budget::DEFAULT_STEPS;

/// The cells that say how wide the lines of a label are, beside its words and their formats.
const LAID_BY: [&str; 11] =
    ["Width", "LeftMargin", "RightMargin", "TextDirection", "DefaultTabStop", "TxtWidth", "TxtPinX", "TxtLocPinX", "TxtAngle", "FlipX", "FlipY"];

/// The sections that say how the words of a label look.
const FORMATS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// The labels of a file, by the `ID` of the page and of the shape.
type Labels<'a> = HashMap<(u32, u32), (ShapeRef, &'a Shape)>;

/// The drawing as a file for other programs holds it: with the wider block on each label of a page that has a word longer than its own. `None` when there is none. `file` is the drawing as its file
/// reads, for a save into that file: a label with the words, the formats and the width it has there keeps the block it has there.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<Document> {
    if !has_the_row(doc) {
        return None;
    }
    let reader = Reader::new(doc);
    let of_file = file.map(|file| (Reader::new(file), labels_of(file)));
    let (mut measured, mut looked_up) = (STEPS, STEPS);
    rewritten(doc, |at, shape| {
        if !keeps_words_whole(&reader, at, shape) {
            return None;
        }
        if let Some((file, labels)) = &of_file
            && let Owner::Page(page) = at.owner
            && let Some((place, held)) = labels.get(&(page, shape.id))
        {
            let plain = in_its_own(file, place, held, &mut looked_up);
            if is_laid_out_as(shape, plain.as_ref().unwrap_or(held), &reader, at, file, place) {
                return if plain.is_some() { Block::held_by(held).put_on(shape) } else { None };
            }
        }
        wider(&reader, at, shape, &mut measured)?.put_on(shape)
    })
}

/// The drawing of a file with each label in its own block again: what [`put_in`] put in is taken off. `None` when no label has a wider block.
pub(crate) fn taken_out(doc: &Document) -> Option<Document> {
    if !has_the_row(doc) {
        return None;
    }
    let reader = Reader::new(doc);
    let mut steps = STEPS;
    rewritten(doc, |at, shape| {
        if !keeps_words_whole(&reader, at, shape) {
            return None;
        }
        in_its_own(&reader, at, shape, &mut steps)
    })
}

/// `held`, a shape of the drawing of a file, in its own block again. `None` for one with no wider block.
fn in_its_own(reader: &Reader<'_>, at: &ShapeRef, held: &Shape, steps: &mut u64) -> Option<Shape> {
    let mut was = None;
    let shape = taken_off(held, &mut |text| {
        was = number_of(reader.doc(), at, text, steps);
        was
    })?;
    let step = reader.resolver().master_step(at).ok().flatten();
    let master = step.and_then(|step| reader.resolver().shape(&step.shape)).map(|master| &**master);
    Some(given_back(shape, master, was?))
}

/// A drawing just read from an `.odg`: the one the session has, with each label in its own block, and the one the file holds where that is another ([`taken_out`]).
pub(crate) fn opened(read: Document) -> (Document, Option<Document>) {
    match taken_out(&read) {
        Some(without) => (without, Some(read)),
        None => (read, None),
    }
}

/// What the next save compares the drawing with, once `held` is saved: `held` with the wider blocks that `written`, the copy that was written, had.
pub(crate) fn baseline_of(held: Document, written: Option<&Document>) -> Document {
    written.and_then(|written| put_in(&held, Some(written))).unwrap_or(held)
}

/// The drawing with `change` applied to each shape of its pages. A drawing with more shapes than one walk visits is refused by the walks of the save itself: its labels stay as they are here.
fn rewritten(doc: &Document, mut change: impl FnMut(&ShapeRef, &Shape) -> Option<Shape>) -> Option<Document> {
    let mut steps = 0u64;
    let mut out: Option<Document> = None;
    for (index, page) in doc.pages.iter().enumerate() {
        let mut on_page = |shape: &Shape, place: &[u32]| {
            if shape.del {
                return None;
            }
            change(&ShapeRef { owner: Owner::Page(page.id), path: place.to_vec() }, shape)
        };
        if let Some(shapes) = rewrite_places(&page.shapes, &mut on_page, &mut steps, &mut Vec::new()).ok().flatten() {
            put_on_page(doc, &mut out, index, shapes);
        }
    }
    out
}

/// Whether some shape of the drawing, or of a master of it, holds the row: a drawing that came from no draw.io file is left at once.
fn has_the_row(doc: &Document) -> bool {
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    lists.flat_map(|list| list.walk()).any(|(shape, _)| matches!(shape.sheet.lookup(text_wrap::cell()), Lookup::Found(_)))
}

/// The shapes of `file` that hold the row, or may take it from a master: the first with an `ID`, if a file repeats it.
fn labels_of(file: &Document) -> Labels<'_> {
    let mut labels = Labels::new();
    for page in file.pages.iter() {
        labels_in(&page.shapes, page.id, &mut Vec::new(), &mut labels);
    }
    labels
}

fn labels_in<'a>(list: &'a ShapeList, page: u32, path: &mut Vec<u32>, labels: &mut Labels<'a>) {
    if path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for (place, shape) in (0u32..).zip(list.iter()) {
        path.push(place);
        if may_keep_words_whole(shape) {
            labels.entry((page, shape.id)).or_insert_with(|| (ShapeRef { owner: Owner::Page(page), path: path.clone() }, &**shape));
        }
        labels_in(&shape.children, page, path, labels);
        path.pop();
    }
}

/// Whether the shape holds the row itself or is an instance, which may take it from its master.
fn may_keep_words_whole(shape: &Shape) -> bool {
    shape.master.is_some() || shape.master_shape.is_some() || matches!(shape.sheet.lookup(text_wrap::cell()), Lookup::Found(_))
}

/// Whether the words of the shape stay whole, by its own row or its master's.
fn keeps_words_whole(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    may_keep_words_whole(shape) && text_wrap::keeps_words_whole(number_at(reader, &SheetRef::Shape(at.clone()), text_wrap::cell()))
}

/// Whether two cells hold the same value, a number to within rounding.
fn same_cell_value(a: &Cell, b: &Cell) -> bool {
    match (a.value.as_ref().and_then(Value::number), b.value.as_ref().and_then(Value::number)) {
        (Some(a), Some(b)) => (a - b).abs() <= 1e-9,
        (None, None) => a.value == b.value,
        _ => false,
    }
}

/// Whether two resolved cells say the same: the same formula and the same value.
fn same_found(a: &Resolved<'_>, b: &Resolved<'_>) -> bool {
    let same = |a: Option<&Cell>, b: Option<&Cell>| match (a, b) {
        (Some(a), Some(b)) => a.formula.text() == b.formula.text() && same_cell_value(a, b),
        (None, None) => true,
        _ => false,
    };
    same(a.formula.cell, b.formula.cell) && same(a.value.cell, b.value.cell)
}

/// Whether the formats `name` of two shapes are the same as the documents resolve them: the same rows and every cell's formula and value.
fn same_formats(reader: &Reader<'_>, at: &ShapeRef, file: &Reader<'_>, place: &ShapeRef, name: &str) -> bool {
    let key = SectionKey::new(name, None);
    let rows = reader.resolver().effective_rows(&SheetRef::Shape(at.clone()), &key).unwrap_or_default();
    let kept = file.resolver().effective_rows(&SheetRef::Shape(place.clone()), &key).unwrap_or_default();
    rows.len() == kept.len()
        && rows.iter().zip(&kept).all(|(a, b)| {
            a.key == b.key
                && a.row_type == b.row_type
                && a.cells.len() == b.cells.len()
                && a.cells.iter().zip(&b.cells).all(|((name_a, cell_a), (name_b, cell_b))| name_a == name_b && same_found(cell_a, cell_b))
        })
}

/// Whether the words of `shape` are laid out as those of `held` are: the same words in the same formats, in a block of the same width, as the documents resolve them.
fn is_laid_out_as(shape: &Shape, held: &Shape, reader: &Reader<'_>, at: &ShapeRef, file: &Reader<'_>, place: &ShapeRef) -> bool {
    // A VSDX file holds every cell of a block of which the drawing may hold some. An instance without one of them reads its master's.
    let has_no_master = shape.master.is_none() && shape.master_shape.is_none();
    let owns = |name: &str| shape.sheet.cell(name).is_some_and(Cell::ends_search) && held.sheet.cell(name).is_some_and(Cell::ends_search);
    let inherited = |name: &str| {
        let addr = CellAddr::direct(name);
        match (
            reader.resolver().resolve_inherited(&SheetRef::Shape(at.clone()), &addr),
            file.resolver().resolve_inherited(&SheetRef::Shape(place.clone()), &addr),
        ) {
            (Some(a), Some(b)) => same_found(&a, &b),
            (None, None) => true,
            _ => false,
        }
    };
    let same_cell = |name: &&str| {
        let own = match (shape.sheet.cell(name), held.sheet.cell(name)) {
            (Some(a), Some(b)) => a.formula.text() == b.formula.text() && same_cell_value(a, b),
            (None, Some(_)) => has_no_master && says_nothing_new(held, name),
            (a, b) => a.is_none() && b.is_none(),
        };
        own && (owns(name) || inherited(name))
    };
    let section = |shape: &Shape, name: &str| shape.sheet.section(&SectionKey::new(name, None)).cloned();
    (shape.master, shape.master_shape) == (held.master, held.master_shape)
        && shape.sheet.links == held.sheet.links
        && shape.text.as_ref().map(|text| &text.parts) == held.text.as_ref().map(|text| &text.parts)
        && LAID_BY.iter().all(same_cell)
        && FORMATS.iter().all(|name| section(shape, name) == section(held, name) && same_formats(reader, at, file, place, name))
}

/// The wider block of the label of `shape`, or `None` for a label with no word longer than its block, and for one whose block a person placed by a pin of its own.
fn wider(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape, steps: &mut u64) -> Option<Block> {
    let sheet = SheetRef::Shape(at.clone());
    let number = |name: &str| number_at(reader, &sheet, &CellAddr::direct(name));
    let shape_width = number("Width")?;
    let own = match said(reader, &sheet, "TxtWidth") {
        None => Own::Shape,
        Some(text) => Own::said(&text),
    };
    let was = if own == Own::Shape { shape_width } else { number("TxtWidth")? };
    if number("TextDirection") == Some(1.0) {
        return None;
    }
    let formula = diacraft_formula::parse(own.text());
    let pinned = said(reader, &sheet, "TxtLocPinX");
    // A block at a side says another pin, and an open can only give back the text that DiaCraft writes for the middle.
    let in_the_middle =
        pinned.as_ref().is_none_or(|text| is_in_the_middle(text) && (is_written_again(text) || side_of(reader, at, &sheet) == Side::Middle));
    let needs = if in_the_middle && !formula.calls("TEXTWIDTH") { needed(reader.doc(), at, was, steps) } else { None };
    let Some(needs) = needs else {
        // A width that a person typed and that reads as one of ours is said so that it is theirs again when the file is opened.
        own_width(&formula)?;
        return Some(Block::of(
            shape,
            &Wider { own: &own, formula: own.or_inches(0.0), width: was, was, side: Side::Middle, is_the_box: false, shape_width },
        ));
    };
    let turned = |name: &str| number(name).is_some_and(|n| n != 0.0);
    let is_the_box =
        own == Own::Shape && pinned.is_none() && said(reader, &sheet, "TxtPinX").is_none() && !["TxtAngle", "FlipX", "FlipY"].into_iter().any(turned);
    // With an odd number of flips left to right, the shape's own and its groups', the block's left is the shape's right.
    let side = turned_over(side_of(reader, at, &sheet), turned("FlipX") != reader.group_flips(at).0);
    // One word is as wide as the whole text: the formula then follows the words when another program changes them.
    let one_word =
        number_of(reader.doc(), at, &format!("IF({NO_BLANK},{OF_THE_TEXT},0)"), steps).filter(|text| *text > was && *text <= needs * (1.0 + 1e-6));
    let (formula, width) = match one_word {
        Some(text) => (own.or_the_text(), text),
        None => {
            let inches = (needs * 1e4).ceil() / 1e4;
            (own.or_inches(inches), inches)
        }
    };
    // A text that no formula can hold, such as one that does not parse, is left as it is.
    if !diacraft_formula::parse(&formula).is_parsed() {
        return None;
    }
    let block = Block::of(shape, &Wider { own: &own, formula, width, was, side, is_the_box, shape_width });
    // An instance of another size than its master's holds a value of its own beside the inherited formula.
    let is_the_masters = pinned.is_some() && shape.sheet.cell("TxtLocPinX").is_none_or(|cell| !matches!(cell.formula, FormulaSlot::Local(_)));
    Some(if side == Side::Middle && is_the_masters { block.with_the_masters_pin(shape, width) } else { block })
}

/// What the cell `name` of the sheet says, its own or its master's: its formula, or its number in inches. `None` for a cell that is nowhere.
fn said(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let found = reader.resolver().resolve(sheet, &CellAddr::direct(name))?;
    if let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|cell| &cell.formula) {
        return Some(formula.source.as_ref().to_owned());
    }
    let number = found.value.cell?.value.as_ref()?.number().filter(|n| n.is_finite())?;
    Some(if number == 0.0 { "0 in".to_owned() } else { format!("{number} in") })
}

/// The side the words of the label stand at: that of its first paragraph, whose start is at the right when it is read from right to left.
fn side_of(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef) -> Side {
    let parts = shown_parts_with(reader.worked(), at);
    let (_, row) = first_rows(&parts);
    let cell = |name: &str| number_at(reader, sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(row), name));
    let from_the_right = cell("Flags") == Some(1.0);
    match cell("HorzAlign").unwrap_or(1.0) {
        1.0 => Side::Middle,
        2.0 if !from_the_right => Side::Right,
        2.0 => Side::Left,
        _ if from_the_right => Side::Right,
        _ => Side::Left,
    }
}

/// The number a cell reads as, its own or its master's.
pub(super) fn number_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    let found = reader.resolver().resolve(sheet, addr)?;
    if reader.worked().needs_working_out(sheet, addr, &found) {
        return reader.worked().number_of(sheet, addr, &found).filter(|n| n.is_finite());
    }
    let found = reader.resolver().root_standin(sheet, addr, &found).unwrap_or(found);
    found.value.cell?.value.as_ref()?.number().filter(|n| n.is_finite())
}

pub(super) fn options() -> EvalOptions {
    EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() }
}

/// How wide the block of the label must be for each of its words to have room, or `None` where one `width` wide has it.
fn needed(doc: &Document, at: &ShapeRef, width: f64, steps: &mut u64) -> Option<f64> {
    let budget = Budget { steps: *steps, bytes: Budget::DEFAULT_BYTES };
    let (needed, spent) = width_for_words(doc, at, width, &options(), &budget);
    *steps = steps.saturating_sub(spent);
    needed
}

/// What the formula `text` works out to on the shape, from the values its cells hold.
pub(super) fn number_of(doc: &Document, at: &ShapeRef, text: &str, steps: &mut u64) -> Option<f64> {
    let budget = Budget { steps: *steps, bytes: Budget::DEFAULT_BYTES };
    let done = evaluate_text_with(doc, &SheetRef::Shape(at.clone()), None, text, &options(), &budget);
    *steps = steps.saturating_sub(done.steps);
    match done.result {
        EvalResult::Value(diacraft_calc::Value::Number(q)) if q.stored.is_finite() => Some(q.stored),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/long_words/tests.rs"]
mod tests;
