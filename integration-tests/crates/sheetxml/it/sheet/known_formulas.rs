//! **A reader that holds the formulas it has met gives the cells that say one formula one allocation, and charges for it once** (`SheetReader::with_known_formulas`). It is a choice of the reader: one
//! that does not choose it reads a formula for every cell. What a cell reads as is the same in both.
mod any_order;

use std::sync::Arc;

use diacraft_doc::{CellName, FormulaSlot};
use diacraft_formula::Formula;
use diacraft_sheetxml::model::FORMULA_NODE_BYTES;
use diacraft_sheetxml::{Caps, Cx, Scope, SheetReader, SheetStats, Warnings};

use crate::{BIG, Main, parse};

/// A formula of a connector, as every connector says it.
const SAID_BY_ALL: &str = "MAX(TEXTWIDTH(TheText),8*Char.Size)";

/// Reads a sheet of one cell for each of `formulas`, one after the other, and gives what each cell says, with the formulas that the reader could not parse.
fn read(reader: &mut SheetReader, formulas: &[String]) -> (Vec<FormulaSlot>, u64) {
    let mut warnings = Warnings::new(0);
    let mut slots = Vec::new();
    for formula in formulas {
        let el = parse(&format!("<Sheet><Cell N=\"TxtWidth\" F=\"{formula}\" V=\"1\"/></Sheet>"));
        let scope = Scope::<Main>::empty().enter(&el);
        let sheet = reader.read_sheet_only(&mut Cx::new(&mut warnings, "a test"), &el, &scope).unwrap();
        slots.push(sheet.cells.get(&CellName::new("TxtWidth")).unwrap().formula.clone());
    }
    (slots, warnings.formula_errors.values().sum())
}

/// A reader that holds the formulas it has met.
pub(super) fn holding(caps: Caps) -> SheetReader {
    SheetReader::new(caps).with_known_formulas()
}

/// What a reader has spent once it has read `formulas`.
fn spent(mut reader: SheetReader, formulas: &[String]) -> SheetStats {
    read(&mut reader, formulas);
    reader.stats()
}

fn times(formula: &str, n: usize) -> Vec<String> {
    vec![formula.to_owned(); n]
}

fn local(slot: &FormulaSlot) -> &Arc<Formula> {
    match slot {
        FormulaSlot::Local(formula) => formula,
        other => panic!("no formula of the cell's own: {other:?}"),
    }
}

#[test]
fn the_cells_that_say_one_formula_share_it() {
    let (slots, _) = read(&mut holding(BIG), &times(SAID_BY_ALL, 3));
    assert!(slots.iter().all(|slot| Arc::ptr_eq(local(slot), local(&slots[0]))));
    assert_eq!(&*local(&slots[0]).source, SAID_BY_ALL);
    let (apart, _) = read(&mut SheetReader::new(BIG), &times(SAID_BY_ALL, 2));
    assert!(!Arc::ptr_eq(local(&apart[0]), local(&apart[1])), "a reader that does not hold them");
    assert_eq!(slots[1], apart[1], "the cell says the same");
}

#[test]
fn a_formula_that_is_held_is_charged_once() {
    let bytes = |formula: &str, n: usize| spent(holding(BIG), &times(formula, n)).bytes;
    let each = bytes(SAID_BY_ALL, 2) - bytes(SAID_BY_ALL, 1);
    assert_eq!(bytes(SAID_BY_ALL, 1_000), bytes(SAID_BY_ALL, 1) + 999 * each);
    assert_eq!(each, bytes("Inh", 2) - bytes("Inh", 1), "a cell that says it again costs what a cell without a formula of its own costs");
    let stats = spent(holding(BIG), &times(SAID_BY_ALL, 1_000));
    assert_eq!(stats.formula_nodes, spent(holding(BIG), &times(SAID_BY_ALL, 1)).formula_nodes, "it is parsed once");
    assert_eq!(stats.formula_cells, 1_000, "each cell that says a formula is counted");
}

/// What the reader holds beside the sheets is said with what it was charged: a sheet that is let go of leaves it.
#[test]
fn the_formulas_that_the_reader_holds_are_a_part_of_what_it_was_charged() {
    let mut reader = holding(BIG);
    assert_eq!(reader.known_formula_bytes(), 0);
    read(&mut reader, &times("Inh", 1));
    let (empty, of_a_cell) = (reader.known_formula_bytes(), reader.stats().bytes);
    read(&mut reader, &times(SAID_BY_ALL, 1));
    let (held, first) = (reader.known_formula_bytes(), reader.stats().bytes - of_a_cell);
    read(&mut reader, &times(SAID_BY_ALL, 5));
    assert_eq!((empty, reader.known_formula_bytes()), (0, held), "said again");
    assert!(held > reader.stats().formula_nodes as u64 * FORMULA_NODE_BYTES && held <= first, "{held} of the {first} bytes of its first sheet");
    let mut other = SheetReader::new(BIG);
    read(&mut other, &times(SAID_BY_ALL, 2));
    assert_eq!(other.known_formula_bytes(), 0, "a reader that does not hold them");
}

/// Ten thousand formulas, no two the same: each is charged with its tree, the ones that the table holds and the ones past it.
#[test]
fn every_formula_that_is_said_once_is_charged() {
    let formulas: Vec<String> = (0..10_000).map(|k| format!("Width*0.5+{k}")).collect();
    let (held, apart) = (spent(holding(BIG), &formulas), spent(SheetReader::new(BIG), &formulas));
    assert_eq!(held.formula_nodes, apart.formula_nodes);
    assert!(held.bytes >= apart.bytes + 4_096 * 64, "each entry of the table is charged too: {} and {}", held.bytes, apart.bytes);
    assert!(apart.bytes >= apart.formula_nodes as u64 * FORMULA_NODE_BYTES);
    // The table is full: a formula that comes after is the cell's own, and one that the table holds is still shared.
    let mut reader = holding(BIG);
    read(&mut reader, &formulas);
    let (slots, _) = read(&mut reader, &[&formulas[..1], &formulas[..1], &formulas[9_999..], &formulas[9_999..]].concat());
    assert!(Arc::ptr_eq(local(&slots[0]), local(&slots[1])));
    assert!(!Arc::ptr_eq(local(&slots[2]), local(&slots[3])));
    assert_eq!(slots[2], slots[3]);
}

/// A formula that names a shape by its number is of that shape's neighbours alone, a long one is said once, and one that does not parse is counted for each cell that says it.
#[test]
fn what_few_cells_say_takes_no_room_of_the_table() {
    let long = format!("Width+{}", vec!["1"; 126].join("+"));
    assert_eq!(long.len(), 257);
    for formula in ["Sheet.12!Width*0.5", long.as_str(), "Width*("] {
        let (slots, errors) = read(&mut holding(BIG), &times(formula, 2));
        assert!(!Arc::ptr_eq(local(&slots[0]), local(&slots[1])), "{formula}");
        assert_eq!(slots[0], slots[1], "{formula}");
        assert_eq!(errors, if formula == "Width*(" { 2 } else { 0 }, "{formula}");
        assert_eq!(spent(holding(BIG), &times(formula, 2)), spent(SheetReader::new(BIG), &times(formula, 2)), "{formula}");
    }
}

/// The nodes of the document are spent by the first cell that says a formula, and a cell that says it again needs none.
#[test]
fn a_formula_that_is_held_is_read_when_no_node_is_left() {
    let nodes = spent(holding(BIG), &times(SAID_BY_ALL, 1)).formula_nodes;
    let caps = Caps { formula_nodes: nodes, ..BIG };
    let (slots, errors) = read(&mut holding(caps), &[times(SAID_BY_ALL, 3), times("Width*0.5", 1)].concat());
    assert!(slots[..3].iter().all(|slot| local(slot).is_parsed()));
    assert!(!local(&slots[3]).is_parsed(), "one that the reader has not met needs nodes of its own");
    assert_eq!(errors, 1);
}

#[test]
fn the_two_markers_are_no_formula() {
    let (slots, _) = read(&mut holding(BIG), &["Inh", "No Formula", "Inh"].map(str::to_owned));
    assert_eq!(slots, [FormulaSlot::Inherit, FormulaSlot::NoFormula, FormulaSlot::Inherit]);
}
