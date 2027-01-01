//! The numbers of shapes that formulas name.

use super::{names_a_page, shapes_in};
use crate::io::check::compare::Compare;
use crate::tally::io;
use diacraft_testkit::build::{DocBuilder, PageBuilder};

fn named(formula: &str) -> Vec<u32> {
    shapes_in(formula).collect()
}

#[test]
fn a_number_that_ends_the_name_of_a_shape_is_named() {
    assert_eq!(named("Sheet.5!Width+sheet.12!Height"), [5, 12]);
    assert_eq!(named("GUARD(Pages[Site-2]!Sheet.7!PinX)"), [7], "after the name of a page");
    assert_eq!(named("'Big disc.v2.8'!PinX"), [8], "in quotes, after the stem of a master's name");
    assert_eq!(named("Disc.9 !PinX"), [9], "with a blank before the mark");
    assert_eq!(named("DEPENDSON(4,Sheet.3!SheetRef())"), [3], "before a call");
}

#[test]
fn a_number_that_ends_no_name_is_not_named() {
    for formula in ["", "!", "Width*0.5", "Box5!Width", "ThePage!PageWidth", "User.Row_1", "Sheet.99999999999!Width", "Sheet.!Width", "5!"] {
        assert_eq!(named(formula), Vec::<u32>::new(), "{formula}");
    }
}

#[test]
fn a_formula_that_names_a_page_is_told_from_one_that_does_not() {
    assert!(names_a_page("Pages[2]!Sheet.5!Width") && names_a_page("1+PAGES[Site]!Sheet.5!Width"));
    assert!(!names_a_page("ThePage!PageWidth") && !names_a_page("Sheet.5!Width"));
}

#[test]
fn a_formula_that_names_a_page_is_scanned_once_for_all_the_shapes_it_names() {
    let shapes: String = (1..=8).map(|n| format!("Sheet.{n}!PinX")).collect::<Vec<_>>().join("+");
    let formula = format!("Pages[1]!Sheet.9!PinX+{shapes}");
    let doc = DocBuilder::new().page(1, PageBuilder::new().formula("PageWidth", &formula, "0")).build();
    let mut compare = Compare::new(&doc, &doc, false, u64::MAX);
    io::reset();
    compare.named_shapes().expect("named shapes");
    assert_eq!(io::formulas_scanned_for_page(), 1, "the page name is looked for once, not once for each shape the formula names");
}
