//! What stays when the shapes that say a formula in DiaCraft's data are let go of: the formulas that the reader holds, each paid for by the shape that said it first.

use proptest::prelude::*;

use crate::ext::names;
use crate::ext::payload;
use crate::limits::Limits;
use crate::read::{ITEM_BYTES, Reader};

/// Formulas that differ in little, one that names a shape by its number, which is never held, and none.
const SAID: [&str; 7] =
    ["Width*0.5", "Width*0.5 ", "width*0.5", "MAX(TEXTWIDTH(TheText),8*Char.Size)", "Height*0.25+Width*0.75", "Sheet.12!Width*0.5", "Inh"];

/// Whether the reader holds the formula at this place of [`SAID`] once it has met it.
fn is_held(formula: usize) -> bool {
    formula < 5
}

/// The data of a shape with one cell that says `formula`.
fn said(formula: &str) -> String {
    format!("<Sheet><Cell N='TxtWidth' V='1' F='{formula}'/></Sheet>")
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_formula_stays_with_the_shape_that_said_it_first_and_a_later_shape_leaves_nothing(shapes in proptest::collection::vec(0..SAID.len(), 1..24)) {
        let limits = Limits::default();
        let mut r = Reader::new(&limits);
        let mut later_ones: [Option<u64>; SAID.len()] = [None; SAID.len()];
        let mut met = [false; SAID.len()];
        let mut stays = 0;
        for (number, shape) in shapes.into_iter().enumerate() {
            let (start, items, known) = (r.child_start(), r.report.work.items, r.ext.sheets.known_formula_bytes());
            let tier2 = payload::decode(&mut r, &[(names::CELLS.to_owned(), said(SAID[shape]))]).unwrap();
            prop_assert_eq!(tier2.cells.len(), 1);
            drop(tier2);
            let (charged, let_go) = (r.report.work.items - items, r.let_go_since(start));
            // The first shape of all brings the order of its cells, which stays too.
            if number == 0 || (is_held(shape) && !met[shape]) {
                prop_assert!(let_go < charged, "{:?} is met: {} of {} items go", SAID[shape], let_go, charged);
                stays += charged - let_go;
                met[shape] = true;
                prop_assert!(!is_held(shape) || r.ext.sheets.known_formula_bytes() > known);
            } else {
                prop_assert_eq!(let_go, charged, "{:?} is said again", SAID[shape]);
                prop_assert_eq!(*later_ones[shape].get_or_insert(charged), charged, "each later one costs the same");
            }
        }
        prop_assert!(stays * ITEM_BYTES as u64 >= r.ext.sheets.kept_for_later_bytes(), "{} items stay", stays);
    }
}
