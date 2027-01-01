//! Shapes that say formulas in DiaCraft's data. A formula that many shapes say is held once and charged once; one that a single shape says is charged to that shape, however many there are.

use std::sync::Arc;

use diacraft_doc::{CellName, FormulaSlot};
use diacraft_odg::{Limits, read_partial};

use super::{attr_value, many, size};
use crate::support::drawing::Drawing;

/// The cells of the data of one shape.
const CELLS: usize = 10;

/// The nodes of the tree of one of the formulas here: the call, the sum, the two products and what they are of.
const NODES: u64 = 9;

/// `n` rectangles, each on a style of its own whose data says ten cells, with the formula that `formula` gives for each of them.
fn rectangles(n: usize, formula: impl Fn(usize) -> String) -> Drawing {
    Drawing::a4()
        .auto(&many(n, |k| {
            let cells: String =
                (0..CELLS).map(|c| format!("<Cell N=\"User{c}\" F=\"{}\" V=\"{k}\"/>", formula(k * CELLS + c))).collect();
            format!(
                r#"<style:style style:name="gr{k}" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:cells="{}"/></style:style>"#,
                attr_value(&format!("<Sheet>{cells}</Sheet>"))
            )
        }))
        .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" {}/>"#, size(k))))
}

/// The rectangles say the same ten formulas.
pub(super) fn the_same(n: usize) -> Drawing {
    rectangles(n, |at| format!("MAX(Width*0.5,Height*0.5+{})", at % CELLS))
}

/// No two cells of the drawing say the same formula.
pub(super) fn of_their_own(n: usize) -> Drawing {
    rectangles(n, |at| format!("MAX(Width*0.5,Height*0.5+{at})"))
}

/// The items that a read of `drawing` spends.
fn items(drawing: &Drawing) -> u64 {
    let (read, report) = read_partial(&drawing.bytes(), &Limits::default());
    assert!(read.is_ok());
    report.index.read_cost().items
}

/// A node of a tree is charged 128 bytes, two items.
#[test]
fn a_formula_that_every_shape_says_is_charged_to_the_first() {
    let each = |drawing: fn(usize) -> Drawing| (items(&drawing(400)) - items(&drawing(100))) / 300;
    let (same, own) = (each(the_same), each(of_their_own));
    assert!(own >= same + CELLS as u64 * NODES * 2, "{same} items a shape that says what the others say, {own} a shape with formulas of its own");
}

#[test]
fn the_shapes_that_say_one_formula_share_it() {
    let (read, _) = read_partial(&the_same(3).bytes(), &Limits::default());
    let doc = read.unwrap();
    let formulas: Vec<_> = (&doc.pages.get(0).unwrap().shapes)
        .into_iter()
        .map(|shape| match &shape.sheet.cells.get(&CellName::new("User4")).unwrap().formula {
            FormulaSlot::Local(formula) => Arc::clone(formula),
            other => panic!("no formula: {other:?}"),
        })
        .collect();
    assert_eq!(formulas.len(), 3);
    assert_eq!(&*formulas[0].source, "MAX(Width*0.5,Height*0.5+4)");
    assert!(formulas.iter().all(|formula| Arc::ptr_eq(formula, &formulas[0])));
}

/// A read that lets go of each shape holds the formulas on, for the shapes after it: the figure of such a read has them, and one of shapes that all say the same does not grow with the shapes.
#[test]
fn a_read_that_keeps_no_shape_says_the_formulas_that_it_holds() {
    let beside = |drawing: fn(usize) -> Drawing, n: usize| {
        let cost = *drawing(n).read().1.index.read_cost();
        cost.package_data_bytes() - cost.transient_bytes()
    };
    let more = |drawing: fn(usize) -> Drawing| beside(drawing, 200) - beside(drawing, 100);
    let trees = 100 * CELLS as u64 * NODES * 128;
    assert!(more(of_their_own) >= trees, "{} bytes more, and the trees alone take {trees}", more(of_their_own));
    assert!(more(the_same) * 2 < more(of_their_own), "{} bytes more for a hundred shapes that say what the others say", more(the_same));
}
