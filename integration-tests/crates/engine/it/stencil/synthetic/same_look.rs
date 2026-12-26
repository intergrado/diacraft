//! The same-look check on a stencil of the tests' own: what it names, and what it asks to be taken out.

use diacraft_engine::stencil::builtin_stencil;
use diacraft_engine::stencil::synthetic::alike::{self, STENCIL};

use crate::stencil::same_look::{AlikeList, FactLines, check_stencil};

/// What the check says of the synthetic stencil with the list `rows`.
fn check(rows: &str) -> Vec<String> {
    let _installed = alike::install();
    let stencil = builtin_stencil(STENCIL).unwrap_or_else(|| panic!("no stencil {STENCIL}"));
    check_stencil(stencil, &AlikeList::parse(rows), &FactLines::new())
}

/// One figure in two sizes (written in other fixed lengths) and one arrow at two lengths (written the same, its places apart) are each one drawing; the triangle is no part of either.
#[test]
fn the_test_names_two_masters_with_one_drawing() {
    assert_eq!(
        check(""),
        [
            "syn-alike: drawn alike, and no row of the list names exactly these: large small",
            "syn-alike: drawn alike, and no row of the list names exactly these: long-arrow short-arrow",
        ]
    );
    // With the two rows the stencil is as the list says.
    assert_eq!(check("syn-alike\tsize\tsmall large\t-\t-\nsyn-alike\tsize\tshort-arrow long-arrow\t-\t-"), Vec::<String>::new());
}

#[test]
fn a_row_whose_shapes_no_longer_look_alike_is_to_be_taken_out() {
    let found = check("syn-alike\tsize\tsmall large other\t-\t-\nsyn-alike\tsize\tshort-arrow long-arrow\t-\t-");
    assert_eq!(
        found,
        [
            "syn-alike: drawn alike, and no row of the list names exactly these: large small",
            "syn-alike: take out other, which no longer looks like the others of its row",
        ]
    );
}

/// A shape to draw leaves its row when it is drawn anew; while it still looks like a neighbor the check names both, and a shape to draw has its facts kept.
#[test]
fn a_shape_to_draw_that_is_taken_out_of_its_row_while_it_looks_alike_is_named() {
    let found = check("syn-alike\tsize\t-\tshort-arrow long-arrow\t-\nsyn-alike\tsize\tsmall\t-\t-");
    assert!(found.iter().any(|f| f == "syn-alike: drawn alike, and no row of the list names exactly these: large small"), "{found:?}");
    assert!(found.iter().filter(|f| f.contains("no facts line for a shape to draw")).count() == 2, "{found:?}");
}
