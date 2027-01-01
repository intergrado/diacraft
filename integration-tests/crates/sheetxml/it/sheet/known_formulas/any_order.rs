//! What holds of any drawing's formulas, in whatever order its cells say them, with a table that has room for all of them or for few.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellName, FormulaSlot};
use diacraft_formula::Formula;
use diacraft_sheetxml::{Cx, Scope, SheetReader, Warnings, price};
use proptest::prelude::*;

use super::{holding, local};
use crate::{BIG, Main, parse};

/// The formulas that a table holds, and what the entry of one costs before the margin.
const ROOM: usize = 4_096;
const ENTRY_BYTES: u64 = 64;

/// The cells of a sheet here, by name.
const CELLS: [&str; 4] = ["TxtWidth", "PinX", "PinY", "Height"];

/// What becomes of a formula.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// The cells that say it share it, where the table has room.
    Shared,
    /// It is the cell's own whatever was said before.
    Own,
    /// It is no formula.
    Marker,
}

/// A sum that is `len` bytes long.
fn sum(len: usize) -> String {
    let text = format!("Width+{}", "1+".repeat(len / 2));
    format!("{}1", &text[..len - 1])
}

/// Formulas that differ in little: in a space, in the case of a letter, in one digit.
fn formula() -> impl Strategy<Value = (String, Fate)> {
    let shared = prop_oneof![
        4 => prop::sample::select(vec!["Width*0.5", "Width*0.5 ", " Width*0.5", "width*0.5", "Width *0.5", "Width*0.50", "1", "MAX(TEXTWIDTH(TheText),8*Char.Size)"]).prop_map(str::to_owned),
        3 => (0..6u32).prop_map(|n| format!("Height*{n}")),
        1 => Just(sum(256)),
    ];
    let own = prop_oneof![Just(sum(258)), Just("Sheet.12!Width*0.5".to_owned()), Just("Width*(".to_owned())];
    prop_oneof![
        8 => shared.prop_map(|text| (text, Fate::Shared)),
        2 => own.prop_map(|text| (text, Fate::Own)),
        1 => prop::sample::select(vec!["Inh", "No Formula"]).prop_map(|text| (text.to_owned(), Fate::Marker)),
    ]
}

/// The formulas that the cells of one sheet say.
fn sheet() -> impl Strategy<Value = Vec<(String, Fate)>> {
    proptest::collection::vec(formula(), 1..=CELLS.len())
}

/// What the cells of a sheet with `formulas` say, and what the sheet was charged.
fn read<'a>(reader: &mut SheetReader, formulas: impl Iterator<Item = &'a str>) -> (Vec<FormulaSlot>, u64) {
    let (mut xml, mut names) = (String::new(), Vec::new());
    for (name, formula) in CELLS.into_iter().zip(formulas) {
        xml += &format!("<Cell N=\"{name}\" F=\"{formula}\" V=\"1\"/>");
        names.push(CellName::new(name));
    }
    let el = parse(&format!("<Sheet>{xml}</Sheet>"));
    let before = reader.stats().bytes;
    let read = reader.read_sheet_only(&mut Cx::new(&mut Warnings::new(0), "a test"), &el, &Scope::<Main>::empty().enter(&el)).unwrap();
    let slots = names.iter().map(|name| read.cells.get(name).unwrap().formula.clone()).collect();
    (slots, reader.stats().bytes - before)
}

/// A reader that holds the formulas it meets, with room for `room` more of them.
fn with_room(room: usize) -> SheetReader {
    let mut reader = holding(BIG);
    for number in room..ROOM {
        read(&mut reader, std::iter::once(format!("Angle+{number}").as_str()));
    }
    reader
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// The charge is held to that of a reader that shares nothing and is given `Inh`, which is no formula, wherever the table has the formula by then.
    #[test]
    fn the_first_cell_that_says_a_formula_pays_for_it_and_the_later_ones_for_none(
        room in prop_oneof![12 => Just(ROOM), 1 => 0..=3usize],
        sheets in proptest::collection::vec(sheet(), 1..12),
    ) {
        let (mut reader, mut apart) = (with_room(room), SheetReader::new(BIG));
        if room < ROOM {
            // The words and the orders of cells that the first reader has met by now cost it nothing any more.
            read(&mut apart, std::iter::once("Inh"));
        }
        let mut shared: HashMap<String, Arc<Formula>> = HashMap::new();
        let mut own: Vec<Arc<Formula>> = Vec::new();
        for sheet in sheets {
            let known = reader.known_formula_bytes();
            let mut met: Vec<&str> = Vec::new();
            let mut said_apart = Vec::new();
            for (text, fate) in &sheet {
                let is_held = shared.contains_key(text) || met.contains(&text.as_str());
                if *fate == Fate::Shared && !is_held && shared.len() + met.len() < room {
                    met.push(text);
                }
                said_apart.push(if is_held { "Inh" } else { text.as_str() });
            }
            let (slots, charge) = read(&mut reader, sheet.iter().map(|(text, _)| text.as_str()));
            let (_, charge_apart) = read(&mut apart, said_apart.iter().copied());
            prop_assert_eq!(charge, charge_apart + met.len() as u64 * price::with_margin(ENTRY_BYTES), "{:?} with {} formulas held", &sheet, shared.len());
            let noted = reader.known_formula_bytes() - known;
            prop_assert!(if met.is_empty() { noted == 0 } else { noted > 0 && noted <= charge }, "{} noted of {}", noted, charge);
            for ((text, fate), slot) in sheet.iter().zip(&slots) {
                if *fate == Fate::Marker {
                    prop_assert!(!matches!(slot, FormulaSlot::Local(_)));
                    continue;
                }
                let formula = local(slot);
                prop_assert_eq!(&*formula.source, text.as_str());
                if met.contains(&text.as_str()) && !shared.contains_key(text) {
                    shared.insert(text.clone(), Arc::clone(formula));
                }
                match shared.get(text) {
                    Some(first) => prop_assert!(Arc::ptr_eq(first, formula), "{} is said again", text),
                    None => own.push(Arc::clone(formula)),
                }
            }
        }
        // No two texts share, and no cell shares what is a cell's own.
        let mut all: Vec<_> = shared.values().chain(&own).map(Arc::as_ptr).collect();
        let count = all.len();
        all.sort_unstable();
        all.dedup();
        prop_assert_eq!(all.len(), count);
    }
}
