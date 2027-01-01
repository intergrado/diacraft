//! Shapes with rows in DiaCraft's data. A row that many shapes say alike is held once and charged once; one that a single shape says is charged to that shape.

use std::fmt::Write as _;
use std::sync::Arc;

use diacraft_odg::{Limits, read_partial};

use super::{attr_value, many, size};
use crate::support::drawing::Drawing;

/// The rows of the data of one shape.
const ROWS: usize = 3;

/// The items that the first leaf of a map of cells is charged: 1,344 bytes.
const LEAF: u64 = 1_344 / 64;

/// `n` rectangles, each on a style of its own whose data says a section with the rows that `rows` gives for it.
fn rectangles(n: usize, rows: impl Fn(usize) -> String) -> Drawing {
    Drawing::a4()
        .auto(&many(n, |k| {
            format!(
                r#"<style:style style:name="gr{k}" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:s-User="{}"/></style:style>"#,
                attr_value(&format!("<Sheet><Section N=\"User\">{}</Section></Sheet>", rows(k)))
            )
        }))
        .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" {}/>"#, size(k))))
}

/// Rows of one cell, whose value is what `value` gives for the number of the row.
fn rows(value: impl Fn(usize) -> String) -> String {
    (0..ROWS).fold(String::new(), |mut rows, at| {
        write!(rows, r#"<Row N="Kind{at}"><Cell N="Value" V="{}"/></Row>"#, value(at)).unwrap();
        rows
    })
}

/// Every rectangle says the same rows.
pub(super) fn alike(n: usize) -> Drawing {
    rectangles(n, |_| rows(|at| format!("Kind of part {at}")))
}

/// Each says rows of its own.
pub(super) fn of_their_own(n: usize) -> Drawing {
    rectangles(n, |k| rows(|at| format!("Part {at} of {k}")))
}

/// Every rectangle says one row, whose formula is long.
pub(super) fn alike_with_a_long_formula(n: usize) -> Drawing {
    let formula = format!("MAX({})", ["Width*0.125"; 17].join(","));
    assert!((200..256).contains(&formula.len()), "a formula that is long, and that a read holds for the shapes after the first");
    rectangles(n, |_| format!(r#"<Row N="Side"><Cell N="Value" F="{formula}" V="1"/></Row>"#))
}

/// The items that a read of `drawing` spends.
fn items(drawing: &Drawing) -> u64 {
    let (read, report) = read_partial(&drawing.bytes(), &Limits::default());
    assert!(read.is_ok());
    report.index.read_cost().items
}

/// What a shape after the first pays for its rows is their text: the maps of their cells are no part of it.
#[test]
fn a_row_that_every_shape_says_is_charged_to_the_first() {
    let each = |drawing: fn(usize) -> Drawing| (items(&drawing(400)) - items(&drawing(100))) / 300;
    let (same, own) = (each(alike), each(of_their_own));
    assert!(own >= same + ROWS as u64 * LEAF * 3 / 4, "{same} items a shape that says what the others say, {own} a shape with rows of its own");
}

/// The shapes after the first pay nothing for a formula that the read holds: what is given back for their rows has none of it.
#[test]
fn what_is_given_back_for_a_row_is_no_more_than_it_was_charged() {
    let of_the_rows = |n: usize| items(&alike_with_a_long_formula(n)).saturating_sub(items(&rectangles(n, |_| String::new())));
    let (one, many) = (of_the_rows(1), of_the_rows(300));
    assert!(one > LEAF && many >= one, "{one} items for the row of one shape, {many} for that of three hundred");
}

#[test]
fn the_shapes_that_say_one_row_share_it_and_no_other() {
    let of = |drawing: Drawing| {
        let doc = read_partial(&drawing.bytes(), &Limits::default()).0.unwrap();
        let shapes = &doc.pages.get(0).unwrap().shapes;
        let rows = shapes.iter().map(|shape| {
            let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "User").unwrap();
            section.rows.iter().cloned().collect::<Vec<_>>()
        });
        rows.collect::<Vec<_>>()
    };
    let same = of(alike(3));
    assert_eq!((same.len(), same[0].len()), (3, ROWS));
    assert!(same.iter().all(|rows| rows.iter().zip(&same[0]).all(|(row, first)| Arc::ptr_eq(row, first))));
    let own = of(of_their_own(2));
    assert!(own[0].iter().zip(&own[1]).all(|(a, b)| !Arc::ptr_eq(a, b) && a != b));
}

/// A read that lets go of each shape holds the rows on, for the shapes after it: the figure of such a read has them.
#[test]
fn a_read_that_keeps_no_shape_says_the_rows_that_it_holds() {
    let beside = |n: usize| {
        let cost = *of_their_own(n).read().1.index.read_cost();
        cost.package_data_bytes() - cost.transient_bytes()
    };
    let more = beside(6) - beside(2);
    assert!(more >= 4 * ROWS as u64 * LEAF * 64, "{more} bytes more for the rows of four shapes");
}
