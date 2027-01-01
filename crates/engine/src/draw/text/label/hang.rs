//! Where the words of a connector stand by the side of the block they are at: in the middle of the line, under it for words at the top and over it for
//! words at the bottom. The block is as high as its words, so the turning centre says it, which is on the line.

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, FormulaSlot, SheetRef, Value, WriteOrigin};

use super::{OF_THE_LINES, held_formula, in_box};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::text_block::block_number;
use crate::snap::geometry::Budget;
use crate::stencil::number_text;

/// The turning centre up the block, as a share of its height, by `VerticalAlign`: words at the top, in the middle and at the bottom.
const SHARES: [(f64, &str); 3] = [(1.0, "TxtHeight*1"), (0.5, "TxtHeight*0.5"), (0.0, "TxtHeight*0")];

const MIDDLE: (f64, &str) = SHARES[1];

const ALIGN: &str = "VerticalAlign";
const CENTRE: &str = "TxtLocPinY";

/// Where the turning centre of the label of `sheet` stands up its block, as a share of the height and as a formula: in the middle, but for a connector whose block is as high as its words.
pub(super) fn centre(reader: &Reader<'_>, sheet: &SheetRef) -> (f64, &'static str) {
    let goes_by_the_words = held_formula(reader, sheet, &CellAddr::direct("TxtHeight")).is_some_and(|height| height.source.trim() == OF_THE_LINES);
    let align = CellAddr::direct(ALIGN);
    if !goes_by_the_words || !reader.is_set(sheet, &align) {
        return MIDDLE;
    }
    match reader.addr_number(sheet, &align) {
        0.0 => SHARES[0],
        2.0 => SHARES[2],
        _ => MIDDLE,
    }
}

/// `changes`, those of an edit of `doc`, with the turning centre of each connector whose `VerticalAlign` is among them put where its words are to stand, and with the block of another program's
/// connector made as high as the box of its line where its words now stand at an edge of it. A centre that a person placed stays.
pub(crate) fn follow_the_side(mut changes: Changes, doc: &mut Document) -> Result<Changes, Problem> {
    let align = CellAddr::direct(ALIGN);
    let writes: Vec<(SheetRef, CellWrite)> = {
        let mut turned = changes.cells.iter().filter(|(_, addr)| *addr == align).peekable();
        if turned.peek().is_none() {
            return Ok(changes);
        }
        let reader = Reader::new(doc);
        let mut budget = Budget::new();
        turned
            .flat_map(|(sheet, _)| {
                [centre_write(&reader, sheet), in_box::height_write(&reader, sheet, &mut budget)]
                    .into_iter()
                    .flatten()
                    .map(move |write| (sheet.clone(), write))
            })
            .collect()
    };
    for (sheet, write) in &writes {
        changes.cells.push((sheet.clone(), write.addr.clone()));
    }
    if !writes.is_empty() {
        doc.write_batch(writes)?;
    }
    Ok(changes)
}

fn centre_write(reader: &Reader<'_>, sheet: &SheetRef) -> Option<CellWrite> {
    let SheetRef::Shape(at) = sheet else { return None };
    let shape = reader.doc().shape(at)?;
    if !reader.is_routed(sheet) || !reader.is_one_d(sheet) {
        return None;
    }
    let (share, formula) = centre(reader, sheet);
    let held = match &shape.sheet.cell(CENTRE)?.formula {
        FormulaSlot::Local(held) => held.source.trim(),
        _ => return None,
    };
    if held == formula || !SHARES.iter().any(|(_, ours)| *ours == held) {
        return None;
    }
    let value = Value::from_text(&number_text(block_number(reader, sheet, "TxtHeight") * share));
    let edit = CellEdit::Formula { formula: diacraft_formula::parse(formula).into(), value: Some(value) };
    Some(CellWrite { addr: CellAddr::direct(CENTRE), edit, origin: WriteOrigin::Drawing })
}
